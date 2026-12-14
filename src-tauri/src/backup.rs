//! Copia de seguridad local de la base de datos Taxorium cifrada con el SDK `criptor`.
//!
//! **Exportar**: sincroniza el WAL activo, genera una instantánea consistente
//!   conservando `PRAGMA user_version`, deriva una clave Argon2id ligada a la
//!   sesión del propietario autenticado (`owner_id`) **y a una frase de respaldo
//!   definida por el propietario**, la cifra con ChaCha20-Poly1305 mediante
//!   `criptor::crypto` y empaqueta `manifest.json` + `taxorium.bk` en `.bk-tx`.
//!
//! **Importar**: verifica el `manifest.json`, exige que la sesión activa del
//!   propietario coincida con quien generó el respaldo, pide la misma frase de
//!   respaldo, descifra `taxorium.bk` con `criptor::crypto`, recifra la base de
//!   datos con la clave local del equipo, reemplaza `taxorium.db` limpiando
//!   `-wal`/`-shm` residuales y reabre la conexión activa.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use criptor::{
    crypto::{decrypt_raw, derive_key, encrypt_raw, generate_password},
    SecretString,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::{db, emit, AppState};

const DB_ENTRY_NAME: &str = "taxorium.db";
const ENCRYPTED_ENTRY_NAME: &str = "taxorium.bk";
const MANIFEST_ENTRY_NAME: &str = "manifest.json";
const DEFAULT_BACKUP_FILENAME: &str = "bk-tx.bk-tx";
const BACKUP_FORMAT_VERSION: u32 = 3;
const PORTABLE_SNAPSHOT_KEY: &str = "taxorium-portable-snapshot-v2";
const BACKUP_DOMAIN: &str = "taxorium::backup::owner-and-passphrase::v3";

#[derive(Debug, Serialize, Deserialize)]
struct BackupManifest {
    format_version: u32,
    created_at: String,
    owner_hint: String,
    owner_fingerprint: String,
    salt_b64: String,
    nonce_b64: String,
}

// ─── Helpers de ruta, clave y huella de propietario ──────────────────────────

fn current_device_key() -> String {
    db::current_device_key()
}

fn db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo obtener el directorio de datos: {e}"))?;
    Ok(dir.join(DB_ENTRY_NAME))
}

fn ensure_bk_tx_extension(path: PathBuf) -> PathBuf {
    let has_bk_tx_ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("bk-tx"));

    if has_bk_tx_ext {
        path
    } else {
        let mut os_str = path.into_os_string();
        os_str.push(".bk-tx");
        PathBuf::from(os_str)
    }
}

fn sql_quote_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn cleanup_wal_sidecars(db_file: &Path) {
    let base = db_file.as_os_str();
    let mut wal = base.to_os_string();
    wal.push("-wal");
    let _ = fs::remove_file(PathBuf::from(wal));

    let mut shm = base.to_os_string();
    shm.push("-shm");
    let _ = fs::remove_file(PathBuf::from(shm));
}

struct TempFileGuard(PathBuf);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        cleanup_wal_sidecars(&self.0);
    }
}

fn unique_temp_path(dir: &Path, prefix: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let pid = std::process::id();
    dir.join(format!(".{prefix}-{pid}-{nanos}.tmp"))
}

fn normalize_owner_id(owner_id: &str) -> Result<String, String> {
    let trimmed = owner_id.trim();
    if trimmed.is_empty() {
        return Err("Debes iniciar sesión como propietario para operar con copias de seguridad.".into());
    }
    Ok(trimmed.to_string())
}

fn mask_owner_email(owner_email: Option<&str>) -> String {
    let Some(raw) = owner_email.map(str::trim).filter(|s| !s.is_empty()) else {
        return "propietario registrado".to_string();
    };
    let Some((local, domain)) = raw.split_once('@') else {
        return "propietario registrado".to_string();
    };
    let prefix: String = local.chars().take(2).collect();
    format!("{prefix}***@{domain}")
}

fn compute_owner_fingerprint(owner_id: &str, salt: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(BACKUP_DOMAIN.as_bytes());
    hasher.update(b"::fingerprint::");
    hasher.update(salt);
    hasher.update(b"::");
    hasher.update(owner_id.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// La clave de respaldo depende de tres factores: el dominio, el `owner_id` de
/// la sesión autenticada y una frase definida por el propietario. El dominio es
/// público (evita colisiones entre usos de Argon2id); la frase es el único
/// secreto, así que un atacante con el `.bk-tx`, el binario y el UUID no puede
/// derivar la clave sin conocerla.
fn build_owner_secret(owner_id: &str, passphrase: &str) -> SecretString {
    SecretString::new(format!(
        "{BACKUP_DOMAIN}::secret::{owner_id}::{passphrase}"
    ))
}

/// Normaliza y valida la frase de respaldo antes de derivar la clave. Se exige
/// longitud suficiente para que la búsqueda offline no sea trivial.
fn normalize_backup_passphrase(passphrase: &str) -> Result<String, String> {
    let trimmed = passphrase.trim();
    if trimmed.is_empty() {
        return Err("Debes definir una frase de respaldo para proteger la copia.".into());
    }
    if trimmed.chars().count() < 12 {
        return Err("La frase de respaldo debe tener al menos 12 caracteres.".into());
    }
    Ok(trimmed.to_string())
}

fn generate_backup_salt() -> Result<[u8; 24], String> {
    let random = generate_password(24, false)
        .map_err(|e| format!("No se pudo generar entropía para el respaldo: {e}"))?;
    let mut salt = [0u8; 24];
    salt.copy_from_slice(&random.as_str().as_bytes()[..24]);
    Ok(salt)
}

// ─── Lógica pura de exportación / restauración (reutilizable en tests) ────────

fn snapshot_connection_bytes(conn: &Connection, work_dir: &Path) -> Result<Vec<u8>, String> {
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .map_err(|e| format!("No se pudo sincronizar el WAL antes del respaldo: {e}"))?;

    let user_version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|e| format!("No se pudo leer la versión del esquema: {e}"))?;

    fs::create_dir_all(work_dir)
        .map_err(|e| format!("No se pudo preparar la carpeta temporal: {e}"))?;

    let snapshot_path = unique_temp_path(work_dir, "taxorium-export");
    let _guard = TempFileGuard(snapshot_path.clone());

    let snapshot_sql = sql_quote_literal(&snapshot_path.to_string_lossy());
    let key_sql = sql_quote_literal(PORTABLE_SNAPSHOT_KEY);

    conn.execute_batch(&format!(
        "ATTACH DATABASE {snapshot_sql} AS backup_export KEY {key_sql};
         SELECT sqlcipher_export('backup_export');
         PRAGMA backup_export.user_version = {user_version};
         DETACH DATABASE backup_export;"
    ))
    .map_err(|e| format!("Error al generar instantánea de respaldo: {e}"))?;

    fs::read(&snapshot_path).map_err(|e| format!("No se pudo leer la instantánea generada: {e}"))
}

fn encrypt_and_write_archive(
    db_bytes: &[u8],
    dest_zip_path: &Path,
    owner_id: &str,
    owner_email: Option<&str>,
    passphrase: &str,
) -> Result<(), String> {
    let owner_id = normalize_owner_id(owner_id)?;
    let passphrase = normalize_backup_passphrase(passphrase)?;
    let salt = generate_backup_salt()?;
    let owner_secret = build_owner_secret(&owner_id, &passphrase);
    let key = derive_key(&owner_secret, &salt)
        .map_err(|e| format!("No se pudo derivar la clave de respaldo con criptor: {e}"))?;

    let (ciphertext, nonce) = encrypt_raw(db_bytes, &key)
        .map_err(|e| format!("No se pudo cifrar la copia de seguridad con criptor: {e}"))?;

    let manifest = BackupManifest {
        format_version: BACKUP_FORMAT_VERSION,
        created_at: chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        owner_hint: mask_owner_email(owner_email),
        owner_fingerprint: compute_owner_fingerprint(&owner_id, &salt),
        salt_b64: B64.encode(salt),
        nonce_b64: B64.encode(nonce),
    };
    let manifest_json = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| format!("Error al serializar el manifiesto del respaldo: {e}"))?;

    let parent = dest_zip_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|e| format!("No se pudo crear la carpeta destino: {e}"))?;

    let part_path = unique_temp_path(parent, "bk-tx-write");
    let _part_guard = TempFileGuard(part_path.clone());

    {
        let file = fs::File::create(&part_path)
            .map_err(|e| format!("No se pudo crear el archivo de respaldo: {e}"))?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(0o644);

        zip.start_file(MANIFEST_ENTRY_NAME, options)
            .map_err(|e| format!("Error al crear manifiesto en .bk-tx: {e}"))?;
        io::Write::write_all(&mut zip, &manifest_json)
            .map_err(|e| format!("Error al escribir manifiesto en .bk-tx: {e}"))?;

        zip.start_file(ENCRYPTED_ENTRY_NAME, options)
            .map_err(|e| format!("Error al crear carga cifrada en .bk-tx: {e}"))?;
        io::Write::write_all(&mut zip, &ciphertext)
            .map_err(|e| format!("Error al escribir respaldo cifrado en .bk-tx: {e}"))?;

        zip.finish()
            .map_err(|e| format!("Error al finalizar el archivo .bk-tx: {e}"))?;
    }

    if dest_zip_path.exists() {
        let _ = fs::remove_file(dest_zip_path);
    }
    fs::rename(&part_path, dest_zip_path)
        .map_err(|e| format!("No se pudo guardar el archivo .bk-tx en el destino: {e}"))?;
    Ok(())
}

fn decrypt_archive_for_owner(
    src_zip_path: &Path,
    owner_id: &str,
    passphrase: &str,
) -> Result<criptor::crypto::secret::SecretBytes, String> {
    let owner_id = normalize_owner_id(owner_id)?;
    let passphrase = normalize_backup_passphrase(passphrase)?;

    let file = fs::File::open(src_zip_path)
        .map_err(|e| format!("No se pudo abrir el archivo de respaldo: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("Archivo .bk-tx inválido: {e}"))?;

    let manifest: BackupManifest = {
        let manifest_entry = archive.by_name(MANIFEST_ENTRY_NAME).map_err(|_| {
            "Este archivo .bk-tx no tiene firma de propietario válida o pertenece a un formato incompatible."
                .to_string()
        })?;
        serde_json::from_reader(manifest_entry)
            .map_err(|e| format!("Manifiesto de copia de seguridad inválido: {e}"))?
    };

    if manifest.format_version != BACKUP_FORMAT_VERSION {
        return Err(format!(
            "Versión de copia de seguridad no soportada ({}).",
            manifest.format_version
        ));
    }

    let salt = B64
        .decode(&manifest.salt_b64)
        .map_err(|_| "El archivo .bk-tx tiene un salt inválido.".to_string())?;
    let nonce = B64
        .decode(&manifest.nonce_b64)
        .map_err(|_| "El archivo .bk-tx tiene un nonce inválido.".to_string())?;

    if nonce.len() != criptor::crypto::NONCE_LEN {
        return Err("El archivo .bk-tx tiene un nonce con longitud inválida.".into());
    }

    let expected_fingerprint = compute_owner_fingerprint(&owner_id, &salt);
    if expected_fingerprint != manifest.owner_fingerprint {
        return Err(format!(
            "Esta copia de seguridad pertenece a otra cuenta ({}). Inicia sesión con la cuenta propietaria para importarla.",
            manifest.owner_hint
        ));
    }

    let ciphertext = {
        let mut entry = archive.by_name(ENCRYPTED_ENTRY_NAME).map_err(|_| {
            "El archivo .bk-tx no contiene los datos cifrados de la base de datos.".to_string()
        })?;
        let mut buf = Vec::new();
        io::Read::read_to_end(&mut entry, &mut buf)
            .map_err(|e| format!("Error al leer la carga cifrada del respaldo: {e}"))?;
        buf
    };

    let owner_secret = build_owner_secret(&owner_id, &passphrase);
    let key = derive_key(&owner_secret, &salt)
        .map_err(|e| format!("No se pudo derivar la clave de respaldo: {e}"))?;

    let plain_bytes = decrypt_raw(&ciphertext, &nonce, &key).map_err(|_| {
        format!(
            "No se pudo descifrar la copia de seguridad. Verifica la frase de respaldo, que la cuenta propietaria sea {} y que el archivo no esté alterado.",
            manifest.owner_hint
        )
    })?;

    if plain_bytes.as_bytes().is_empty() {
        return Err("La base de datos descifrada está vacía.".into());
    }

    Ok(plain_bytes)
}

fn open_verified_snapshot(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path)
        .map_err(|e| format!("No se pudo abrir la instantánea restaurada: {e}"))?;
    conn.pragma_update(None, "key", PORTABLE_SNAPSHOT_KEY)
        .map_err(|e| format!("No se pudo aplicar la clave de instantánea: {e}"))?;

    let table_count: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table'",
            [],
            |row| row.get(0),
        )
        .map_err(|_| {
            "La base de datos dentro del respaldo está dañada o no es compatible con Taxorium."
                .to_string()
        })?;

    if table_count <= 0 {
        return Err("El respaldo no contiene tablas válidas de Taxorium.".into());
    }

    Ok(conn)
}

fn prepare_restored_db_file(
    src_zip_path: &Path,
    work_dir: &Path,
    owner_id: &str,
    target_device_key: &str,
    passphrase: &str,
) -> Result<TempFileGuard, String> {
    let plain_bytes = decrypt_archive_for_owner(src_zip_path, owner_id, passphrase)?;

    let extracted_path = unique_temp_path(work_dir, "taxorium-import-raw");
    let _extracted_guard = TempFileGuard(extracted_path.clone());
    fs::write(&extracted_path, plain_bytes.as_bytes())
        .map_err(|e| format!("No se pudo preparar la instantánea extraída: {e}"))?;
    drop(plain_bytes);

    let src_conn = open_verified_snapshot(&extracted_path)?;
    let user_version: i64 = src_conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|e| format!("No se pudo leer la versión del respaldo: {e}"))?;

    let staged_path = unique_temp_path(work_dir, "taxorium-import-staged");
    let staged_guard = TempFileGuard(staged_path.clone());

    let staged_sql = sql_quote_literal(&staged_path.to_string_lossy());
    let key_sql = sql_quote_literal(target_device_key);

    src_conn
        .execute_batch(&format!(
            "ATTACH DATABASE {staged_sql} AS restore_target KEY {key_sql};
             SELECT sqlcipher_export('restore_target');
             PRAGMA restore_target.user_version = {user_version};
             DETACH DATABASE restore_target;"
        ))
        .map_err(|e| format!("Error al preparar la base de datos restaurada: {e}"))?;

    drop(src_conn);
    Ok(staged_guard)
}

fn swap_db_file(staged_path: &Path, target_db_path: &Path) -> Result<(), String> {
    let backup_prev = unique_temp_path(
        target_db_path.parent().unwrap_or_else(|| Path::new(".")),
        "taxorium-prev",
    );

    cleanup_wal_sidecars(target_db_path);

    let had_existing = target_db_path.exists();
    if had_existing {
        fs::rename(target_db_path, &backup_prev).map_err(|e| {
            format!("No se pudo respaldar la base de datos actual antes de reemplazar: {e}")
        })?;
    }

    if let Err(e) = fs::rename(staged_path, target_db_path) {
        if had_existing {
            let _ = fs::rename(&backup_prev, target_db_path);
        }
        return Err(format!("No se pudo reemplazar la base de datos: {e}"));
    }

    if had_existing {
        let _ = fs::remove_file(&backup_prev);
        cleanup_wal_sidecars(&backup_prev);
    }

    Ok(())
}

// ─── Comandos Tauri ──────────────────────────────────────────────────────────

/// Genera una copia de seguridad local `.bk-tx` cifrada con `criptor` y ligada
/// a la cuenta del propietario autenticado (`owner_id`).
#[tauri::command]
pub async fn exportar_copia_seguridad(
    app: AppHandle,
    state: State<'_, AppState>,
    owner_id: String,
    owner_email: Option<String>,
    passphrase: String,
) -> Result<String, String> {
    let owner_id = normalize_owner_id(&owner_id)?;
    let passphrase = normalize_backup_passphrase(&passphrase)?;

    {
        let guard = state
            .db
            .lock()
            .map_err(|e| format!("No se pudo acceder al estado de la base de datos: {e}"))?;
        if guard.is_none() {
            return Err(
                "No hay una base de datos local activa en este dispositivo. Las copias de seguridad se generan en el servidor principal."
                    .into(),
            );
        }
    }

    let dialog_app = app.clone();
    let dest: Option<FilePath> = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .set_title("Guardar copia de seguridad")
            .set_file_name(DEFAULT_BACKUP_FILENAME)
            .add_filter("Taxorium Backup", &["bk-tx"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| format!("Error al abrir el selector de archivos: {e}"))?;

    let dest = match dest {
        Some(p) => p,
        None => return Err("Cancelado".into()),
    };

    let dest_path = match dest {
        FilePath::Path(p) => ensure_bk_tx_extension(p),
        _ => return Err("Ruta de destino no válida".into()),
    };

    let work_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver la carpeta de datos: {e}"))?;

    let snapshot_bytes = {
        let guard = state
            .db
            .lock()
            .map_err(|e| format!("No se pudo bloquear la base de datos para respaldar: {e}"))?;
        let conn = guard.as_ref().ok_or_else(|| {
            "No hay una base de datos local activa para respaldar.".to_string()
        })?;
        snapshot_connection_bytes(conn, &work_dir)?
    };

    let dest_clone = dest_path.clone();
    tauri::async_runtime::spawn_blocking(move || {
        encrypt_and_write_archive(
            &snapshot_bytes,
            &dest_clone,
            &owner_id,
            owner_email.as_deref(),
            &passphrase,
        )
    })
    .await
    .map_err(|e| format!("Error en el proceso de cifrado del respaldo: {e}"))??;

    let path_str = dest_path.to_string_lossy().into_owned();
    emit::info(
        &app,
        "backup",
        format!("Copia de seguridad local exportada en {path_str}"),
    );
    Ok(path_str)
}

/// Importa una copia de seguridad local `.bk-tx` validando con `criptor` que
/// pertenezca al propietario autenticado (`owner_id`), reemplaza `taxorium.db`
/// y reabre la conexión activa.
#[tauri::command]
pub async fn importar_copia_seguridad(
    app: AppHandle,
    state: State<'_, AppState>,
    owner_id: String,
    passphrase: String,
) -> Result<String, String> {
    let owner_id = normalize_owner_id(&owner_id)?;
    let passphrase = normalize_backup_passphrase(&passphrase)?;

    let dialog_app = app.clone();
    let src: Option<FilePath> = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .set_title("Importar copia de seguridad")
            .add_filter("Taxorium Backup", &["bk-tx"])
            .blocking_pick_file()
    })
    .await
    .map_err(|e| format!("Error al abrir el selector de archivos: {e}"))?;

    let src = match src {
        Some(p) => p,
        None => return Err("Cancelado".into()),
    };

    let src_path = match src {
        FilePath::Path(p) => p,
        _ => return Err("Ruta de origen no válida".into()),
    };

    let target_db = db_path(&app)?;
    let work_dir = target_db
        .parent()
        .ok_or_else(|| "No se pudo resolver la carpeta de la base de datos".to_string())?
        .to_path_buf();
    fs::create_dir_all(&work_dir)
        .map_err(|e| format!("No se pudo preparar el directorio de datos: {e}"))?;

    let device_key = current_device_key();
    let src_clone = src_path.clone();
    let work_clone = work_dir.clone();
    let device_clone = device_key.clone();

    let pass_clone = passphrase.clone();
    let staged_guard = tauri::async_runtime::spawn_blocking(move || {
        prepare_restored_db_file(
            &src_clone,
            &work_clone,
            &owner_id,
            &device_clone,
            &pass_clone,
        )
    })
    .await
    .map_err(|e| format!("Error al descifrar la copia de seguridad: {e}"))??;

    let mut guard = state
        .db
        .lock()
        .map_err(|e| format!("No se pudo bloquear la base de datos para restaurar: {e}"))?;

    let was_open = guard.take().is_some();

    if let Err(err) = swap_db_file(&staged_guard.0, &target_db) {
        if was_open {
            if let Ok(reopened) = db::init_db(&app) {
                *guard = Some(reopened);
            }
        }
        return Err(err);
    }

    let new_conn = db::init_db(&app)?;
    *guard = Some(new_conn);

    let path_str = src_path.to_string_lossy().into_owned();
    emit::info(
        &app,
        "backup",
        format!("Copia de seguridad local restaurada desde {path_str}"),
    );
    Ok(path_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "taxorium-backup-test-{name}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn ensure_extension_preserves_or_appends_bk_tx() {
        assert_eq!(
            ensure_bk_tx_extension(PathBuf::from("/tmp/bk-tx")),
            PathBuf::from("/tmp/bk-tx.bk-tx")
        );
        assert_eq!(
            ensure_bk_tx_extension(PathBuf::from("/tmp/bk-tx.bk-tx")),
            PathBuf::from("/tmp/bk-tx.bk-tx")
        );
        assert_eq!(
            ensure_bk_tx_extension(PathBuf::from("/tmp/bk-tx.2026")),
            PathBuf::from("/tmp/bk-tx.2026.bk-tx")
        );
    }

    #[test]
    fn owner_bound_criptor_roundtrip_works_across_machines_for_same_owner() {
        let dir = create_test_dir("owner-roundtrip");
        let src_db_path = dir.join("source.db");
        let archive_path = dir.join("bk-tx.bk-tx");
        let restored_db_path = dir.join("restored.db");
        let juan_uid = "user-uuid-juan-perez-001";

        let bytes = {
            let conn = Connection::open(&src_db_path).unwrap();
            conn.pragma_update(None, "key", "machine-key-A").unwrap();
            conn.execute_batch(
                "PRAGMA journal_mode = WAL;
                 PRAGMA user_version = 12;
                 CREATE TABLE productos (id INTEGER PRIMARY KEY, nombre TEXT NOT NULL);
                 INSERT INTO productos (nombre) VALUES ('Producto amazónico');",
            )
            .unwrap();

            snapshot_connection_bytes(&conn, &dir).unwrap()
        };

        encrypt_and_write_archive(
            &bytes,
            &archive_path,
            juan_uid,
            Some("juan@empresa.pe"),
            "frase-secreta-de-juan-2026",
        )
        .unwrap();

        // Otra cuenta NO puede importarlo
        let other_err = prepare_restored_db_file(
            &archive_path,
            &dir,
            "user-uuid-pedro-999",
            "machine-key-B",
            "frase-secreta-de-juan-2026",
        )
        .err()
        .unwrap();
        assert!(other_err.contains("ju***@empresa.pe"));
        assert!(other_err.contains("otra cuenta"));

        // La misma cuenta pero sin la frase NO puede importarlo.
        let wrong_pass_err = prepare_restored_db_file(
            &archive_path,
            &dir,
            juan_uid,
            "machine-key-B",
            "frase-incorrecta-2026",
        )
        .err()
        .unwrap();
        assert!(wrong_pass_err.contains("No se pudo descifrar"));

        // Juan sí puede importarlo incluso en otra máquina con su frase.
        let staged = prepare_restored_db_file(
            &archive_path,
            &dir,
            juan_uid,
            "machine-key-B",
            "frase-secreta-de-juan-2026",
        )
        .unwrap();
        swap_db_file(&staged.0, &restored_db_path).unwrap();

        let restored = Connection::open(&restored_db_path).unwrap();
        restored.pragma_update(None, "key", "machine-key-B").unwrap();
        let user_version: i64 = restored
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        let nombre: String = restored
            .query_row("SELECT nombre FROM productos WHERE id = 1", [], |r| r.get(0))
            .unwrap();

        assert_eq!(user_version, 12);
        assert_eq!(nombre, "Producto amazónico");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tampered_ciphertext_fails_aead_authentication() {
        let dir = create_test_dir("tampered");
        let src_db_path = dir.join("source.db");
        let archive_path = dir.join("bk-tx.bk-tx");
        let tampered_path = dir.join("bk-tx-tampered.bk-tx");
        let juan_uid = "user-uuid-juan-perez-001";

        let conn = Connection::open(&src_db_path).unwrap();
        conn.pragma_update(None, "key", "machine-key-A").unwrap();
        conn.execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY);")
            .unwrap();
        let bytes = snapshot_connection_bytes(&conn, &dir).unwrap();
        encrypt_and_write_archive(
            &bytes,
            &archive_path,
            juan_uid,
            Some("juan@empresa.pe"),
            "frase-secreta-de-juan-2026",
        )
        .unwrap();

        // Reempaquetar alterando un byte de taxorium.bk pero conservando el manifest original
        let in_file = fs::File::open(&archive_path).unwrap();
        let mut in_zip = zip::ZipArchive::new(in_file).unwrap();
        let mut manifest_bytes = Vec::new();
        io::Read::read_to_end(
            &mut in_zip.by_name(MANIFEST_ENTRY_NAME).unwrap(),
            &mut manifest_bytes,
        )
        .unwrap();
        let mut enc_bytes = Vec::new();
        io::Read::read_to_end(
            &mut in_zip.by_name(ENCRYPTED_ENTRY_NAME).unwrap(),
            &mut enc_bytes,
        )
        .unwrap();
        enc_bytes[0] ^= 0xFF;

        let out_file = fs::File::create(&tampered_path).unwrap();
        let mut out_zip = zip::ZipWriter::new(out_file);
        let opts = zip::write::SimpleFileOptions::default();
        out_zip.start_file(MANIFEST_ENTRY_NAME, opts).unwrap();
        io::Write::write_all(&mut out_zip, &manifest_bytes).unwrap();
        out_zip.start_file(ENCRYPTED_ENTRY_NAME, opts).unwrap();
        io::Write::write_all(&mut out_zip, &enc_bytes).unwrap();
        out_zip.finish().unwrap();

        let err = prepare_restored_db_file(
            &tampered_path,
            &dir,
            juan_uid,
            "machine-key-A",
            "frase-secreta-de-juan-2026",
        )
        .err()
        .unwrap();
        assert!(err.contains("No se pudo descifrar"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_rejects_invalid_archive_without_touching_live_db() {
        let dir = create_test_dir("invalid");
        let bad_file = dir.join("corrupto.bk-tx");
        fs::write(&bad_file, b"not a zip").unwrap();

        let err = prepare_restored_db_file(
            &bad_file,
            &dir,
            "owner-1",
            "machine-key",
            "frase-secreta-de-prueba",
        )
        .err()
        .unwrap();
        assert!(err.contains("inválido"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn passphrase_min_length_is_enforced() {
        assert!(normalize_backup_passphrase("   ").is_err());
        assert!(normalize_backup_passphrase("corta").is_err());
        assert_eq!(
            normalize_backup_passphrase("  frase-valida-2026  ").unwrap(),
            "frase-valida-2026"
        );
    }
}
