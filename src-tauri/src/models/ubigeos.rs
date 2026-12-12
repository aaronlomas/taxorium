use crate::AppState;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use tauri::State;

/// Distrito del catálogo geográfico del Perú (INEI).
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Ubigeo {
    pub codigo: String,
    pub departamento: String,
    pub provincia: String,
    pub distrito: String,
}

pub fn core_get_ubigeos(db: &Connection) -> Result<Vec<Ubigeo>, String> {
    let mut stmt = db
        .prepare(
            "SELECT codigo, departamento, provincia, distrito
             FROM ubigeos
             ORDER BY departamento, provincia, distrito",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Ubigeo {
                codigo: row.get(0)?,
                departamento: row.get(1)?,
                provincia: row.get(2)?,
                distrito: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_ubigeos(state: State<'_, AppState>) -> Result<Vec<Ubigeo>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_ubigeos(db)
}
