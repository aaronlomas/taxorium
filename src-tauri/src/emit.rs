use crate::logging;
use tauri::{AppHandle, Emitter};

fn emit_record(app: &AppHandle, level: &str, source: &'static str, message: String) {
    let record = logging::build_record(app, level, "rust_core", source, message);

    if let Ok(line) = serde_json::to_string(&record) {
        match level {
            "error" => log::error!("{line}"),
            "warn" => log::warn!("{line}"),
            _ => log::info!("{line}"),
        }
    }

    let _ = app.emit("taxo://log", &record);
}

/// Emit an INFO-level log event to the frontend TaxoLog.
pub fn info(app: &AppHandle, source: &'static str, message: impl Into<String>) {
    emit_record(app, "info", source, message.into());
}

/// Emit a WARN-level log event to the frontend TaxoLog.
pub fn warn(app: &AppHandle, source: &'static str, message: impl Into<String>) {
    emit_record(app, "warn", source, message.into());
}

/// Emit an ERROR-level log event to the frontend TaxoLog.
pub fn error(app: &AppHandle, source: &'static str, message: impl Into<String>) {
    emit_record(app, "error", source, message.into());
}
