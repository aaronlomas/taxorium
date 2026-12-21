use base64::{engine::general_purpose::STANDARD, Engine as _};
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};

use criptor::crypto::{decrypt_with_password, encrypt_with_password, verify_with_password};

use crate::AppState;

#[derive(Debug, Serialize, Deserialize)]
pub struct Seller {
    pub id: i64,
    pub nombres: Option<String>,
    pub apellidos: Option<String>,
    pub usuario: String,
    // Note: We deliberately don't send the clave_cifrada back to the client
    pub accesos: Option<String>,
    pub dominio: Option<String>,
    pub activo: bool,
}

/// Datos mínimos de un vendedor que puede ver una caja (pantalla de login y
/// directorio del chat), sin permisos ni datos sensibles.
#[derive(Debug, Serialize, Deserialize)]
pub struct PublicSeller {
    pub id: i64,
    pub nombres: Option<String>,
    pub apellidos: Option<String>,
    pub usuario: String,
    pub dominio: Option<String>,
    pub activo: bool,
}

/// Sesión validada de una caja. Se adjunta a la petición HTTP para que los
/// handlers conozcan al vendedor real y sus permisos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionVendedor {
    pub vendedor_id: i64,
    pub usuario: String,
    pub accesos: Option<String>,
    /// Caja física asignada al vendedor (`vendedores.dominio` → `cajas.nombre`).
    #[serde(default)]
    pub caja_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginSellerResponse {
    pub seller: Seller,
    pub session_token: String,
}

const SESSION_DURATION_HOURS: i64 = 24;

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSellerPayload {
    pub nombres: Option<String>,
    pub apellidos: Option<String>,
    pub usuario: String,
    pub clave_plana: String,
    /// CSV de módulos (`"sales,products"`). Se acepta también como arreglo para
    /// no romper clientes antiguos que enviaban la selección múltiple cruda.
    #[serde(default, deserialize_with = "deserialize_accesos")]
    pub accesos: Option<String>,
    pub dominio: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginSellerPayload {
    pub usuario: String,
    pub clave_plana: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateSellerPayload {
    pub nombres: Option<String>,
    pub apellidos: Option<String>,
    pub usuario: String,
    pub clave_plana: Option<String>,
    /// CSV de módulos (`"sales,products"`). Se acepta también como arreglo para
    /// no romper clientes antiguos que enviaban la selección múltiple cruda.
    #[serde(default, deserialize_with = "deserialize_accesos")]
    pub accesos: Option<String>,
    pub dominio: Option<String>,
}

/// Acepta `accesos` como CSV (`"sales,products"`), arreglo (`["sales"]`) o null,
/// normalizando siempre a CSV. Las versiones anteriores del panel enviaban un
/// arreglo y el backend rechazaba el payload completo.
fn deserialize_accesos<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{self, SeqAccess, Visitor};

    struct AccesosVisitor;

    impl<'de> Visitor<'de> for AccesosVisitor {
        type Value = Option<String>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("un CSV, un arreglo de módulos o null")
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_some<D: serde::Deserializer<'de>>(
            self,
            deserializer: D,
        ) -> Result<Self::Value, D::Error> {
            deserializer.deserialize_any(AccesosVisitor)
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            let limpio = value.trim();
            Ok((!limpio.is_empty()).then(|| limpio.to_string()))
        }

        fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
            self.visit_str(&value)
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut accesos = Vec::new();
            while let Some(acceso) = seq.next_element::<String>()? {
                let limpio = acceso.trim();
                if !limpio.is_empty() {
                    accesos.push(limpio.to_string());
                }
            }
            Ok((!accesos.is_empty()).then(|| accesos.join(",")))
        }
    }

    deserializer.deserialize_option(AccesosVisitor)
}

// Domain salt: deterministic, scoped to seller password encryption.
const SELLER_SALT: &[u8] = b"taxorium::sellers::v1";

/// Sufijo que se agrega al usuario de un vendedor dado de baja. La columna
/// `usuario` es UNIQUE y las bajas son lógicas (`activo = 0`), así que sin
/// renombrar la fila el nombre quedaría bloqueado para siempre aunque el
/// vendedor ya no aparezca en la lista.
const SELLER_DELETED_SUFFIX: &str = "#eliminado#";

/// Mensaje uniforme cuando dos vendedores intentan usar el mismo usuario.
fn mensaje_usuario_duplicado(error: rusqlite::Error, usuario: &str) -> String {
    let msg = error.to_string();
    if msg.contains("UNIQUE constraint failed") {
        format!(
            "El usuario '{}' ya existe. Por favor elige un nombre de usuario diferente.",
            usuario
        )
    } else {
        msg
    }
}

// ─── Core logic ─────────────────────────────────────────────────────────────

pub fn core_get_sellers(db: &Connection) -> Result<Vec<Seller>, String> {
    let mut stmt = db
        .prepare("SELECT id, nombres, apellidos, usuario, accesos, dominio, activo FROM vendedores WHERE activo = 1")
        .map_err(|e| e.to_string())?;

    let seller_iter = stmt
        .query_map([], |row| {
            Ok(Seller {
                id: row.get(0)?,
                nombres: row.get(1)?,
                apellidos: row.get(2)?,
                usuario: row.get(3)?,
                accesos: row.get(4)?,
                dominio: row.get(5)?,
                activo: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut sellers = Vec::new();
    for seller in seller_iter {
        sellers.push(seller.map_err(|e| e.to_string())?);
    }
    Ok(sellers)
}

pub fn core_create_seller(
    db: &Connection,
    payload: CreateSellerPayload,
    device_id: &str,
) -> Result<Seller, String> {
    let password_encrypted = encrypt_with_password(&payload.clave_plana, device_id, SELLER_SALT)
        .map_err(|e| e.to_string())?;

    db.execute(
        "INSERT INTO vendedores (nombres, apellidos, usuario, clave_cifrada, accesos, dominio) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![payload.nombres, payload.apellidos, payload.usuario, password_encrypted, payload.accesos, payload.dominio],
    )
    .map_err(|e| mensaje_usuario_duplicado(e, &payload.usuario))?;

    let id = db.last_insert_rowid();

    Ok(Seller {
        id,
        nombres: payload.nombres,
        apellidos: payload.apellidos,
        usuario: payload.usuario,
        accesos: payload.accesos,
        dominio: payload.dominio,
        activo: true,
    })
}

pub fn core_update_seller(
    db: &Connection,
    id: i64,
    payload: UpdateSellerPayload,
    device_id: &str,
) -> Result<Seller, String> {
    if let Some(pwd) = &payload.clave_plana {
        let password_encrypted =
            encrypt_with_password(pwd, device_id, SELLER_SALT).map_err(|e| e.to_string())?;
        db.execute(
            "UPDATE vendedores SET nombres = ?1, apellidos = ?2, usuario = ?3, clave_cifrada = ?4, accesos = ?5, dominio = ?6 WHERE id = ?7",
            params![payload.nombres, payload.apellidos, payload.usuario, password_encrypted, payload.accesos, payload.dominio, id],
        )
        .map_err(|e| mensaje_usuario_duplicado(e, &payload.usuario))?;
    } else {
        db.execute(
            "UPDATE vendedores SET nombres = ?1, apellidos = ?2, usuario = ?3, accesos = ?4, dominio = ?5 WHERE id = ?6",
            params![payload.nombres, payload.apellidos, payload.usuario, payload.accesos, payload.dominio, id],
        )
        .map_err(|e| mensaje_usuario_duplicado(e, &payload.usuario))?;
    }

    Ok(Seller {
        id,
        nombres: payload.nombres,
        apellidos: payload.apellidos,
        usuario: payload.usuario,
        accesos: payload.accesos,
        dominio: payload.dominio,
        activo: true,
    })
}

/// Da de baja a un vendedor y libera su nombre de usuario.
///
/// La baja es lógica (`activo = 0`) para no romper las ventas históricas que
/// lo referencian por `id`, pero el usuario se renombra para que pueda volver
/// a registrarse uno nuevo con el mismo nombre.
pub fn core_delete_seller(db: &Connection, id: i64) -> Result<(), String> {
    db.execute(
        "UPDATE vendedores
         SET activo = 0,
             usuario = usuario || ?1 || id
         WHERE id = ?2 AND activo = 1",
        params![SELLER_DELETED_SUFFIX, id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

/// Libera los usuarios de las bajas creadas por versiones anteriores, que solo
/// marcaban `activo = 0` y dejaban el nombre bloqueado por el UNIQUE.
///
/// Se ejecuta al abrir la base de datos; es idempotente porque ignora las filas
/// que ya llevan el sufijo.
pub fn core_liberar_usuarios_eliminados(db: &Connection) -> Result<usize, String> {
    db.execute(
        "UPDATE vendedores
         SET usuario = usuario || ?1 || id
         WHERE activo = 0 AND instr(usuario, ?1) = 0",
        params![SELLER_DELETED_SUFFIX],
    )
    .map_err(|e| e.to_string())
}

pub fn core_login_seller(
    db: &Connection,
    payload: LoginSellerPayload,
    device_id: &str,
) -> Result<Seller, String> {
    // Fetch the seller row by usuario only — never by hash in plaintext comparison
    let mut stmt = db
        .prepare("SELECT id, nombres, apellidos, usuario, clave_cifrada, accesos, dominio, activo FROM vendedores WHERE usuario = ?1 AND activo = 1")
        .map_err(|e| e.to_string())?;

    let result = stmt.query_row(params![payload.usuario], |row| {
        Ok((
            Seller {
                id: row.get(0)?,
                nombres: row.get(1)?,
                apellidos: row.get(2)?,
                usuario: row.get(3)?,
                accesos: row.get(5)?,
                dominio: row.get(6)?,
                activo: row.get(7)?,
            },
            row.get::<_, String>(4)?, // clave_cifrada (now stores ciphertext)
        ))
    });

    match result {
        Ok((seller, ciphertext)) => {
            if verify_with_password(&payload.clave_plana, &ciphertext, device_id, SELLER_SALT) {
                Ok(seller)
            } else {
                Err("Invalid credentials".into())
            }
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => Err("Invalid credentials".into()),
        Err(e) => Err(e.to_string()),
    }
}

fn hash_session_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Crea una sesión aleatoria para un vendedor y devuelve el token en claro.
/// En la base solo se guarda su SHA-256.
pub fn core_crear_sesion_vendedor(db: &Connection, vendedor_id: i64) -> Result<String, String> {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let token = STANDARD.encode(bytes);
    let hash = hash_session_token(&token);

    db.execute(
        "DELETE FROM sesiones_vendedor WHERE expira_en <= datetime('now', 'localtime')",
        [],
    )
    .map_err(|e| e.to_string())?;

    db.execute(
        "INSERT INTO sesiones_vendedor (token_hash, vendedor_id, expira_en)
         VALUES (?1, ?2, datetime('now', 'localtime', ?3))",
        params![
            hash,
            vendedor_id,
            format!("+{SESSION_DURATION_HOURS} hours")
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(token)
}

/// Devuelve la sesión del vendedor si el token es válido, el vendedor sigue
/// activo y la sesión no ha expirado.
pub fn core_validar_sesion_vendedor(
    db: &Connection,
    token: &str,
) -> Result<Option<SessionVendedor>, String> {
    let token = token.trim();
    if token.is_empty() {
        return Ok(None);
    }

    let hash = hash_session_token(token);
    db.query_row(
        "SELECT v.id, v.usuario, v.accesos,
                (SELECT c.id FROM cajas c
                 WHERE c.activo = 1
                   AND lower(c.nombre) = lower(v.dominio)
                 LIMIT 1)
         FROM sesiones_vendedor s
         JOIN vendedores v ON v.id = s.vendedor_id
         WHERE s.token_hash = ?1
           AND v.activo = 1
           AND s.expira_en > datetime('now', 'localtime')",
        params![hash],
        |row| {
            Ok(SessionVendedor {
                vendedor_id: row.get(0)?,
                usuario: row.get(1)?,
                accesos: row.get(2)?,
                caja_id: row.get(3)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())
}

pub fn core_get_public_sellers(db: &Connection) -> Result<Vec<PublicSeller>, String> {
    let mut stmt = db
        .prepare(
            "SELECT id, nombres, apellidos, usuario, dominio, activo
             FROM vendedores WHERE activo = 1 ORDER BY nombres, apellidos, usuario",
        )
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([], |row| {
            Ok(PublicSeller {
                id: row.get(0)?,
                nombres: row.get(1)?,
                apellidos: row.get(2)?,
                usuario: row.get(3)?,
                dominio: row.get(4)?,
                activo: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut sellers = Vec::new();
    for fila in filas {
        sellers.push(fila.map_err(|e| e.to_string())?);
    }
    Ok(sellers)
}

pub fn core_get_seller_by_id(db: &Connection, id: i64) -> Result<Option<Seller>, String> {
    db.query_row(
        "SELECT id, nombres, apellidos, usuario, accesos, dominio, activo
         FROM vendedores WHERE id = ?1 AND activo = 1",
        params![id],
        |row| {
            Ok(Seller {
                id: row.get(0)?,
                nombres: row.get(1)?,
                apellidos: row.get(2)?,
                usuario: row.get(3)?,
                accesos: row.get(4)?,
                dominio: row.get(5)?,
                activo: row.get(6)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())
}

pub fn core_login_seller_con_sesion(
    db: &Connection,
    payload: LoginSellerPayload,
    device_id: &str,
) -> Result<LoginSellerResponse, String> {
    let seller = core_login_seller(db, payload, device_id)?;
    let session_token = core_crear_sesion_vendedor(db, seller.id)?;
    Ok(LoginSellerResponse {
        seller,
        session_token,
    })
}

// ─── Tauri commands ──────────────────────────────────────────────────────────

fn get_device_id() -> String {
    crate::db::current_device_key()
}

#[tauri::command]
pub fn get_sellers(state: State<'_, AppState>) -> Result<Vec<Seller>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_sellers(db)
}

#[tauri::command]
pub fn create_seller(
    payload: CreateSellerPayload,
    state: State<'_, AppState>,
) -> Result<Seller, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_create_seller(db, payload, &get_device_id())
}

#[tauri::command]
pub fn update_seller(
    id: i64,
    payload: UpdateSellerPayload,
    state: State<'_, AppState>,
) -> Result<Seller, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_update_seller(db, id, payload, &get_device_id())
}

#[tauri::command]
pub fn delete_seller(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_delete_seller(db, id)
}

#[tauri::command]
pub fn login_seller(
    payload: LoginSellerPayload,
    state: State<'_, AppState>,
) -> Result<LoginSellerResponse, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_login_seller_con_sesion(db, payload, &get_device_id())
}

#[tauri::command]
pub fn get_public_sellers(state: State<'_, AppState>) -> Result<Vec<PublicSeller>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_public_sellers(db)
}

/// Re-cifra las contraseñas de los vendedores con una clave nueva.
///
/// Se ejecuta al migrar una base existente de la clave heredada del equipo a
/// la clave aleatoria guardada en el llavero. Es idempotente: si una fila ya
/// está cifrada con `clave_nueva` (por un intento previo interrumpido), se
/// conserva sin error.
pub fn core_migrar_claves_vendedores(
    db: &Connection,
    clave_anterior: &str,
    clave_nueva: &str,
) -> Result<usize, String> {
    let mut stmt = db
        .prepare("SELECT id, clave_cifrada FROM vendedores")
        .map_err(|e| e.to_string())?;
    let filas: Vec<(i64, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);

    let mut migradas = 0;
    for (id, cifrada) in filas {
        match decrypt_with_password(&cifrada, clave_anterior, SELLER_SALT) {
            Ok(clave) => {
                let nueva = encrypt_with_password(&clave, clave_nueva, SELLER_SALT)
                    .map_err(|e| e.to_string())?;
                db.execute(
                    "UPDATE vendedores SET clave_cifrada = ?1 WHERE id = ?2",
                    params![nueva, id],
                )
                .map_err(|e| e.to_string())?;
                migradas += 1;
            }
            Err(_) => {
                if decrypt_with_password(&cifrada, clave_nueva, SELLER_SALT).is_ok() {
                    continue;
                }
                return Err(format!(
                    "No se pudo descifrar la contraseña del vendedor {id} para migrar la clave."
                ));
            }
        }
    }

    Ok(migradas)
}

pub fn core_get_seller_password(
    db: &Connection,
    id: i64,
    device_id: &str,
) -> Result<String, String> {
    let ciphertext: String = db
        .query_row(
            "SELECT clave_cifrada FROM vendedores WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Vendedor no encontrado: {e}"))?;

    decrypt_with_password(&ciphertext, device_id, SELLER_SALT).map_err(|e| e.to_string())
}

/// Exposes the decrypted password for a specific seller ID.
/// Used by the frontend to populate the password cache on demand.
/// Runs in a background thread via `spawn_blocking` to avoid freezing the UI
/// during cryptographic key derivation and decryption.
#[tauri::command]
pub async fn get_seller_password(app: AppHandle, id: i64) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let app_state = app.state::<AppState>();
        let db_guard = app_state.db.lock().map_err(|e| e.to_string())?;
        let db = db_guard.as_ref().ok_or("Database not initialized.")?;
        core_get_seller_password(db, id, &get_device_id())
    })
    .await
    .map_err(|e| format!("Error en la tarea de desencriptación: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS vendedores (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                nombres TEXT,
                apellidos TEXT,
                usuario TEXT NOT NULL UNIQUE,
                clave_cifrada TEXT NOT NULL,
                accesos TEXT,
                dominio TEXT,
                activo BOOLEAN NOT NULL DEFAULT 1
            );
            CREATE TABLE IF NOT EXISTS cajas (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                nombre TEXT NOT NULL UNIQUE COLLATE NOCASE,
                ip TEXT,
                activo INTEGER NOT NULL DEFAULT 1,
                creado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
            );
            CREATE TABLE IF NOT EXISTS sesiones_vendedor (
                token_hash  TEXT PRIMARY KEY,
                vendedor_id INTEGER NOT NULL REFERENCES vendedores(id) ON DELETE CASCADE,
                creada_en   TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                expira_en   TEXT NOT NULL
            );",
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_create_and_get_seller_password() {
        let conn = setup_test_db();
        let device_id = "test_machine_uid_123";

        let payload = CreateSellerPayload {
            nombres: Some("Carlos".into()),
            apellidos: Some("Gomez".into()),
            usuario: "cgomez".into(),
            clave_plana: "MiClaveSecreta123".into(),
            accesos: Some("sales".into()),
            dominio: Some("retail".into()),
        };

        let seller = core_create_seller(&conn, payload, device_id).expect("Should create seller");
        assert_eq!(seller.usuario, "cgomez");

        let decrypted =
            core_get_seller_password(&conn, seller.id, device_id).expect("Should decrypt password");
        assert_eq!(decrypted, "MiClaveSecreta123");
    }

    fn payload_seller(usuario: &str) -> CreateSellerPayload {
        CreateSellerPayload {
            nombres: Some("Max".into()),
            apellidos: Some("Prueba".into()),
            usuario: usuario.into(),
            clave_plana: "clave123".into(),
            accesos: Some("sales".into()),
            dominio: None,
        }
    }

    #[test]
    fn sesion_vendedor_valida_y_respeta_actividad() {
        let conn = setup_test_db();
        let device_id = "test_machine_uid_123";
        let seller = core_create_seller(&conn, payload_seller("max@gmail.com"), device_id).unwrap();

        let token = core_crear_sesion_vendedor(&conn, seller.id).unwrap();
        let sesion = core_validar_sesion_vendedor(&conn, &token)
            .unwrap()
            .expect("la sesión recién creada debe ser válida");
        assert_eq!(sesion.vendedor_id, seller.id);
        assert_eq!(sesion.usuario, "max@gmail.com");
        assert!(core_validar_sesion_vendedor(&conn, "token-inventado")
            .unwrap()
            .is_none());

        core_delete_seller(&conn, seller.id).unwrap();
        assert!(core_validar_sesion_vendedor(&conn, &token)
            .unwrap()
            .is_none());
    }

    #[test]
    fn migra_claves_de_vendedores_a_la_nueva_clave() {
        let conn = setup_test_db();
        let clave_vieja = "clave_heredada_123";
        let clave_nueva = "clave_aleatoria_llavero_456";

        let seller = core_create_seller(&conn, payload_seller("max@gmail.com"), clave_vieja)
            .expect("debe crear el vendedor");

        let migradas = core_migrar_claves_vendedores(&conn, clave_vieja, clave_nueva)
            .expect("debe migrar las contraseñas");
        assert_eq!(migradas, 1);

        assert_eq!(
            core_get_seller_password(&conn, seller.id, clave_nueva).unwrap(),
            "clave123"
        );
        assert!(core_get_seller_password(&conn, seller.id, clave_vieja).is_err());

        // Idempotente: una segunda ejecución reconoce las filas ya migradas.
        assert_eq!(
            core_migrar_claves_vendedores(&conn, clave_vieja, clave_nueva).unwrap(),
            0
        );
    }

    #[test]
    fn eliminar_vendedor_libera_su_usuario() {
        let conn = setup_test_db();
        let device_id = "test_machine_uid_123";

        let seller = core_create_seller(&conn, payload_seller("max@gmail.com"), device_id)
            .expect("debe crear el vendedor");
        core_delete_seller(&conn, seller.id).expect("debe eliminar el vendedor");

        assert!(core_get_sellers(&conn).unwrap().is_empty());

        let recreado = core_create_seller(&conn, payload_seller("max@gmail.com"), device_id)
            .expect("el usuario eliminado debe poder reutilizarse");
        assert_eq!(recreado.usuario, "max@gmail.com");

        let inactivo: String = conn
            .query_row(
                "SELECT usuario FROM vendedores WHERE activo = 0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(inactivo.starts_with("max@gmail.com#eliminado#"));
    }

    #[test]
    fn libera_usuarios_de_bajas_anteriores_al_arrancar() {
        let conn = setup_test_db();
        conn.execute(
            "INSERT INTO vendedores (usuario, clave_cifrada, activo) VALUES ('max@gmail.com', 'x', 0)",
            [],
        )
        .unwrap();

        let liberados = core_liberar_usuarios_eliminados(&conn).unwrap();
        assert_eq!(liberados, 1);

        // Idempotente: la segunda ejecución no vuelve a renombrar.
        assert_eq!(core_liberar_usuarios_eliminados(&conn).unwrap(), 0);

        let recreado = core_create_seller(&conn, payload_seller("max@gmail.com"), "test_device")
            .expect("el usuario de una baja anterior debe poder reutilizarse");
        assert_eq!(recreado.usuario, "max@gmail.com");
    }

    #[test]
    fn acepta_accesos_como_csv_arreglo_o_ausente() {
        let csv: CreateSellerPayload = serde_json::from_str(
            r#"{"usuario":"ana","clave_plana":"secreta","accesos":"sales, products"}"#,
        )
        .unwrap();
        assert_eq!(csv.accesos.as_deref(), Some("sales, products"));

        let lista: CreateSellerPayload = serde_json::from_str(
            r#"{"usuario":"ana","clave_plana":"secreta","accesos":["sales","products",""]}"#,
        )
        .unwrap();
        assert_eq!(lista.accesos.as_deref(), Some("sales,products"));

        let ausente: CreateSellerPayload =
            serde_json::from_str(r#"{"usuario":"ana","clave_plana":"secreta"}"#).unwrap();
        assert_eq!(ausente.accesos, None);

        let actualizacion: UpdateSellerPayload =
            serde_json::from_str(r#"{"usuario":"ana","accesos":["shop"]}"#).unwrap();
        assert_eq!(actualizacion.accesos.as_deref(), Some("shop"));
    }
}
