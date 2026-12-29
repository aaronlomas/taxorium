use crate::emit;
use crate::models::branch::SEDES;
use crate::models::catalogs::{TIPOS_COMPROBANTE, TIPOS_OPERACION, TIPOS_PAGO};
use crate::models::currency::TIPO_MONEDA;
use crate::models::customers::{
    CLIENTES_VARIOS_NOMBRE, CLIENTES_VARIOS_NUM_DOC, CLIENTES_VARIOS_TIPO_DOC,
};
use crate::models::series::SERIES_DEFECTO;
use crate::models::tax_types::{DESTINO_AFECTACION_COMPRAS, TIPOS_AFECTACION_VENTAS};
use crate::models::units::UNITS;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use rand::RngCore;
use rusqlite::{params, Connection, OptionalExtension};
use rusqlite_migration::{Migrations, M};
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// Clave heredada de versiones antiguas cuando `machine_uid` no estaba
/// disponible. Solo se usa para abrir y migrar bases existentes; nunca para
/// crear una base nueva.
const LEGACY_DEVICE_KEY_FALLBACK: &str = "default_secure_password_123!";
const DEVICE_KEY_FILE: &str = "device_key";
const KEYRING_SERVICE: &str = "com.taxorium.app";
const KEYRING_USER: &str = "sqlcipher-db-key";

/// Clave resuelta del equipo, cacheada en memoria para que todos los módulos
/// (DB, vendedores, copias de seguridad) usen exactamente el mismo valor.
static DEVICE_KEY: Mutex<Option<String>> = Mutex::new(None);

fn machine_key() -> String {
    machine_uid::get().unwrap_or_else(|_| LEGACY_DEVICE_KEY_FALLBACK.to_string())
}

fn device_key_path(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|dir| dir.join(DEVICE_KEY_FILE))
}

/// Lee la clave heredada que versiones anteriores guardaban en disco junto a
/// la base de datos. Solo sirve para abrir y migrar instalaciones existentes.
fn leer_clave_archivo_legacy(app: &AppHandle) -> Option<String> {
    device_key_path(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|raw| raw.trim().to_string())
        .filter(|key| !key.is_empty())
}

fn eliminar_clave_archivo_legacy(app: &AppHandle) {
    let Some(path) = device_key_path(app) else {
        return;
    };
    if path.exists() {
        if let Err(e) = fs::remove_file(&path) {
            log::warn!(
                "No se pudo eliminar la clave heredada en {}: {e}",
                path.display()
            );
        }
    }
}

fn clave_keyring() -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|e| format!("No se pudo acceder al llavero del SO: {e}"))?;

    match entry.get_password() {
        Ok(valor) if !valor.trim().is_empty() => Ok(Some(valor)),
        Ok(_) => Ok(None),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("No se pudo leer la clave del llavero del SO: {e}")),
    }
}

fn guardar_clave_keyring(clave: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|e| format!("No se pudo acceder al llavero del SO: {e}"))?;
    entry
        .set_password(clave)
        .map_err(|e| format!("No se pudo guardar la clave en el llavero del SO: {e}"))
}

/// Genera una clave aleatoria de 256 bits (CSPRNG del sistema operativo).
fn generar_clave_aleatoria() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    STANDARD.encode(bytes)
}

fn guardar_en_cache(clave: &str) {
    let mut guard = DEVICE_KEY.lock().unwrap_or_else(|e| e.into_inner());
    *guard = Some(clave.to_string());
}

/// Devuelve la clave de cifrado de la base de datos ya resuelta. Si todavía no
/// se primó, intenta leerla del llavero o recurre a la clave heredada del
/// equipo para no romper llamadas fuera del ciclo de arranque.
pub fn current_device_key() -> String {
    {
        let guard = DEVICE_KEY.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(key) = guard.as_ref() {
            return key.clone();
        }
    }

    if let Ok(Some(key)) = clave_keyring() {
        guardar_en_cache(&key);
        return key;
    }

    machine_key()
}

/// Identificador estable del dispositivo para licencias. Es un hash con
/// dominio separado, nunca la clave que cifra la base de datos.
pub fn license_device_id() -> String {
    use sha2::{Digest, Sha256};

    let origen = machine_uid::get().unwrap_or_else(|_| current_device_key());
    let mut hasher = Sha256::new();
    hasher.update(b"taxorium-license-device::v1::");
    hasher.update(origen.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) fn obtener_migraciones() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(include_str!("../migrations/01_esquema_inicial.sql")),
        // Migración 2: Amplía el CHECK constraint de estado_validez para incluir
        // 'anulado'. SQLite no permite ALTER COLUMN, por lo que se usa el patrón
        // estándar: renombrar → recrear → copiar → eliminar temporal.
        M::up(
            "PRAGMA foreign_keys = OFF;
             ALTER TABLE comprobantes RENAME TO _comprobantes_old;
             CREATE TABLE comprobantes (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 fecha_de_emision TEXT NOT NULL,
                 cliente TEXT NOT NULL,
                 numero_comprobante TEXT NOT NULL UNIQUE,
                 estado_validez TEXT NOT NULL DEFAULT 'registrado'
                     CHECK (estado_validez IN ('registrado', 'rechazado', 'aceptado', 'anulado')),
                 estado_pago TEXT NOT NULL DEFAULT 'pendiente'
                     CHECK (estado_pago IN ('pendiente', 'pagado')),
                 xml_firmado TEXT,
                 moneda TEXT NOT NULL DEFAULT 'PEN',
                 tipo_cambio REAL,
                 gravado REAL NOT NULL DEFAULT 0,
                 igv REAL NOT NULL DEFAULT 0,
                 total REAL NOT NULL DEFAULT 0,
                 forma_pago TEXT NOT NULL DEFAULT 'Contado' REFERENCES tipos_pago(codigo),
                 monto_neto_pendiente REAL,
                 fecha_vencimiento TEXT,
                 estado BOOLEAN NOT NULL DEFAULT 1,
                 hash_cpe TEXT,
                 estado_sunat INTEGER NOT NULL DEFAULT 0,
                 codigo_cdr TEXT,
                 descripcion_cdr TEXT,
                 xml_cdr TEXT
             );
             INSERT INTO comprobantes SELECT * FROM _comprobantes_old;
             DROP TABLE _comprobantes_old;
             CREATE INDEX IF NOT EXISTS idx_comprobantes_numero ON comprobantes(numero_comprobante);
             CREATE INDEX IF NOT EXISTS idx_comprobantes_estado_validez ON comprobantes(estado_validez);
             PRAGMA foreign_keys = ON;",
        ),
        // Migración 3: Tabla anulaciones para almacenar historial, tickets y
        // CDRs devueltos por SUNAT al procesar una Comunicación de Baja o anulación.
        M::up(
            "DROP TABLE IF EXISTS anulaciones;
             CREATE TABLE anulaciones (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
                 tipo TEXT NOT NULL CHECK (tipo IN ('baja', 'nota_credito', 'local')),
                 motivo TEXT NOT NULL,
                 id_baja TEXT,
                 ticket TEXT,
                 codigo_cdr TEXT,
                 descripcion_cdr TEXT,
                 xml_cdr TEXT,
                 xml_baja_firmado TEXT,
                 fecha_anulacion TEXT NOT NULL DEFAULT (datetime('now'))
             );
             CREATE INDEX IF NOT EXISTS idx_anulaciones_comprobante ON anulaciones(comprobante_id);
             CREATE INDEX IF NOT EXISTS idx_anulaciones_ticket ON anulaciones(ticket);",
        ),
        // Migración 4: cobranza (cuotas y abonos) y estado de pago 'parcial'.
        //
        // La migración 2 recrea `comprobantes` con el patrón rename→create→copy→drop.
        // SQLite reescribe las FK de las tablas hijas hacia `_comprobantes_old`, por
        // lo que aquí se reparan `comprobantes_detalles` y se recrean `cuotas`/`pagos`
        // (creadas por el esquema inicial) apuntando ya a la tabla definitiva.
        //
        // Para no volver a romper las FK de `anulaciones`, `comprobantes` se sustituye
        // con una tabla nueva + DROP + RENAME (no se renombra la tabla original). Las
        // claves foráneas se desactivan desde `run_migrations` antes de ejecutar las
        // migraciones, porque un PRAGMA dentro de la transacción no tendría efecto.
        M::up(
            r#"DROP TRIGGER IF EXISTS trg_pagos_comprobante_ai;
               DROP TRIGGER IF EXISTS trg_pagos_comprobante_au_old;
               DROP TRIGGER IF EXISTS trg_pagos_comprobante_au_new;
               DROP TRIGGER IF EXISTS trg_pagos_comprobante_ad;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_ai;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_au_old;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_au_new;
               DROP TRIGGER IF EXISTS trg_pagos_cuota_ad;

               CREATE TABLE comprobantes_nuevo (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   fecha_de_emision TEXT NOT NULL,
                   cliente TEXT NOT NULL,
                   numero_comprobante TEXT NOT NULL UNIQUE,
                   estado_validez TEXT NOT NULL DEFAULT 'registrado'
                       CHECK (estado_validez IN ('registrado', 'rechazado', 'aceptado', 'anulado')),
                   estado_pago TEXT NOT NULL DEFAULT 'pendiente'
                       CHECK (estado_pago IN ('pendiente', 'parcial', 'pagado')),
                   xml_firmado TEXT,
                   moneda TEXT NOT NULL DEFAULT 'PEN',
                   tipo_cambio REAL,
                   gravado REAL NOT NULL DEFAULT 0,
                   igv REAL NOT NULL DEFAULT 0,
                   total REAL NOT NULL DEFAULT 0,
                   forma_pago TEXT NOT NULL DEFAULT 'Contado' REFERENCES tipos_pago(codigo),
                   monto_neto_pendiente REAL,
                   fecha_vencimiento TEXT,
                   estado BOOLEAN NOT NULL DEFAULT 1,
                   hash_cpe TEXT,
                   estado_sunat INTEGER NOT NULL DEFAULT 0,
                   codigo_cdr TEXT,
                   descripcion_cdr TEXT,
                   xml_cdr TEXT
               );
               INSERT INTO comprobantes_nuevo (
                   id, fecha_de_emision, cliente, numero_comprobante, estado_validez,
                   estado_pago, xml_firmado, moneda, tipo_cambio, gravado, igv, total,
                   forma_pago, monto_neto_pendiente, fecha_vencimiento, estado, hash_cpe,
                   estado_sunat, codigo_cdr, descripcion_cdr, xml_cdr
               )
               SELECT
                   id, fecha_de_emision, cliente, numero_comprobante, estado_validez,
                   estado_pago, xml_firmado, moneda, tipo_cambio, gravado, igv, total,
                   forma_pago, monto_neto_pendiente, fecha_vencimiento, estado, hash_cpe,
                   estado_sunat, codigo_cdr, descripcion_cdr, xml_cdr
               FROM comprobantes;
               DROP TABLE comprobantes;
               ALTER TABLE comprobantes_nuevo RENAME TO comprobantes;
               CREATE INDEX IF NOT EXISTS idx_comprobantes_numero ON comprobantes(numero_comprobante);
               CREATE INDEX IF NOT EXISTS idx_comprobantes_estado_validez ON comprobantes(estado_validez);

               -- Reparar la FK de comprobantes_detalles (quedó apuntando a _comprobantes_old).
               CREATE TABLE comprobantes_detalles_nuevo (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   comprobante_id INTEGER NOT NULL,
                   producto_id INTEGER NOT NULL,
                   cantidad REAL NOT NULL CHECK (cantidad > 0),
                   precio_unitario REAL NOT NULL,
                   afectacion_venta TEXT NOT NULL,
                   igv REAL NOT NULL DEFAULT 0,
                   total REAL NOT NULL DEFAULT 0,
                   FOREIGN KEY(comprobante_id) REFERENCES comprobantes(id),
                   FOREIGN KEY(producto_id) REFERENCES productos(id),
                   FOREIGN KEY(afectacion_venta) REFERENCES afectaciones_venta(codigo)
               );
               INSERT INTO comprobantes_detalles_nuevo (
                   id, comprobante_id, producto_id, cantidad, precio_unitario,
                   afectacion_venta, igv, total
               )
               SELECT
                   id, comprobante_id, producto_id, cantidad, precio_unitario,
                   afectacion_venta, igv, total
               FROM comprobantes_detalles;
               DROP TABLE comprobantes_detalles;
               ALTER TABLE comprobantes_detalles_nuevo RENAME TO comprobantes_detalles;

               -- Recrear cobranza apuntando a la tabla comprobantes definitiva.
               DROP TABLE IF EXISTS pagos;
               DROP TABLE IF EXISTS cuotas;

               CREATE TABLE cuotas (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
                   numero INTEGER NOT NULL DEFAULT 1,
                   monto REAL NOT NULL CHECK (monto > 0),
                   fecha_vencimiento TEXT NOT NULL,
                   estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'pagado')),
                   UNIQUE (comprobante_id, numero)
               );

               CREATE TABLE pagos (
                   id INTEGER PRIMARY KEY AUTOINCREMENT,
                   comprobante_id INTEGER NOT NULL REFERENCES comprobantes(id),
                   cuota_id INTEGER REFERENCES cuotas(id) ON DELETE SET NULL,
                   monto REAL NOT NULL CHECK (monto > 0),
                   fecha_pago TEXT NOT NULL DEFAULT (datetime('now')),
                   metodo_pago TEXT NOT NULL CHECK (length(trim(metodo_pago)) > 0),
                   referencia TEXT,
                   nota TEXT
               );

               CREATE INDEX IF NOT EXISTS idx_cuotas_comprobante ON cuotas(comprobante_id);
               CREATE INDEX IF NOT EXISTS idx_cuotas_vencimiento ON cuotas(fecha_vencimiento, estado);
               CREATE INDEX IF NOT EXISTS idx_pagos_comprobante ON pagos(comprobante_id);
               CREATE INDEX IF NOT EXISTS idx_pagos_cuota ON pagos(cuota_id);
               CREATE INDEX IF NOT EXISTS idx_pagos_fecha ON pagos(fecha_pago);

               CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_ai
               AFTER INSERT ON pagos
               BEGIN
                   UPDATE comprobantes
                      SET monto_neto_pendiente = MAX(
                              0,
                              total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id)
                          ),
                          estado_pago = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) >= total
                                  THEN 'pagado'
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) > 0
                                  THEN 'parcial'
                              ELSE 'pendiente'
                          END
                    WHERE id = NEW.comprobante_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_au_old
               AFTER UPDATE ON pagos
               WHEN OLD.comprobante_id <> NEW.comprobante_id
               BEGIN
                   UPDATE comprobantes
                      SET monto_neto_pendiente = MAX(
                              0,
                              total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id)
                          ),
                          estado_pago = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) >= total
                                  THEN 'pagado'
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) > 0
                                  THEN 'parcial'
                              ELSE 'pendiente'
                          END
                    WHERE id = OLD.comprobante_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_au_new
               AFTER UPDATE ON pagos
               BEGIN
                   UPDATE comprobantes
                      SET monto_neto_pendiente = MAX(
                              0,
                              total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id)
                          ),
                          estado_pago = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) >= total
                                  THEN 'pagado'
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = NEW.comprobante_id) > 0
                                  THEN 'parcial'
                              ELSE 'pendiente'
                          END
                    WHERE id = NEW.comprobante_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_comprobante_ad
               AFTER DELETE ON pagos
               BEGIN
                   UPDATE comprobantes
                      SET monto_neto_pendiente = MAX(
                              0,
                              total - (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id)
                          ),
                          estado_pago = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) >= total
                                  THEN 'pagado'
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = OLD.comprobante_id) > 0
                                  THEN 'parcial'
                              ELSE 'pendiente'
                          END
                    WHERE id = OLD.comprobante_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_ai
               AFTER INSERT ON pagos
               WHEN NEW.cuota_id IS NOT NULL
               BEGIN
                   UPDATE cuotas
                      SET estado = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = NEW.cuota_id) >= monto
                                  THEN 'pagado'
                              ELSE 'pendiente'
                          END
                    WHERE id = NEW.cuota_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_au_old
               AFTER UPDATE ON pagos
               WHEN OLD.cuota_id IS NOT NULL AND OLD.cuota_id IS NOT NEW.cuota_id
               BEGIN
                   UPDATE cuotas
                      SET estado = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = OLD.cuota_id) >= monto
                                  THEN 'pagado'
                              ELSE 'pendiente'
                          END
                    WHERE id = OLD.cuota_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_au_new
               AFTER UPDATE ON pagos
               WHEN NEW.cuota_id IS NOT NULL
               BEGIN
                   UPDATE cuotas
                      SET estado = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = NEW.cuota_id) >= monto
                                  THEN 'pagado'
                              ELSE 'pendiente'
                          END
                    WHERE id = NEW.cuota_id;
               END;

               CREATE TRIGGER IF NOT EXISTS trg_pagos_cuota_ad
               AFTER DELETE ON pagos
               WHEN OLD.cuota_id IS NOT NULL
               BEGIN
                   UPDATE cuotas
                      SET estado = CASE
                              WHEN (SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE cuota_id = OLD.cuota_id) >= monto
                                  THEN 'pagado'
                              ELSE 'pendiente'
                          END
                    WHERE id = OLD.cuota_id;
               END;"#,
        ),
        // Migración 5: unifica `comprobantes.fecha_de_emision` en ISO 8601.
        //
        // Las versiones anteriores guardaban `DD/MM/YYYY [HH:MM]`, lo que rompía
        // filtros y agrupaciones cronológicas. Se conserva la hora si existe.
        M::up(
            "UPDATE comprobantes
                SET fecha_de_emision =
                    substr(fecha_de_emision, 7, 4) || '-' ||
                    substr(fecha_de_emision, 4, 2) || '-' ||
                    substr(fecha_de_emision, 1, 2) ||
                    CASE
                        WHEN length(fecha_de_emision) > 10
                        THEN substr(fecha_de_emision, 11)
                        ELSE ''
                    END
              WHERE fecha_de_emision LIKE '__/__/____%';",
        ),
        // Migración 6: completa las series de comprobantes.
        //
        // Antes, las series por defecto solo se sembraban cuando la tabla estaba
        // vacía; por eso las bases existentes nunca recibían las series de notas
        // de crédito/débito. `INSERT OR IGNORE` respeta las series que el usuario
        // ya tenga configuradas (el código es único).
        M::up(
            "INSERT OR IGNORE INTO series (codigo, tipo_documento, numero_actual) VALUES
                 ('F001', '01', 1),
                 ('B001', '03', 1),
                 ('FC01', '07', 1),
                 ('BC01', '07', 1),
                 ('FD01', '08', 1),
                 ('BD01', '08', 1);",
        ),
        // Migración 7: chat interno entre el servidor y los vendedores.
        // Se agrega aquí para que las bases existentes reciban la tabla; las
        // nuevas ya la crean desde `01_esquema_inicial.sql`.
        M::up(
            "CREATE TABLE IF NOT EXISTS chat_mensajes (
                 id      INTEGER PRIMARY KEY AUTOINCREMENT,
                 emisor  TEXT NOT NULL,
                 destino TEXT NOT NULL,
                 mensaje TEXT NOT NULL,
                 fecha   TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
             );
             CREATE INDEX IF NOT EXISTS idx_chat_mensajes_destino ON chat_mensajes(destino, id);
             CREATE INDEX IF NOT EXISTS idx_chat_mensajes_emisor ON chat_mensajes(emisor, id);",
        ),
        // Migración 8: sesiones de vendedor para autorizar las cajas en HTTP.
        M::up(
            "CREATE TABLE IF NOT EXISTS sesiones_vendedor (
                 token_hash  TEXT PRIMARY KEY,
                 vendedor_id INTEGER NOT NULL REFERENCES vendedores(id) ON DELETE CASCADE,
                 creada_en   TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                 expira_en   TEXT NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_sesiones_vendedor_vendedor ON sesiones_vendedor(vendedor_id);
             CREATE INDEX IF NOT EXISTS idx_sesiones_vendedor_expira ON sesiones_vendedor(expira_en);",
        ),
    ])
}

pub fn init_db(app: &AppHandle) -> Result<Connection, String> {
    let app_dir = app.path().app_data_dir().map_err(|e| {
        let msg = format!("No se pudo obtener el directorio de datos de la app: {e}");
        emit::error(app, "db", &msg);
        msg
    })?;

    if !app_dir.exists() {
        fs::create_dir_all(&app_dir).map_err(|e| e.to_string())?;
    }

    let db_path = app_dir.join("taxorium.db");

    let clave_llavero = match clave_keyring() {
        Ok(valor) => valor,
        Err(e) => {
            log::warn!("{e}");
            None
        }
    };

    // Base nueva: clave aleatoria de 256 bits en el llavero del SO. No se usa
    // `machine_uid` ni la clave heredada para bases nuevas.
    if !db_path.exists() {
        let clave = match clave_llavero {
            Some(clave) => clave,
            None => {
                let nueva = generar_clave_aleatoria();
                guardar_clave_keyring(&nueva).map_err(|e| {
                    let msg = format!(
                        "No se pudo crear la base de datos: se requiere acceso al llavero del sistema operativo para guardar la clave ({e})."
                    );
                    emit::error(app, "db", &msg);
                    msg
                })?;
                nueva
            }
        };

        guardar_en_cache(&clave);
        let conn = open_encrypted_db(&db_path, &clave).map_err(|e| {
            let msg = format!(
                "No se pudo crear la base de datos en {}: {e}",
                db_path.display()
            );
            emit::error(app, "db", &msg);
            msg
        })?;
        eliminar_clave_archivo_legacy(app);
        return finalizar_init_db(conn, app);
    }

    // Base existente: primero la clave del llavero y luego las claves heredadas
    // para poder abrir y migrar instalaciones de versiones anteriores.
    let mut candidatos: Vec<String> = Vec::new();
    if let Some(clave) = clave_llavero.clone() {
        candidatos.push(clave);
    }
    if let Some(clave) = leer_clave_archivo_legacy(app) {
        if !candidatos.contains(&clave) {
            candidatos.push(clave);
        }
    }
    for clave in [machine_key(), LEGACY_DEVICE_KEY_FALLBACK.to_string()] {
        if !candidatos.contains(&clave) {
            candidatos.push(clave);
        }
    }

    let mut abierta: Option<(String, Connection)> = None;
    let mut ultimo_error = String::new();
    for clave in candidatos {
        match open_encrypted_db(&db_path, &clave) {
            Ok(conn) => {
                abierta = Some((clave, conn));
                break;
            }
            Err(e) => ultimo_error = e,
        }
    }

    let (clave_apertura, mut conn) = abierta.ok_or_else(|| {
        let msg = format!(
            "No se pudo abrir la base de datos en {}: {ultimo_error}",
            db_path.display()
        );
        emit::error(app, "db", &msg);
        msg
    })?;

    if clave_llavero.as_deref() == Some(clave_apertura.as_str()) {
        guardar_en_cache(&clave_apertura);
        eliminar_clave_archivo_legacy(app);
        return finalizar_init_db(conn, app);
    }

    // Migración: pasar la base a la clave del llavero (aleatoria si aún no hay).
    let clave_destino = match clave_llavero {
        Some(clave) => clave,
        None => {
            let nueva = generar_clave_aleatoria();
            match guardar_clave_keyring(&nueva) {
                Ok(()) => nueva,
                Err(e) => {
                    log::warn!(
                        "No se pudo guardar la clave en el llavero del SO ({e}); se continúa con la clave heredada."
                    );
                    guardar_en_cache(&clave_apertura);
                    return finalizar_init_db(conn, app);
                }
            }
        }
    };

    let migracion = (|| -> Result<(), String> {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        crate::models::sellers::core_migrar_claves_vendedores(
            &tx,
            &clave_apertura,
            &clave_destino,
        )?;
        tx.commit().map_err(|e| e.to_string())?;

        conn.pragma_update(None, "rekey", &clave_destino)
            .map_err(|e| format!("No se pudo rotar la clave SQLCipher: {e}"))?;
        conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
            .map_err(|e| format!("No se pudo verificar la base tras rotar la clave: {e}"))?;
        Ok(())
    })();

    match migracion {
        Ok(()) => {
            guardar_en_cache(&clave_destino);
            eliminar_clave_archivo_legacy(app);
            log::info!("Base de datos migrada a la clave aleatoria del llavero del SO.");
        }
        Err(e) => {
            log::warn!(
                "No se pudo migrar la base a la clave del llavero ({e}); se conserva la clave heredada."
            );
            guardar_en_cache(&clave_apertura);
        }
    }

    finalizar_init_db(conn, app)
}

fn finalizar_init_db(mut conn: Connection, app: &AppHandle) -> Result<Connection, String> {
    // Ejecutar migraciones y sembrados
    run_migrations(&mut conn, app)?;
    // Liberar los usuarios de vendedores dados de baja por versiones anteriores.
    crate::models::sellers::core_liberar_usuarios_eliminados(&conn)?;
    seed_monedas(&mut conn, app)?;
    seed_units(&mut conn, app)?;
    seed_sedes(&mut conn, app)?;
    seed_almacenes(&mut conn, app)?;
    seed_afectaciones(&mut conn, app)?;
    seed_tipos_operacion(&mut conn, app)?;
    seed_tipos_pago(&mut conn, app)?;
    seed_tipos_comprobante(&mut conn, app)?;
    seed_clientes_varios(&mut conn, app)?;
    seed_series(&mut conn, app)?;
    seed_ubigeos(&mut conn, app)?;

    Ok(conn)
}

fn open_encrypted_db(path: &Path, key: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;

    conn.pragma_update(None, "key", key)
        .map_err(|e| e.to_string())?;

    // Validar encriptación antes de tocar el esquema
    conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
        .map_err(|_| "Clave de encriptación incorrecta".to_string())?;

    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;",
    )
    .map_err(|e| e.to_string())?;

    Ok(conn)
}

/// Normaliza estados SUNAT legados y deja consistentes los estados ampliados.
///
/// Estados vigentes (`comprobantes.estado_sunat`):
/// 0 = Pendiente, 1 = En proceso, 2 = Aceptado, 3 = Rechazado,
/// 4 = Anulado, 5 = Observado.
///
/// El backend antiguo grababa 1 al aceptar, 2 al rechazar y 3 al anular. Se
/// usan `codigo_cdr` y `estado_validez` como discriminadores. Las observaciones
/// de SUNAT (códigos desde 4000) pasan a estado 5 con validez `aceptado`.
/// Es idempotente: el código nuevo nunca vuelve a escribir los valores antiguos
/// que aquí se migran.
fn normalizar_estados_sunat(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "UPDATE comprobantes SET estado_sunat = 2
          WHERE estado_sunat = 1 AND codigo_cdr = '0';
         UPDATE comprobantes
            SET estado_sunat = CASE
                    WHEN CAST(codigo_cdr AS INTEGER) >= 4000 THEN 5
                    ELSE 3
                END,
                estado_validez = CASE
                    WHEN CAST(codigo_cdr AS INTEGER) >= 4000 THEN 'aceptado'
                    ELSE estado_validez
                END
          WHERE estado_sunat = 2
            AND codigo_cdr IS NOT NULL
            AND trim(codigo_cdr) <> ''
            AND trim(codigo_cdr) <> '0';
         UPDATE comprobantes SET estado_sunat = 4
          WHERE estado_sunat = 3 AND estado_validez = 'anulado';
         UPDATE comprobantes SET estado_sunat = 4
          WHERE estado_validez = 'anulado' AND estado_sunat <> 4;",
    )
    .map_err(|e| e.to_string())
}

fn run_migrations(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let migraciones = obtener_migraciones();

    // Las migraciones recrean tablas (rename/create/copy/drop). Con las FK activas,
    // SQLite rechaza el DROP de una tabla padre que aún tiene filas hijas. El
    // `PRAGMA foreign_keys` dentro de una migración no tiene efecto porque cada
    // migración corre en su propia transacción, así que se desactiva aquí.
    conn.execute_batch("PRAGMA foreign_keys = OFF;")
        .map_err(|e| e.to_string())?;

    let resultado = migraciones.to_latest(conn);

    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| e.to_string())?;

    resultado.map_err(|e| {
        let msg = format!("Error ejecutando migraciones iniciales: {e}");
        emit::error(app, "db", &msg);
        msg
    })?;

    // Bases creadas antes de distinguir mensajes libres de menciones no tienen
    // `es_mencion` en `chat_mensajes`. Se agrega de forma idempotente.
    let tiene_es_mencion: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('chat_mensajes') WHERE name = 'es_mencion'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_es_mencion {
        conn.execute(
            "ALTER TABLE chat_mensajes ADD COLUMN es_mencion INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .map_err(|e| e.to_string())?;
        // Antes del mensaje libre, los mensajes del servidor dirigidos a todos
        // siempre provenían de una mención @todos/@all.
        conn.execute(
            "UPDATE chat_mensajes SET es_mencion = 1
             WHERE destino = 'todos' AND emisor = 'Administrador'",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    // Bases creadas antes de la migración 6 no tienen `descripcion` en `series`.
    // La migración inicial sí la incluye, así que se agrega de forma idempotente.
    let series_tiene_descripcion: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('series') WHERE name = 'descripcion'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !series_tiene_descripcion {
        conn.execute(
            "ALTER TABLE series ADD COLUMN descripcion TEXT NOT NULL DEFAULT ''",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    // Bases creadas con la primera versión del esquema no tienen esta columna.
    // `rusqlite_migration` ya marcó la migración inicial como aplicada, así que se
    // agrega de forma idempotente para no obligar a recrear la base.
    let ya_existe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'tipo_cambio'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !ya_existe {
        conn.execute("ALTER TABLE comprobantes ADD COLUMN tipo_cambio REAL", [])
            .map_err(|e| e.to_string())?;
    }

    let tiene_forma_pago: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'forma_pago'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_forma_pago {
        conn.execute(
            "ALTER TABLE comprobantes ADD COLUMN forma_pago TEXT NOT NULL DEFAULT 'Contado'",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    let tiene_monto_pendiente: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'monto_neto_pendiente'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_monto_pendiente {
        conn.execute(
            "ALTER TABLE comprobantes ADD COLUMN monto_neto_pendiente REAL",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    let tiene_fecha_venc: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes') WHERE name = 'fecha_vencimiento'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !tiene_fecha_venc {
        conn.execute(
            "ALTER TABLE comprobantes ADD COLUMN fecha_vencimiento TEXT",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    normalizar_estados_sunat(conn)?;

    // Asegurar catálogos y tablas SUNAT para Inventario y GRE
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS tipos_operacion_kardex (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
            descripcion TEXT NOT NULL,
            tipo_movimiento TEXT NOT NULL CHECK (tipo_movimiento IN ('entrada', 'salida', 'ambos'))
        );
        INSERT OR IGNORE INTO tipos_operacion_kardex (codigo, descripcion, tipo_movimiento) VALUES
        ('01', 'Venta', 'salida'),
        ('02', 'Compra', 'entrada'),
        ('03', 'Consignación recibida', 'entrada'),
        ('04', 'Consignación entregada', 'salida'),
        ('05', 'Devolución recibida', 'entrada'),
        ('06', 'Devolución entregada', 'salida'),
        ('07', 'Bonificación / Promoción', 'salida'),
        ('08', 'Premio', 'salida'),
        ('09', 'Donación', 'ambos'),
        ('10', 'Salida a producción / Consumo interno', 'salida'),
        ('11', 'Mermas (pérdidas físicas sustentadas)', 'salida'),
        ('12', 'Desmedros (pérdida de calidad/obsolescencia)', 'salida'),
        ('13', 'Destrucción', 'salida'),
        ('14', 'Retiro de bienes', 'salida'),
        ('16', 'Saldo inicial', 'entrada'),
        ('21', 'Entrada por traslado entre almacenes', 'entrada'),
        ('22', 'Salida por traslado entre almacenes', 'salida'),
        ('99', 'Otros / Ajustes de inventario', 'ambos');

        CREATE TABLE IF NOT EXISTS motivos_traslado_gre (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
            descripcion TEXT NOT NULL
        );
        INSERT OR IGNORE INTO motivos_traslado_gre (codigo, descripcion) VALUES
        ('01', 'Venta'),
        ('02', 'Compra'),
        ('04', 'Traslado entre establecimientos de la misma empresa'),
        ('08', 'Importación'),
        ('09', 'Exportación'),
        ('13', 'Otros'),
        ('14', 'Venta sujeta a confirmación del comprador'),
        ('17', 'Traslado de bienes para transformación'),
        ('18', 'Traslado emisor itinerante de comprobantes de pago'),
        ('19', 'Traslado a zona primaria');

        CREATE TABLE IF NOT EXISTS guias_remision (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            tipo_documento TEXT NOT NULL DEFAULT '09',
            serie TEXT NOT NULL,
            numero INTEGER NOT NULL,
            fecha_emision TEXT NOT NULL,
            fecha_inicio_traslado TEXT NOT NULL,
            codigo_motivo_traslado TEXT NOT NULL REFERENCES motivos_traslado_gre(codigo),
            descripcion_motivo TEXT,
            modalidad_traslado TEXT NOT NULL DEFAULT '02',
            peso_bruto_total REAL NOT NULL DEFAULT 0,
            unidad_peso TEXT NOT NULL DEFAULT 'KGM',
            numero_bultos INTEGER NOT NULL DEFAULT 1,
            codigo_sede_origen TEXT NOT NULL REFERENCES sedes(codigo),
            ubigeo_partida TEXT NOT NULL,
            direccion_partida TEXT NOT NULL,
            codigo_sede_destino TEXT REFERENCES sedes(codigo),
            ubigeo_llegada TEXT NOT NULL,
            direccion_llegada TEXT NOT NULL,
            destinatario_tipo_doc TEXT NOT NULL,
            destinatario_num_doc TEXT NOT NULL,
            destinatario_nombre TEXT NOT NULL,
            transportista_ruc TEXT,
            transportista_razon_social TEXT,
            vehiculo_placa TEXT,
            conductor_tipo_doc TEXT,
            conductor_num_doc TEXT,
            conductor_nombre TEXT,
            conductor_licencia TEXT,
            estado_envio TEXT NOT NULL DEFAULT 'borrador' CHECK (estado_envio IN ('borrador', 'emitido', 'enviado', 'aceptado', 'rechazado', 'anulado')),
            estado_sunat INTEGER NOT NULL DEFAULT 0,
            codigo_cdr TEXT,
            descripcion_cdr TEXT,
            xml_firmado TEXT,
            hash_cpe TEXT,
            fecha_registro TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS guias_remision_detalles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            guia_remision_id INTEGER NOT NULL REFERENCES guias_remision(id),
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            codigo_unidad TEXT NOT NULL REFERENCES unidades(codigo),
            descripcion TEXT NOT NULL,
            FOREIGN KEY(guia_remision_id) REFERENCES guias_remision(id),
            FOREIGN KEY(producto_id) REFERENCES productos(id),
            FOREIGN KEY(codigo_unidad) REFERENCES unidades(codigo)
        );

        CREATE TABLE IF NOT EXISTS movimientos_inventario (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            producto_id INTEGER NOT NULL,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            codigo_almacen TEXT NOT NULL DEFAULT 'ALM-01',
            tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
            cantidad_base REAL NOT NULL,
            costo_unitario_base REAL NOT NULL DEFAULT 0,
            codigo_tipo_operacion TEXT NOT NULL DEFAULT '99' REFERENCES tipos_operacion_kardex(codigo),
            tipo_comprobante TEXT,
            serie_comprobante TEXT,
            numero_comprobante TEXT,
            comprobante_id INTEGER REFERENCES comprobantes(id),
            compra_id INTEGER REFERENCES compras(id),
            guia_remision_id INTEGER REFERENCES guias_remision(id),
            referencia_tipo TEXT,
            referencia_id INTEGER,
            descripcion TEXT,
            fecha TEXT NOT NULL DEFAULT (datetime('now')),
            FOREIGN KEY(producto_id) REFERENCES productos(id),
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo),
            CHECK (
                (tipo = 'entrada' AND cantidad_base > 0) OR
                (tipo = 'salida'  AND cantidad_base < 0) OR
                (tipo = 'ajuste')
            )
        );
        CREATE INDEX IF NOT EXISTS idx_mov_inv_producto_sede ON movimientos_inventario(producto_id, codigo_sede);
        CREATE INDEX IF NOT EXISTS idx_mov_inv_referencia ON movimientos_inventario(referencia_tipo, referencia_id);
        CREATE INDEX IF NOT EXISTS idx_mov_inv_fecha ON movimientos_inventario(fecha);

        CREATE TABLE IF NOT EXISTS tipos_existencia (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
            descripcion TEXT NOT NULL
        );
        INSERT OR IGNORE INTO tipos_existencia (codigo, descripcion) VALUES
        ('01', 'Mercadería'),
        ('02', 'Producto terminado'),
        ('03', 'Materias primas'),
        ('04', 'Envases y embalajes'),
        ('05', 'Materiales auxiliares'),
        ('06', 'Suministros'),
        ('07', 'Repuestos'),
        ('08', 'Embalajes'),
        ('99', 'Otros');

        CREATE TABLE IF NOT EXISTS almacenes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo TEXT NOT NULL UNIQUE,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            nombre TEXT NOT NULL,
            direccion TEXT,
            es_principal BOOLEAN NOT NULL DEFAULT 0,
            activo BOOLEAN NOT NULL DEFAULT 1,
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS producto_insumos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            insumo_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            codigo_unidad TEXT NOT NULL REFERENCES unidades(codigo),
            merma_porcentaje REAL NOT NULL DEFAULT 0,
            activo BOOLEAN NOT NULL DEFAULT 1,
            UNIQUE (producto_id, insumo_id)
        );
        CREATE INDEX IF NOT EXISTS idx_producto_insumos_prod ON producto_insumos(producto_id);
        CREATE INDEX IF NOT EXISTS idx_producto_insumos_insumo ON producto_insumos(insumo_id);

        CREATE TABLE IF NOT EXISTS ambientes_mesas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            nombre TEXT NOT NULL,
            activo BOOLEAN NOT NULL DEFAULT 1,
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS mesas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            ambiente_id INTEGER NOT NULL REFERENCES ambientes_mesas(id),
            numero TEXT NOT NULL,
            capacidad INTEGER NOT NULL DEFAULT 4,
            estado TEXT NOT NULL DEFAULT 'libre' CHECK (estado IN ('libre', 'ocupada', 'reservada', 'cuenta_solicitada', 'sucia')),
            activo BOOLEAN NOT NULL DEFAULT 1,
            UNIQUE(ambiente_id, numero)
        );

        CREATE TABLE IF NOT EXISTS comandas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            mesa_id INTEGER NOT NULL REFERENCES mesas(id),
            numero_comanda TEXT NOT NULL,
            numero_personas INTEGER NOT NULL DEFAULT 1,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            mozo TEXT,
            estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'en_preparacion', 'servida', 'facturada', 'anulada')),
            fecha_apertura TEXT NOT NULL DEFAULT (datetime('now')),
            fecha_cierre TEXT,
            comprobante_id INTEGER REFERENCES comprobantes(id),
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS comandas_detalles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            comanda_id INTEGER NOT NULL REFERENCES comandas(id),
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            precio_unitario REAL NOT NULL DEFAULT 0,
            importe REAL NOT NULL DEFAULT 0,
            notas TEXT,
            estado TEXT NOT NULL DEFAULT 'pedido' CHECK (estado IN ('pedido', 'cocinando', 'servido', 'anulado'))
        );

        CREATE TABLE IF NOT EXISTS ventas_borrador (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            mesa_id INTEGER NOT NULL REFERENCES mesas(id),
            numero_venta TEXT NOT NULL,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            mozo TEXT,
            estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'en_preparacion', 'servida', 'cobrada', 'anulada')),
            fecha_apertura TEXT NOT NULL DEFAULT (datetime('now')),
            fecha_cierre TEXT,
            forma_pago TEXT NOT NULL DEFAULT 'contado' CHECK (forma_pago IN ('contado', 'credito')),
            total REAL NOT NULL DEFAULT 0,
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS detalles_borrador (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            venta_borrador_id INTEGER NOT NULL REFERENCES ventas_borrador(id),
            producto_id INTEGER NOT NULL REFERENCES productos(id),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            precio_unitario REAL NOT NULL DEFAULT 0,
            importe REAL NOT NULL DEFAULT 0,
            notas_cocina TEXT,
            estado_producto TEXT NOT NULL DEFAULT 'pedido' CHECK (estado_producto IN ('pedido', 'en_cocina', 'entregado', 'anulado')),
            fecha_creacion TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE INDEX IF NOT EXISTS idx_mesas_ambiente ON mesas(ambiente_id);
        CREATE INDEX IF NOT EXISTS idx_comandas_mesa ON comandas(mesa_id);
        CREATE INDEX IF NOT EXISTS idx_comandas_estado ON comandas(estado);
        CREATE INDEX IF NOT EXISTS idx_comandas_detalles_comanda ON comandas_detalles(comanda_id);
        CREATE INDEX IF NOT EXISTS idx_ventas_borrador_mesa ON ventas_borrador(mesa_id);
        CREATE INDEX IF NOT EXISTS idx_ventas_borrador_estado ON ventas_borrador(estado);
        CREATE INDEX IF NOT EXISTS idx_detalles_borrador_venta ON detalles_borrador(venta_borrador_id);
        CREATE INDEX IF NOT EXISTS idx_detalles_borrador_estado ON detalles_borrador(estado_producto);",
    )
    .map_err(|e| e.to_string())?;

    // Reparar columnas de tablas que ya existían en versiones anteriores del
    // esquema. Debe ejecutarse después de crear las tablas nuevas y antes de los
    // índices/vistas que dependen de esas columnas.
    asegurar_esquema_inventario(conn)?;
    asegurar_esquema_caja(conn)?;
    asegurar_esquema_taxor_core(conn)?;

    // La migración 2 renombró `comprobantes` a `_comprobantes_old` y SQLite
    // reescribió las cláusulas REFERENCES de varias tablas hijas. La migración 4
    // solo reparó algunas, por lo que bases existentes pueden conservar FKs hacia
    // una tabla que ya no existe. Se reparan al final, con las FK desactivadas.
    conn.execute_batch("PRAGMA foreign_keys = OFF;")
        .map_err(|e| e.to_string())?;
    let reparacion = reparar_fks_comprobantes(conn);
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| e.to_string())?;

    reparacion.map_err(|e| {
        let msg = format!("Error reparando claves foráneas de comprobantes: {e}");
        emit::error(app, "db", &msg);
        msg
    })?;

    Ok(())
}

/// Repara las tablas hijas que quedaron referenciando `_comprobantes_old`.
///
/// SQLite reescribe las cláusulas `REFERENCES` de otras tablas cuando se renombra
/// una tabla padre. La migración 2 hizo ese rename y la migración 4 solo reparó
/// `comprobantes_detalles`, `cuotas` y `pagos`. Las tablas listadas aquí se
/// reconstruyen conservando sus filas, índices y triggers. Las vistas que dependen
/// de ellas se eliminan y recrean porque SQLite valida el esquema al hacer
/// `DROP TABLE`.
///
/// Es idempotente: si ninguna tabla referencia `_comprobantes_old`, no hace nada.
fn reparar_fks_comprobantes(conn: &Connection) -> Result<(), String> {
    const TABLAS_AFECTADAS: [&str; 4] = [
        "borradores",
        "cajas_movimientos",
        "guias_remision",
        "movimientos_inventario",
    ];

    // Primero se determina qué tablas requieren reparación. En un arranque normal
    // no hay ninguna y la función termina sin tocar el esquema.
    let mut pendientes: Vec<(&str, String)> = Vec::new();
    for tabla in TABLAS_AFECTADAS {
        let ddl: Option<String> = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                params![tabla],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;

        if let Some(ddl) = ddl {
            if ddl.contains("_comprobantes_old") {
                pendientes.push((tabla, ddl));
            }
        }
    }

    if pendientes.is_empty() {
        return Ok(());
    }

    // Las vistas que leen de estas tablas deben quitarse antes de reconstruirlas.
    let vistas = vistas_dependientes(conn, &TABLAS_AFECTADAS)?;
    for (nombre, _) in &vistas {
        conn.execute_batch(&format!("DROP VIEW IF EXISTS \"{nombre}\";"))
            .map_err(|e| e.to_string())?;
    }

    for (tabla, ddl) in pendientes {
        // Reemplaza únicamente el nombre de la tabla en el CREATE TABLE.
        let tabla_nueva = format!("{tabla}_fk_tmp");
        let ddl_nueva = match ddl.find(tabla) {
            Some(pos) => format!(
                "{}{}{}",
                &ddl[..pos],
                tabla_nueva,
                &ddl[pos + tabla.len()..]
            ),
            None => ddl.clone(),
        };
        let ddl_nueva = corregir_referencia_comprobantes(&ddl_nueva);

        // Guarda índices y triggers para recrearlos tras reconstruir la tabla.
        let indices = sentencias_de_esquema(conn, "index", tabla)?;
        let triggers = sentencias_de_esquema(conn, "trigger", tabla)?;

        let columnas = {
            let mut stmt = conn
                .prepare(&format!("PRAGMA table_info({tabla})"))
                .map_err(|e| e.to_string())?;
            let filas = stmt
                .query_map([], |row| row.get::<_, String>(1))
                .map_err(|e| e.to_string())?;
            let mut cols = Vec::new();
            for fila in filas {
                cols.push(fila.map_err(|e| e.to_string())?);
            }
            cols
        };
        let columnas_sql = columnas.join(", ");

        let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
        tx.execute_batch(&format!("DROP TABLE IF EXISTS {tabla_nueva};"))
            .map_err(|e| e.to_string())?;
        tx.execute_batch(&ddl_nueva).map_err(|e| e.to_string())?;
        tx.execute(
            &format!(
                "INSERT INTO {tabla_nueva} ({columnas_sql}) SELECT {columnas_sql} FROM {tabla}"
            ),
            [],
        )
        .map_err(|e| e.to_string())?;
        tx.execute_batch(&format!(
            "DROP TABLE {tabla}; ALTER TABLE {tabla_nueva} RENAME TO {tabla};"
        ))
        .map_err(|e| e.to_string())?;
        for sql in indices.iter().chain(triggers.iter()) {
            tx.execute_batch(&corregir_referencia_comprobantes(sql))
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;

        log::warn!("FK de `{tabla}` reparada: apuntaba a `_comprobantes_old`.");
    }

    for (_, sql) in &vistas {
        conn.execute_batch(&corregir_referencia_comprobantes(sql))
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Sustituye el nombre temporal por la tabla `comprobantes` definitiva.
fn corregir_referencia_comprobantes(sql: &str) -> String {
    sql.replace("\"_comprobantes_old\"", "comprobantes")
        .replace("_comprobantes_old", "comprobantes")
}

/// Devuelve las vistas cuyo SQL menciona alguna de las tablas indicadas.
fn vistas_dependientes(
    conn: &Connection,
    tablas: &[&str],
) -> Result<Vec<(String, String)>, String> {
    let mut stmt = conn
        .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'view' AND sql IS NOT NULL")
        .map_err(|e| e.to_string())?;
    let filas = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|e| e.to_string())?;

    let mut vistas = Vec::new();
    for fila in filas {
        let (nombre, sql) = fila.map_err(|e| e.to_string())?;
        if tablas.iter().any(|tabla| sql.contains(tabla)) {
            vistas.push((nombre, sql));
        }
    }
    Ok(vistas)
}

/// Devuelve las sentencias SQL de índices o triggers asociados a una tabla.
fn sentencias_de_esquema(
    conn: &Connection,
    tipo: &str,
    tabla: &str,
) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT sql FROM sqlite_master
             WHERE type = ?1 AND tbl_name = ?2 AND sql IS NOT NULL",
        )
        .map_err(|e| e.to_string())?;
    let filas = stmt
        .query_map(params![tipo, tabla], |row| row.get::<_, String>(0))
        .map_err(|e| e.to_string())?;
    let mut sentencias = Vec::new();
    for fila in filas {
        sentencias.push(fila.map_err(|e| e.to_string())?);
    }
    Ok(sentencias)
}

/// Ajusta bases de datos creadas con versiones anteriores del esquema.
///
/// `rusqlite_migration` no vuelve a ejecutar migraciones ya aplicadas, por lo que
/// las columnas añadidas después a `01_esquema_inicial.sql` deben crearse aquí de
/// forma idempotente antes de construir los índices y la vista `stock_actual`.
fn asegurar_esquema_inventario(conn: &Connection) -> Result<(), String> {
    // Asegurar columnas nuevas en movimientos_inventario si ya existía la tabla
    let columnas_a_verificar = [
        ("codigo_tipo_operacion", "TEXT NOT NULL DEFAULT '99'"),
        ("codigo_almacen", "TEXT NOT NULL DEFAULT 'ALM-01'"),
        ("tipo_comprobante", "TEXT"),
        ("serie_comprobante", "TEXT"),
        ("numero_comprobante", "TEXT"),
        ("comprobante_id", "INTEGER"),
        ("compra_id", "INTEGER"),
        ("guia_remision_id", "INTEGER"),
    ];

    for (columna, def) in columnas_a_verificar {
        let existe: bool = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM pragma_table_info('movimientos_inventario') WHERE name = '{}'",
                    columna
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);

        if !existe {
            conn.execute(
                &format!(
                    "ALTER TABLE movimientos_inventario ADD COLUMN {} {}",
                    columna, def
                ),
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // Asegurar columna codigo_tipo_existencia en productos
    let existe_col_existencia: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('productos') WHERE name = 'codigo_tipo_existencia'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false);

    if !existe_col_existencia {
        conn.execute(
            "ALTER TABLE productos ADD COLUMN codigo_tipo_existencia TEXT NOT NULL DEFAULT '01'",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    // Asegurar columnas de vinculación con CPE en guias_remision
    let columnas_guias = [
        ("comprobante_id", "INTEGER"),
        ("compra_id", "INTEGER"),
        ("doc_relacionado_tipo", "TEXT"),
        ("doc_relacionado_serie", "TEXT"),
        ("doc_relacionado_numero", "TEXT"),
    ];

    for (columna, def) in columnas_guias {
        let existe: bool = conn
            .query_row(
                &format!(
                    "SELECT COUNT(*) FROM pragma_table_info('guias_remision') WHERE name = '{}'",
                    columna
                ),
                [],
                |row| row.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);

        if !existe {
            conn.execute(
                &format!("ALTER TABLE guias_remision ADD COLUMN {} {}", columna, def),
                [],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    // Los índices y la vista dependen de las columnas reparadas arriba; se crean
    // después de garantizar que existan también en bases de datos antiguas.
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_mov_inv_cpe ON movimientos_inventario(tipo_comprobante, serie_comprobante, numero_comprobante);
         CREATE INDEX IF NOT EXISTS idx_mov_inv_operacion ON movimientos_inventario(codigo_tipo_operacion);
         CREATE INDEX IF NOT EXISTS idx_mov_inv_almacen ON movimientos_inventario(codigo_almacen);
         DROP VIEW IF EXISTS stock_actual;
         CREATE VIEW stock_actual AS
         SELECT producto_id, codigo_sede, codigo_almacen, SUM(cantidad_base) AS cantidad_base
         FROM movimientos_inventario
         GROUP BY producto_id, codigo_sede, codigo_almacen;",
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

/// Asegura las tablas e índices del módulo de control de caja de forma idempotente.
fn asegurar_esquema_caja(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS cajas (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre      TEXT NOT NULL UNIQUE COLLATE NOCASE,
            ip          TEXT,
            activo      INTEGER NOT NULL DEFAULT 1,
            creado_en   TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
        );

        INSERT OR IGNORE INTO cajas (id, nombre) VALUES
            (1, 'Admin'),
            (2, 'CAJA-1'),
            (3, 'CAJA-2'),
            (4, 'CAJA-3');

        CREATE TABLE IF NOT EXISTS cajas_sesiones (
            id                          INTEGER PRIMARY KEY AUTOINCREMENT,
            nombre                      TEXT NOT NULL DEFAULT 'Caja Principal',
            caja_id                     INTEGER REFERENCES cajas(id),
            vendedor_id                 INTEGER REFERENCES vendedores(id),
            vendedor_nombre             TEXT NOT NULL,
            fecha_apertura              TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
            monto_apertura              REAL NOT NULL DEFAULT 0.0 CHECK (monto_apertura >= 0),
            fecha_cierre                TEXT,
            monto_cierre_efectivo       REAL,
            monto_esperado_efectivo     REAL,
            diferencia_efectivo         REAL,
            total_ventas_efectivo       REAL NOT NULL DEFAULT 0.0,
            total_ventas_tarjeta        REAL NOT NULL DEFAULT 0.0,
            total_ventas_billetera      REAL NOT NULL DEFAULT 0.0,
            total_ventas_transferencia  REAL NOT NULL DEFAULT 0.0,
            total_ingresos_manuales     REAL NOT NULL DEFAULT 0.0,
            total_egresos_manuales      REAL NOT NULL DEFAULT 0.0,
            estado                      TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'cerrada')),
            nota_apertura               TEXT,
            nota_cierre                 TEXT
        );

        CREATE TABLE IF NOT EXISTS cajas_movimientos (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            sesion_id       INTEGER NOT NULL REFERENCES cajas_sesiones(id) ON DELETE CASCADE,
            tipo            TEXT NOT NULL CHECK (tipo IN ('ingreso', 'egreso')),
            origen          TEXT NOT NULL CHECK (origen IN ('apertura', 'venta', 'pago', 'devolucion', 'manual')),
            metodo_pago     TEXT NOT NULL DEFAULT 'Efectivo',
            monto           REAL NOT NULL CHECK (monto > 0),
            comprobante_id  INTEGER REFERENCES comprobantes(id),
            motivo          TEXT NOT NULL,
            fecha           TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
            usuario         TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_cajas_sesiones_estado ON cajas_sesiones(estado);
        CREATE INDEX IF NOT EXISTS idx_cajas_movimientos_sesion ON cajas_movimientos(sesion_id);
        CREATE INDEX IF NOT EXISTS idx_cajas_movimientos_comprobante ON cajas_movimientos(comprobante_id);
        CREATE INDEX IF NOT EXISTS idx_cajas_movimientos_fecha ON cajas_movimientos(fecha);",
    )
    .map_err(|e| format!("Error asegurando esquema de caja: {e}"))?;

    // Bases creadas antes de la IP por punto de venta no tienen esta columna.
    let cajas_tiene_ip: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('cajas') WHERE name = 'ip'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !cajas_tiene_ip {
        conn.execute("ALTER TABLE cajas ADD COLUMN ip TEXT", [])
            .map_err(|e| e.to_string())?;
    }

    // Bases antiguas no tenían caja_id en las sesiones: el turno era global.
    // Se vincula cada sesión histórica a la caja de su nombre (o a Admin).
    let sesiones_tiene_caja_id: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('cajas_sesiones') WHERE name = 'caja_id'",
            [],
            |row| row.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .map_err(|e| e.to_string())?;

    if !sesiones_tiene_caja_id {
        conn.execute(
            "ALTER TABLE cajas_sesiones ADD COLUMN caja_id INTEGER REFERENCES cajas(id)",
            [],
        )
        .map_err(|e| e.to_string())?;
    }

    let _ = conn.execute(
        "UPDATE cajas_sesiones
         SET caja_id = (
             SELECT c.id FROM cajas c
             WHERE lower(c.nombre) = lower(cajas_sesiones.nombre)
             LIMIT 1
         )
         WHERE caja_id IS NULL",
        [],
    );
    let _ = conn.execute(
        "UPDATE cajas_sesiones
         SET caja_id = (SELECT id FROM cajas WHERE lower(nombre) = 'admin' LIMIT 1)
         WHERE caja_id IS NULL",
        [],
    );
    conn.execute(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_cajas_sesiones_abierta_por_caja
         ON cajas_sesiones(caja_id) WHERE estado = 'abierta'",
        [],
    )
    .map_err(|e| format!("Error creando índice de caja abierta por terminal: {e}"))?;

    // Asegurar que la caja principal 'Admin' exista y tenga la IP real del nodo
    let _ = conn.execute(
        "UPDATE OR IGNORE cajas SET nombre = 'Admin' WHERE LOWER(nombre) = 'administrador'",
        [],
    );
    let _ = conn.execute("INSERT OR IGNORE INTO cajas (nombre) VALUES ('Admin')", []);

    Ok(())
}

/// Asegura tablas, columnas e índices de alto rendimiento para el Core Taxor.
fn asegurar_esquema_taxor_core(conn: &Connection) -> Result<(), String> {
    // 1. Asegurar columna descripcion en comprobantes_detalles
    let tiene_desc: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('comprobantes_detalles') WHERE name = 'descripcion'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false);

    if !tiene_desc {
        let _ = conn.execute(
            "ALTER TABLE comprobantes_detalles ADD COLUMN descripcion TEXT NOT NULL DEFAULT ''",
            [],
        );
    }

    // 2. Asegurar tablas e índices del Core Taxor para Borradores / Proformas / Cotizaciones
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS borradores (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            codigo_sede TEXT NOT NULL DEFAULT '0000',
            numero TEXT NOT NULL UNIQUE,
            tipo TEXT NOT NULL DEFAULT 'cotizacion' CHECK (tipo IN ('cotizacion', 'proforma', 'pedido', 'preventa', 'borrador')),
            cliente_id INTEGER REFERENCES clientes(id),
            cliente_tipo_doc TEXT DEFAULT '1',
            cliente_num_doc TEXT DEFAULT '',
            cliente_nombre TEXT NOT NULL DEFAULT 'CLIENTES VARIOS',
            cliente_direccion TEXT DEFAULT '',
            moneda TEXT NOT NULL DEFAULT 'PEN' REFERENCES monedas(codigo),
            tipo_cambio REAL DEFAULT 1.0,
            forma_pago TEXT NOT NULL DEFAULT 'Contado',
            fecha_emision TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
            fecha_vencimiento TEXT,
            gravado REAL NOT NULL DEFAULT 0,
            exonerado REAL NOT NULL DEFAULT 0,
            inafecto REAL NOT NULL DEFAULT 0,
            igv REAL NOT NULL DEFAULT 0,
            total REAL NOT NULL DEFAULT 0,
            estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'aprobado', 'rechazado', 'convertido', 'anulado')),
            comprobante_id INTEGER REFERENCES comprobantes(id),
            observaciones TEXT,
            origen_plugin TEXT NOT NULL DEFAULT 'taxor',
            metadata_json TEXT,
            vendedor_id INTEGER REFERENCES vendedores(id),
            creado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
            actualizado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
            FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
        );

        CREATE TABLE IF NOT EXISTS borrador_detalles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            borrador_id INTEGER NOT NULL REFERENCES borradores(id) ON DELETE CASCADE,
            producto_id INTEGER REFERENCES productos(id),
            descripcion TEXT NOT NULL,
            codigo_unidad TEXT NOT NULL DEFAULT 'NIU' REFERENCES unidades(codigo),
            cantidad REAL NOT NULL CHECK (cantidad > 0),
            precio_unitario REAL NOT NULL DEFAULT 0,
            afectacion_venta TEXT NOT NULL DEFAULT '10' REFERENCES afectaciones_venta(codigo),
            igv REAL NOT NULL DEFAULT 0,
            total REAL NOT NULL DEFAULT 0,
            notas TEXT,
            metadata_json TEXT
        );

        CREATE INDEX IF NOT EXISTS idx_comprobantes_detalles_comprobante ON comprobantes_detalles(comprobante_id);
        CREATE INDEX IF NOT EXISTS idx_comprobantes_detalles_producto ON comprobantes_detalles(producto_id);
        CREATE INDEX IF NOT EXISTS idx_compras_detalles_compra ON compras_detalles(compra_id);
        CREATE INDEX IF NOT EXISTS idx_compras_detalles_producto ON compras_detalles(producto_id);

        CREATE INDEX IF NOT EXISTS idx_borradores_numero ON borradores(numero);
        CREATE INDEX IF NOT EXISTS idx_borradores_tipo ON borradores(tipo);
        CREATE INDEX IF NOT EXISTS idx_borradores_estado ON borradores(estado);
        CREATE INDEX IF NOT EXISTS idx_borradores_fecha ON borradores(fecha_emision);
        CREATE INDEX IF NOT EXISTS idx_borradores_cliente ON borradores(cliente_id);
        CREATE INDEX IF NOT EXISTS idx_borradores_comprobante ON borradores(comprobante_id);
        CREATE INDEX IF NOT EXISTS idx_borrador_detalles_borrador ON borrador_detalles(borrador_id);
        CREATE INDEX IF NOT EXISTS idx_borrador_detalles_producto ON borrador_detalles(producto_id);

        CREATE VIEW IF NOT EXISTS borrador AS SELECT * FROM borradores;",
    )
    .map_err(|e| format!("Error asegurando esquema core de borradores: {e}"))?;

    Ok(())
}

fn seed_monedas(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM monedas", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO monedas (codigo, descripcion, simbolo) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;

        for moneda in TIPO_MONEDA {
            stmt.execute(params![moneda.codigo, moneda.descripcion, moneda.simbolo])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} monedas", TIPO_MONEDA.len()),
    );
    Ok(())
}

fn seed_units(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM unidades", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO unidades (codigo, descripcion, simbolo) VALUES (?1, ?2, ?3)")
            .map_err(|e| e.to_string())?;

        for unit in UNITS {
            stmt.execute(params![unit.codigo, unit.descripcion, unit.simbolo])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", format!("Se sembraron {} unidades", UNITS.len()));
    Ok(())
}

fn seed_sedes(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sedes", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO sedes (codigo, label) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for sede in SEDES {
            stmt.execute(params![sede.codigo, sede.label])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", format!("Se sembraron {} sedes", SEDES.len()));
    Ok(())
}

fn seed_almacenes(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM almacenes", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO almacenes (codigo, codigo_sede, nombre, es_principal) VALUES (?1, ?2, ?3, ?4)")
            .map_err(|e| e.to_string())?;

        // Debe sembrarse después de `sedes`: el almacén principal referencia la
        // sede '0000' y el FK está activo durante la siembra.
        stmt.execute(params!["ALM-01", "0000", "Almacén Principal", 1])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", "Se sembró el almacén principal".to_string());
    Ok(())
}

fn seed_afectaciones(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    // Se siembra con `INSERT OR IGNORE` y sin guarda de "tabla vacía" para que los
    // códigos añadidos después lleguen también a las bases de datos ya creadas, sin
    // duplicar los existentes.
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        // 1. Sembrar Afectaciones de Venta
        let mut stmt_v = tx
            .prepare(
                "INSERT OR IGNORE INTO afectaciones_venta (codigo, descripcion) VALUES (?1, ?2)",
            )
            .map_err(|e| e.to_string())?;

        for item in TIPOS_AFECTACION_VENTAS {
            stmt_v
                .execute(params![item.codigo, item.descripcion])
                .map_err(|e| e.to_string())?;
        }

        // 2. Sembrar Afectaciones de Compra
        let mut stmt_c = tx
            .prepare(
                "INSERT OR IGNORE INTO afectaciones_compra (codigo, descripcion) VALUES (?1, ?2)",
            )
            .map_err(|e| e.to_string())?;

        for item in DESTINO_AFECTACION_COMPRAS {
            stmt_c
                .execute(params![item.codigo, item.descripcion])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        "Se sembraron los catálogos de afectación de ventas y compras SUNAT".to_string(),
    );
    Ok(())
}

fn seed_tipos_operacion(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM tipos_operacion", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO tipos_operacion (codigo, descripcion) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for item in TIPOS_OPERACION {
            stmt.execute(params![item.0, item.1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} tipos de operación", TIPOS_OPERACION.len()),
    );
    Ok(())
}

fn seed_tipos_pago(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM tipos_pago", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO tipos_pago (codigo, descripcion) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for item in TIPOS_PAGO {
            stmt.execute(params![item.0, item.1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Se sembraron {} tipos de pago", TIPOS_PAGO.len()),
    );
    Ok(())
}

fn seed_tipos_comprobante(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM tipos_comprobante", [], |row| {
            row.get(0)
        })
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO tipos_comprobante (codigo, descripcion) VALUES (?1, ?2)")
            .map_err(|e| e.to_string())?;

        for item in TIPOS_COMPROBANTE {
            stmt.execute(params![item.0, item.1])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!(
            "Se sembraron {} tipos de comprobante",
            TIPOS_COMPROBANTE.len()
        ),
    );
    Ok(())
}

fn seed_ubigeos(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    // Bases creadas antes de agregar `ubigeos` al esquema inicial ya tienen la
    // migración 1 aplicada, por lo que la tabla se crea aquí de forma
    // idempotente antes de sembrar.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS ubigeos (
             codigo TEXT PRIMARY KEY,
             departamento TEXT NOT NULL,
             provincia TEXT NOT NULL,
             distrito TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_ubigeos_departamento ON ubigeos(departamento);
         CREATE INDEX IF NOT EXISTS idx_ubigeos_provincia ON ubigeos(departamento, provincia);",
    )
    .map_err(|e| e.to_string())?;

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM ubigeos", [], |row| row.get(0))
        .unwrap_or(0);

    if count > 0 {
        return Ok(());
    }

    let contenido = include_str!("../data/ubigeos.tsv");
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let sembrados;
    {
        let mut stmt = tx
            .prepare(
                "INSERT OR IGNORE INTO ubigeos (codigo, departamento, provincia, distrito)
                 VALUES (?1, ?2, ?3, ?4)",
            )
            .map_err(|e| e.to_string())?;

        let mut total = 0usize;
        for linea in contenido.lines().skip(1) {
            let mut campos = linea.split('\t');
            let (Some(codigo), Some(departamento), Some(provincia), Some(distrito)) =
                (campos.next(), campos.next(), campos.next(), campos.next())
            else {
                continue;
            };

            if codigo.is_empty() || distrito.is_empty() {
                continue;
            }

            stmt.execute(params![
                codigo.trim(),
                departamento.trim(),
                provincia.trim(),
                distrito.trim()
            ])
            .map_err(|e| e.to_string())?;
            total += 1;
        }
        sembrados = total;
    }

    tx.commit().map_err(|e| e.to_string())?;

    emit::info(app, "db", format!("Se sembraron {sembrados} ubigeos"));
    Ok(())
}

/// El cliente genérico existe desde el primer arranque, incluso en bases vacías.
///
/// `INSERT OR IGNORE` permite ejecutarlo en cada inicio sin duplicarlo y sin
/// sobreescribir otras filas: el documento reservado '-' es la clave que lo
/// identifica. Las bases antiguas también lo reciben porque esta siembra no
/// depende de que vuelva a ejecutarse la migración inicial.
fn seed_clientes_varios(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    conn.execute(
        "INSERT OR IGNORE INTO clientes (tipo_documento, numero_documento, nombre, pais, activo)
         VALUES (?1, ?2, ?3, 'PERU', 1)",
        params![
            CLIENTES_VARIOS_TIPO_DOC,
            CLIENTES_VARIOS_NUM_DOC,
            CLIENTES_VARIOS_NOMBRE
        ],
    )
    .map_err(|e| {
        let msg = format!("Error sembrando Clientes Varios: {e}");
        emit::error(app, "db", &msg);
        msg
    })?;

    Ok(())
}

fn seed_series(conn: &mut Connection, app: &AppHandle) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    {
        // Se siembran las series por defecto que no existan aún (INSERT OR IGNORE).
        let mut stmt = tx
            .prepare(
                "INSERT OR IGNORE INTO series (codigo, tipo_documento, descripcion, numero_actual)
                 VALUES (?1, ?2, ?3, 1)",
            )
            .map_err(|e| e.to_string())?;

        for item in SERIES_DEFECTO {
            stmt.execute(params![item.0, item.1, item.2])
                .map_err(|e| e.to_string())?;
        }

        // Completa descripciones vacías de las series conocidas sin pisar las
        // descripciones personalizadas por el usuario.
        let mut completar = tx
            .prepare(
                "UPDATE series
                    SET descripcion = ?1
                  WHERE codigo = ?2
                    AND (descripcion IS NULL OR trim(descripcion) = '')",
            )
            .map_err(|e| e.to_string())?;

        for item in SERIES_DEFECTO {
            completar
                .execute(params![item.2, item.0])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;

    emit::info(
        app,
        "db",
        format!("Series por defecto verificadas ({})", SERIES_DEFECTO.len()),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::asegurar_esquema_inventario;
    use super::obtener_migraciones;

    #[test]
    fn genera_claves_aleatorias_de_256_bits() {
        let primera = super::generar_clave_aleatoria();
        let segunda = super::generar_clave_aleatoria();
        assert_eq!(primera.len(), 44); // 32 bytes en base64 estándar
        assert_ne!(primera, segunda);
    }

    #[test]
    fn license_device_id_es_un_hash_de_64_hex() {
        let id = super::license_device_id();
        assert_eq!(id.len(), 64);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn rekey_sqlcipher_cambia_la_clave_de_apertura() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("taxorium-rekey-{stamp}"));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("taxorium.db");

        {
            let conn = super::open_encrypted_db(&path, "clave_vieja").unwrap();
            conn.execute_batch(
                "CREATE TABLE prueba (id INTEGER PRIMARY KEY, valor TEXT);
                 INSERT INTO prueba (valor) VALUES ('ok');",
            )
            .unwrap();
            conn.pragma_update(None, "rekey", "clave_nueva").unwrap();
            conn.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(()))
                .unwrap();
        }

        let conn = super::open_encrypted_db(&path, "clave_nueva").unwrap();
        let valor: String = conn
            .query_row("SELECT valor FROM prueba WHERE id = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(valor, "ok");
        drop(conn);

        assert!(super::open_encrypted_db(&path, "clave_vieja").is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn migraciones_validas() {
        let migraciones = obtener_migraciones();
        assert!(migraciones.validate().is_ok());
    }

    #[test]
    fn migraciones_aplican_en_memoria() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();
    }

    /// Devuelve las tablas cuyo DDL todavía referencia `_comprobantes_old`.
    fn tablas_con_fk_rota(conn: &rusqlite::Connection) -> Vec<String> {
        let mut stmt = conn
            .prepare(
                "SELECT name FROM sqlite_master
                 WHERE type = 'table' AND sql LIKE '%_comprobantes_old%'
                 ORDER BY name",
            )
            .unwrap();
        stmt.query_map([], |row| row.get::<_, String>(0))
            .unwrap()
            .map(|fila| fila.unwrap())
            .collect()
    }

    #[test]
    fn repara_fks_que_apuntan_a_comprobantes_old() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();

        // La migración 2 renombra `comprobantes` y SQLite reescribe las FK de las
        // tablas hijas hacia el nombre temporal. La migración 4 solo repara algunas,
        // así que el estado final es el mismo que tiene una base real en producción.
        migraciones.to_latest(&mut conn).unwrap();
        assert_eq!(
            tablas_con_fk_rota(&conn),
            vec![
                "borradores".to_string(),
                "cajas_movimientos".to_string(),
                "guias_remision".to_string(),
                "movimientos_inventario".to_string(),
            ],
            "el escenario debe reproducir FKs apuntando a `_comprobantes_old`"
        );

        // Filas previas que deben sobrevivir a la reconstrucción de las tablas.
        // La reparación real corre con las FK desactivadas (las filas pueden
        // referenciar padres que aún no existen), así que el test hace lo mismo.
        conn.pragma_update(None, "foreign_keys", false).unwrap();
        conn.execute(
            "INSERT INTO movimientos_inventario (producto_id, tipo, cantidad_base, descripcion)
             VALUES (1, 'entrada', 5, 'stock inicial')",
            [],
        )
        .unwrap();

        super::reparar_fks_comprobantes(&conn).unwrap();

        assert!(
            tablas_con_fk_rota(&conn).is_empty(),
            "ninguna tabla debe conservar la FK hacia `_comprobantes_old`"
        );

        let movimientos: i64 = conn
            .query_row("SELECT COUNT(*) FROM movimientos_inventario", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(movimientos, 1, "las filas de inventario deben conservarse");

        // La reparación es idempotente: una segunda pasada no debe fallar.
        super::reparar_fks_comprobantes(&conn).unwrap();
    }

    #[test]
    fn migracion_6_agrega_series_de_notas_sin_pisar_las_existentes() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_version(&mut conn, 5).unwrap();

        // Una base antigua puede tener series configuradas con correlativos propios.
        conn.execute(
            "INSERT INTO series (codigo, tipo_documento, numero_actual)
             VALUES ('F001', '01', 42)",
            [],
        )
        .unwrap();

        migraciones.to_latest(&mut conn).unwrap();

        let correlativo: i64 = conn
            .query_row(
                "SELECT numero_actual FROM series WHERE codigo = 'F001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(correlativo, 42, "no debe reiniciar series existentes");

        let notas: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM series WHERE tipo_documento IN ('07', '08')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(notas, 4, "deben existir 2 series de NC y 2 de ND");
    }

    #[test]
    fn normaliza_estados_sunat_legados_y_observados() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();
        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Pago al contado')",
            [],
        )
        .unwrap();

        let insertar = |numero: &str, estado_sunat: i64, cdr: Option<&str>, validez: &str| {
            conn.execute(
                "INSERT INTO comprobantes (
                    fecha_de_emision, cliente, numero_comprobante, estado_validez,
                    estado_sunat, codigo_cdr
                 ) VALUES ('2026-11-16', 'CLIENTE', ?1, ?2, ?3, ?4)",
                rusqlite::params![numero, validez, estado_sunat, cdr],
            )
            .unwrap();
        };

        insertar("F001-00000001", 1, Some("0"), "aceptado"); // legado aceptado
        insertar("F001-00000002", 2, Some("2335"), "rechazado"); // legado rechazado
        insertar("F001-00000003", 2, Some("4012"), "rechazado"); // observación
        insertar("F001-00000004", 1, None, "registrado"); // en proceso actual
        insertar("F001-00000005", 2, None, "anulado"); // anulado local
        insertar("F001-00000006", 0, None, "registrado"); // pendiente actual

        super::normalizar_estados_sunat(&conn).unwrap();
        // Debe ser idempotente.
        super::normalizar_estados_sunat(&conn).unwrap();

        let estado = |numero: &str| -> (i64, String) {
            conn.query_row(
                "SELECT estado_sunat, estado_validez FROM comprobantes WHERE numero_comprobante = ?1",
                [numero],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
        };

        assert_eq!(estado("F001-00000001"), (2, "aceptado".into()));
        assert_eq!(estado("F001-00000002"), (3, "rechazado".into()));
        assert_eq!(estado("F001-00000003"), (5, "aceptado".into()));
        assert_eq!(estado("F001-00000004"), (1, "registrado".into()));
        assert_eq!(estado("F001-00000005"), (4, "anulado".into()));
        assert_eq!(estado("F001-00000006"), (0, "registrado".into()));
    }

    #[test]
    fn migracion_normaliza_fechas_dd_mm_yyyy_a_iso() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        // Versión previa a la migración que normaliza fechas.
        migraciones.to_version(&mut conn, 4).unwrap();

        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Pago al contado')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, gravado, igv, total)
             VALUES ('03/11/2026 14:30', 'CLIENTE', 'F001-00000001', 100.0, 18.0, 118.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, gravado, igv, total)
             VALUES ('2026-10-15', 'CLIENTE', 'F001-00000002', 50.0, 9.0, 59.0)",
            [],
        )
        .unwrap();

        migraciones.to_latest(&mut conn).unwrap();

        let con_hora: String = conn
            .query_row(
                "SELECT fecha_de_emision FROM comprobantes WHERE numero_comprobante = 'F001-00000001'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let sin_hora: String = conn
            .query_row(
                "SELECT fecha_de_emision FROM comprobantes WHERE numero_comprobante = 'F001-00000002'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(con_hora, "2026-11-03 14:30");
        assert_eq!(sin_hora, "2026-10-15");
    }

    /// Regresión: bases creadas con una versión anterior del esquema ya no
    /// vuelven a ejecutar la migración inicial, así que las columnas nuevas de
    /// `movimientos_inventario` deben añadirse antes de crear sus índices/vista.
    #[test]
    fn repara_esquema_de_inventario_antiguo() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE productos (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);
             CREATE TABLE guias_remision (id INTEGER PRIMARY KEY);
             CREATE TABLE movimientos_inventario (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                producto_id INTEGER NOT NULL,
                codigo_sede TEXT NOT NULL DEFAULT '0000',
                tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
                cantidad_base REAL NOT NULL,
                costo_unitario_base REAL NOT NULL DEFAULT 0,
                referencia_tipo TEXT,
                referencia_id INTEGER,
                descripcion TEXT,
                fecha TEXT NOT NULL DEFAULT (datetime('now'))
             );
             INSERT INTO movimientos_inventario (producto_id, tipo, cantidad_base)
             VALUES (1, 'entrada', 5);",
        )
        .unwrap();

        asegurar_esquema_inventario(&conn).unwrap();

        let columnas = [
            "codigo_almacen",
            "codigo_tipo_operacion",
            "tipo_comprobante",
            "serie_comprobante",
            "numero_comprobante",
            "comprobante_id",
            "compra_id",
            "guia_remision_id",
        ];

        for columna in columnas {
            let existe: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('movimientos_inventario') WHERE name = ?1",
                    [columna],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(existe, 1, "falta la columna {columna}");
        }

        let existe_existencia: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('productos') WHERE name = 'codigo_tipo_existencia'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            existe_existencia, 1,
            "falta productos.codigo_tipo_existencia"
        );

        // Las filas existentes reciben los valores por defecto.
        let (almacen, operacion): (String, String) = conn
            .query_row(
                "SELECT codigo_almacen, codigo_tipo_operacion FROM movimientos_inventario",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(almacen, "ALM-01");
        assert_eq!(operacion, "99");

        // La vista se recrea con la nueva estructura sin perder los datos.
        let total: f64 = conn
            .query_row("SELECT cantidad_base FROM stock_actual", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(total, 5.0);
    }

    #[test]
    fn tabla_anulaciones_funciona() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();

        // Poblar catálogo requerido por FK de comprobantes
        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Pago al contado')",
            [],
        )
        .unwrap();

        // Insertar comprobante de prueba
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, gravado, igv, total)
             VALUES ('2026-10-22', 'CLIENTE DE PRUEBA', 'F001-00000001', 100.0, 18.0, 118.0)",
            [],
        )
        .unwrap();
        let voucher_id = conn.last_insert_rowid();

        // Insertar anulación con CDR
        conn.execute(
            "INSERT INTO anulaciones (
                comprobante_id, tipo, motivo, id_baja, ticket,
                codigo_cdr, descripcion_cdr, xml_cdr, xml_baja_firmado
            ) VALUES (?1, 'baja', 'Error en el RUC', 'RA-20261022-1', '1234567890', '0', 'La baja ha sido aceptada', '<xml_cdr/>', '<xml_baja/>')",
            rusqlite::params![voucher_id],
        )
        .unwrap();

        // Verificar consulta
        let (tipo, motivo, ticket, codigo_cdr): (String, String, Option<String>, Option<String>) = conn
            .query_row(
                "SELECT tipo, motivo, ticket, codigo_cdr FROM anulaciones WHERE comprobante_id = ?1",
                rusqlite::params![voucher_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap();

        assert_eq!(tipo, "baja");
        assert_eq!(motivo, "Error en el RUC");
        assert_eq!(ticket.as_deref(), Some("1234567890"));
        assert_eq!(codigo_cdr.as_deref(), Some("0"));
    }

    #[test]
    fn migracion_repara_fk_de_detalles() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();

        let tabla_padre: String = conn
            .query_row(
                "SELECT \"table\" FROM pragma_foreign_key_list('comprobantes_detalles')
                 WHERE \"from\" = 'comprobante_id'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(tabla_padre, "comprobantes");
    }

    #[test]
    fn cobranza_actualiza_estado_y_saldo() {
        let migraciones = obtener_migraciones();
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        migraciones.to_latest(&mut conn).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();

        conn.execute(
            "INSERT INTO tipos_pago (codigo, descripcion) VALUES ('Credito', 'Pago al crédito')",
            [],
        )
        .unwrap();

        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, estado_pago, total, forma_pago)
             VALUES ('2026-10-28', 'CLIENTE DE PRUEBA', 'F001-00000001', 'pendiente', 100.0, 'Credito')",
            [],
        )
        .unwrap();
        let comprobante_id = conn.last_insert_rowid();

        conn.execute(
            "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento)
             VALUES (?1, 1, 100.0, '2026-11-28')",
            rusqlite::params![comprobante_id],
        )
        .unwrap();
        let cuota_id = conn.last_insert_rowid();

        // Abono parcial: el total no cambia, el saldo y el estado sí.
        conn.execute(
            "INSERT INTO pagos (comprobante_id, cuota_id, monto, metodo_pago)
             VALUES (?1, ?2, 30.0, 'Efectivo')",
            rusqlite::params![comprobante_id, cuota_id],
        )
        .unwrap();

        let (estado, saldo): (String, f64) = conn
            .query_row(
                "SELECT estado_pago, monto_neto_pendiente FROM comprobantes WHERE id = ?1",
                rusqlite::params![comprobante_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(estado, "parcial");
        assert!((saldo - 70.0).abs() < f64::EPSILON);

        // Segundo abono imputado a la cuota: se completa la venta y la cuota.
        conn.execute(
            "INSERT INTO pagos (comprobante_id, cuota_id, monto, metodo_pago)
             VALUES (?1, ?2, 70.0, 'Yape')",
            rusqlite::params![comprobante_id, cuota_id],
        )
        .unwrap();

        let (estado, saldo): (String, f64) = conn
            .query_row(
                "SELECT estado_pago, monto_neto_pendiente FROM comprobantes WHERE id = ?1",
                rusqlite::params![comprobante_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        let estado_cuota: String = conn
            .query_row(
                "SELECT estado FROM cuotas WHERE id = ?1",
                rusqlite::params![cuota_id],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(estado, "pagado");
        assert!(saldo.abs() < f64::EPSILON);
        assert_eq!(estado_cuota, "pagado");

        // Al eliminar el último abono, ambos estados se recalculan.
        conn.execute(
            "DELETE FROM pagos WHERE comprobante_id = ?1 AND monto = 70.0",
            rusqlite::params![comprobante_id],
        )
        .unwrap();

        let estado: String = conn
            .query_row(
                "SELECT estado_pago FROM comprobantes WHERE id = ?1",
                rusqlite::params![comprobante_id],
                |row| row.get(0),
            )
            .unwrap();
        let estado_cuota: String = conn
            .query_row(
                "SELECT estado FROM cuotas WHERE id = ?1",
                rusqlite::params![cuota_id],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(estado, "parcial");
        assert_eq!(estado_cuota, "pendiente");
    }
}
