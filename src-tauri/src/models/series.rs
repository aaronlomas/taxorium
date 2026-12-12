use crate::AppState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Serie {
    pub id: i64,
    pub codigo: String,
    pub tipo_documento: String,
    pub descripcion: String,
    pub numero_actual: i64,
    pub activo: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSeriePayload {
    pub codigo: String,
    pub tipo_documento: String,
    #[serde(default)]
    pub descripcion: String,
    pub numero_actual: i64,
    /// `None` conserva el estado actual al actualizar; al crear, por defecto es activa.
    #[serde(default)]
    pub activo: Option<bool>,
}

// --- CONSTANTES PARA DATOS INICIALES ---
// (código, tipo_documento, descripción)
pub const SERIES_DEFECTO: &[(&str, &str, &str)] = &[
    ("F001", "01", "Facturas - Sede principal"),
    ("B001", "03", "Boletas - Sede principal"),
    ("FC01", "07", "Notas de crédito de facturas"),
    ("BC01", "07", "Notas de crédito de boletas"),
    ("FD01", "08", "Notas de débito de facturas"),
    ("BD01", "08", "Notas de débito de boletas"),
    ("NV01", "NV", "Notas de venta / consumo"),
];

/// Valida la serie según las reglas de SUNAT (ver apoyo/seriesDeComprobantes.png)
pub fn is_valid_serie(codigo: &str, tipo_documento: &str) -> bool {
    let codigo = codigo.trim().to_uppercase();
    if codigo.len() != 4 {
        return false;
    }

    match tipo_documento {
        "01" => codigo.starts_with('F') || codigo == "E001", // Factura
        "03" => codigo.starts_with('B') || codigo == "EB01", // Boleta de Venta
        "07" => codigo.starts_with('F') || codigo.starts_with('B'), // Nota de Crédito
        "08" => codigo.starts_with('F') || codigo.starts_with('B'), // Nota de Débito
        "09" => codigo.starts_with('T') || codigo == "EG07", // Guía Remitente
        "31" => codigo.starts_with('V') || codigo == "EG03", // Guía Transportista
        "NV" => codigo.starts_with("NV") || codigo.starts_with('N'), // Nota de Venta interna
        _ => {
            // Guía por evento usa EG05, pero dependerá del código que se asigne (no estándar para emisión normal)
            if codigo == "EG05" {
                return true;
            }
            false
        }
    }
}

pub fn core_get_series(db: &Connection) -> Result<Vec<Serie>, String> {
    // Se devuelven también las inactivas para que el usuario pueda revisarlas y
    // reactivarlas desde Configuración. Los selectores de venta filtran por
    // `activo` en el frontend.
    let mut stmt = db
        .prepare(
            "SELECT id, codigo, tipo_documento, descripcion, numero_actual, activo
             FROM series
             ORDER BY tipo_documento, codigo",
        )
        .map_err(|e| e.to_string())?;

    let series_iter = stmt
        .query_map([], |row| {
            Ok(Serie {
                id: row.get(0)?,
                codigo: row.get(1)?,
                tipo_documento: row.get(2)?,
                descripcion: row.get(3)?,
                numero_actual: row.get(4)?,
                activo: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut series = Vec::new();
    for s in series_iter {
        series.push(s.map_err(|e| e.to_string())?);
    }
    Ok(series)
}

pub fn core_create_serie(db: &Connection, payload: CreateSeriePayload) -> Result<Serie, String> {
    let codigo = payload.codigo.trim().to_uppercase();
    let tipo_documento = payload.tipo_documento.trim().to_string();
    let descripcion = payload.descripcion.trim().to_string();
    let activo = payload.activo.unwrap_or(true);

    if payload.numero_actual < 1 {
        return Err("El próximo correlativo debe ser mayor o igual a 1.".to_string());
    }

    if !is_valid_serie(&codigo, &tipo_documento) {
        return Err(format!(
            "La serie {codigo} no es válida para el tipo de documento {tipo_documento}. Revisa los prefijos permitidos (F, B, T, V, E001, etc.)"
        ));
    }

    let existe: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM series WHERE codigo = ?1",
            params![codigo],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    if existe > 0 {
        return Err(format!("Ya existe una serie con el código {codigo}."));
    }

    db.execute(
        "INSERT INTO series (codigo, tipo_documento, descripcion, numero_actual, activo)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            codigo,
            tipo_documento,
            descripcion,
            payload.numero_actual,
            activo
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = db.last_insert_rowid();
    Ok(Serie {
        id,
        codigo,
        tipo_documento,
        descripcion,
        numero_actual: payload.numero_actual,
        activo,
    })
}

pub fn core_update_serie(
    db: &Connection,
    id: i64,
    payload: CreateSeriePayload,
) -> Result<Serie, String> {
    let codigo = payload.codigo.trim().to_uppercase();
    let tipo_documento = payload.tipo_documento.trim().to_string();
    let descripcion = payload.descripcion.trim().to_string();

    if payload.numero_actual < 1 {
        return Err("El próximo correlativo debe ser mayor o igual a 1.".to_string());
    }

    if !is_valid_serie(&codigo, &tipo_documento) {
        return Err(format!(
            "La serie {codigo} no es válida para el tipo de documento {tipo_documento}. Revisa los prefijos permitidos."
        ));
    }

    let existe: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM series WHERE codigo = ?1 AND id <> ?2",
            params![codigo, id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    if existe > 0 {
        return Err(format!("Ya existe otra serie con el código {codigo}."));
    }

    let actualizadas = db
        .execute(
            "UPDATE series
                SET codigo = ?1,
                    tipo_documento = ?2,
                    descripcion = ?3,
                    numero_actual = ?4,
                    activo = COALESCE(?5, activo)
              WHERE id = ?6",
            params![
                codigo,
                tipo_documento,
                descripcion,
                payload.numero_actual,
                payload.activo,
                id
            ],
        )
        .map_err(|e| e.to_string())?;

    if actualizadas == 0 {
        return Err(format!("La serie con id {id} no existe."));
    }

    let activo: bool = db
        .query_row(
            "SELECT activo FROM series WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    Ok(Serie {
        id,
        codigo,
        tipo_documento,
        descripcion,
        numero_actual: payload.numero_actual,
        activo,
    })
}

pub fn core_delete_serie(db: &Connection, id: i64) -> Result<(), String> {
    let actualizadas = db
        .execute("UPDATE series SET activo = 0 WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    if actualizadas == 0 {
        return Err(format!("La serie con id {id} no existe."));
    }
    Ok(())
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_series(state: State<'_, AppState>) -> Result<Vec<Serie>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_series(db)
}

#[tauri::command]
pub fn create_serie(
    payload: CreateSeriePayload,
    state: State<'_, AppState>,
) -> Result<Serie, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_create_serie(db, payload)
}

#[tauri::command]
pub fn update_serie(
    id: i64,
    payload: CreateSeriePayload,
    state: State<'_, AppState>,
) -> Result<Serie, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_update_serie(db, id, payload)
}

#[tauri::command]
pub fn delete_serie(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_delete_serie(db, id)
}
