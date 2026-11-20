use crate::AppState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Borrador {
    pub id: i64,
    pub codigo_sede: String,
    pub numero: String,
    pub tipo: String, // 'cotizacion', 'proforma', 'pedido', 'preventa', 'borrador'
    pub cliente_id: Option<i64>,
    pub cliente_tipo_doc: Option<String>,
    pub cliente_num_doc: Option<String>,
    pub cliente_nombre: String,
    pub cliente_direccion: Option<String>,
    pub moneda: String,
    pub tipo_cambio: Option<f64>,
    pub forma_pago: String,
    pub fecha_emision: String,
    pub fecha_vencimiento: Option<String>,
    pub gravado: f64,
    pub exonerado: f64,
    pub inafecto: f64,
    pub igv: f64,
    pub total: f64,
    pub estado: String, // 'pendiente', 'aprobado', 'rechazado', 'convertido', 'anulado'
    pub comprobante_id: Option<i64>,
    pub observaciones: Option<String>,
    pub origen_plugin: String,
    pub metadata_json: Option<String>,
    pub vendedor_id: Option<i64>,
    pub creado_en: String,
    pub actualizado_en: String,
    pub detalles: Option<Vec<BorradorDetalle>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BorradorDetalle {
    pub id: i64,
    pub borrador_id: i64,
    pub producto_id: Option<i64>,
    pub descripcion: String,
    pub codigo_unidad: String,
    pub cantidad: f64,
    pub precio_unitario: f64,
    pub afectacion_venta: String,
    pub igv: f64,
    pub total: f64,
    pub notas: Option<String>,
    pub metadata_json: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CreateBorradorDetallePayload {
    pub producto_id: Option<i64>,
    pub descripcion: String,
    #[serde(default = "default_unidad")]
    pub codigo_unidad: String,
    pub cantidad: f64,
    pub precio_unitario: f64,
    #[serde(default = "default_afectacion")]
    pub afectacion_venta: String,
    pub total: Option<f64>,
    pub notas: Option<String>,
    pub metadata_json: Option<String>,
}

fn default_unidad() -> String {
    "NIU".to_string()
}

fn default_afectacion() -> String {
    "10".to_string()
}

fn default_moneda() -> String {
    "PEN".to_string()
}

fn default_forma_pago() -> String {
    "Contado".to_string()
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CreateBorradorPayload {
    pub codigo_sede: Option<String>,
    pub numero: Option<String>,
    pub tipo: String, // 'cotizacion', 'proforma', 'pedido', 'preventa', 'borrador'
    pub cliente_id: Option<i64>,
    pub cliente_tipo_doc: Option<String>,
    pub cliente_num_doc: Option<String>,
    pub cliente_nombre: Option<String>,
    pub cliente_direccion: Option<String>,
    #[serde(default = "default_moneda")]
    pub moneda: String,
    pub tipo_cambio: Option<f64>,
    #[serde(default = "default_forma_pago")]
    pub forma_pago: String,
    pub fecha_emision: Option<String>,
    pub fecha_vencimiento: Option<String>,
    pub observaciones: Option<String>,
    pub origen_plugin: Option<String>,
    pub metadata_json: Option<String>,
    pub vendedor_id: Option<i64>,
    pub items: Vec<CreateBorradorDetallePayload>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct UpdateBorradorPayload {
    pub tipo: Option<String>,
    pub cliente_id: Option<i64>,
    pub cliente_tipo_doc: Option<String>,
    pub cliente_num_doc: Option<String>,
    pub cliente_nombre: Option<String>,
    pub cliente_direccion: Option<String>,
    pub moneda: Option<String>,
    pub tipo_cambio: Option<f64>,
    pub forma_pago: Option<String>,
    pub fecha_vencimiento: Option<String>,
    pub estado: Option<String>,
    pub observaciones: Option<String>,
    pub metadata_json: Option<String>,
    pub items: Option<Vec<CreateBorradorDetallePayload>>,
}

fn generar_siguiente_numero(db: &Connection, tipo: &str) -> Result<String, String> {
    let prefijo = match tipo {
        "cotizacion" => "COT",
        "proforma" => "PROF",
        "pedido" => "PED",
        "preventa" => "PREV",
        _ => "BORR",
    };

    let patron = format!("{prefijo}-%");
    let count: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM borradores WHERE numero LIKE ?1",
            params![patron],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    Ok(format!("{prefijo}-{:06}", count + 1))
}

pub fn core_get_borradores(
    db: &Connection,
    tipo: Option<String>,
    estado: Option<String>,
) -> Result<Vec<Borrador>, String> {
    let mut query = "SELECT id, codigo_sede, numero, tipo, cliente_id, cliente_tipo_doc, cliente_num_doc,
                            cliente_nombre, cliente_direccion, moneda, tipo_cambio, forma_pago,
                            fecha_emision, fecha_vencimiento, gravado, exonerado, inafecto, igv,
                            total, estado, comprobante_id, observaciones, origen_plugin, metadata_json,
                            vendedor_id, creado_en, actualizado_en
                     FROM borradores
                     WHERE 1=1".to_string();

    let mut params_vec: Vec<rusqlite::types::Value> = Vec::new();

    if let Some(t) = tipo {
        if !t.trim().is_empty() {
            query.push_str(" AND tipo = ?");
            params_vec.push(t.into());
        }
    }

    if let Some(e) = estado {
        if !e.trim().is_empty() {
            query.push_str(" AND estado = ?");
            params_vec.push(e.into());
        }
    }

    query.push_str(" ORDER BY id DESC LIMIT 500");

    let mut stmt = db.prepare(&query).map_err(|e| e.to_string())?;
    let params_slice: Vec<&dyn rusqlite::types::ToSql> = params_vec
        .iter()
        .map(|v| v as &dyn rusqlite::types::ToSql)
        .collect();

    let rows = stmt
        .query_map(params_slice.as_slice(), |row| {
            Ok(Borrador {
                id: row.get(0)?,
                codigo_sede: row.get(1)?,
                numero: row.get(2)?,
                tipo: row.get(3)?,
                cliente_id: row.get(4)?,
                cliente_tipo_doc: row.get(5)?,
                cliente_num_doc: row.get(6)?,
                cliente_nombre: row.get(7)?,
                cliente_direccion: row.get(8)?,
                moneda: row.get(9)?,
                tipo_cambio: row.get(10)?,
                forma_pago: row.get(11)?,
                fecha_emision: row.get(12)?,
                fecha_vencimiento: row.get(13)?,
                gravado: row.get(14)?,
                exonerado: row.get(15)?,
                inafecto: row.get(16)?,
                igv: row.get(17)?,
                total: row.get(18)?,
                estado: row.get(19)?,
                comprobante_id: row.get(20)?,
                observaciones: row.get(21)?,
                origen_plugin: row.get(22)?,
                metadata_json: row.get(23)?,
                vendedor_id: row.get(24)?,
                creado_en: row.get(25)?,
                actualizado_en: row.get(26)?,
                detalles: None,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    Ok(rows)
}

pub fn core_get_borrador_by_id(db: &Connection, id: i64) -> Result<Borrador, String> {
    let mut borrador = db
        .query_row(
            "SELECT id, codigo_sede, numero, tipo, cliente_id, cliente_tipo_doc, cliente_num_doc,
                    cliente_nombre, cliente_direccion, moneda, tipo_cambio, forma_pago,
                    fecha_emision, fecha_vencimiento, gravado, exonerado, inafecto, igv,
                    total, estado, comprobante_id, observaciones, origen_plugin, metadata_json,
                    vendedor_id, creado_en, actualizado_en
             FROM borradores
             WHERE id = ?1",
            params![id],
            |row| {
                Ok(Borrador {
                    id: row.get(0)?,
                    codigo_sede: row.get(1)?,
                    numero: row.get(2)?,
                    tipo: row.get(3)?,
                    cliente_id: row.get(4)?,
                    cliente_tipo_doc: row.get(5)?,
                    cliente_num_doc: row.get(6)?,
                    cliente_nombre: row.get(7)?,
                    cliente_direccion: row.get(8)?,
                    moneda: row.get(9)?,
                    tipo_cambio: row.get(10)?,
                    forma_pago: row.get(11)?,
                    fecha_emision: row.get(12)?,
                    fecha_vencimiento: row.get(13)?,
                    gravado: row.get(14)?,
                    exonerado: row.get(15)?,
                    inafecto: row.get(16)?,
                    igv: row.get(17)?,
                    total: row.get(18)?,
                    estado: row.get(19)?,
                    comprobante_id: row.get(20)?,
                    observaciones: row.get(21)?,
                    origen_plugin: row.get(22)?,
                    metadata_json: row.get(23)?,
                    vendedor_id: row.get(24)?,
                    creado_en: row.get(25)?,
                    actualizado_en: row.get(26)?,
                    detalles: None,
                })
            },
        )
        .map_err(|e| format!("Borrador no encontrado: {e}"))?;

    let mut stmt = db
        .prepare(
            "SELECT id, borrador_id, producto_id, descripcion, codigo_unidad,
                    cantidad, precio_unitario, afectacion_venta, igv, total, notas, metadata_json
             FROM borrador_detalles
             WHERE borrador_id = ?1
             ORDER BY id",
        )
        .map_err(|e| e.to_string())?;

    let detalles = stmt
        .query_map(params![id], |row| {
            Ok(BorradorDetalle {
                id: row.get(0)?,
                borrador_id: row.get(1)?,
                producto_id: row.get(2)?,
                descripcion: row.get(3)?,
                codigo_unidad: row.get(4)?,
                cantidad: row.get(5)?,
                precio_unitario: row.get(6)?,
                afectacion_venta: row.get(7)?,
                igv: row.get(8)?,
                total: row.get(9)?,
                notas: row.get(10)?,
                metadata_json: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect::<Vec<_>>();

    borrador.detalles = Some(detalles);
    Ok(borrador)
}

pub fn core_create_borrador(
    db: &mut Connection,
    payload: CreateBorradorPayload,
) -> Result<Borrador, String> {
    if payload.items.is_empty() {
        return Err("No se puede crear un borrador sin ítems.".to_string());
    }

    let numero = match payload.numero {
        Some(num) if !num.trim().is_empty() => num,
        _ => generar_siguiente_numero(db, &payload.tipo)?,
    };

    let codigo_sede = payload.codigo_sede.unwrap_or_else(|| "0000".to_string());
    let cliente_nombre = payload
        .cliente_nombre
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "CLIENTES VARIOS".to_string());
    let origen_plugin = payload
        .origen_plugin
        .unwrap_or_else(|| "taxor".to_string());

    // Calcular totales
    let mut gravado = 0.0;
    let mut exonerado = 0.0;
    let mut inafecto = 0.0;
    let mut igv_total = 0.0;
    let mut total_general = 0.0;

    let items_procesados: Vec<(CreateBorradorDetallePayload, f64, f64)> = payload
        .items
        .into_iter()
        .map(|item| {
            let linea_total = item
                .total
                .unwrap_or(item.cantidad * item.precio_unitario);
            let igv_linea = if item.afectacion_venta == "10" {
                let base = linea_total / 1.18;
                let igv = linea_total - base;
                gravado += base;
                igv_total += igv;
                igv
            } else if item.afectacion_venta == "20" {
                exonerado += linea_total;
                0.0
            } else {
                inafecto += linea_total;
                0.0
            };
            total_general += linea_total;
            (item, linea_total, igv_linea)
        })
        .collect();

    let tx = db.transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO borradores (
            codigo_sede, numero, tipo, cliente_id, cliente_tipo_doc, cliente_num_doc,
            cliente_nombre, cliente_direccion, moneda, tipo_cambio, forma_pago,
            fecha_emision, fecha_vencimiento, gravado, exonerado, inafecto, igv,
            total, estado, observaciones, origen_plugin, metadata_json, vendedor_id
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11,
                  COALESCE(?12, datetime('now', 'localtime')), ?13, ?14, ?15, ?16, ?17,
                  ?18, 'pendiente', ?19, ?20, ?21, ?22)",
        params![
            codigo_sede,
            numero,
            payload.tipo,
            payload.cliente_id,
            payload.cliente_tipo_doc,
            payload.cliente_num_doc,
            cliente_nombre,
            payload.cliente_direccion,
            payload.moneda,
            payload.tipo_cambio.unwrap_or(1.0),
            payload.forma_pago,
            payload.fecha_emision,
            payload.fecha_vencimiento,
            gravado,
            exonerado,
            inafecto,
            igv_total,
            total_general,
            payload.observaciones,
            origen_plugin,
            payload.metadata_json,
            payload.vendedor_id,
        ],
    )
    .map_err(|e| format!("Error insertando borrador: {e}"))?;

    let borrador_id = tx.last_insert_rowid();

    for (item, linea_total, igv_linea) in &items_procesados {
        tx.execute(
            "INSERT INTO borrador_detalles (
                borrador_id, producto_id, descripcion, codigo_unidad,
                cantidad, precio_unitario, afectacion_venta, igv, total, notas, metadata_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                borrador_id,
                item.producto_id,
                item.descripcion,
                item.codigo_unidad,
                item.cantidad,
                item.precio_unitario,
                item.afectacion_venta,
                igv_linea,
                linea_total,
                item.notas,
                item.metadata_json,
            ],
        )
        .map_err(|e| format!("Error insertando detalle de borrador: {e}"))?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    core_get_borrador_by_id(db, borrador_id)
}

pub fn core_update_borrador(
    db: &mut Connection,
    id: i64,
    payload: UpdateBorradorPayload,
) -> Result<Borrador, String> {
    let tx = db.transaction().map_err(|e| e.to_string())?;

    if let Some(ref estado) = payload.estado {
        tx.execute(
            "UPDATE borradores SET estado = ?1, actualizado_en = datetime('now', 'localtime') WHERE id = ?2",
            params![estado, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if let Some(ref obs) = payload.observaciones {
        tx.execute(
            "UPDATE borradores SET observaciones = ?1, actualizado_en = datetime('now', 'localtime') WHERE id = ?2",
            params![obs, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if let Some(ref fv) = payload.fecha_vencimiento {
        tx.execute(
            "UPDATE borradores SET fecha_vencimiento = ?1, actualizado_en = datetime('now', 'localtime') WHERE id = ?2",
            params![fv, id],
        )
        .map_err(|e| e.to_string())?;
    }

    if let Some(ref items) = payload.items {
        if !items.is_empty() {
            tx.execute(
                "DELETE FROM borrador_detalles WHERE borrador_id = ?1",
                params![id],
            )
            .map_err(|e| e.to_string())?;

            let mut gravado = 0.0;
            let mut exonerado = 0.0;
            let mut inafecto = 0.0;
            let mut igv_total = 0.0;
            let mut total_general = 0.0;

            for item in items {
                let linea_total = item
                    .total
                    .unwrap_or(item.cantidad * item.precio_unitario);
                let igv_linea = if item.afectacion_venta == "10" {
                    let base = linea_total / 1.18;
                    let igv = linea_total - base;
                    gravado += base;
                    igv_total += igv;
                    igv
                } else if item.afectacion_venta == "20" {
                    exonerado += linea_total;
                    0.0
                } else {
                    inafecto += linea_total;
                    0.0
                };
                total_general += linea_total;

                tx.execute(
                    "INSERT INTO borrador_detalles (
                        borrador_id, producto_id, descripcion, codigo_unidad,
                        cantidad, precio_unitario, afectacion_venta, igv, total, notas, metadata_json
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        id,
                        item.producto_id,
                        item.descripcion,
                        item.codigo_unidad,
                        item.cantidad,
                        item.precio_unitario,
                        item.afectacion_venta,
                        igv_linea,
                        linea_total,
                        item.notas,
                        item.metadata_json,
                    ],
                )
                .map_err(|e| format!("Error actualizando detalle de borrador: {e}"))?;
            }

            tx.execute(
                "UPDATE borradores SET gravado = ?1, exonerado = ?2, inafecto = ?3, igv = ?4, total = ?5,
                        actualizado_en = datetime('now', 'localtime') WHERE id = ?6",
                params![gravado, exonerado, inafecto, igv_total, total_general, id],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    core_get_borrador_by_id(db, id)
}

pub fn core_delete_borrador(db: &mut Connection, id: i64) -> Result<(), String> {
    let tx = db.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM borrador_detalles WHERE borrador_id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM borradores WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn core_convertir_borrador_a_comprobante(
    db: &mut Connection,
    borrador_id: i64,
    comprobante_id: i64,
) -> Result<(), String> {
    db.execute(
        "UPDATE borradores SET estado = 'convertido', comprobante_id = ?1,
                actualizado_en = datetime('now', 'localtime') WHERE id = ?2",
        params![comprobante_id, borrador_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ============================================================================
// TAURI COMMANDS
// ============================================================================

#[tauri::command]
pub fn get_borradores(
    tipo: Option<String>,
    estado: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Borrador>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_borradores(db, tipo, estado)
}

#[tauri::command]
pub fn get_borrador(id: i64, state: State<'_, AppState>) -> Result<Borrador, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_borrador_by_id(db, id)
}

#[tauri::command]
pub fn create_borrador(
    payload: CreateBorradorPayload,
    state: State<'_, AppState>,
) -> Result<Borrador, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_create_borrador(db, payload)
}

#[tauri::command]
pub fn update_borrador(
    id: i64,
    payload: UpdateBorradorPayload,
    state: State<'_, AppState>,
) -> Result<Borrador, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_update_borrador(db, id, payload)
}

#[tauri::command]
pub fn delete_borrador(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_delete_borrador(db, id)
}

#[tauri::command]
pub fn convertir_borrador_a_comprobante(
    borrador_id: i64,
    comprobante_id: i64,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_convertir_borrador_a_comprobante(db, borrador_id, comprobante_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS monedas (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo TEXT NOT NULL UNIQUE,
                descripcion TEXT NOT NULL,
                simbolo TEXT NOT NULL,
                activo BOOLEAN NOT NULL DEFAULT 1
            );
            INSERT INTO monedas (codigo, descripcion, simbolo) VALUES ('PEN', 'Soles', 'S/');

            CREATE TABLE IF NOT EXISTS sedes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo TEXT NOT NULL UNIQUE,
                label TEXT NOT NULL,
                activo BOOLEAN NOT NULL DEFAULT 1
            );
            INSERT INTO sedes (codigo, label) VALUES ('0000', 'Principal');

            CREATE TABLE IF NOT EXISTS unidades (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo TEXT NOT NULL UNIQUE,
                descripcion TEXT NOT NULL,
                simbolo TEXT
            );
            INSERT INTO unidades (codigo, descripcion) VALUES ('NIU', 'Unidad');

            CREATE TABLE IF NOT EXISTS afectaciones_venta (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo TEXT NOT NULL UNIQUE,
                descripcion TEXT NOT NULL
            );
            INSERT INTO afectaciones_venta (codigo, descripcion) VALUES ('10', 'Gravado'), ('20', 'Exonerado');

            CREATE TABLE IF NOT EXISTS comprobantes (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                numero_comprobante TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS borradores (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                codigo_sede TEXT NOT NULL DEFAULT '0000',
                numero TEXT NOT NULL UNIQUE,
                tipo TEXT NOT NULL DEFAULT 'cotizacion' CHECK (tipo IN ('cotizacion', 'proforma', 'pedido', 'preventa', 'borrador')),
                cliente_id INTEGER,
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
                vendedor_id INTEGER,
                creado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                actualizado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                FOREIGN KEY(codigo_sede) REFERENCES sedes(codigo)
            );

            CREATE TABLE IF NOT EXISTS borrador_detalles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                borrador_id INTEGER NOT NULL REFERENCES borradores(id) ON DELETE CASCADE,
                producto_id INTEGER,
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
            "#,
        )
        .unwrap();
        db
    }

    #[test]
    fn test_crear_y_obtener_borrador() {
        let mut db = create_test_db();

        let payload = CreateBorradorPayload {
            codigo_sede: None,
            numero: None,
            tipo: "cotizacion".to_string(),
            cliente_id: None,
            cliente_tipo_doc: Some("1".to_string()),
            cliente_num_doc: Some("12345678".to_string()),
            cliente_nombre: Some("Acme Corp".to_string()),
            cliente_direccion: None,
            moneda: "PEN".to_string(),
            tipo_cambio: None,
            forma_pago: "Contado".to_string(),
            fecha_emision: None,
            fecha_vencimiento: None,
            observaciones: Some("Cotización válida por 15 días".to_string()),
            origen_plugin: Some("taxor".to_string()),
            metadata_json: None,
            vendedor_id: None,
            items: vec![
                CreateBorradorDetallePayload {
                    producto_id: None,
                    descripcion: "Producto A".to_string(),
                    codigo_unidad: "NIU".to_string(),
                    cantidad: 2.0,
                    precio_unitario: 59.0, // 2 * 59 = 118 (100 base + 18 IGV)
                    afectacion_venta: "10".to_string(),
                    total: None,
                    notas: None,
                    metadata_json: None,
                },
                CreateBorradorDetallePayload {
                    producto_id: None,
                    descripcion: "Producto B (Exonerado)".to_string(),
                    codigo_unidad: "NIU".to_string(),
                    cantidad: 1.0,
                    precio_unitario: 50.0,
                    afectacion_venta: "20".to_string(),
                    total: None,
                    notas: None,
                    metadata_json: None,
                },
            ],
        };

        let borrador = core_create_borrador(&mut db, payload).unwrap();
        assert_eq!(borrador.numero, "COT-000001");
        assert_eq!(borrador.tipo, "cotizacion");
        assert_eq!(borrador.estado, "pendiente");
        assert_eq!(borrador.total, 168.0);
        assert!((borrador.gravado - 100.0).abs() < 0.01);
        assert!((borrador.igv - 18.0).abs() < 0.01);
        assert_eq!(borrador.exonerado, 50.0);

        let detalles = borrador.detalles.unwrap();
        assert_eq!(detalles.len(), 2);
        assert_eq!(detalles[0].descripcion, "Producto A");
        assert_eq!(detalles[0].total, 118.0);

        // Consultar lista
        let lista = core_get_borradores(&db, Some("cotizacion".to_string()), None).unwrap();
        assert_eq!(lista.len(), 1);
    }

    #[test]
    fn test_actualizar_borrador() {
        let mut db = create_test_db();

        let payload = CreateBorradorPayload {
            codigo_sede: None,
            numero: None,
            tipo: "proforma".to_string(),
            cliente_id: None,
            cliente_tipo_doc: None,
            cliente_num_doc: None,
            cliente_nombre: Some("Cliente Test".to_string()),
            cliente_direccion: None,
            moneda: "PEN".to_string(),
            tipo_cambio: None,
            forma_pago: "Contado".to_string(),
            fecha_emision: None,
            fecha_vencimiento: None,
            observaciones: None,
            origen_plugin: None,
            metadata_json: None,
            vendedor_id: None,
            items: vec![CreateBorradorDetallePayload {
                producto_id: None,
                descripcion: "Item 1".to_string(),
                codigo_unidad: "NIU".to_string(),
                cantidad: 1.0,
                precio_unitario: 10.0,
                afectacion_venta: "10".to_string(),
                total: None,
                notas: None,
                metadata_json: None,
            }],
        };

        let creado = core_create_borrador(&mut db, payload).unwrap();
        assert_eq!(creado.numero, "PROF-000001");

        let update_payload = UpdateBorradorPayload {
            tipo: None,
            cliente_id: None,
            cliente_tipo_doc: None,
            cliente_num_doc: None,
            cliente_nombre: None,
            cliente_direccion: None,
            moneda: None,
            tipo_cambio: None,
            forma_pago: None,
            fecha_vencimiento: None,
            estado: Some("aprobado".to_string()),
            observaciones: Some("Aprobado por gerencia".to_string()),
            metadata_json: None,
            items: None,
        };

        let actualizado = core_update_borrador(&mut db, creado.id, update_payload).unwrap();
        assert_eq!(actualizado.estado, "aprobado");
        assert_eq!(actualizado.observaciones.as_deref(), Some("Aprobado por gerencia"));
    }

    #[test]
    fn test_eliminar_borrador_y_cascada() {
        let mut db = create_test_db();

        let payload = CreateBorradorPayload {
            codigo_sede: None,
            numero: None,
            tipo: "pedido".to_string(),
            cliente_id: None,
            cliente_tipo_doc: None,
            cliente_num_doc: None,
            cliente_nombre: None,
            cliente_direccion: None,
            moneda: "PEN".to_string(),
            tipo_cambio: None,
            forma_pago: "Contado".to_string(),
            fecha_emision: None,
            fecha_vencimiento: None,
            observaciones: None,
            origen_plugin: None,
            metadata_json: None,
            vendedor_id: None,
            items: vec![CreateBorradorDetallePayload {
                producto_id: None,
                descripcion: "Item Borrar".to_string(),
                codigo_unidad: "NIU".to_string(),
                cantidad: 1.0,
                precio_unitario: 25.0,
                afectacion_venta: "10".to_string(),
                total: None,
                notas: None,
                metadata_json: None,
            }],
        };

        let creado = core_create_borrador(&mut db, payload).unwrap();
        core_delete_borrador(&mut db, creado.id).unwrap();

        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM borradores WHERE id = ?1", params![creado.id], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);

        let count_det: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM borrador_detalles WHERE borrador_id = ?1",
                params![creado.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count_det, 0);
    }

    #[test]
    fn test_convertir_borrador_a_comprobante() {
        let mut db = create_test_db();
        db.execute(
            "INSERT INTO comprobantes (id, numero_comprobante) VALUES (999, 'B001-00000001')",
            [],
        )
        .unwrap();

        let payload = CreateBorradorPayload {
            codigo_sede: None,
            numero: None,
            tipo: "cotizacion".to_string(),
            cliente_id: None,
            cliente_tipo_doc: None,
            cliente_num_doc: None,
            cliente_nombre: None,
            cliente_direccion: None,
            moneda: "PEN".to_string(),
            tipo_cambio: None,
            forma_pago: "Contado".to_string(),
            fecha_emision: None,
            fecha_vencimiento: None,
            observaciones: None,
            origen_plugin: None,
            metadata_json: None,
            vendedor_id: None,
            items: vec![CreateBorradorDetallePayload {
                producto_id: None,
                descripcion: "Item A Convertir".to_string(),
                codigo_unidad: "NIU".to_string(),
                cantidad: 1.0,
                precio_unitario: 100.0,
                afectacion_venta: "10".to_string(),
                total: None,
                notas: None,
                metadata_json: None,
            }],
        };

        let creado = core_create_borrador(&mut db, payload).unwrap();
        core_convertir_borrador_a_comprobante(&mut db, creado.id, 999).unwrap();

        let borrador = core_get_borrador_by_id(&db, creado.id).unwrap();
        assert_eq!(borrador.estado, "convertido");
        assert_eq!(borrador.comprobante_id, Some(999));
    }
}

