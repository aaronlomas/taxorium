use crate::AppState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Purchase {
    pub id: i64,
    pub fecha_emision: String,
    pub proveedor_id: i64,
    pub proveedor: String,
    pub tipo_comprobante: String,
    pub serie: String,
    pub numero: String,
    pub moneda: String,
    pub tipo_cambio: f64,
    pub gravado: f64,
    pub igv: f64,
    pub total: f64,
    pub items: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CreatePurchaseItemPayload {
    pub producto_id: i64,
    pub cantidad_compra: f64,
    pub cantidad_base: f64,
    pub codigo_unidad_compra: String,
    pub costo_unitario_compra: f64,
    pub costo_unitario_base: f64,
    pub total: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreatePurchasePayload {
    pub fecha_emision: String,
    pub proveedor_id: i64,
    pub tipo_comprobante: String,
    pub serie: String,
    pub numero: String,
    pub moneda: String,
    pub tipo_cambio: f64,
    pub gravado: f64,
    pub igv: f64,
    pub total: f64,
    /// Sede en la que ingresan las existencias (por defecto `0000`).
    pub codigo_sede: Option<String>,
    /// Líneas de la compra. Vacío cuando solo se edita la cabecera desde la lista.
    #[serde(default)]
    pub items: Vec<CreatePurchaseItemPayload>,
}

// --- CORE LOGIC ---

const PURCHASE_SELECT: &str =
    "SELECT c.id, c.fecha_emision, c.proveedor_id, COALESCE(p.nombre, ''), \
     c.tipo_comprobante, c.serie, c.numero, c.moneda, COALESCE(c.tipo_cambio, 1.0), c.gravado, \
     c.igv, c.total, \
     (SELECT COUNT(*) FROM compras_detalles d WHERE d.compra_id = c.id) \
     FROM compras c LEFT JOIN proveedores p ON p.id = c.proveedor_id";

fn row_to_purchase(row: &rusqlite::Row<'_>) -> rusqlite::Result<Purchase> {
    Ok(Purchase {
        id: row.get(0)?,
        fecha_emision: row.get(1)?,
        proveedor_id: row.get(2)?,
        proveedor: row.get(3)?,
        tipo_comprobante: row.get(4)?,
        serie: row.get(5)?,
        numero: row.get(6)?,
        moneda: row.get(7)?,
        tipo_cambio: row.get(8)?,
        gravado: row.get(9)?,
        igv: row.get(10)?,
        total: row.get(11)?,
        items: row.get(12)?,
    })
}

pub fn core_get_purchases(db: &Connection) -> Result<Vec<Purchase>, String> {
    let sql = format!(
        "{} ORDER BY c.fecha_emision DESC, c.id DESC",
        PURCHASE_SELECT
    );
    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let purchase_iter = stmt
        .query_map([], row_to_purchase)
        .map_err(|e| e.to_string())?;

    let mut purchases = Vec::new();
    for purchase in purchase_iter {
        purchases.push(purchase.map_err(|e| e.to_string())?);
    }
    Ok(purchases)
}

fn get_proveedor_nombre(db: &Connection, proveedor_id: i64) -> Result<String, String> {
    db.query_row(
        "SELECT nombre FROM proveedores WHERE id = ?1",
        params![proveedor_id],
        |row| row.get(0),
    )
    .map_err(|_| "El proveedor seleccionado no existe".to_string())
}

fn purchase_by_id(db: &Connection, id: i64) -> Result<Purchase, String> {
    let sql = format!("{} WHERE c.id = ?1", PURCHASE_SELECT);
    db.query_row(&sql, params![id], row_to_purchase)
        .map_err(|e| e.to_string())
}

pub fn core_create_purchase(
    db: &mut Connection,
    payload: CreatePurchasePayload,
) -> Result<Purchase, String> {
    let proveedor = get_proveedor_nombre(db, payload.proveedor_id)?;
    let items_count = payload.items.len() as i64;
    let sede = payload
        .codigo_sede
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "0000".to_string());
    let descripcion = format!("Compra {}-{}", payload.serie, payload.numero);
    let fecha_movimiento = format!("{} 00:00:00", payload.fecha_emision);

    let tx = db.transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO compras (fecha_emision, proveedor_id, tipo_comprobante, serie, numero, moneda, \
         tipo_cambio, gravado, igv, total) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            payload.fecha_emision,
            payload.proveedor_id,
            payload.tipo_comprobante,
            payload.serie,
            payload.numero,
            payload.moneda,
            payload.tipo_cambio,
            payload.gravado,
            payload.igv,
            payload.total,
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = tx.last_insert_rowid();

    for item in &payload.items {
        if item.cantidad_compra <= 0.0 || item.cantidad_base <= 0.0 {
            return Err("Las cantidades de la compra deben ser mayores a 0".to_string());
        }

        tx.execute(
            "INSERT INTO compras_detalles (compra_id, producto_id, cantidad_compra, \
             codigo_unidad_compra, precio_unitario_compra, total) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                item.producto_id,
                item.cantidad_compra,
                item.codigo_unidad_compra,
                item.costo_unitario_compra,
                item.total,
            ],
        )
        .map_err(|e| format!("No se pudo registrar la línea de compra: {e}"))?;

        // La entrada de inventario se genera en la misma transacción: la compra
        // y su kardex quedan siempre consistentes.
        tx.execute(
            "INSERT INTO movimientos_inventario (
                producto_id, codigo_sede, tipo, cantidad_base, costo_unitario_base,
                codigo_tipo_operacion, tipo_comprobante, serie_comprobante, numero_comprobante,
                compra_id, referencia_tipo, referencia_id, descripcion, fecha
            ) VALUES (?1, ?2, 'entrada', ?3, ?4, '02', ?5, ?6, ?7, ?8, 'compra', ?9, ?10, ?11)",
            params![
                item.producto_id,
                sede,
                item.cantidad_base,
                item.costo_unitario_base,
                payload.tipo_comprobante,
                payload.serie,
                payload.numero,
                id,
                id,
                descripcion,
                fecha_movimiento,
            ],
        )
        .map_err(|e| format!("No se pudo registrar el movimiento de inventario: {e}"))?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(Purchase {
        id,
        fecha_emision: payload.fecha_emision,
        proveedor_id: payload.proveedor_id,
        proveedor,
        tipo_comprobante: payload.tipo_comprobante,
        serie: payload.serie,
        numero: payload.numero,
        moneda: payload.moneda,
        tipo_cambio: payload.tipo_cambio,
        gravado: payload.gravado,
        igv: payload.igv,
        total: payload.total,
        items: items_count,
    })
}

pub fn core_update_purchase(
    db: &mut Connection,
    id: i64,
    payload: CreatePurchasePayload,
) -> Result<Purchase, String> {
    let descripcion = format!("Compra {}-{}", payload.serie, payload.numero);
    let fecha_movimiento = format!("{} 00:00:00", payload.fecha_emision);
    let sede = payload.codigo_sede.clone().filter(|s| !s.trim().is_empty());

    let tx = db.transaction().map_err(|e| e.to_string())?;

    let affected = tx
        .execute(
            "UPDATE compras SET fecha_emision = ?1, proveedor_id = ?2, tipo_comprobante = ?3, \
             serie = ?4, numero = ?5, moneda = ?6, tipo_cambio = ?7, gravado = ?8, igv = ?9, \
             total = ?10 WHERE id = ?11",
            params![
                payload.fecha_emision,
                payload.proveedor_id,
                payload.tipo_comprobante,
                payload.serie,
                payload.numero,
                payload.moneda,
                payload.tipo_cambio,
                payload.gravado,
                payload.igv,
                payload.total,
                id,
            ],
        )
        .map_err(|e| e.to_string())?;

    if affected == 0 {
        return Err(format!("No existe la compra con id {id}"));
    }

    // Mantener sincronizados los datos del comprobante en el kardex.
    if let Some(sede) = sede {
        tx.execute(
            "UPDATE movimientos_inventario SET codigo_sede = ?1, tipo_comprobante = ?2, \
             serie_comprobante = ?3, numero_comprobante = ?4, descripcion = ?5, fecha = ?6 \
             WHERE compra_id = ?7",
            params![
                sede,
                payload.tipo_comprobante,
                payload.serie,
                payload.numero,
                descripcion,
                fecha_movimiento,
                id,
            ],
        )
        .map_err(|e| e.to_string())?;
    } else {
        tx.execute(
            "UPDATE movimientos_inventario SET tipo_comprobante = ?1, serie_comprobante = ?2, \
             numero_comprobante = ?3, descripcion = ?4, fecha = ?5 WHERE compra_id = ?6",
            params![
                payload.tipo_comprobante,
                payload.serie,
                payload.numero,
                descripcion,
                fecha_movimiento,
                id,
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    purchase_by_id(db, id)
}

pub fn core_delete_purchase(db: &mut Connection, id: i64) -> Result<(), String> {
    let tx = db.transaction().map_err(|e| e.to_string())?;

    // Al eliminar la compra se revierte también su entrada de inventario para
    // que el kardex no conserve movimientos huérfanos.
    tx.execute(
        "DELETE FROM movimientos_inventario WHERE compra_id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM compras_detalles WHERE compra_id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM compras WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_purchases(state: State<'_, AppState>) -> Result<Vec<Purchase>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_purchases(db)
}

#[tauri::command]
pub fn create_purchase(
    payload: CreatePurchasePayload,
    state: State<'_, AppState>,
) -> Result<Purchase, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_create_purchase(db, payload)
}

#[tauri::command]
pub fn update_purchase(
    id: i64,
    payload: CreatePurchasePayload,
    state: State<'_, AppState>,
) -> Result<Purchase, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_update_purchase(db, id, payload)
}

#[tauri::command]
pub fn delete_purchase(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_delete_purchase(db, id)
}
