//! Servicio global de eventos en tiempo real.
//!
//! Cualquier módulo puede publicar eventos con un `topic` y un `payload`
//! serializable. Las conexiones WebSocket se suscriben al hub y reciben solo
//! lo que les corresponde. Chat es el primer consumidor, pero el servicio no
//! depende de él: mañana caja, inventario o notificaciones pueden publicar y
//! consumir sus propios topics.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use tokio::sync::broadcast;

/// Capacidad del canal. Si una caja queda rezagada más de esta cantidad de
/// eventos, el receptor recibe `Lagged` y el WebSocket le pide resincronizar
/// por HTTP en lugar de perder mensajes silenciosamente.
const CAPACIDAD_CANAL: usize = 256;

#[derive(Debug, Clone, Serialize)]
pub struct RealtimeEvent {
    pub topic: String,
    pub payload: serde_json::Value,
}

pub struct RealtimeHub {
    tx: broadcast::Sender<RealtimeEvent>,
}

impl RealtimeHub {
    fn new() -> Self {
        let (tx, _) = broadcast::channel(CAPACIDAD_CANAL);
        Self { tx }
    }

    /// Suscribe una conexión a todos los eventos. El filtrado por topic y por
    /// destinatario se hace al enviar por el WebSocket.
    pub fn subscribe(&self) -> broadcast::Receiver<RealtimeEvent> {
        self.tx.subscribe()
    }

    /// Publica un evento sin bloquear. Si no hay conexiones, devuelve 0.
    pub fn publish<T: Serialize>(&self, topic: &str, payload: T) -> usize {
        let payload = match serde_json::to_value(payload) {
            Ok(valor) => valor,
            Err(error) => {
                log::warn!("No se pudo serializar el evento {topic}: {error}");
                return 0;
            }
        };

        self.tx
            .send(RealtimeEvent {
                topic: topic.to_string(),
                payload,
            })
            .unwrap_or(0)
    }
}

static HUB: OnceLock<RealtimeHub> = OnceLock::new();

/// Instancia global del servicio de eventos.
pub fn hub() -> &'static RealtimeHub {
    HUB.get_or_init(RealtimeHub::new)
}

/// Conexiones WebSocket activas por usuario (un usuario puede tener más de una).
static USUARIOS_CONECTADOS: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();

fn mapa_conectados() -> &'static Mutex<HashMap<String, usize>> {
    USUARIOS_CONECTADOS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn registrar_usuario_conectado(usuario: &str) {
    let limpio = usuario.trim();
    if limpio.is_empty() {
        return;
    }
    let mut guard = mapa_conectados()
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner());
    *guard.entry(limpio.to_string()).or_insert(0) += 1;
}

pub(crate) fn quitar_usuario_conectado(usuario: &str) {
    let limpio = usuario.trim();
    if limpio.is_empty() {
        return;
    }
    let mut guard = mapa_conectados()
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner());
    if let Some(cantidad) = guard.get_mut(limpio) {
        if *cantidad <= 1 {
            guard.remove(limpio);
        } else {
            *cantidad -= 1;
        }
    }
}

/// Usuarios con al menos una conexión WebSocket activa, ordenados.
pub fn usuarios_conectados() -> Vec<String> {
    let guard = mapa_conectados()
        .lock()
        .unwrap_or_else(|envenenado| envenenado.into_inner());
    let mut usuarios: Vec<String> = guard.keys().cloned().collect();
    usuarios.sort_by_key(|usuario| usuario.to_lowercase());
    usuarios
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publica_eventos_a_los_suscritos() {
        let hub = RealtimeHub::new();
        let mut receptor = hub.subscribe();

        let enviados = hub.publish("chat.mensaje", serde_json::json!({ "id": 7 }));
        assert_eq!(enviados, 1);

        let evento = receptor.try_recv().expect("debe recibir el evento");
        assert_eq!(evento.topic, "chat.mensaje");
        assert_eq!(evento.payload.get("id").and_then(|v| v.as_i64()), Some(7));
    }

    #[test]
    fn publicar_sin_suscritos_no_falla() {
        let hub = RealtimeHub::new();
        assert_eq!(hub.publish("sistema", serde_json::json!({})), 0);
    }

    #[test]
    fn cuenta_conexiones_por_usuario() {
        let usuario = format!("presencia-test-{}", std::process::id());
        registrar_usuario_conectado(&usuario);
        registrar_usuario_conectado(&usuario);
        assert!(usuarios_conectados().contains(&usuario));

        quitar_usuario_conectado(&usuario);
        assert!(usuarios_conectados().contains(&usuario));

        quitar_usuario_conectado(&usuario);
        assert!(!usuarios_conectados().contains(&usuario));
    }
}
