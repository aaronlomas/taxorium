use crate::AppState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

// ============================================================================
// TIPOS DE RETORNO
// ============================================================================

/// Resumen de ventas agrupado por período (día, semana, mes o año).
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VentasPeriodo {
    pub periodo: String,
    pub documentos: i64,
    pub gravado: f64,
    pub igv: f64,
    pub total: f64,
}

/// Producto más vendido con métricas de cantidad e ingresos.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TopProducto {
    pub producto_id: i64,
    pub nombre: String,
    pub codigo_interno: Option<String>,
    pub codigo_unidad: String,
    pub cantidad_vendida: f64,
    pub ingresos_totales: f64,
}

/// Estado de envío de comprobantes electrónicos (CPE) a la SUNAT.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EstadoCpe {
    pub id: i64,
    pub fecha_de_emision: String,
    pub numero_comprobante: String,
    pub cliente: String,
    pub total: f64,
    pub moneda: String,
    pub estado_validez: String,
    pub estado_sunat: i64,
    pub codigo_cdr: Option<String>,
    pub descripcion_cdr: Option<String>,
}

/// Fila del Registro de Ventas en formato SIRE/PLE para el contador.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RegistroVentasSire {
    pub fecha_de_emision: String,
    pub numero_comprobante: String,
    pub cliente: String,
    pub moneda: String,
    pub gravado: f64,
    pub igv: f64,
    pub total: f64,
    pub estado_validez: String,
}

/// Resumen de ventas agrupado por método de pago.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VentasMetodoPago {
    pub metodo: String,
    pub transacciones: i64,
    pub total: f64,
}

/// Registro de comprobantes anulados y sustento para auditoría SUNAT.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AnulacionCpe {
    pub id: i64,
    pub fecha_anulacion: String,
    pub numero_comprobante: String,
    pub cliente: String,
    pub total: f64,
    pub moneda: String,
    pub tipo: String,
    pub motivo: String,
    pub ticket: Option<String>,
}

/// Auditoría de consistencia de stock vs ventas (detección de stock negativo/crítico).
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuditoriaStock {
    pub producto_id: i64,
    pub nombre: String,
    pub codigo_interno: Option<String>,
    pub codigo_unidad: String,
    pub stock_actual: f64,
    pub stock_minimo: f64,
    pub cantidad_vendida: f64,
    pub estado_consistencia: String,
}

/// Análisis de rotación de existencias en kardex.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RotacionKardex {
    pub producto_id: i64,
    pub nombre: String,
    pub codigo_interno: Option<String>,
    pub codigo_unidad: String,
    pub stock_actual: f64,
    pub total_entradas: f64,
    pub total_salidas: f64,
    pub total_ajustes: f64,
}

/// Parámetro de agrupación temporal para el reporte de ventas por período.
#[derive(Debug, Deserialize)]
pub struct FiltroFechas {
    pub fecha_inicio: Option<String>,
    pub fecha_fin: Option<String>,
    /// Granularidad: "dia", "semana", "mes" (por defecto), "anio"
    pub agrupacion: Option<String>,
    /// Límite de resultados para top productos
    pub limite: Option<i64>,
}

// ============================================================================
// UTILIDADES SQL
// ============================================================================

/// Expresión SQL que normaliza una fecha mixta a `YYYY-MM-DD` para poder
/// compararla y agruparla cronológicamente.
///
/// Desde la migración 5 `comprobantes.fecha_de_emision` se guarda como
/// `YYYY-MM-DD HH:MM`, pero se siguen aceptando valores heredados
/// `DD/MM/YYYY HH:MM`. Comparar texto en ese formato con un filtro ISO no
/// funciona porque el día va primero, así que primero se lleva a ISO en la
/// consulta.
fn fecha_iso_sql(campo: &str) -> String {
    format!(
        "CASE WHEN {campo} LIKE '__/__/____%' \
         THEN substr({campo}, 7, 4) || '-' || substr({campo}, 4, 2) || '-' || substr({campo}, 1, 2) \
         ELSE substr({campo}, 1, 10) END"
    )
}

// ============================================================================
// FUNCIONES CORE
// ============================================================================

/// Ventas por período: agrupa comprobantes aceptados/registrados por la
/// granularidad solicitada. Solo cuenta comprobantes válidos (no anulados).
pub fn core_get_ventas_periodo(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<VentasPeriodo>, String> {
    let agrupacion = filtro.agrupacion.as_deref().unwrap_or("mes");

    // Formato de agrupación SQLite según granularidad
    let strftime_fmt = match agrupacion {
        "dia" => "%Y-%m-%d",
        "semana" => "%Y-W%W",
        "mes" => "%Y-%m",
        "anio" => "%Y",
        _ => "%Y-%m",
    };

    let fecha_iso = fecha_iso_sql("fecha_de_emision");
    let sql = format!(
        "SELECT
            strftime('{strftime}', {fecha}) AS periodo,
            COUNT(*) AS documentos,
            SUM(gravado) AS gravado,
            SUM(igv) AS igv,
            SUM(total) AS total
         FROM comprobantes
         WHERE estado_validez != 'anulado'
           AND (?1 IS NULL OR {fecha} >= ?1)
           AND (?2 IS NULL OR {fecha} <= ?2)
         GROUP BY periodo
         ORDER BY periodo DESC",
        strftime = strftime_fmt,
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(VentasPeriodo {
                    periodo: row.get(0)?,
                    documentos: row.get(1)?,
                    gravado: row.get(2)?,
                    igv: row.get(3)?,
                    total: row.get(4)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Top productos: cruza comprobantes_detalles con productos para obtener
/// los artículos más vendidos por cantidad e ingresos generados.
pub fn core_get_top_productos(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<TopProducto>, String> {
    let limite = filtro.limite.unwrap_or(20);
    let fecha_iso = fecha_iso_sql("c.fecha_de_emision");

    let sql = format!(
        "SELECT
            p.id,
            p.nombre,
            p.codigo_interno,
            p.codigo_unidad,
            SUM(cd.cantidad) AS cantidad_vendida,
            SUM(cd.total) AS ingresos_totales
         FROM comprobantes_detalles cd
         INNER JOIN productos p ON p.id = cd.producto_id
         INNER JOIN comprobantes c ON c.id = cd.comprobante_id
         WHERE c.estado_validez != 'anulado'
           AND (?1 IS NULL OR {fecha} >= ?1)
           AND (?2 IS NULL OR {fecha} <= ?2)
         GROUP BY p.id
         ORDER BY ingresos_totales DESC
         LIMIT ?3",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin, limite],
            |row| {
                Ok(TopProducto {
                    producto_id: row.get(0)?,
                    nombre: row.get(1)?,
                    codigo_interno: row.get(2)?,
                    codigo_unidad: row.get(3)?,
                    cantidad_vendida: row.get(4)?,
                    ingresos_totales: row.get(5)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Estado CPE: lista todos los comprobantes con su estado SUNAT para
/// detectar los pendientes, rechazados o sin enviar.
pub fn core_get_estado_cpe(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<EstadoCpe>, String> {
    let fecha_iso = fecha_iso_sql("fecha_de_emision");
    let sql = format!(
        "SELECT
            id,
            {fecha} AS fecha_de_emision,
            numero_comprobante,
            cliente,
            total,
            moneda,
            estado_validez,
            estado_sunat,
            codigo_cdr,
            descripcion_cdr
         FROM comprobantes
         WHERE (?1 IS NULL OR {fecha} >= ?1)
           AND (?2 IS NULL OR {fecha} <= ?2)
         ORDER BY {fecha} DESC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(EstadoCpe {
                    id: row.get(0)?,
                    fecha_de_emision: row.get(1)?,
                    numero_comprobante: row.get(2)?,
                    cliente: row.get(3)?,
                    total: row.get(4)?,
                    moneda: row.get(5)?,
                    estado_validez: row.get(6)?,
                    estado_sunat: row.get(7)?,
                    codigo_cdr: row.get(8)?,
                    descripcion_cdr: row.get(9)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Registro de Ventas (SIRE): estructura equivalente al libro electrónico
/// de ventas que exige la SUNAT. Útil para conciliación contable.
pub fn core_get_registro_ventas_sire(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<RegistroVentasSire>, String> {
    let fecha_iso = fecha_iso_sql("fecha_de_emision");
    let sql = format!(
        "SELECT
            {fecha} AS fecha_de_emision,
            numero_comprobante,
            cliente,
            moneda,
            gravado,
            igv,
            total,
            estado_validez
         FROM comprobantes
         WHERE estado_validez != 'anulado'
           AND (?1 IS NULL OR {fecha} >= ?1)
           AND (?2 IS NULL OR {fecha} <= ?2)
         ORDER BY {fecha} ASC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(RegistroVentasSire {
                    fecha_de_emision: row.get(0)?,
                    numero_comprobante: row.get(1)?,
                    cliente: row.get(2)?,
                    moneda: row.get(3)?,
                    gravado: row.get(4)?,
                    igv: row.get(5)?,
                    total: row.get(6)?,
                    estado_validez: row.get(7)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Ventas por método de pago: consolida lo cobrado vía pagos registrados y comprobantes al contado.
pub fn core_get_ventas_metodo_pago(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<VentasMetodoPago>, String> {
    let fecha_iso = fecha_iso_sql("c.fecha_de_emision");
    let sql = format!(
        "SELECT
            metodo,
            COUNT(*) AS transacciones,
            ROUND(SUM(monto), 2) AS total
         FROM (
            SELECT
                p.metodo_pago AS metodo,
                p.monto
            FROM pagos p
            JOIN comprobantes c ON c.id = p.comprobante_id
            WHERE c.estado_validez != 'anulado'
              AND (?1 IS NULL OR {fecha} >= ?1)
              AND (?2 IS NULL OR {fecha} <= ?2)
            UNION ALL
            SELECT
                c.forma_pago AS metodo,
                c.total AS monto
            FROM comprobantes c
            WHERE c.estado_validez != 'anulado'
              AND c.id NOT IN (SELECT comprobante_id FROM pagos)
              AND (?1 IS NULL OR {fecha} >= ?1)
              AND (?2 IS NULL OR {fecha} <= ?2)
         )
         GROUP BY metodo
         ORDER BY total DESC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(VentasMetodoPago {
                    metodo: row.get(0)?,
                    transacciones: row.get(1)?,
                    total: row.get(2)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Cuadrante de auditoría de comprobantes anulados y sustento tributario.
pub fn core_get_anulaciones_cpe(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<AnulacionCpe>, String> {
    let fecha_comprobante = fecha_iso_sql("c.fecha_de_emision");
    // La anulación puede venir de `anulaciones` (ISO) o del comprobante
    // (heredado `DD/MM/YYYY`); ambas se normalizan a ISO para filtrar,
    // ordenar y mostrar en la tabla.
    let fecha_anulacion = "COALESCE(a.fecha_anulacion, c.fecha_de_emision)";
    let fecha_anulacion_iso = fecha_iso_sql(fecha_anulacion);
    let sql = format!(
        "SELECT
            COALESCE(a.id, c.id) AS id,
            {fecha_anulacion_iso} AS fecha_anulacion,
            c.numero_comprobante,
            c.cliente,
            c.total,
            c.moneda,
            COALESCE(a.tipo, 'baja') AS tipo,
            COALESCE(a.motivo, 'Comprobante anulado') AS motivo,
            a.ticket
         FROM comprobantes c
         LEFT JOIN anulaciones a ON a.comprobante_id = c.id
         WHERE c.estado_validez = 'anulado'
           AND (?1 IS NULL OR {fecha_comprobante} >= ?1)
           AND (?2 IS NULL OR {fecha_comprobante} <= ?2)
         ORDER BY {fecha_anulacion_iso} DESC",
        fecha_comprobante = fecha_comprobante,
        fecha_anulacion_iso = fecha_anulacion_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(AnulacionCpe {
                    id: row.get(0)?,
                    fecha_anulacion: row.get(1)?,
                    numero_comprobante: row.get(2)?,
                    cliente: row.get(3)?,
                    total: row.get(4)?,
                    moneda: row.get(5)?,
                    tipo: row.get(6)?,
                    motivo: row.get(7)?,
                    ticket: row.get(8)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Consistencia de stock vs ventas: detecta existencias en estado crítico (< 0), agotado (0) o bajo.
pub fn core_get_auditoria_stock(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<AuditoriaStock>, String> {
    let fecha_iso = fecha_iso_sql("c.fecha_de_emision");
    let sql = format!(
        "SELECT
            p.id,
            p.nombre,
            p.codigo_interno,
            p.codigo_unidad,
            p.stock_actual,
            p.stock_minimo,
            COALESCE((
                SELECT SUM(cd.cantidad)
                FROM comprobantes_detalles cd
                JOIN comprobantes c ON c.id = cd.comprobante_id
                WHERE cd.producto_id = p.id
                  AND c.estado_validez != 'anulado'
                  AND (?1 IS NULL OR {fecha} >= ?1)
                  AND (?2 IS NULL OR {fecha} <= ?2)
            ), 0.0) AS cantidad_vendida,
            CASE
                WHEN p.stock_actual < 0 THEN 'critico'
                WHEN p.stock_actual = 0 THEN 'agotado'
                WHEN p.stock_actual <= p.stock_minimo THEN 'bajo'
                ELSE 'correcto'
            END AS estado_consistencia
         FROM productos p
         WHERE p.estado = 1
         ORDER BY p.stock_actual ASC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(AuditoriaStock {
                    producto_id: row.get(0)?,
                    nombre: row.get(1)?,
                    codigo_interno: row.get(2)?,
                    codigo_unidad: row.get(3)?,
                    stock_actual: row.get(4)?,
                    stock_minimo: row.get(5)?,
                    cantidad_vendida: row.get(6)?,
                    estado_consistencia: row.get(7)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Rotación de existencias en Kardex valorizado.
pub fn core_get_rotacion_kardex(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<RotacionKardex>, String> {
    let fecha_iso = fecha_iso_sql("m.fecha");
    let sql = format!(
        "SELECT
            p.id,
            p.nombre,
            p.codigo_interno,
            p.codigo_unidad,
            p.stock_actual,
            COALESCE(SUM(CASE WHEN m.tipo = 'entrada' THEN m.cantidad_base ELSE 0 END), 0.0) AS total_entradas,
            COALESCE(SUM(CASE WHEN m.tipo = 'salida' THEN ABS(m.cantidad_base) ELSE 0 END), 0.0) AS total_salidas,
            COALESCE(SUM(CASE WHEN m.tipo = 'ajuste' THEN m.cantidad_base ELSE 0 END), 0.0) AS total_ajustes
         FROM productos p
         LEFT JOIN movimientos_inventario m ON m.producto_id = p.id
            AND (?1 IS NULL OR {fecha} >= ?1)
            AND (?2 IS NULL OR {fecha} <= ?2)
         WHERE p.estado = 1
         GROUP BY p.id
         ORDER BY total_salidas DESC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(
            params![filtro.fecha_inicio, filtro.fecha_fin],
            |row| {
                Ok(RotacionKardex {
                    producto_id: row.get(0)?,
                    nombre: row.get(1)?,
                    codigo_interno: row.get(2)?,
                    codigo_unidad: row.get(3)?,
                    stock_actual: row.get(4)?,
                    total_entradas: row.get(5)?,
                    total_salidas: row.get(6)?,
                    total_ajustes: row.get(7)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

// ============================================================================
// COMANDOS TAURI
// ============================================================================

#[tauri::command]
pub fn get_ventas_periodo(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    agrupacion: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<VentasPeriodo>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion, limite: None };
    core_get_ventas_periodo(db, &filtro)
}

#[tauri::command]
pub fn get_top_productos(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    limite: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<TopProducto>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite };
    core_get_top_productos(db, &filtro)
}

#[tauri::command]
pub fn get_estado_cpe(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<EstadoCpe>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite: None };
    core_get_estado_cpe(db, &filtro)
}

#[tauri::command]
pub fn get_registro_ventas_sire(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<RegistroVentasSire>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite: None };
    core_get_registro_ventas_sire(db, &filtro)
}

#[tauri::command]
pub fn get_ventas_metodo_pago(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<VentasMetodoPago>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite: None };
    core_get_ventas_metodo_pago(db, &filtro)
}

#[tauri::command]
pub fn get_anulaciones_cpe(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<AnulacionCpe>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite: None };
    core_get_anulaciones_cpe(db, &filtro)
}

#[tauri::command]
pub fn get_auditoria_stock(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<AuditoriaStock>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite: None };
    core_get_auditoria_stock(db, &filtro)
}

#[tauri::command]
pub fn get_rotacion_kardex(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<RotacionKardex>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Base de datos no inicializada.")?;
    let filtro = FiltroFechas { fecha_inicio, fecha_fin, agrupacion: None, limite: None };
    core_get_rotacion_kardex(db, &filtro)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db_con_comprobantes() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE comprobantes (
                id INTEGER PRIMARY KEY,
                fecha_de_emision TEXT NOT NULL,
                estado_validez TEXT NOT NULL DEFAULT 'registrado',
                gravado REAL NOT NULL,
                igv REAL NOT NULL,
                total REAL NOT NULL
            );
            INSERT INTO comprobantes (fecha_de_emision, estado_validez, gravado, igv, total) VALUES
                ('03/11/2026 14:30', 'registrado', 100, 18, 118),
                ('01/11/2026 00:00', 'registrado', 50, 9, 59),
                ('31/10/2026 23:59', 'registrado', 20, 3.6, 23.6),
                ('03/11/2026 09:00', 'anulado', 999, 0, 999);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn ventas_periodo_incluye_ventas_de_hoy_con_fecha_dd_mm_yyyy() {
        let conn = db_con_comprobantes();
        let filtro = FiltroFechas {
            fecha_inicio: Some("2026-11-01".into()),
            fecha_fin: Some("2026-11-03".into()),
            agrupacion: Some("dia".into()),
            limite: None,
        };

        let filas = core_get_ventas_periodo(&conn, &filtro).unwrap();

        assert_eq!(filas.len(), 2);
        assert_eq!(filas[0].periodo, "2026-11-03");
        assert_eq!(filas[0].documentos, 1);
        assert_eq!(filas[0].total, 118.0);
        assert_eq!(filas[1].periodo, "2026-11-01");
    }
}
