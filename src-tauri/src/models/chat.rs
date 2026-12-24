use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, State};

use crate::AppState;

const MAX_MENSAJE: usize = 2000;
const MAX_EMISOR: usize = 120;
const MENSAJES_POR_CONSULTA: i64 = 200;
const MAX_ENVIOS_POR_MINUTO: usize = 30;

/// Límite simple en memoria por remitente. Evita que una caja o el propio
/// servidor sature la base con cientos de mensajes por minuto.
static ENVIOS_RECIENTES: OnceLock<Mutex<HashMap<String, Vec<Instant>>>> = OnceLock::new();

fn permitir_envio(emisor: &str) -> bool {
    let ahora = Instant::now();
    let mut envios = match ENVIOS_RECIENTES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
    {
        Ok(guard) => guard,
        Err(envenenado) => envenenado.into_inner(),
    };

    let marcas = envios.entry(emisor.to_string()).or_default();
    marcas.retain(|marca| ahora.duration_since(*marca) < Duration::from_secs(60));

    if marcas.len() >= MAX_ENVIOS_POR_MINUTO {
        return false;
    }

    marcas.push(ahora);
    true
}

/// Mensaje del chat interno entre el servidor y los vendedores.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MensajeChat {
    pub id: i64,
    pub emisor: String,
    /// Usuario del vendedor destinatario, `"Administrador"` o `"todos"`.
    pub destino: String,
    pub mensaje: String,
    pub fecha: String,
    /// `true` cuando se envió con una mención explícita (`@usuario`, `@todos`
    /// o `@all`). Un mensaje libre también va a `"todos"`, pero no se resalta.
    #[serde(default)]
    pub es_mencion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrearMensajeChat {
    pub emisor: String,
    /// Vacío u omitido significa mensaje libre para todos (`"todos"`).
    #[serde(default)]
    pub destino: String,
    pub mensaje: String,
    /// Indica si el mensaje usa una mención explícita en el texto.
    #[serde(default)]
    pub es_mencion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoLimpiezaChat {
    pub mensajes_eliminados: usize,
    pub mes_conservado: Option<String>,
}

fn normalizar_destino(destino: &str) -> String {
    let limpio = destino.trim().trim_start_matches('@');
    if limpio.is_empty() {
        // Sin mención el mensaje es libre y lo ve todo el equipo.
        return "todos".to_string();
    }

    let minusculas = limpio.to_lowercase();
    if minusculas == "todos" || minusculas == "all" {
        "todos".to_string()
    } else {
        limpio.to_string()
    }
}

/// Guarda un mensaje y devuelve la fila creada.
///
/// El destino debe ser un vendedor activo, `Administrador` o `todos`/`all`.
/// Se usa el usuario canónico de la tabla para que las comparaciones
/// posteriores no dependan de mayúsculas o de cómo lo escribió el remitente.
pub fn core_enviar_mensaje(
    db: &Connection,
    payload: CrearMensajeChat,
) -> Result<MensajeChat, String> {
    let mensaje = payload.mensaje.trim();
    if mensaje.is_empty() {
        return Err("Escribe un mensaje antes de enviarlo.".to_string());
    }
    if mensaje.chars().count() > MAX_MENSAJE {
        return Err(format!(
            "El mensaje no puede superar los {MAX_MENSAJE} caracteres."
        ));
    }

    let emisor = payload.emisor.trim();
    let emisor = if emisor.is_empty() {
        "Administrador"
    } else {
        emisor
    };
    if emisor.chars().count() > MAX_EMISOR {
        return Err("El nombre del remitente no es válido.".to_string());
    }

    let destino = normalizar_destino(&payload.destino);

    let destino = if destino == "todos" {
        destino
    } else if destino.eq_ignore_ascii_case("Administrador") {
        // El servidor principal no es un vendedor de la tabla, pero las cajas
        // deben poder responderle en privado.
        "Administrador".to_string()
    } else {
        db.query_row(
            "SELECT usuario FROM vendedores
             WHERE activo = 1 AND lower(usuario) = lower(?1)
             LIMIT 1",
            params![destino],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("El vendedor @{destino} no existe o no está activo."))?
    };

    if !permitir_envio(emisor) {
        return Err("Demasiados mensajes en poco tiempo. Espera un momento.".to_string());
    }

    db.execute(
        "INSERT INTO chat_mensajes (emisor, destino, mensaje, es_mencion)
         VALUES (?1, ?2, ?3, ?4)",
        params![emisor, destino, mensaje, payload.es_mencion],
    )
    .map_err(|e| e.to_string())?;

    let id = db.last_insert_rowid();
    db.query_row(
        "SELECT id, emisor, destino, mensaje, fecha, es_mencion
         FROM chat_mensajes WHERE id = ?1",
        params![id],
        |row| {
            Ok(MensajeChat {
                id: row.get(0)?,
                emisor: row.get(1)?,
                destino: row.get(2)?,
                mensaje: row.get(3)?,
                fecha: row.get(4)?,
                es_mencion: row.get::<_, bool>(5)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

/// Devuelve los últimos mensajes visibles para `usuario` con id mayor a
/// `desde_id`. Incluye los dirigidos a todos, los dirigidos a él y los que él
/// mismo envió (para que su historial no quede vacío).
pub fn core_get_mensajes(
    db: &Connection,
    usuario: String,
    desde_id: i64,
) -> Result<Vec<MensajeChat>, String> {
    let usuario = usuario.trim();
    if usuario.is_empty() {
        return Err("No se indicó el usuario del chat.".to_string());
    }

    let desde = desde_id.max(0);
    let mut stmt = db
        .prepare(
            "SELECT id, emisor, destino, mensaje, fecha, es_mencion FROM (
                 SELECT id, emisor, destino, mensaje, fecha, es_mencion
                 FROM chat_mensajes
                 WHERE id > ?1
                   AND (destino = 'todos' OR destino = ?2 OR emisor = ?2)
                 ORDER BY id DESC
                 LIMIT ?3
             )
             ORDER BY id ASC",
        )
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map(params![desde, usuario, MENSAJES_POR_CONSULTA], |row| {
            Ok(MensajeChat {
                id: row.get(0)?,
                emisor: row.get(1)?,
                destino: row.get(2)?,
                mensaje: row.get(3)?,
                fecha: row.get(4)?,
                es_mencion: row.get::<_, bool>(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut mensajes = Vec::new();
    for fila in filas {
        mensajes.push(fila.map_err(|e| e.to_string())?);
    }
    Ok(mensajes)
}

/// Envía el mensaje y publica el evento global para las conexiones WebSocket.
/// La escritura SQLite se ejecuta en `spawn_blocking` desde los handlers.
pub fn core_enviar_y_publicar(
    db: &Connection,
    payload: CrearMensajeChat,
) -> Result<MensajeChat, String> {
    let mensaje = core_enviar_mensaje(db, payload)?;
    crate::realtime::hub().publish("chat.mensaje", &mensaje);
    Ok(mensaje)
}

#[tauri::command]
pub async fn enviar_mensaje_chat(
    app: AppHandle,
    payload: CrearMensajeChat,
) -> Result<MensajeChat, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let db_guard = state.db.lock().map_err(|e| e.to_string())?;
        let db = db_guard.as_ref().ok_or("Database not initialized.")?;
        core_enviar_y_publicar(db, payload)
    })
    .await
    .map_err(|e| format!("Error en la tarea de envío del chat: {e}"))?
}

#[tauri::command]
pub fn get_chat_mensajes(
    usuario: String,
    desde_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<MensajeChat>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_mensajes(db, usuario, desde_id)
}

#[tauri::command]
pub fn get_usuarios_chat_conectados() -> Vec<String> {
    crate::realtime::usuarios_conectados()
}

/// Borra todos los mensajes del chat interno.
pub fn core_limpiar_todos_mensajes(db: &Connection) -> Result<usize, String> {
    db.execute("DELETE FROM chat_mensajes", [])
        .map_err(|e| format!("No se pudo limpiar el historial de chat: {e}"))
}

/// Borra los mensajes de chat anteriores al mes calendario indicado (`YYYY-MM`).
pub fn core_limpiar_mensajes_mes_actual(
    db: &Connection,
    mes_actual: &str,
) -> Result<usize, String> {
    db.execute(
        "DELETE FROM chat_mensajes WHERE substr(fecha, 1, 7) != ?1",
        params![mes_actual],
    )
    .map_err(|e| format!("No se pudo limpiar el historial de chat: {e}"))
}

fn estado_servidor_para_chat(app: &AppHandle) -> Result<(), String> {
    if crate::config::load_config(app).role.as_deref() != Some("server") {
        return Err(
            "Solo el servidor principal puede limpiar el historial de chat.".to_string(),
        );
    }
    Ok(())
}

#[tauri::command]
pub fn limpiar_todos_mensajes_chat(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ResultadoLimpiezaChat, String> {
    estado_servidor_para_chat(&app)?;
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    let mensajes_eliminados = core_limpiar_todos_mensajes(db)?;
    Ok(ResultadoLimpiezaChat {
        mensajes_eliminados,
        mes_conservado: None,
    })
}

#[tauri::command]
pub fn limpiar_mensajes_chat_mes_actual(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ResultadoLimpiezaChat, String> {
    estado_servidor_para_chat(&app)?;
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    let mes_actual = chrono::Local::now().format("%Y-%m").to_string();
    let mensajes_eliminados = core_limpiar_mensajes_mes_actual(db, &mes_actual)?;
    Ok(ResultadoLimpiezaChat {
        mensajes_eliminados,
        mes_conservado: Some(mes_actual),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE vendedores (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 usuario TEXT NOT NULL UNIQUE,
                 activo INTEGER NOT NULL DEFAULT 1
             );
             CREATE TABLE chat_mensajes (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 emisor TEXT NOT NULL,
                 destino TEXT NOT NULL,
                 mensaje TEXT NOT NULL,
                 fecha TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                 es_mencion INTEGER NOT NULL DEFAULT 0
             );
             INSERT INTO vendedores (usuario) VALUES ('max');
             INSERT INTO vendedores (usuario) VALUES ('ana');",
        )
        .unwrap();
        conn
    }

    fn payload(destino: &str, mensaje: &str) -> CrearMensajeChat {
        CrearMensajeChat {
            emisor: "Administrador".to_string(),
            destino: destino.to_string(),
            mensaje: mensaje.to_string(),
            es_mencion: !destino.trim().is_empty(),
        }
    }

    #[test]
    fn normaliza_todos_y_all() {
        assert_eq!(normalizar_destino("@todos"), "todos");
        assert_eq!(normalizar_destino("ALL"), "todos");
        assert_eq!(normalizar_destino(" @max "), "max");
        assert_eq!(normalizar_destino(""), "todos");
        assert_eq!(normalizar_destino("   "), "todos");
    }

    #[test]
    fn mensaje_sin_mencion_lo_ven_todos() {
        let conn = setup_db();
        let creado = core_enviar_mensaje(&conn, payload("", "Mensaje libre")).unwrap();
        assert_eq!(creado.destino, "todos");
        assert!(!creado.es_mencion);

        let de_max = core_get_mensajes(&conn, "max".to_string(), 0).unwrap();
        let de_ana = core_get_mensajes(&conn, "ana".to_string(), 0).unwrap();
        assert_eq!(de_max.len(), 1);
        assert_eq!(de_ana.len(), 1);
        assert_eq!(de_ana[0].mensaje, "Mensaje libre");
        assert!(!de_ana[0].es_mencion);
    }

    #[test]
    fn envia_y_filtra_por_destinatario() {
        let conn = setup_db();

        let para_todos = core_enviar_mensaje(&conn, payload("@todos", "Hola a todos")).unwrap();
        assert!(para_todos.es_mencion);
        core_enviar_mensaje(&conn, payload("max", "Solo para Max")).unwrap();

        let de_max = core_get_mensajes(&conn, "max".to_string(), 0).unwrap();
        assert_eq!(de_max.len(), 2);

        let de_ana = core_get_mensajes(&conn, "ana".to_string(), 0).unwrap();
        assert_eq!(de_ana.len(), 1);
        assert_eq!(de_ana[0].mensaje, "Hola a todos");

        let desde_ultimo = core_get_mensajes(&conn, "max".to_string(), de_max[1].id).unwrap();
        assert!(desde_ultimo.is_empty());
    }

    #[test]
    fn usa_el_usuario_canonico_del_vendedor() {
        let conn = setup_db();
        conn.execute(
            "UPDATE vendedores SET usuario = 'Max' WHERE usuario = 'max'",
            [],
        )
        .unwrap();

        let creado = core_enviar_mensaje(&conn, payload("@MAX", "Hola")).unwrap();
        assert_eq!(creado.destino, "Max");
    }

    #[test]
    fn permite_responder_al_administrador() {
        let conn = setup_db();
        let respuesta = CrearMensajeChat {
            emisor: "max".to_string(),
            destino: "administrador".to_string(),
            mensaje: "Recibido, jefe".to_string(),
            es_mencion: true,
        };

        let creado = core_enviar_mensaje(&conn, respuesta).unwrap();
        assert_eq!(creado.destino, "Administrador");

        let de_admin = core_get_mensajes(&conn, "Administrador".to_string(), 0).unwrap();
        assert_eq!(de_admin.len(), 1);
        assert_eq!(de_admin[0].mensaje, "Recibido, jefe");

        let de_max = core_get_mensajes(&conn, "max".to_string(), 0).unwrap();
        assert_eq!(de_max.len(), 1);
        assert_eq!(de_max[0].destino, "Administrador");
    }

    #[test]
    fn rechaza_destinatarios_y_mensajes_invalidos() {
        let conn = setup_db();
        assert!(core_enviar_mensaje(&conn, payload("nadie", "Hola")).is_err());
        assert!(core_enviar_mensaje(&conn, payload("max", "   ")).is_err());
        assert!(core_get_mensajes(&conn, "  ".to_string(), 0).is_err());
    }

    #[test]
    fn limpia_mensajes_antiguos_y_todos() {
        let conn = setup_db();
        conn.execute_batch(
            "INSERT INTO chat_mensajes (emisor, destino, mensaje, fecha) VALUES
                ('Administrador', 'max', 'Noviembre 1', '2026-11-15 10:00:00'),
                ('Administrador', 'max', 'Noviembre 2', '2026-11-20 10:00:00'),
                ('Administrador', 'max', 'Diciembre 1', '2026-12-15 10:00:00'),
                ('max', 'Administrador', 'Diciembre 2', '2026-12-16 10:00:00');",
        )
        .unwrap();

        let eliminados = core_limpiar_mensajes_mes_actual(&conn, "2026-12").unwrap();
        assert_eq!(eliminados, 2);
        let restantes: i64 = conn
            .query_row("SELECT COUNT(*) FROM chat_mensajes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(restantes, 2);

        let eliminados = core_limpiar_todos_mensajes(&conn).unwrap();
        assert_eq!(eliminados, 2);
        let restantes: i64 = conn
            .query_row("SELECT COUNT(*) FROM chat_mensajes", [], |r| r.get(0))
            .unwrap();
        assert_eq!(restantes, 0);
    }
}
