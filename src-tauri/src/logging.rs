use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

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

fn device_id() -> String {
    static DEVICE_ID: OnceLock<String> = OnceLock::new();
    DEVICE_ID
        .get_or_init(|| machine_uid::get().unwrap_or_else(|_| "desconocido".to_string()))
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

fn secret_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(
            r#"(?i)(password|passwd|clave[_a-z]*|token|secret|pin)(\s*[:=]\s*)([^\s,;"'}]+)"#,
        )
        .expect("regex de secretos inválida")
    })
}

fn jwt_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"eyJ[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}\.[A-Za-z0-9_\-]{8,}")
            .expect("regex de JWT inválida")
    })
}

fn document_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"\b(\d{2})\d{4,9}(\d{2})\b").expect("regex de documentos inválida")
    })
}

fn email_pattern() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"[\w.+-]+@[\w-]+\.[A-Za-z]{2,}").expect("regex de correos inválida")
    })
}

/// Anonimiza credenciales, tokens, correos y números de documento antes de
/// empaquetar los logs para soporte. El archivo local conserva el detalle; el
/// ZIP que sale del equipo no debe llevar datos sensibles.
pub fn sanitize_log_text(input: &str) -> String {
    let masked_secrets = secret_pattern().replace_all(input, "$1$2***");
    let masked_jwt = jwt_pattern().replace_all(&masked_secrets, "<jwt>");
    let masked_emails = email_pattern().replace_all(&masked_jwt, "***@***");
    document_pattern()
        .replace_all(&masked_emails, "$1****$2")
        .to_string()
}

/// Empaqueta los logs rotados en un ZIP anonimizado junto a un manifiesto del
/// equipo. El destino lo elige el usuario desde la interfaz.
#[tauri::command]
pub fn export_diagnostics(app: AppHandle, target_path: String) -> Result<String, String> {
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

    let target = std::path::PathBuf::from(&target_path);
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear el directorio destino: {e}"))?;
        }
    }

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
}
