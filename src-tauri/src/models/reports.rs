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
    /// 'registrado' | 'rechazado' | 'aceptado' | 'anulado' (observado conserva 'aceptado')
    pub estado_validez: String,
    /// 0=Pendiente, 1=En proceso, 2=Aceptado, 3=Rechazado, 4=Anulado, 5=Observado
    pub estado_sunat: i64,
    pub codigo_cdr: Option<String>,
    pub descripcion_cdr: Option<String>,
    /// Tipo de documento según la serie (`01`, `03`, `07`, `08`, `NV`, ...).
    pub tipo_documento: String,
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
/// granularidad solicitada. Solo cuenta comprobantes válidos (no anulados) y
/// excluye notas de crédito/débito (07/08), que ajustan ventas pero no son
/// ventas por sí mismas.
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

    let fecha_iso = fecha_iso_sql("c.fecha_de_emision");
    let sql = format!(
        "SELECT
            strftime('{strftime}', {fecha}) AS periodo,
            COUNT(*) AS documentos,
            SUM(c.gravado) AS gravado,
            SUM(c.igv) AS igv,
            SUM(c.total) AS total
         FROM comprobantes c
         LEFT JOIN series s ON s.codigo = substr(c.numero_comprobante, 1, 4)
         WHERE c.estado_validez != 'anulado'
           AND COALESCE(s.tipo_documento, '') NOT IN ('07', '08')
           AND (?1 IS NULL OR {fecha} >= ?1)
           AND (?2 IS NULL OR {fecha} <= ?2)
         GROUP BY periodo
         ORDER BY periodo DESC",
        strftime = strftime_fmt,
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
            Ok(VentasPeriodo {
                periodo: row.get(0)?,
                documentos: row.get(1)?,
                gravado: row.get(2)?,
                igv: row.get(3)?,
                total: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Top productos: cruza comprobantes_detalles con productos para obtener
/// los artículos más vendidos por cantidad e ingresos generados. Excluye los
/// comprobantes anulados y las notas de crédito/débito.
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
         LEFT JOIN series s ON s.codigo = substr(c.numero_comprobante, 1, 4)
         WHERE c.estado_validez != 'anulado'
           AND COALESCE(s.tipo_documento, '') NOT IN ('07', '08')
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
/// detectar los pendientes, rechazados o sin enviar. Incluye el tipo de
/// documento para que las vistas puedan separar notas de crédito/débito.
pub fn core_get_estado_cpe(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<EstadoCpe>, String> {
    let fecha_iso = fecha_iso_sql("c.fecha_de_emision");
    let sql = format!(
        "SELECT
            c.id,
            {fecha} AS fecha_de_emision,
            c.numero_comprobante,
            c.cliente,
            c.total,
            c.moneda,
            c.estado_validez,
            c.estado_sunat,
            c.codigo_cdr,
            c.descripcion_cdr,
            COALESCE(s.tipo_documento, '') AS tipo_documento
         FROM comprobantes c
         LEFT JOIN series s ON s.codigo = substr(c.numero_comprobante, 1, 4)
         WHERE (?1 IS NULL OR {fecha} >= ?1)
           AND (?2 IS NULL OR {fecha} <= ?2)
         ORDER BY {fecha} DESC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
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
                tipo_documento: row.get(10)?,
            })
        })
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
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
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
        })
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

/// Ventas por método de pago: consolida lo realmente cobrado.
///
/// Los pagos registrados (`pagos`) son la fuente principal. Si un comprobante
/// no tiene pagos pero su venta quedó vinculada a una caja, se usa el
/// movimiento de caja (`cajas_movimientos`, ingreso por venta) como método.
/// Un comprobante al contado sin ninguna de esas fuentes cae en
/// "Sin método registrado"; una venta al crédito sin pagos no se cuenta.
///
/// `forma_pago` (Contado/Crédito) es una condición de pago, no un método, por
/// lo que nunca se usa como método. También se excluyen las notas de
/// crédito/débito (07/08), que no representan cobros.
pub fn core_get_ventas_metodo_pago(
    db: &Connection,
    filtro: &FiltroFechas,
) -> Result<Vec<VentasMetodoPago>, String> {
    let fecha_iso = fecha_iso_sql("c.fecha_de_emision");
    let sql = format!(
        "WITH ventas AS (
            SELECT c.id, c.forma_pago, c.total
            FROM comprobantes c
            LEFT JOIN series s ON s.codigo = substr(c.numero_comprobante, 1, 4)
            WHERE c.estado_validez != 'anulado'
              AND COALESCE(s.tipo_documento, '') NOT IN ('07', '08')
              AND (?1 IS NULL OR {fecha} >= ?1)
              AND (?2 IS NULL OR {fecha} <= ?2)
         )
         SELECT
            metodo,
            COUNT(*) AS transacciones,
            ROUND(SUM(monto), 2) AS total
         FROM (
            SELECT p.metodo_pago AS metodo, p.monto AS monto
            FROM pagos p
            INNER JOIN ventas v ON v.id = p.comprobante_id
            UNION ALL
            SELECT cm.metodo_pago AS metodo, cm.monto AS monto
            FROM cajas_movimientos cm
            INNER JOIN ventas v ON v.id = cm.comprobante_id
            WHERE cm.tipo = 'ingreso'
              AND cm.origen = 'venta'
              AND NOT EXISTS (
                  SELECT 1 FROM pagos p WHERE p.comprobante_id = v.id
              )
            UNION ALL
            SELECT 'Sin método registrado' AS metodo, v.total AS monto
            FROM ventas v
            WHERE v.forma_pago <> 'Credito'
              AND NOT EXISTS (
                  SELECT 1 FROM pagos p WHERE p.comprobante_id = v.id
              )
              AND NOT EXISTS (
                  SELECT 1 FROM cajas_movimientos cm
                  WHERE cm.comprobante_id = v.id
                    AND cm.tipo = 'ingreso'
                    AND cm.origen = 'venta'
              )
         )
         GROUP BY metodo
         ORDER BY total DESC",
        fecha = fecha_iso
    );

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
            Ok(VentasMetodoPago {
                metodo: row.get(0)?,
                transacciones: row.get(1)?,
                total: row.get(2)?,
            })
        })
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
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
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
        })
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
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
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
        })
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
        .query_map(params![filtro.fecha_inicio, filtro.fecha_fin], |row| {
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
        })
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion,
        limite: None,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite: None,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite: None,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite: None,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite: None,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite: None,
    };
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
    let filtro = FiltroFechas {
        fecha_inicio,
        fecha_fin,
        agrupacion: None,
        limite: None,
    };
    core_get_rotacion_kardex(db, &filtro)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db_con_comprobantes() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE series (
                codigo TEXT PRIMARY KEY,
                tipo_documento TEXT NOT NULL
            );
            INSERT INTO series (codigo, tipo_documento) VALUES
                ('F001', '01'),
                ('B001', '03'),
                ('FC01', '07'),
                ('BC01', '07');
            CREATE TABLE comprobantes (
                id INTEGER PRIMARY KEY,
                fecha_de_emision TEXT NOT NULL,
                numero_comprobante TEXT NOT NULL,
                estado_validez TEXT NOT NULL DEFAULT 'registrado',
                gravado REAL NOT NULL,
                igv REAL NOT NULL,
                total REAL NOT NULL
            );
            INSERT INTO comprobantes (fecha_de_emision, numero_comprobante, estado_validez, gravado, igv, total) VALUES
                ('03/11/2026 14:30', 'F001-00000001', 'registrado', 100, 18, 118),
                ('01/11/2026 00:00', 'B001-00000001', 'registrado', 50, 9, 59),
                ('31/10/2026 23:59', 'F001-00000002', 'registrado', 20, 3.6, 23.6),
                ('02/11/2026 10:00', 'FC01-00000001', 'aceptado', 50, 9, 59),
                ('03/11/2026 09:00', 'F001-00000003', 'anulado', 999, 0, 999);",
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

    #[test]
    fn ventas_periodo_excluye_notas_de_credito() {
        let conn = db_con_comprobantes();
        let filtro = FiltroFechas {
            fecha_inicio: Some("2026-11-02".into()),
            fecha_fin: Some("2026-11-02".into()),
            agrupacion: Some("dia".into()),
            limite: None,
        };

        let filas = core_get_ventas_periodo(&conn, &filtro).unwrap();

        assert!(filas.is_empty(), "la nota de crédito 07 no es una venta");
    }

    fn db_con_ventas_y_pagos() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE series (
                codigo TEXT PRIMARY KEY,
                tipo_documento TEXT NOT NULL
            );
            INSERT INTO series (codigo, tipo_documento) VALUES
                ('F001', '01'),
                ('FC01', '07');
            CREATE TABLE comprobantes (
                id INTEGER PRIMARY KEY,
                fecha_de_emision TEXT NOT NULL,
                numero_comprobante TEXT NOT NULL,
                cliente TEXT NOT NULL DEFAULT 'Cliente',
                moneda TEXT NOT NULL DEFAULT 'PEN',
                estado_validez TEXT NOT NULL,
                estado_sunat INTEGER NOT NULL DEFAULT 2,
                forma_pago TEXT NOT NULL,
                total REAL NOT NULL,
                codigo_cdr TEXT,
                descripcion_cdr TEXT
            );
            CREATE TABLE pagos (
                id INTEGER PRIMARY KEY,
                comprobante_id INTEGER NOT NULL,
                monto REAL NOT NULL,
                metodo_pago TEXT NOT NULL
            );
            CREATE TABLE cajas_movimientos (
                id INTEGER PRIMARY KEY,
                comprobante_id INTEGER,
                tipo TEXT NOT NULL,
                origen TEXT NOT NULL,
                metodo_pago TEXT NOT NULL,
                monto REAL NOT NULL
            );
            INSERT INTO comprobantes
                (id, fecha_de_emision, numero_comprobante, estado_validez, forma_pago, total)
            VALUES
                (1, '2026-11-02 10:00', 'F001-00000001', 'aceptado', 'Contado', 118),
                (2, '2026-11-02 11:00', 'F001-00000002', 'aceptado', 'Contado', 59),
                (3, '2026-11-02 12:00', 'F001-00000003', 'aceptado', 'Contado', 200),
                (4, '2026-11-02 13:00', 'F001-00000004', 'aceptado', 'Credito', 500),
                (5, '2026-11-02 14:00', 'FC01-00000001', 'aceptado', 'Contado', 118),
                (6, '2026-11-02 15:00', 'F001-00000005', 'anulado', 'Contado', 300);
            INSERT INTO pagos (comprobante_id, monto, metodo_pago) VALUES
                (1, 118, 'Yape');
            INSERT INTO cajas_movimientos
                (comprobante_id, tipo, origen, metodo_pago, monto)
            VALUES
                (1, 'ingreso', 'venta', 'Efectivo', 118),
                (3, 'ingreso', 'venta', 'Efectivo', 200);",
        )
        .unwrap();
        conn
    }

    #[test]
    fn metodo_pago_prioriza_pagos_y_caja_y_nunca_forma_pago() {
        let conn = db_con_ventas_y_pagos();
        let filtro = FiltroFechas {
            fecha_inicio: None,
            fecha_fin: None,
            agrupacion: None,
            limite: None,
        };

        let filas = core_get_ventas_metodo_pago(&conn, &filtro).unwrap();

        // Efectivo (caja) + Yape (pago) + contado sin fuente. La venta al
        // crédito sin pagos, la nota de crédito y la anulada no se cuentan.
        assert_eq!(filas.len(), 3);
        assert_eq!(filas[0].metodo, "Efectivo");
        assert_eq!(filas[0].total, 200.0);
        assert_eq!(filas[0].transacciones, 1);
        assert_eq!(filas[1].metodo, "Yape");
        assert_eq!(filas[1].total, 118.0);
        assert_eq!(filas[2].metodo, "Sin método registrado");
        assert_eq!(filas[2].total, 59.0);
        assert!(!filas.iter().any(|f| f.metodo == "Contado"));
    }

    #[test]
    fn estado_cpe_expone_el_tipo_documento_de_la_serie() {
        let conn = db_con_ventas_y_pagos();
        let filtro = FiltroFechas {
            fecha_inicio: None,
            fecha_fin: None,
            agrupacion: None,
            limite: None,
        };

        let filas = core_get_estado_cpe(&conn, &filtro).unwrap();

        let factura = filas
            .iter()
            .find(|f| f.numero_comprobante == "F001-00000001")
            .unwrap();
        assert_eq!(factura.tipo_documento, "01");

        let nota = filas
            .iter()
            .find(|f| f.numero_comprobante == "FC01-00000001")
            .unwrap();
        assert_eq!(nota.tipo_documento, "07");
    }
}
