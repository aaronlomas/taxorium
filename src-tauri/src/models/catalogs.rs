use crate::AppState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoMoneda {
    pub codigo: String,
    pub descripcion: String,
    pub simbolo: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoUnidad {
    pub codigo: String,
    pub descripcion: String,
    pub simbolo: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoSede {
    pub id: i64,
    pub codigo: String,
    pub label: String,
    pub activo: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateSedePayload {
    pub label: String,
    /// `None` conserva el estado actual.
    #[serde(default)]
    pub activo: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoAfectacion {
    pub codigo: String,
    pub descripcion: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoTipoOperacion {
    pub codigo: String,
    pub descripcion: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoTipoPago {
    pub codigo: String,
    pub descripcion: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CatalogoTipoComprobante {
    pub codigo: String,
    pub descripcion: String,
}

// --- CONSTANTES PARA DATOS INICIALES ---

pub const TIPOS_OPERACION: &[(&str, &str)] = &[
    ("0101", "Venta Interna"),
    ("0102", "Venta Interna - Anticipos"),
];

pub const TIPOS_PAGO: &[(&str, &str)] = &[("Contado", "Contado"), ("Credito", "Crédito")];

pub const TIPOS_COMPROBANTE: &[(&str, &str)] = &[
    ("01", "Factura Electrónica"),
    ("03", "Boleta de Venta Electrónica"),
    ("07", "Nota de Crédito Electrónica"),
    ("08", "Nota de Débito Electrónica"),
];

// --- CORE LOGIC ---

pub fn core_get_monedas(db: &Connection) -> Result<Vec<CatalogoMoneda>, String> {
    let mut stmt = db
        .prepare(
            "SELECT codigo, descripcion, simbolo FROM monedas WHERE activo = 1 ORDER BY codigo",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoMoneda {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
                simbolo: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut monedas = Vec::new();
    for row in rows {
        monedas.push(row.map_err(|e| e.to_string())?);
    }
    Ok(monedas)
}

pub fn core_get_unidades(db: &Connection) -> Result<Vec<CatalogoUnidad>, String> {
    let mut stmt = db
        .prepare("SELECT codigo, descripcion, simbolo FROM unidades ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoUnidad {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
                simbolo: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut unidades = Vec::new();
    for row in rows {
        unidades.push(row.map_err(|e| e.to_string())?);
    }
    Ok(unidades)
}

pub fn core_get_sedes(db: &Connection) -> Result<Vec<CatalogoSede>, String> {
    // Se devuelven también las sedes inactivas para poder renombrarlas o
    // reactivarlas desde Configuración. Los selectores filtran por `activo`.
    let mut stmt = db
        .prepare("SELECT id, codigo, label, activo FROM sedes ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoSede {
                id: row.get(0)?,
                codigo: row.get(1)?,
                label: row.get(2)?,
                activo: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut sedes = Vec::new();
    for row in rows {
        sedes.push(row.map_err(|e| e.to_string())?);
    }
    Ok(sedes)
}

pub fn core_update_sede(
    db: &Connection,
    id: i64,
    payload: UpdateSedePayload,
) -> Result<CatalogoSede, String> {
    let label = payload.label.trim().to_string();

    if label.is_empty() {
        return Err("El nombre de la sede no puede estar vacío.".to_string());
    }

    let actualizadas = db
        .execute(
            "UPDATE sedes
                SET label = ?1,
                    activo = COALESCE(?2, activo)
              WHERE id = ?3",
            params![label, payload.activo, id],
        )
        .map_err(|e| e.to_string())?;

    if actualizadas == 0 {
        return Err(format!("La sede con id {id} no existe."));
    }

    db.query_row(
        "SELECT id, codigo, label, activo FROM sedes WHERE id = ?1",
        params![id],
        |row| {
            Ok(CatalogoSede {
                id: row.get(0)?,
                codigo: row.get(1)?,
                label: row.get(2)?,
                activo: row.get(3)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn core_get_afectaciones_venta(db: &Connection) -> Result<Vec<CatalogoAfectacion>, String> {
    let mut stmt = db
        .prepare("SELECT codigo, descripcion FROM afectaciones_venta ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoAfectacion {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| e.to_string())?);
    }
    Ok(items)
}

pub fn core_get_afectaciones_compra(db: &Connection) -> Result<Vec<CatalogoAfectacion>, String> {
    let mut stmt = db
        .prepare("SELECT codigo, descripcion FROM afectaciones_compra ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoAfectacion {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| e.to_string())?);
    }
    Ok(items)
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_monedas(state: State<'_, AppState>) -> Result<Vec<CatalogoMoneda>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_monedas(db)
}

#[tauri::command]
pub fn get_unidades(state: State<'_, AppState>) -> Result<Vec<CatalogoUnidad>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_unidades(db)
}

#[tauri::command]
pub fn get_sedes(state: State<'_, AppState>) -> Result<Vec<CatalogoSede>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_sedes(db)
}

#[tauri::command]
pub fn update_sede(
    id: i64,
    payload: UpdateSedePayload,
    state: State<'_, AppState>,
) -> Result<CatalogoSede, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_update_sede(db, id, payload)
}

#[tauri::command]
pub fn get_afectaciones_venta(
    state: State<'_, AppState>,
) -> Result<Vec<CatalogoAfectacion>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_afectaciones_venta(db)
}

#[tauri::command]
pub fn get_afectaciones_compra(
    state: State<'_, AppState>,
) -> Result<Vec<CatalogoAfectacion>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_afectaciones_compra(db)
}

pub fn core_get_tipos_operacion(db: &Connection) -> Result<Vec<CatalogoTipoOperacion>, String> {
    let mut stmt = db
        .prepare("SELECT codigo, descripcion FROM tipos_operacion ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoTipoOperacion {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| e.to_string())?);
    }
    Ok(items)
}

pub fn core_get_tipos_pago(db: &Connection) -> Result<Vec<CatalogoTipoPago>, String> {
    let mut stmt = db
        .prepare("SELECT codigo, descripcion FROM tipos_pago ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoTipoPago {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| e.to_string())?);
    }
    Ok(items)
}

pub fn core_get_tipos_comprobante(db: &Connection) -> Result<Vec<CatalogoTipoComprobante>, String> {
    let mut stmt = db
        .prepare("SELECT codigo, descripcion FROM tipos_comprobante ORDER BY codigo")
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(CatalogoTipoComprobante {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row.map_err(|e| e.to_string())?);
    }
    Ok(items)
}

#[tauri::command]
pub fn get_tipos_operacion(
    state: State<'_, AppState>,
) -> Result<Vec<CatalogoTipoOperacion>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_tipos_operacion(db)
}

#[tauri::command]
pub fn get_tipos_pago(state: State<'_, AppState>) -> Result<Vec<CatalogoTipoPago>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_tipos_pago(db)
}

#[tauri::command]
pub fn get_tipos_comprobante(
    state: State<'_, AppState>,
) -> Result<Vec<CatalogoTipoComprobante>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_tipos_comprobante(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db_con_sedes() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE sedes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo TEXT NOT NULL UNIQUE,
                label TEXT NOT NULL,
                activo BOOLEAN NOT NULL DEFAULT 1
            );
            INSERT INTO sedes (codigo, label)
            VALUES ('0000', 'Oficina Principal'), ('0001', 'Sucursal');",
        )
        .unwrap();
        conn
    }

    #[test]
    fn actualiza_el_nombre_y_estado_de_una_sede() {
        let conn = db_con_sedes();

        let sede = core_update_sede(
            &conn,
            1,
            UpdateSedePayload {
                label: "  Tienda Centro  ".to_string(),
                activo: Some(false),
            },
        )
        .unwrap();

        assert_eq!(sede.codigo, "0000");
        assert_eq!(sede.label, "Tienda Centro");
        assert!(!sede.activo);
    }

    #[test]
    fn rechaza_nombre_de_sede_vacio() {
        let conn = db_con_sedes();

        let error = core_update_sede(
            &conn,
            1,
            UpdateSedePayload {
                label: "   ".to_string(),
                activo: None,
            },
        )
        .unwrap_err();

        assert!(error.contains("vacío"));
    }
}
