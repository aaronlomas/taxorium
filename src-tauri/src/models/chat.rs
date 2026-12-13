use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::AppState;

const MAX_MENSAJE: usize = 2000;
const MAX_EMISOR: usize = 120;
const MENSAJES_POR_CONSULTA: i64 = 200;

/// Mensaje del chat interno entre el servidor y los vendedores.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MensajeChat {
    pub id: i64,
    pub emisor: String,
    /// Usuario del vendedor destinatario o `"todos"`.
    pub destino: String,
    pub mensaje: String,
    pub fecha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrearMensajeChat {
    pub emisor: String,
    pub destino: String,
    pub mensaje: String,
}

fn normalizar_destino(destino: &str) -> String {
    let limpio = destino.trim().trim_start_matches('@');
    if limpio.is_empty() {
        return String::new();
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
/// El destino debe ser un vendedor activo o `todos`/`all`. Se usa el usuario
/// canónico de la tabla para que las comparaciones posteriores no dependan de
/// mayúsculas o de cómo lo escribió el remitente.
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
    if destino.is_empty() {
        return Err("Indica un vendedor o usa @todos.".to_string());
    }

    let destino = if destino == "todos" {
        destino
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

    db.execute(
        "INSERT INTO chat_mensajes (emisor, destino, mensaje) VALUES (?1, ?2, ?3)",
        params![emisor, destino, mensaje],
    )
    .map_err(|e| e.to_string())?;

    let id = db.last_insert_rowid();
    db.query_row(
        "SELECT id, emisor, destino, mensaje, fecha FROM chat_mensajes WHERE id = ?1",
        params![id],
        |row| {
            Ok(MensajeChat {
                id: row.get(0)?,
                emisor: row.get(1)?,
                destino: row.get(2)?,
                mensaje: row.get(3)?,
                fecha: row.get(4)?,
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
            "SELECT id, emisor, destino, mensaje, fecha FROM (
                 SELECT id, emisor, destino, mensaje, fecha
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
            })
        })
        .map_err(|e| e.to_string())?;

    let mut mensajes = Vec::new();
    for fila in filas {
        mensajes.push(fila.map_err(|e| e.to_string())?);
    }
    Ok(mensajes)
}

#[tauri::command]
pub fn enviar_mensaje_chat(
    payload: CrearMensajeChat,
    state: State<'_, AppState>,
) -> Result<MensajeChat, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_enviar_mensaje(db, payload)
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
                 fecha TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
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
        }
    }

    #[test]
    fn normaliza_todos_y_all() {
        assert_eq!(normalizar_destino("@todos"), "todos");
        assert_eq!(normalizar_destino("ALL"), "todos");
        assert_eq!(normalizar_destino(" @max "), "max");
    }

    #[test]
    fn envia_y_filtra_por_destinatario() {
        let conn = setup_db();

        core_enviar_mensaje(&conn, payload("@todos", "Hola a todos")).unwrap();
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
    fn rechaza_destinatarios_y_mensajes_invalidos() {
        let conn = setup_db();
        assert!(core_enviar_mensaje(&conn, payload("nadie", "Hola")).is_err());
        assert!(core_enviar_mensaje(&conn, payload("max", "   ")).is_err());
        assert!(core_get_mensajes(&conn, "  ".to_string(), 0).is_err());
    }
}
