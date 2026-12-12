use crate::AppState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct StockStatus {
    pub producto_id: i64,
    pub codigo_interno: Option<String>,
    pub nombre: String,
    pub codigo_unidad: String,
    pub categoria: Option<String>,
    pub marca: Option<String>,
    pub stock_actual: f64,
    pub stock_minimo: f64,
    pub costo_unitario: f64,
    pub precio_venta: f64,
    pub valorizado: f64,
    pub alerta_stock: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TipoOperacionKardex {
    pub codigo: String,
    pub descripcion: String,
    pub tipo_movimiento: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InventoryMovement {
    pub id: i64,
    pub producto_id: i64,
    pub producto_nombre: String,
    pub codigo_interno: Option<String>,
    pub codigo_unidad: String,
    pub codigo_sede: String,
    pub tipo: String,
    pub cantidad_base: f64,
    pub costo_unitario_base: f64,
    pub total_valorizado: f64,
    // Catálogo 12 SUNAT
    pub codigo_tipo_operacion: String,
    pub tipo_operacion_descripcion: Option<String>,
    // Vinculación CPE / GRE (SUNAT)
    pub tipo_comprobante: Option<String>,
    pub serie_comprobante: Option<String>,
    pub numero_comprobante: Option<String>,
    pub comprobante_id: Option<i64>,
    pub compra_id: Option<i64>,
    pub guia_remision_id: Option<i64>,
    pub referencia_tipo: Option<String>,
    pub referencia_id: Option<i64>,
    pub descripcion: Option<String>,
    pub fecha: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CreateMovementPayload {
    pub producto_id: i64,
    pub codigo_sede: Option<String>,
    pub tipo: String, // "entrada" | "salida" | "ajuste"
    pub cantidad: f64,
    pub costo_unitario: Option<f64>,
    // Catálogo 12 SUNAT
    pub codigo_tipo_operacion: Option<String>,
    // Vinculación CPE / GRE (SUNAT)
    pub tipo_comprobante: Option<String>,
    pub serie_comprobante: Option<String>,
    pub numero_comprobante: Option<String>,
    pub comprobante_id: Option<i64>,
    pub compra_id: Option<i64>,
    pub guia_remision_id: Option<i64>,
    pub referencia_tipo: Option<String>,
    pub referencia_id: Option<i64>,
    pub descripcion: Option<String>,
}

// --- CORE FUNCTIONS ---

pub fn core_get_stock_status(db: &Connection) -> Result<Vec<StockStatus>, String> {
    let mut stmt = db
        .prepare(
            "SELECT 
                p.id,
                p.codigo_interno,
                p.nombre,
                p.codigo_unidad,
                p.categoria,
                p.marca,
                COALESCE(SUM(m.cantidad_base), 0.0) AS stock_actual,
                p.stock_minimo,
                p.precio_unitario_compra,
                p.precio_unitario_venta
             FROM productos p
             LEFT JOIN movimientos_inventario m ON m.producto_id = p.id
             WHERE p.activo = 1
             GROUP BY p.id
             ORDER BY p.nombre ASC",
        )
        .map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map([], |row| {
            let stock_actual: f64 = row.get(6)?;
            let stock_minimo: f64 = row.get(7)?;
            let costo_unitario: f64 = row.get(8)?;
            let precio_venta: f64 = row.get(9)?;
            let valorizado = (stock_actual.max(0.0)) * costo_unitario;
            let alerta_stock = stock_actual <= stock_minimo;

            Ok(StockStatus {
                producto_id: row.get(0)?,
                codigo_interno: row.get(1)?,
                nombre: row.get(2)?,
                codigo_unidad: row.get(3)?,
                categoria: row.get(4)?,
                marca: row.get(5)?,
                stock_actual,
                stock_minimo,
                costo_unitario,
                precio_venta,
                valorizado,
                alerta_stock,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

pub fn core_get_tipos_operacion_kardex(
    db: &Connection,
) -> Result<Vec<TipoOperacionKardex>, String> {
    let mut stmt = db
        .prepare(
            "SELECT codigo, descripcion, tipo_movimiento 
             FROM tipos_operacion_kardex 
             ORDER BY codigo ASC",
        )
        .map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map([], |row| {
            Ok(TipoOperacionKardex {
                codigo: row.get(0)?,
                descripcion: row.get(1)?,
                tipo_movimiento: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

pub fn core_get_inventory_movements(
    db: &Connection,
    product_id: Option<i64>,
) -> Result<Vec<InventoryMovement>, String> {
    let sql = "SELECT 
            m.id,
            m.producto_id,
            p.nombre,
            p.codigo_interno,
            p.codigo_unidad,
            m.codigo_sede,
            m.tipo,
            m.cantidad_base,
            m.costo_unitario_base,
            COALESCE(m.codigo_tipo_operacion, '99'),
            tok.descripcion AS tipo_operacion_descripcion,
            m.tipo_comprobante,
            m.serie_comprobante,
            m.numero_comprobante,
            m.comprobante_id,
            m.compra_id,
            m.guia_remision_id,
            m.referencia_tipo,
            m.referencia_id,
            m.descripcion,
            m.fecha
        FROM movimientos_inventario m
        INNER JOIN productos p ON p.id = m.producto_id
        LEFT JOIN tipos_operacion_kardex tok ON tok.codigo = m.codigo_tipo_operacion
        WHERE (?1 IS NULL OR m.producto_id = ?1)
        ORDER BY m.id DESC";

    let mut stmt = db.prepare(sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(params![product_id], |row| {
            let cantidad_base: f64 = row.get(7)?;
            let costo_unitario_base: f64 = row.get(8)?;
            let total_valorizado = cantidad_base.abs() * costo_unitario_base;

            Ok(InventoryMovement {
                id: row.get(0)?,
                producto_id: row.get(1)?,
                producto_nombre: row.get(2)?,
                codigo_interno: row.get(3)?,
                codigo_unidad: row.get(4)?,
                codigo_sede: row.get(5)?,
                tipo: row.get(6)?,
                cantidad_base,
                costo_unitario_base,
                total_valorizado,
                codigo_tipo_operacion: row.get(9)?,
                tipo_operacion_descripcion: row.get(10)?,
                tipo_comprobante: row.get(11)?,
                serie_comprobante: row.get(12)?,
                numero_comprobante: row.get(13)?,
                comprobante_id: row.get(14)?,
                compra_id: row.get(15)?,
                guia_remision_id: row.get(16)?,
                referencia_tipo: row.get(17)?,
                referencia_id: row.get(18)?,
                descripcion: row.get(19)?,
                fecha: row.get(20)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

pub fn core_create_inventory_movement(
    db: &Connection,
    payload: CreateMovementPayload,
) -> Result<InventoryMovement, String> {
    let sede = payload.codigo_sede.unwrap_or_else(|| "0000".to_string());

    // Obtener información del producto para costo por defecto y validación
    let (nombre, codigo_interno, codigo_unidad, costo_compra) = db
        .query_row(
            "SELECT nombre, codigo_interno, codigo_unidad, precio_unitario_compra FROM productos WHERE id = ?1",
            params![payload.producto_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, f64>(3)?,
                ))
            },
        )
        .map_err(|e| format!("Producto no encontrado: {e}"))?;

    let costo_unitario_base = payload.costo_unitario.unwrap_or(costo_compra);

    // Calcular cantidad con signo según el tipo de movimiento
    let cantidad_base = match payload.tipo.to_lowercase().as_str() {
        "entrada" => {
            if payload.cantidad <= 0.0 {
                return Err("La cantidad de entrada debe ser mayor a 0".to_string());
            }
            payload.cantidad.abs()
        }
        "salida" => {
            if payload.cantidad <= 0.0 {
                return Err("La cantidad de salida debe ser mayor a 0".to_string());
            }
            -payload.cantidad.abs()
        }
        "ajuste" => {
            if payload.cantidad == 0.0 {
                return Err("El ajuste debe tener una variación distinta de 0".to_string());
            }
            payload.cantidad
        }
        _ => {
            return Err(
                "Tipo de movimiento inválido (use 'entrada', 'salida' o 'ajuste')".to_string(),
            )
        }
    };

    let tipo_final = payload.tipo.to_lowercase();

    // Determinar código SUNAT de la Tabla 12 si no viene explícito
    let codigo_tipo_operacion = if let Some(ref c) = payload.codigo_tipo_operacion {
        c.clone()
    } else {
        match tipo_final.as_str() {
            "entrada" => "02".to_string(), // Compra
            "salida" => "11".to_string(),  // Mermas
            "ajuste" => "99".to_string(),  // Otros
            _ => "99".to_string(),
        }
    };

    db.execute(
        "INSERT INTO movimientos_inventario (
            producto_id, codigo_sede, tipo, cantidad_base, costo_unitario_base,
            codigo_tipo_operacion, tipo_comprobante, serie_comprobante, numero_comprobante,
            comprobante_id, compra_id, guia_remision_id,
            referencia_tipo, referencia_id, descripcion, fecha
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, datetime('now'))",
        params![
            payload.producto_id,
            sede,
            tipo_final,
            cantidad_base,
            costo_unitario_base,
            codigo_tipo_operacion,
            payload.tipo_comprobante,
            payload.serie_comprobante,
            payload.numero_comprobante,
            payload.comprobante_id,
            payload.compra_id,
            payload.guia_remision_id,
            payload.referencia_tipo,
            payload.referencia_id,
            payload.descripcion,
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = db.last_insert_rowid();

    // Obtener la descripción del tipo de operación y la fecha registrada
    let (tipo_operacion_desc, fecha): (Option<String>, String) = db
        .query_row(
            "SELECT tok.descripcion, m.fecha 
             FROM movimientos_inventario m 
             LEFT JOIN tipos_operacion_kardex tok ON tok.codigo = m.codigo_tipo_operacion 
             WHERE m.id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap_or_else(|_| (None, "".to_string()));

    let total_valorizado = cantidad_base.abs() * costo_unitario_base;

    Ok(InventoryMovement {
        id,
        producto_id: payload.producto_id,
        producto_nombre: nombre,
        codigo_interno,
        codigo_unidad,
        codigo_sede: sede,
        tipo: tipo_final,
        cantidad_base,
        costo_unitario_base,
        total_valorizado,
        codigo_tipo_operacion,
        tipo_operacion_descripcion: tipo_operacion_desc,
        tipo_comprobante: payload.tipo_comprobante,
        serie_comprobante: payload.serie_comprobante,
        numero_comprobante: payload.numero_comprobante,
        comprobante_id: payload.comprobante_id,
        compra_id: payload.compra_id,
        guia_remision_id: payload.guia_remision_id,
        referencia_tipo: payload.referencia_tipo,
        referencia_id: payload.referencia_id,
        descripcion: payload.descripcion,
        fecha,
    })
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_stock_status(state: State<'_, AppState>) -> Result<Vec<StockStatus>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_stock_status(db)
}

#[tauri::command]
pub fn get_inventory_movements(
    product_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<InventoryMovement>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_inventory_movements(db, product_id)
}

#[tauri::command]
pub fn get_tipos_operacion_kardex(
    state: State<'_, AppState>,
) -> Result<Vec<TipoOperacionKardex>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_tipos_operacion_kardex(db)
}

#[tauri::command]
pub fn create_inventory_movement(
    payload: CreateMovementPayload,
    state: State<'_, AppState>,
) -> Result<InventoryMovement, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_create_inventory_movement(db, payload)
}
