#[cfg(desktop)]
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Datelike;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
#[cfg(desktop)]
use tauri_plugin_dialog::{DialogExt, FilePath};

/// Registro estructurado de telemetría. Se escribe como una línea JSON en el
/// archivo de log y se envía con la misma forma a la interfaz.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogRecord {
    pub timestamp: String,
    pub level: String,
    pub layer: String,
    pub app_version: String,
    pub os_info: String,
    pub device_id: String,
    pub trace_id: String,
    pub event: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<serde_json::Value>,
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn raw_machine_uid() -> Option<String> {
    static RAW: OnceLock<Option<String>> = OnceLock::new();
    RAW.get_or_init(|| {
        machine_uid::get()
            .ok()
            .map(|valor| valor.trim().to_string())
            .filter(|valor| !valor.is_empty())
    })
    .clone()
}

/// En móvil no existe `machine_uid`; el identificador de telemetría usa el
/// respaldo estable del propio sistema.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn raw_machine_uid() -> Option<String> {
    None
}

fn hash_telemetry(value: &str) -> String {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"taxorium-telemetry::");
    hasher.update(value.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Identificador de telemetría con dominio separado. Nunca se expone el
/// `machine_uid` crudo ni se usa como clave de cifrado de la base de datos.
fn device_id() -> String {
    static DEVICE_ID: OnceLock<String> = OnceLock::new();
    DEVICE_ID
        .get_or_init(|| {
            let origen = raw_machine_uid().unwrap_or_else(|| "desconocido".to_string());
            hash_telemetry(&origen)
        })
        .clone()
}

pub fn os_info() -> String {
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

fn new_trace_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);

    format!("{now:x}-{sequence:x}")
}

/// Construye un registro con la metadata de la aplicación y del equipo.
pub fn build_record(
    app: &AppHandle,
    level: &str,
    layer: &str,
    event: &str,
    message: impl Into<String>,
) -> LogRecord {
    LogRecord {
        timestamp: chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        level: level.to_string(),
        layer: layer.to_string(),
        app_version: app.package_info().version.to_string(),
        os_info: os_info(),
        device_id: device_id(),
        trace_id: new_trace_id(),
        event: event.to_string(),
        message: message.into(),
        source: None,
        context: None,
        error: None,
    }
}

#[cfg(desktop)]
fn secret_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(
            r#"(?i)(password|passwd|clave[_a-z]*|token|secret|pin)(\s*[:=]\s*)([^\s,;"'}]+)"#,
        )
        .expect("regex de secretos inválida")
    })
}

#[cfg(desktop)]
fn jwt_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}")
            .expect("regex de JWT inválida")
    })
}

#[cfg(desktop)]
fn document_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"\b(\d{2})\d{4,9}(\d{2})\b").expect("regex de documentos inválida")
    })
}

#[cfg(desktop)]
fn email_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"[\w.+-]+@[\w-]+\.[A-Za-z]{2,}").expect("regex de correos inválida")
    })
}

/// Anonimiza credenciales, tokens, correos y números de documento antes de
/// empaquetar los logs para soporte. El archivo local conserva el detalle; el
/// ZIP que sale del equipo no debe llevar datos sensibles.
#[cfg(desktop)]
pub fn sanitize_log_text(input: &str) -> String {
    // Los logs de versiones anteriores incluían el machine_uid crudo; al
    // exportar diagnóstico se reemplaza por su hash de telemetría antes de
    // aplicar los demás patrones de anonimización.
    let mut texto = input.to_string();
    if let Some(raw) = raw_machine_uid() {
        if !raw.is_empty() && texto.contains(&raw) {
            texto = texto.replace(&raw, &device_id());
        }
    }

    let masked_secrets = secret_pattern().replace_all(&texto, "$1$2***");
    let masked_jwt = jwt_pattern().replace_all(&masked_secrets, "<jwt>");
    let masked_emails = email_pattern().replace_all(&masked_jwt, "***@***");
    document_pattern()
        .replace_all(&masked_emails, "$1****$2")
        .to_string()
}

/// Empaqueta los logs rotados en un ZIP anonimizado junto a un manifiesto del
/// equipo. El destino lo elige el usuario mediante el diálogo nativo de guardado
/// (abierto en Rust) para evitar escritura arbitraria por IPC.
#[cfg(desktop)]
#[tauri::command]
pub async fn export_diagnostics(app: AppHandle) -> Result<String, String> {
    let dialog_app = app.clone();
    let dest: Option<FilePath> = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .set_title("Guardar diagnóstico")
            .set_file_name("diagnostico-taxorium.zip")
            .add_filter("ZIP", &["zip"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| format!("Error al abrir el selector de archivos: {e}"))?;

    let dest = match dest {
        Some(p) => p,
        None => return Err("Cancelado".into()),
    };

    let mut target = match dest {
        FilePath::Path(p) => p,
        _ => return Err("Ruta de destino no válida".into()),
    };

    // Defensa en profundidad: forzar extensión .zip.
    let has_zip_ext = target
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("zip"))
        .unwrap_or(false);
    if !has_zip_ext {
        target.set_extension("zip");
    }

    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de logs: {e}"))?;

    let mut entries: Vec<_> = std::fs::read_dir(&log_dir)
        .map(|dir| {
            dir.filter_map(|entry| entry.ok())
                .filter(|entry| {
                    entry
                        .file_type()
                        .map(|kind| kind.is_file())
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    entries.sort_by_key(|entry| entry.file_name());

    let output = std::fs::File::create(&target)
        .map_err(|e| format!("No se pudo crear el archivo de diagnóstico: {e}"))?;
    let mut zip = zip::ZipWriter::new(output);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut included = Vec::new();
    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        let raw = std::fs::read(entry.path())
            .map_err(|e| format!("No se pudo leer el log {name}: {e}"))?;
        let cleaned = sanitize_log_text(&String::from_utf8_lossy(&raw));

        zip.start_file(format!("logs/{name}"), options)
            .map_err(|e| format!("No se pudo agregar {name} al ZIP: {e}"))?;
        zip.write_all(cleaned.as_bytes())
            .map_err(|e| format!("No se pudo escribir {name} en el ZIP: {e}"))?;
        included.push(name);
    }

    let manifest = serde_json::json!({
        "generated_at": chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        "app_version": app.package_info().version.to_string(),
        "os_info": os_info(),
        "device_id": device_id(),
        "log_files": included,
    });

    zip.start_file("diagnostico.json", options)
        .map_err(|e| format!("No se pudo agregar el manifiesto al ZIP: {e}"))?;
    zip.write_all(
        serde_json::to_string_pretty(&manifest)
            .map_err(|e| format!("No se pudo serializar el manifiesto: {e}"))?
            .as_bytes(),
    )
    .map_err(|e| format!("No se pudo escribir el manifiesto en el ZIP: {e}"))?;

    zip.finish()
        .map_err(|e| format!("No se pudo cerrar el ZIP: {e}"))?;

    Ok(target.to_string_lossy().to_string())
}

/// Extrae registros `LogRecord` válidos desde el contenido de un archivo `.log`.
/// Tolera prefijos de fecha/nivel que agrega `tauri_plugin_log` antes del JSON.
pub fn parse_log_records_from_str(content: &str) -> Vec<LogRecord> {
    let mut records = Vec::new();
    for line in content.lines() {
        let Some(start) = line.find('{') else {
            continue;
        };
        if let Ok(record) = serde_json::from_str::<LogRecord>(&line[start..]) {
            records.push(record);
        }
    }
    records
}

/// Lee los registros históricos persistidos en `app_log_dir` ordenados cronológicamente
/// para auditoría en el Sandbox sin poblar el historial en vivo al arrancar.
#[tauri::command]
pub fn read_audit_logs(app: AppHandle) -> Result<Vec<LogRecord>, String> {
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de logs: {e}"))?;

    if !log_dir.exists() {
        return Ok(Vec::new());
    }

    let entries = std::fs::read_dir(&log_dir)
        .map_err(|e| format!("No se pudo leer el directorio de logs: {e}"))?;

    let mut records = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }
        let Ok(raw) = std::fs::read(entry.path()) else {
            continue;
        };
        let text = String::from_utf8_lossy(&raw);
        records.extend(parse_log_records_from_str(&text));
    }

    records.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    Ok(records)
}

/// Resultado de limpiar logs antiguos conservando el mes calendario actual.
#[derive(Debug, Serialize, Clone, PartialEq, Eq)]
pub struct ResultadoLimpiezaLogs {
    pub archivos_eliminados: usize,
    pub archivos_actualizados: usize,
    pub lineas_eliminadas: usize,
    pub mes_conservado: String,
}

/// Indica si una línea de log pertenece al año/mes indicados.
///
/// Primero intenta leer el `timestamp` RFC 3339 de los registros JSON propios
/// de Taxorium. Si la línea es de `tauri_plugin_log` con prefijo de fecha
/// (`[YYYY-MM-DD][...]`), usa ese prefijo. Las líneas sin fecha identificable
/// se consideran antiguas y se eliminan.
fn linea_pertenece_al_mes(linea: &str, anio: i32, mes: u32) -> bool {
    if let Some(inicio) = linea.find('{') {
        if let Ok(record) = serde_json::from_str::<LogRecord>(&linea[inicio..]) {
            if let Ok(fecha) = chrono::DateTime::parse_from_rfc3339(&record.timestamp) {
                let local = fecha.with_timezone(&chrono::Local);
                return local.year() == anio && local.month() == mes;
            }
        }
    }

    let recortada = linea.trim_start();
    if let Some(resto) = recortada.strip_prefix('[') {
        if let Some(fin) = resto.find(']') {
            if let Ok(fecha) = chrono::NaiveDate::parse_from_str(&resto[..fin], "%Y-%m-%d") {
                return fecha.year() == anio && fecha.month() == mes;
            }
        }
    }

    false
}

/// Filtra el contenido de un archivo de log conservando solo las líneas del mes.
fn filtrar_contenido_mes(contenido: &str, anio: i32, mes: u32) -> (String, usize) {
    let mut conservadas: Vec<&str> = Vec::new();
    let mut eliminadas = 0usize;

    for linea in contenido.lines() {
        if linea_pertenece_al_mes(linea, anio, mes) {
            conservadas.push(linea);
        } else {
            eliminadas += 1;
        }
    }

    let mut salida = conservadas.join("\n");
    if !salida.is_empty() {
        salida.push('\n');
    }
    (salida, eliminadas)
}

fn es_archivo_log(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let nombre = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
    if nombre.to_lowercase().ends_with(".log.bak") {
        return true;
    }
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("log"))
}

fn rutas_de_logs(dir: &Path) -> Result<Vec<std::path::PathBuf>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("No se pudo leer el directorio de logs: {e}"))?;
    let mut rutas: Vec<std::path::PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| es_archivo_log(path))
        .collect();
    rutas.sort();
    Ok(rutas)
}

/// Limpia los archivos `.log` de `dir`: elimina los que no tienen líneas del
/// mes actual y reescribe los mixtos conservando únicamente las del mes.
pub fn limpiar_logs_en_directorio(
    dir: &Path,
    anio: i32,
    mes: u32,
) -> Result<ResultadoLimpiezaLogs, String> {
    let mes_conservado = format!("{anio:04}-{mes:02}");
    let mut resultado = ResultadoLimpiezaLogs {
        archivos_eliminados: 0,
        archivos_actualizados: 0,
        lineas_eliminadas: 0,
        mes_conservado,
    };

    let rutas = rutas_de_logs(dir)?;
    if rutas.is_empty() {
        return Ok(resultado);
    }

    for path in rutas {
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("No se pudo leer el log {}: {e}", path.display()))?;
        let contenido = String::from_utf8_lossy(&bytes);
        let (conservado, eliminadas) = filtrar_contenido_mes(&contenido, anio, mes);
        if eliminadas == 0 {
            continue;
        }

        resultado.lineas_eliminadas += eliminadas;
        if conservado.is_empty() {
            match std::fs::remove_file(&path) {
                Ok(()) => resultado.archivos_eliminados += 1,
                Err(_) => {
                    // Si el archivo está abierto por el logger (p. ej. el activo
                    // en Windows), se vacía manteniendo el archivo.
                    std::fs::write(&path, b"")
                        .map_err(|e| format!("No se pudo limpiar el log {}: {e}", path.display()))?;
                    resultado.archivos_actualizados += 1;
                }
            }
        } else {
            std::fs::write(&path, conservado)
                .map_err(|e| format!("No se pudo actualizar el log {}: {e}", path.display()))?;
            resultado.archivos_actualizados += 1;
        }
    }

    Ok(resultado)
}

/// Borra todos los archivos de log de `dir`. Si un archivo está abierto por el
/// logger y no se puede eliminar (p. ej. el activo en Windows), lo vacía.
pub fn limpiar_todos_logs_en_directorio(dir: &Path) -> Result<ResultadoLimpiezaLogs, String> {
    let mut resultado = ResultadoLimpiezaLogs {
        archivos_eliminados: 0,
        archivos_actualizados: 0,
        lineas_eliminadas: 0,
        mes_conservado: String::new(),
    };

    let rutas = rutas_de_logs(dir)?;
    for path in rutas {
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("No se pudo leer el log {}: {e}", path.display()))?;
        let contenido = String::from_utf8_lossy(&bytes);
        resultado.lineas_eliminadas += contenido.lines().count();

        match std::fs::remove_file(&path) {
            Ok(()) => resultado.archivos_eliminados += 1,
            Err(_) => {
                std::fs::write(&path, b"")
                    .map_err(|e| format!("No se pudo limpiar el log {}: {e}", path.display()))?;
                resultado.archivos_actualizados += 1;
            }
        }
    }

    Ok(resultado)
}

/// Comando del sandbox `log -d --keep this-month`: limpia todos los logs
/// persistidos conservando únicamente los del mes calendario actual.
#[tauri::command]
pub async fn limpiar_logs_mes_actual(app: AppHandle) -> Result<ResultadoLimpiezaLogs, String> {
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de logs: {e}"))?;
    let ahora = chrono::Local::now();
    let anio = ahora.year();
    let mes = ahora.month();

    tauri::async_runtime::spawn_blocking(move || limpiar_logs_en_directorio(&log_dir, anio, mes))
        .await
        .map_err(|e| format!("Error en la tarea de limpieza de logs: {e}"))?
}

/// Comando del sandbox `log -d`: borra todos los logs persistidos.
#[tauri::command]
pub async fn limpiar_todos_logs(app: AppHandle) -> Result<ResultadoLimpiezaLogs, String> {
    let log_dir = app
        .path()
        .app_log_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de logs: {e}"))?;

    tauri::async_runtime::spawn_blocking(move || limpiar_todos_logs_en_directorio(&log_dir))
        .await
        .map_err(|e| format!("Error en la tarea de limpieza de logs: {e}"))?
}

/// Persiste un evento originado en el frontend (`svelte_ui`) en `tauri_plugin_log`
/// sin re-emitirlo por `taxo://log` para evitar duplicación en memoria.
#[tauri::command]
pub fn write_ui_log(record: LogRecord) -> Result<(), String> {
    let line = serde_json::to_string(&record)
        .map_err(|e| format!("No se pudo serializar el evento de log: {e}"))?;

    match record.level.to_lowercase().as_str() {
        "error" => log::error!("{line}"),
        "warn" => log::warn!("{line}"),
        _ => log::info!("{line}"),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_secrets_tokens_and_documents() {
        let raw =
            r#"clave_sol=1234567890 token: abc.def correo ana.lopez@example.com doc 12345678"#;
        let clean = sanitize_log_text(raw);

        assert!(!clean.contains("1234567890"));
        assert!(!clean.contains("abc.def"));
        assert!(!clean.contains("ana.lopez@example.com"));
        assert!(!clean.contains("12345678"));
        assert!(clean.contains("***"));
    }

    #[test]
    fn masks_jwt_values() {
        let raw =
            "Authorization: eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.abcdefghijklmnop";
        let clean = sanitize_log_text(raw);

        assert!(clean.contains("<jwt>"));
        assert!(!clean.contains("eyJhbGciOiJIUzI1NiJ9"));
    }

    #[test]
    fn masks_legacy_machine_uid_in_logs() {
        let id = device_id();
        assert_eq!(id.len(), 64);
        assert!(id.chars().all(|c| c.is_ascii_hexdigit()));

        if let Some(raw) = raw_machine_uid() {
            assert_ne!(id, raw);
            let clean = sanitize_log_text(&format!(r#"{{"device_id":"{raw}"}}"#));
            assert!(!clean.contains(&raw));
            assert!(clean.contains(&id));
        }
    }

    #[test]
    fn parses_prefixed_log_records_and_ignores_plain_lines() {
        let sample = "\
[2026-12-01][10:00:00][app_lib::emit][INFO] {\"timestamp\":\"2026-12-01T10:00:00.000-05:00\",\"level\":\"info\",\"layer\":\"rust_core\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"tr-1\",\"event\":\"db\",\"message\":\"Base lista\"}
[2026-12-01][10:00:01][info] linea sin json que debe ignorarse
{\"timestamp\":\"2026-12-08T11:30:00.000-05:00\",\"level\":\"warn\",\"layer\":\"svelte_ui\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"tr-2\",\"event\":\"ui\",\"source\":\"caja\",\"message\":\"Caja abierta\"}
";
        let records = parse_log_records_from_str(sample);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0].trace_id, "tr-1");
        assert_eq!(records[1].source.as_deref(), Some("caja"));
    }

    #[test]
    fn filtra_lineas_conservando_solo_el_mes_indicado() {
        let sample = "\
{\"timestamp\":\"2026-11-15T10:00:00.000-05:00\",\"level\":\"info\",\"layer\":\"rust_core\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"tr-1\",\"event\":\"db\",\"message\":\"Noviembre\"}
{\"timestamp\":\"2026-12-15T10:00:00.000-05:00\",\"level\":\"info\",\"layer\":\"rust_core\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"tr-2\",\"event\":\"db\",\"message\":\"Diciembre\"}
[2026-12-05][10:00:00][app_lib][INFO] linea con prefijo de diciembre
[2026-11-05][10:00:00][app_lib][INFO] linea con prefijo de noviembre
linea sin fecha
";
        let (conservado, eliminadas) = filtrar_contenido_mes(sample, 2026, 12);
        assert_eq!(eliminadas, 3);
        assert!(conservado.contains("Diciembre"));
        assert!(conservado.contains("prefijo de diciembre"));
        assert!(!conservado.contains("Noviembre"));
        assert!(!conservado.contains("sin fecha"));
    }

    #[test]
    fn limpia_archivos_antiguos_y_reescribe_mixtos() {
        let dir = std::env::temp_dir().join(format!(
            "taxorium-log-cleanup-{}-{}",
            std::process::id(),
            new_trace_id()
        ));
        std::fs::create_dir_all(&dir).unwrap();

        let viejo = dir.join("Taxorium_2026-11-01.log");
        let mixto = dir.join("Taxorium.log");
        std::fs::write(
            &viejo,
            "{\"timestamp\":\"2026-11-20T10:00:00.000-05:00\",\"level\":\"info\",\"layer\":\"rust_core\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"old\",\"event\":\"db\",\"message\":\"Viejo\"}\n",
        )
        .unwrap();
        std::fs::write(
            &mixto,
            "{\"timestamp\":\"2026-11-20T10:00:00.000-05:00\",\"level\":\"info\",\"layer\":\"rust_core\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"old2\",\"event\":\"db\",\"message\":\"Viejo\"}\n{\"timestamp\":\"2026-12-02T10:00:00.000-05:00\",\"level\":\"info\",\"layer\":\"rust_core\",\"app_version\":\"0.1.0\",\"os_info\":\"linux x86_64\",\"device_id\":\"dev-1\",\"trace_id\":\"new\",\"event\":\"db\",\"message\":\"Actual\"}\n",
        )
        .unwrap();

        let res = limpiar_logs_en_directorio(&dir, 2026, 12).unwrap();
        assert_eq!(res.archivos_eliminados, 1);
        assert_eq!(res.archivos_actualizados, 1);
        assert_eq!(res.lineas_eliminadas, 2);
        assert!(!viejo.exists());
        let contenido = std::fs::read_to_string(&mixto).unwrap();
        assert!(contenido.contains("Actual"));
        assert!(!contenido.contains("Viejo"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn borra_todos_los_logs_del_directorio() {
        let dir = std::env::temp_dir().join(format!(
            "taxorium-log-delete-all-{}-{}",
            std::process::id(),
            new_trace_id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let primero = dir.join("Taxorium.log");
        let segundo = dir.join("Taxorium_2026-11-01.log");
        let bak = dir.join("Taxorium_2026-10-01.log.bak");
        std::fs::write(&primero, "linea 1\nlinea 2\n").unwrap();
        std::fs::write(&segundo, "linea 3\n").unwrap();
        std::fs::write(&bak, "linea 4\n").unwrap();

        let res = limpiar_todos_logs_en_directorio(&dir).unwrap();
        assert_eq!(res.archivos_eliminados, 3);
        assert_eq!(res.lineas_eliminadas, 4);
        assert!(!primero.exists());
        assert!(!segundo.exists());
        assert!(!bak.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
