use crate::AppState;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CajaSesion {
    pub id: i64,
    pub nombre: String,
    pub caja_id: Option<i64>,
    pub vendedor_id: Option<i64>,
    pub vendedor_nombre: String,
    pub fecha_apertura: String,
    pub monto_apertura: f64,
    pub fecha_cierre: Option<String>,
    pub monto_cierre_efectivo: Option<f64>,
    pub monto_esperado_efectivo: Option<f64>,
    pub diferencia_efectivo: Option<f64>,
    pub total_ventas_efectivo: f64,
    pub total_ventas_tarjeta: f64,
    pub total_ventas_billetera: f64,
    pub total_ventas_transferencia: f64,
    pub total_ingresos_manuales: f64,
    pub total_egresos_manuales: f64,
    pub estado: String,
    pub nota_apertura: Option<String>,
    pub nota_cierre: Option<String>,
    // Totales calculados en tiempo real
    pub total_ventas: f64,
    pub total_ingresos: f64,
    pub total_egresos: f64,
    pub saldo_actual_efectivo: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CajaMovimiento {
    pub id: i64,
    pub sesion_id: i64,
    pub tipo: String,
    pub origen: String,
    pub metodo_pago: String,
    pub monto: f64,
    pub comprobante_id: Option<i64>,
    pub motivo: String,
    pub fecha: String,
    pub usuario: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CajaTerminal {
    pub id: i64,
    pub nombre: String,
    pub ip: Option<String>,
    pub activo: bool,
    pub creado_en: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CrearCajaTerminalPayload {
    pub nombre: String,
    pub ip: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ActualizarCajaTerminalPayload {
    pub nombre: String,
    pub ip: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AbrirCajaPayload {
    /// Caja física a la que pertenece el turno. En el servidor local se usa
    /// la caja Admin si se omite; en una caja HTTP se deriva de la sesión.
    #[serde(default)]
    pub caja_id: Option<i64>,
    pub nombre: Option<String>,
    pub vendedor_id: Option<i64>,
    pub vendedor_nombre: String,
    pub monto_apertura: f64,
    pub nota_apertura: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CerrarCajaPayload {
    pub sesion_id: i64,
    pub monto_cierre_efectivo: f64,
    pub nota_cierre: Option<String>,
    #[serde(default)]
    pub caja_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CrearMovimientoPayload {
    pub sesion_id: Option<i64>,
    #[serde(default)]
    pub caja_id: Option<i64>,
    pub tipo: String,
    pub origen: Option<String>,
    pub metodo_pago: Option<String>,
    pub monto: f64,
    pub motivo: String,
    pub comprobante_id: Option<i64>,
    pub usuario: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResumenCaja {
    pub sesion: CajaSesion,
    pub cantidad_ventas: i64,
    pub cantidad_movimientos: i64,
}

// --- CORE LOGIC ---

/// Mapea un método de pago arbitrario a los estándares de caja SUNAT:
/// Efectivo, Tarjeta, Billetera Digital, Transferencia.
pub fn normalizar_metodo_caja(metodo: &str) -> &'static str {
    let lower = metodo.to_lowercase();
    if lower.contains("008") || lower.contains("efectivo") {
        "Efectivo"
    } else if lower.contains("006")
        || lower.contains("005")
        || lower.contains("tarjeta")
        || lower.contains("trj")
        || lower.contains("visa")
        || lower.contains("master")
    {
        "Tarjeta"
    } else if lower.contains("003")
        || lower.contains("yape")
        || lower.contains("plin")
        || lower.contains("billetera")
    {
        "Billetera Digital"
    } else {
        "Transferencia"
    }
}

/// Construye una estructura CajaSesion calculando dinámicamente sus importes si está abierta.
#[allow(clippy::too_many_arguments)]
fn hidratar_sesion(
    db: &Connection,
    id: i64,
    nombre: String,
    vendedor_id: Option<i64>,
    vendedor_nombre: String,
    fecha_apertura: String,
    monto_apertura: f64,
    fecha_cierre: Option<String>,
    monto_cierre_efectivo: Option<f64>,
    monto_esperado_efectivo: Option<f64>,
    diferencia_efectivo: Option<f64>,
    saved_v_efectivo: f64,
    saved_v_tarjeta: f64,
    saved_v_billetera: f64,
    saved_v_transf: f64,
    saved_ing_manuales: f64,
    saved_egr_manuales: f64,
    estado: String,
    nota_apertura: Option<String>,
    nota_cierre: Option<String>,
    caja_id: Option<i64>,
) -> Result<CajaSesion, String> {
    if estado == "cerrada" {
        let total_devoluciones_efectivo: f64 = db
            .query_row(
                "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
                 WHERE sesion_id = ?1 AND tipo = 'egreso' AND origen = 'devolucion' AND metodo_pago = 'Efectivo'",
                params![id],
                |r| r.get(0),
            )
            .unwrap_or(0.0);

        let total_ventas = saved_v_efectivo + saved_v_tarjeta + saved_v_billetera + saved_v_transf;
        let total_ingresos = total_ventas + saved_ing_manuales;
        let total_egresos = saved_egr_manuales + total_devoluciones_efectivo;
        let saldo_actual_efectivo = monto_cierre_efectivo.unwrap_or(0.0);

        return Ok(CajaSesion {
            id,
            nombre,
            caja_id,
            vendedor_id,
            vendedor_nombre,
            fecha_apertura,
            monto_apertura,
            fecha_cierre,
            monto_cierre_efectivo,
            monto_esperado_efectivo,
            diferencia_efectivo,
            total_ventas_efectivo: saved_v_efectivo,
            total_ventas_tarjeta: saved_v_tarjeta,
            total_ventas_billetera: saved_v_billetera,
            total_ventas_transferencia: saved_v_transf,
            total_ingresos_manuales: saved_ing_manuales,
            total_egresos_manuales: saved_egr_manuales,
            estado,
            nota_apertura,
            nota_cierre,
            total_ventas,
            total_ingresos,
            total_egresos,
            saldo_actual_efectivo,
        });
    }

    // Si está abierta, agregamos desde cajas_movimientos en tiempo real
    let total_ventas_efectivo: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'ingreso' AND origen IN ('venta', 'pago') AND metodo_pago = 'Efectivo'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let total_ventas_tarjeta: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'ingreso' AND origen IN ('venta', 'pago') AND metodo_pago = 'Tarjeta'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let total_ventas_billetera: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'ingreso' AND origen IN ('venta', 'pago') AND metodo_pago = 'Billetera Digital'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let total_ventas_transferencia: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'ingreso' AND origen IN ('venta', 'pago') AND metodo_pago = 'Transferencia'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let total_ingresos_manuales: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'ingreso' AND origen = 'manual'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let total_egresos_manuales: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'egreso' AND origen = 'manual'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let total_devoluciones_efectivo: f64 = db
        .query_row(
            "SELECT COALESCE(SUM(monto), 0.0) FROM cajas_movimientos \
             WHERE sesion_id = ?1 AND tipo = 'egreso' AND origen = 'devolucion' AND metodo_pago = 'Efectivo'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let saldo_actual_efectivo = (monto_apertura + total_ventas_efectivo + total_ingresos_manuales
        - total_egresos_manuales
        - total_devoluciones_efectivo)
        .max(0.0);

    let total_ventas = total_ventas_efectivo
        + total_ventas_tarjeta
        + total_ventas_billetera
        + total_ventas_transferencia;
    let total_ingresos = total_ventas + total_ingresos_manuales;
    let total_egresos = total_egresos_manuales + total_devoluciones_efectivo;

    Ok(CajaSesion {
        id,
        nombre,
        caja_id,
        vendedor_id,
        vendedor_nombre,
        fecha_apertura,
        monto_apertura,
        fecha_cierre: None,
        monto_cierre_efectivo: None,
        monto_esperado_efectivo: Some(saldo_actual_efectivo),
        diferencia_efectivo: None,
        total_ventas_efectivo,
        total_ventas_tarjeta,
        total_ventas_billetera,
        total_ventas_transferencia,
        total_ingresos_manuales,
        total_egresos_manuales: total_egresos,
        estado,
        nota_apertura,
        nota_cierre,
        total_ventas,
        total_ingresos,
        total_egresos,
        saldo_actual_efectivo,
    })
}

const SESION_SELECT_COLS: &str =
    "id, nombre, vendedor_id, vendedor_nombre, fecha_apertura, monto_apertura, \
     fecha_cierre, monto_cierre_efectivo, monto_esperado_efectivo, diferencia_efectivo, \
     total_ventas_efectivo, total_ventas_tarjeta, total_ventas_billetera, total_ventas_transferencia, \
     total_ingresos_manuales, total_egresos_manuales, estado, nota_apertura, nota_cierre, caja_id";

/// Columnas crudas de una sesión, en el orden de `SESION_SELECT_COLS`.
type FilaSesion = (
    i64,
    String,
    Option<i64>,
    String,
    String,
    f64,
    Option<String>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    String,
    Option<String>,
    Option<String>,
    Option<i64>,
);

fn mapear_fila_sesion(r: &rusqlite::Row<'_>) -> rusqlite::Result<FilaSesion> {
    Ok((
        r.get(0)?,
        r.get(1)?,
        r.get(2)?,
        r.get(3)?,
        r.get(4)?,
        r.get(5)?,
        r.get(6)?,
        r.get(7)?,
        r.get(8)?,
        r.get(9)?,
        r.get(10)?,
        r.get(11)?,
        r.get(12)?,
        r.get(13)?,
        r.get(14)?,
        r.get(15)?,
        r.get(16)?,
        r.get(17)?,
        r.get(18)?,
        r.get(19)?,
    ))
}

fn hidratar_fila(db: &Connection, t: FilaSesion) -> Result<CajaSesion, String> {
    hidratar_sesion(
        db, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7, t.8, t.9, t.10, t.11, t.12, t.13, t.14, t.15,
        t.16, t.17, t.18, t.19,
    )
}

/// Resuelve una caja física activa por id.
fn core_caja_por_id(db: &Connection, id: i64) -> Result<CajaTerminal, String> {
    db.query_row(
        "SELECT id, nombre, ip, activo, creado_en FROM cajas WHERE id = ?1 AND activo = 1",
        params![id],
        |row| {
            let activo_int: i64 = row.get(3)?;
            Ok(CajaTerminal {
                id: row.get(0)?,
                nombre: row.get(1)?,
                ip: row.get(2)?,
                activo: activo_int == 1,
                creado_en: row.get(4)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())?
    .ok_or_else(|| "La caja seleccionada no existe o está inactiva.".to_string())
}

/// Devuelve la caja principal `Admin`, creándola si hace falta.
pub(crate) fn core_caja_admin(db: &Connection) -> Result<CajaTerminal, String> {
    let _ = db.execute("INSERT OR IGNORE INTO cajas (nombre) VALUES ('Admin')", []);
    db.query_row(
        "SELECT id, nombre, ip, activo, creado_en FROM cajas
         WHERE lower(nombre) = 'admin' AND activo = 1
         LIMIT 1",
        [],
        |row| {
            let activo_int: i64 = row.get(3)?;
            Ok(CajaTerminal {
                id: row.get(0)?,
                nombre: row.get(1)?,
                ip: row.get(2)?,
                activo: activo_int == 1,
                creado_en: row.get(4)?,
            })
        },
    )
    .map_err(|e| format!("No se pudo resolver la caja principal Admin: {e}"))
}

pub fn core_get_sesion_activa(db: &Connection, caja_id: i64) -> Result<Option<CajaSesion>, String> {
    let sql = format!(
        "SELECT {} FROM cajas_sesiones WHERE estado = 'abierta' AND caja_id = ?1 ORDER BY id DESC LIMIT 1",
        SESION_SELECT_COLS
    );

    let row_data = db
        .query_row(&sql, params![caja_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, f64>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<f64>>(7)?,
                r.get::<_, Option<f64>>(8)?,
                r.get::<_, Option<f64>>(9)?,
                r.get::<_, f64>(10)?,
                r.get::<_, f64>(11)?,
                r.get::<_, f64>(12)?,
                r.get::<_, f64>(13)?,
                r.get::<_, f64>(14)?,
                r.get::<_, f64>(15)?,
                r.get::<_, String>(16)?,
                r.get::<_, Option<String>>(17)?,
                r.get::<_, Option<String>>(18)?,
                r.get::<_, Option<i64>>(19)?,
            ))
        })
        .optional()
        .map_err(|e| e.to_string())?;

    match row_data {
        Some(t) => {
            let sesion = hidratar_sesion(
                db, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7, t.8, t.9, t.10, t.11, t.12, t.13, t.14,
                t.15, t.16, t.17, t.18, t.19,
            )?;
            Ok(Some(sesion))
        }
        None => Ok(None),
    }
}

pub fn core_get_sesion_por_id(db: &Connection, id: i64) -> Result<CajaSesion, String> {
    let sql = format!(
        "SELECT {} FROM cajas_sesiones WHERE id = ?1",
        SESION_SELECT_COLS
    );

    let t = db
        .query_row(&sql, params![id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<i64>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, f64>(5)?,
                r.get::<_, Option<String>>(6)?,
                r.get::<_, Option<f64>>(7)?,
                r.get::<_, Option<f64>>(8)?,
                r.get::<_, Option<f64>>(9)?,
                r.get::<_, f64>(10)?,
                r.get::<_, f64>(11)?,
                r.get::<_, f64>(12)?,
                r.get::<_, f64>(13)?,
                r.get::<_, f64>(14)?,
                r.get::<_, f64>(15)?,
                r.get::<_, String>(16)?,
                r.get::<_, Option<String>>(17)?,
                r.get::<_, Option<String>>(18)?,
                r.get::<_, Option<i64>>(19)?,
            ))
        })
        .map_err(|e| format!("Sesión de caja no encontrada: {e}"))?;

    hidratar_sesion(
        db, t.0, t.1, t.2, t.3, t.4, t.5, t.6, t.7, t.8, t.9, t.10, t.11, t.12, t.13, t.14, t.15,
        t.16, t.17, t.18, t.19,
    )
}

pub fn core_abrir_caja(
    db: &mut Connection,
    payload: AbrirCajaPayload,
) -> Result<CajaSesion, String> {
    let caja = match payload.caja_id {
        Some(id) => core_caja_por_id(db, id)?,
        None => core_caja_admin(db)?,
    };

    // Validar si ya hay una sesión abierta en esta caja física
    if let Some(activa) = core_get_sesion_activa(db, caja.id)? {
        return Err(format!(
            "Ya existe una caja abierta en {} (#{}, iniciada por {}). Debe cerrarla antes de abrir una nueva.",
            caja.nombre, activa.id, activa.vendedor_nombre
        ));
    }

    if payload.monto_apertura < 0.0 {
        return Err("El monto de apertura no puede ser negativo.".into());
    }

    let vendedor_nombre = if let Some(vendedor_id) = payload.vendedor_id {
        db.query_row(
            "SELECT COALESCE(
                 NULLIF(TRIM(COALESCE(nombres, '') || ' ' || COALESCE(apellidos, '')), ''),
                 usuario
             )
             FROM vendedores WHERE id = ?1 AND activo = 1",
            params![vendedor_id],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| payload.vendedor_nombre.trim().to_string())
    } else {
        payload.vendedor_nombre.trim().to_string()
    };
    if vendedor_nombre.is_empty() {
        return Err("Debe indicar el nombre del cajero o vendedor.".into());
    }

    let nombre_caja = caja.nombre;

    let tx = db.transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO cajas_sesiones (nombre, caja_id, vendedor_id, vendedor_nombre, monto_apertura, estado, nota_apertura) \
         VALUES (?1, ?2, ?3, ?4, ?5, 'abierta', ?6)",
        params![
            nombre_caja,
            caja.id,
            payload.vendedor_id,
            vendedor_nombre,
            payload.monto_apertura,
            payload.nota_apertura.as_deref().map(|n| n.trim())
        ],
    )
    .map_err(|e| format!("Error al abrir caja: {e}"))?;

    let sesion_id = tx.last_insert_rowid();

    // Registrar el fondo de apertura como movimiento inicial si es mayor a 0
    if payload.monto_apertura > 0.0 {
        tx.execute(
            "INSERT INTO cajas_movimientos (sesion_id, tipo, origen, metodo_pago, monto, motivo, usuario) \
             VALUES (?1, 'ingreso', 'apertura', 'Efectivo', ?2, 'Fondo inicial de apertura', ?3)",
            params![sesion_id, payload.monto_apertura, vendedor_nombre],
        )
        .map_err(|e| format!("Error al registrar movimiento inicial de apertura: {e}"))?;
    }

    tx.commit().map_err(|e| e.to_string())?;

    core_get_sesion_por_id(db, sesion_id)
}

pub fn core_cerrar_caja(
    db: &mut Connection,
    payload: CerrarCajaPayload,
) -> Result<CajaSesion, String> {
    let sesion = core_get_sesion_por_id(db, payload.sesion_id)?;
    if sesion.estado != "abierta" {
        return Err("La caja ya se encuentra cerrada.".into());
    }
    if let (Some(caja_esperada), Some(caja_sesion)) = (payload.caja_id, sesion.caja_id) {
        if caja_esperada != caja_sesion {
            return Err("La sesión de caja pertenece a otra terminal.".into());
        }
    }

    if payload.monto_cierre_efectivo < 0.0 {
        return Err("El efectivo contado no puede ser negativo.".into());
    }

    let monto_esperado = sesion.saldo_actual_efectivo;
    let diferencia = payload.monto_cierre_efectivo - monto_esperado;

    let tx = db.transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "UPDATE cajas_sesiones SET \
            estado = 'cerrada', \
            fecha_cierre = datetime('now', 'localtime'), \
            monto_cierre_efectivo = ?1, \
            monto_esperado_efectivo = ?2, \
            diferencia_efectivo = ?3, \
            total_ventas_efectivo = ?4, \
            total_ventas_tarjeta = ?5, \
            total_ventas_billetera = ?6, \
            total_ventas_transferencia = ?7, \
            total_ingresos_manuales = ?8, \
            total_egresos_manuales = ?9, \
            nota_cierre = ?10 \
         WHERE id = ?11",
        params![
            payload.monto_cierre_efectivo,
            monto_esperado,
            diferencia,
            sesion.total_ventas_efectivo,
            sesion.total_ventas_tarjeta,
            sesion.total_ventas_billetera,
            sesion.total_ventas_transferencia,
            sesion.total_ingresos_manuales,
            sesion.total_egresos_manuales,
            payload.nota_cierre.as_deref().map(|n| n.trim()),
            payload.sesion_id,
        ],
    )
    .map_err(|e| format!("Error al cerrar caja: {e}"))?;

    tx.commit().map_err(|e| e.to_string())?;

    core_get_sesion_por_id(db, payload.sesion_id)
}

pub fn core_registrar_movimiento(
    db: &Connection,
    payload: CrearMovimientoPayload,
) -> Result<CajaMovimiento, String> {
    let tipo = payload.tipo.to_lowercase();
    if tipo != "ingreso" && tipo != "egreso" {
        return Err("El tipo de movimiento debe ser 'ingreso' o 'egreso'.".into());
    }

    if payload.monto <= 0.0 {
        return Err("El importe debe ser mayor a 0.00.".into());
    }

    let motivo = payload.motivo.trim();
    if motivo.is_empty() {
        return Err("Debe especificar el motivo o descripción del movimiento.".into());
    }

    let sesion_id = match payload.sesion_id {
        Some(id) => {
            let sesion = core_get_sesion_por_id(db, id)?;
            if sesion.estado != "abierta" {
                return Err("No se pueden registrar movimientos en una caja cerrada.".into());
            }
            if let (Some(caja_esperada), Some(caja_sesion)) = (payload.caja_id, sesion.caja_id) {
                if caja_esperada != caja_sesion {
                    return Err("La sesión de caja pertenece a otra terminal.".into());
                }
            }
            id
        }
        None => {
            let caja_id = match payload.caja_id {
                Some(id) => id,
                None => core_caja_admin(db)?.id,
            };
            let activa = core_get_sesion_activa(db, caja_id)?
                .ok_or_else(|| "No hay ninguna caja abierta en este momento.".to_string())?;
            activa.id
        }
    };

    let metodo = normalizar_metodo_caja(payload.metodo_pago.as_deref().unwrap_or("Efectivo"));
    let origen = payload
        .origen
        .unwrap_or_else(|| "manual".to_string())
        .to_lowercase();

    db.execute(
        "INSERT INTO cajas_movimientos (sesion_id, tipo, origen, metodo_pago, monto, comprobante_id, motivo, usuario) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            sesion_id,
            tipo,
            origen,
            metodo,
            payload.monto,
            payload.comprobante_id,
            motivo,
            payload.usuario.as_deref().map(|u| u.trim())
        ],
    )
    .map_err(|e| format!("Error al registrar movimiento de caja: {e}"))?;

    let mov_id = db.last_insert_rowid();

    db.query_row(
        "SELECT id, sesion_id, tipo, origen, metodo_pago, monto, comprobante_id, motivo, fecha, usuario \
         FROM cajas_movimientos WHERE id = ?1",
        params![mov_id],
        |r| {
            Ok(CajaMovimiento {
                id: r.get(0)?,
                sesion_id: r.get(1)?,
                tipo: r.get(2)?,
                origen: r.get(3)?,
                metodo_pago: r.get(4)?,
                monto: r.get(5)?,
                comprobante_id: r.get(6)?,
                motivo: r.get(7)?,
                fecha: r.get(8)?,
                usuario: r.get(9)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn core_get_movimientos(
    db: &Connection,
    sesion_id: i64,
) -> Result<Vec<CajaMovimiento>, String> {
    let mut stmt = db
        .prepare(
            "SELECT id, sesion_id, tipo, origen, metodo_pago, monto, comprobante_id, motivo, fecha, usuario \
             FROM cajas_movimientos WHERE sesion_id = ?1 ORDER BY id DESC",
        )
        .map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map(params![sesion_id], |r| {
            Ok(CajaMovimiento {
                id: r.get(0)?,
                sesion_id: r.get(1)?,
                tipo: r.get(2)?,
                origen: r.get(3)?,
                metodo_pago: r.get(4)?,
                monto: r.get(5)?,
                comprobante_id: r.get(6)?,
                motivo: r.get(7)?,
                fecha: r.get(8)?,
                usuario: r.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for item in iter {
        lista.push(item.map_err(|e| e.to_string())?);
    }
    Ok(lista)
}

pub fn core_get_sesiones(db: &Connection, limit: Option<i64>) -> Result<Vec<CajaSesion>, String> {
    let mut sql = format!(
        "SELECT {} FROM cajas_sesiones ORDER BY id DESC",
        SESION_SELECT_COLS
    );
    let mut valores: Vec<i64> = Vec::new();
    if let Some(cant) = limit {
        sql.push_str(" LIMIT ?1");
        valores.push(cant.max(1));
    }

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(
            rusqlite::params_from_iter(valores.iter()),
            mapear_fila_sesion,
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for row in iter {
        lista.push(hidratar_fila(db, row.map_err(|e| e.to_string())?)?);
    }

    Ok(lista)
}

/// Lista todas las sesiones de caja, opcionalmente acotadas por fecha de apertura.
///
/// `fecha_inicio` y `fecha_fin` se interpretan como días ISO 8601 (`YYYY-MM-DD`).
/// Se usan valores `NULL` o vacíos para omitir el límite correspondiente.
pub fn core_get_sesiones_filtradas(
    db: &Connection,
    fecha_inicio: Option<&str>,
    fecha_fin: Option<&str>,
) -> Result<Vec<CajaSesion>, String> {
    let mut sql = format!(
        "SELECT {} FROM cajas_sesiones WHERE 1 = 1",
        SESION_SELECT_COLS
    );
    let mut filtros: Vec<String> = Vec::new();

    if let Some(inicio) = fecha_inicio.map(str::trim).filter(|v| !v.is_empty()) {
        sql.push_str(" AND date(fecha_apertura) >= date(?)");
        filtros.push(inicio.to_string());
    }
    if let Some(fin) = fecha_fin.map(str::trim).filter(|v| !v.is_empty()) {
        sql.push_str(" AND date(fecha_apertura) <= date(?)");
        filtros.push(fin.to_string());
    }
    sql.push_str(" ORDER BY id DESC");

    let mut stmt = db.prepare(&sql).map_err(|e| e.to_string())?;
    let iter = stmt
        .query_map(
            rusqlite::params_from_iter(filtros.iter()),
            mapear_fila_sesion,
        )
        .map_err(|e| e.to_string())?;

    let mut lista = Vec::new();
    for row in iter {
        lista.push(hidratar_fila(db, row.map_err(|e| e.to_string())?)?);
    }

    Ok(lista)
}

/// Elimina una sesión de caja cerrada junto con sus movimientos.
///
/// Una sesión abierta no puede eliminarse: su arqueo todavía está en curso.
pub fn core_eliminar_sesion_caja(db: &Connection, id: i64) -> Result<(), String> {
    let estado: String = db
        .query_row(
            "SELECT estado FROM cajas_sesiones WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or("La sesión de caja no existe o ya fue eliminada.")?;

    if estado == "abierta" {
        return Err("No se puede eliminar una sesión de caja abierta. Ciérrela primero.".into());
    }

    db.execute("DELETE FROM cajas_sesiones WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub fn core_get_resumen_sesion(db: &Connection, sesion_id: i64) -> Result<ResumenCaja, String> {
    let sesion = core_get_sesion_por_id(db, sesion_id)?;

    let cantidad_ventas: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM cajas_movimientos WHERE sesion_id = ?1 AND origen = 'venta'",
            params![sesion_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let cantidad_movimientos: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM cajas_movimientos WHERE sesion_id = ?1",
            params![sesion_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    Ok(ResumenCaja {
        sesion,
        cantidad_ventas,
        cantidad_movimientos,
    })
}

/// Vincula automáticamente una venta o cobro de comprobante a la caja activa.
/// Si no hay caja abierta, la venta se realiza con normalidad sin fallar.
pub fn core_vincular_venta_a_caja_activa(
    conn: &Connection,
    comprobante_id: i64,
    numero_comprobante: &str,
    cliente: &str,
    monto: f64,
    metodo_pago: &str,
    usuario: &str,
    caja_id: Option<i64>,
) -> Result<(), String> {
    if monto <= 0.0 {
        return Ok(());
    }

    let caja_id = match caja_id {
        Some(id) => id,
        None => core_caja_admin(conn)?.id,
    };
    let sesion_activa = core_get_sesion_activa(conn, caja_id)?;
    if let Some(sesion) = sesion_activa {
        let metodo = normalizar_metodo_caja(metodo_pago);
        let motivo = format!("Venta {} - {}", numero_comprobante, cliente);
        conn.execute(
            "INSERT INTO cajas_movimientos (sesion_id, tipo, origen, metodo_pago, monto, comprobante_id, motivo, usuario) \
             VALUES (?1, 'ingreso', 'venta', ?2, ?3, ?4, ?5, ?6)",
            params![
                sesion.id,
                metodo,
                monto,
                comprobante_id,
                motivo,
                usuario
            ],
        )
        .map_err(|e| format!("Error vinculando venta a caja: {e}"))?;
    }

    Ok(())
}

/// Valida y normaliza la IP/dominio asignado a un punto de venta.
///
/// Acepta IPv4 o nombres de host con puerto opcional (`192.168.1.50`,
/// `caja-2.local`, `192.168.1.50:3000`). Un valor vacío equivale a "sin
/// asignar" y se guarda como `NULL`.
fn normalizar_ip(ip: Option<String>) -> Result<Option<String>, String> {
    let Some(raw) = ip else { return Ok(None) };
    let valor = raw.trim();
    if valor.is_empty() {
        return Ok(None);
    }

    let (host, puerto) = match valor.rsplit_once(':') {
        Some((host, puerto)) => (host, Some(puerto)),
        None => (valor, None),
    };

    if host.is_empty() || host.starts_with('.') || host.ends_with('.') {
        return Err("La IP o dominio no es válido.".into());
    }
    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return Err("La IP o dominio solo admite letras, números, puntos y guiones.".into());
    }
    if let Some(puerto) = puerto {
        let numero: u32 = puerto
            .parse()
            .map_err(|_| "El puerto de la IP debe ser numérico.".to_string())?;
        if !(1..=65535).contains(&numero) {
            return Err("El puerto de la IP debe estar entre 1 y 65535.".into());
        }
    }

    Ok(Some(valor.to_string()))
}

pub fn core_get_cajas(db: &Connection) -> Result<Vec<CajaTerminal>, String> {
    // Asegurar que la caja principal 'Admin' exista y tenga la IP real del nodo
    let _ = db.execute(
        "UPDATE OR IGNORE cajas SET nombre = 'Admin' WHERE LOWER(nombre) = 'administrador'",
        [],
    );
    let _ = db.execute("INSERT OR IGNORE INTO cajas (nombre) VALUES ('Admin')", []);

    let mut stmt = db
        .prepare(
            "SELECT id, nombre, ip, activo, creado_en FROM cajas WHERE activo = 1 ORDER BY CASE WHEN LOWER(nombre) = 'admin' THEN 0 ELSE 1 END, id ASC",
        )
        .map_err(|e| e.to_string())?;

    let iter = stmt
        .query_map([], |row| {
            let activo_int: i64 = row.get(3)?;
            Ok(CajaTerminal {
                id: row.get(0)?,
                nombre: row.get(1)?,
                ip: row.get(2)?,
                activo: activo_int == 1,
                creado_en: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut list = Vec::new();
    for item in iter {
        list.push(item.map_err(|e| e.to_string())?);
    }
    Ok(list)
}

pub fn core_crear_caja(
    db: &Connection,
    payload: CrearCajaTerminalPayload,
) -> Result<CajaTerminal, String> {
    let nombre = payload.nombre.trim();
    if nombre.is_empty() {
        return Err("El nombre de la caja no puede estar vacío.".into());
    }
    let ip = normalizar_ip(payload.ip)?;

    db.execute(
        "INSERT INTO cajas (nombre, ip) VALUES (?1, ?2)",
        params![nombre, ip],
    )
    .map_err(|e| {
        if e.to_string().contains("UNIQUE") {
            format!("Ya existe una caja con el nombre '{}'.", nombre)
        } else {
            e.to_string()
        }
    })?;

    let id = db.last_insert_rowid();
    Ok(CajaTerminal {
        id,
        nombre: nombre.to_string(),
        ip,
        activo: true,
        creado_en: None,
    })
}

pub fn core_actualizar_caja(
    db: &Connection,
    id: i64,
    payload: ActualizarCajaTerminalPayload,
) -> Result<CajaTerminal, String> {
    let nombre = payload.nombre.trim();
    if nombre.is_empty() {
        return Err("El nombre de la caja no puede estar vacío.".into());
    }
    let ip = normalizar_ip(payload.ip)?;

    let nombre_anterior: String = db
        .query_row(
            "SELECT nombre FROM cajas WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or("La caja no existe o fue eliminada.")?;

    let actualizada = db
        .execute(
            "UPDATE cajas SET nombre = ?1, ip = ?2 WHERE id = ?3",
            params![nombre, ip, id],
        )
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                format!("Ya existe una caja con el nombre '{}'.", nombre)
            } else {
                e.to_string()
            }
        })?;

    if actualizada == 0 {
        return Err("La caja no existe o fue eliminada.".into());
    }

    if !nombre_anterior.eq_ignore_ascii_case(nombre) {
        db.execute(
            "UPDATE vendedores SET dominio = ?1 WHERE lower(dominio) = lower(?2)",
            params![nombre, nombre_anterior],
        )
        .map_err(|e| e.to_string())?;
    }

    db.query_row(
        "SELECT id, nombre, ip, activo, creado_en FROM cajas WHERE id = ?1",
        params![id],
        |row| {
            let activo_int: i64 = row.get(3)?;
            Ok(CajaTerminal {
                id: row.get(0)?,
                nombre: row.get(1)?,
                ip: row.get(2)?,
                activo: activo_int == 1,
                creado_en: row.get(4)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn core_eliminar_caja(db: &Connection, id: i64) -> Result<(), String> {
    let nombre: String = db
        .query_row(
            "SELECT nombre FROM cajas WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or("La caja no existe o ya fue eliminada.")?;

    if nombre.eq_ignore_ascii_case("admin") {
        return Err("No se puede eliminar la caja principal 'Admin'.".into());
    }

    // Un turno abierto dejaría su arqueo sin punto de venta al que pertenecer.
    let turno_abierto: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM cajas_sesiones
             WHERE estado = 'abierta'
               AND (caja_id = ?1 OR (caja_id IS NULL AND nombre = ?2))",
            params![id, nombre],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if turno_abierto > 0 {
        return Err(format!(
            "No se puede eliminar la caja '{}' porque tiene un turno abierto. Ciérrelo primero.",
            nombre
        ));
    }

    // Los vendedores guardan el nombre de la caja como su dominio/puesto.
    let vendedores: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM vendedores WHERE activo = 1 AND dominio = ?1",
            params![nombre],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if vendedores > 0 {
        return Err(format!(
            "No se puede eliminar la caja '{}': está asignada a {} vendedor(es) activo(s). Reasígnelos primero.",
            nombre, vendedores
        ));
    }

    db.execute("DELETE FROM cajas WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    Ok(())
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_sesion_caja_activa(state: State<'_, AppState>) -> Result<Option<CajaSesion>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    let caja = core_caja_admin(db)?;
    core_get_sesion_activa(db, caja.id)
}

#[tauri::command]
pub fn abrir_caja(
    mut payload: AbrirCajaPayload,
    state: State<'_, AppState>,
) -> Result<CajaSesion, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    if payload.caja_id.is_none() {
        payload.caja_id = Some(core_caja_admin(db)?.id);
    }
    core_abrir_caja(db, payload)
}

#[tauri::command]
pub fn cerrar_caja(
    payload: CerrarCajaPayload,
    state: State<'_, AppState>,
) -> Result<CajaSesion, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_cerrar_caja(db, payload)
}

#[tauri::command]
pub fn registrar_movimiento_caja(
    payload: CrearMovimientoPayload,
    state: State<'_, AppState>,
) -> Result<CajaMovimiento, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_registrar_movimiento(db, payload)
}

#[tauri::command]
pub fn get_movimientos_caja(
    sesion_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<CajaMovimiento>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_movimientos(db, sesion_id)
}

#[tauri::command]
pub fn get_historial_cajas(
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<CajaSesion>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_sesiones(db, limit)
}

#[tauri::command]
pub fn get_resumen_caja(sesion_id: i64, state: State<'_, AppState>) -> Result<ResumenCaja, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_resumen_sesion(db, sesion_id)
}

#[tauri::command]
pub fn get_cajas(state: State<'_, AppState>) -> Result<Vec<CajaTerminal>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_cajas(db)
}

#[tauri::command]
pub fn create_caja(
    payload: CrearCajaTerminalPayload,
    state: State<'_, AppState>,
) -> Result<CajaTerminal, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_crear_caja(db, payload)
}

#[tauri::command]
pub fn update_caja(
    id: i64,
    payload: ActualizarCajaTerminalPayload,
    state: State<'_, AppState>,
) -> Result<CajaTerminal, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_actualizar_caja(db, id, payload)
}

#[tauri::command]
pub fn delete_caja(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_eliminar_caja(db, id)
}

#[tauri::command]
pub fn get_sesiones_caja(
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<CajaSesion>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_sesiones_filtradas(db, fecha_inicio.as_deref(), fecha_fin.as_deref())
}

#[tauri::command]
pub fn delete_sesion_caja(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_eliminar_sesion_caja(db, id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normaliza_ips_y_dominios_validos() {
        assert_eq!(normalizar_ip(None).unwrap(), None);
        assert_eq!(normalizar_ip(Some("   ".into())).unwrap(), None);
        assert_eq!(
            normalizar_ip(Some(" 192.168.1.50 ".into())).unwrap(),
            Some("192.168.1.50".to_string())
        );
        assert_eq!(
            normalizar_ip(Some("caja-2.local".into())).unwrap(),
            Some("caja-2.local".to_string())
        );
        assert_eq!(
            normalizar_ip(Some("192.168.1.50:3000".into())).unwrap(),
            Some("192.168.1.50:3000".to_string())
        );
    }

    #[test]
    fn rechaza_ips_o_puertos_invalidos() {
        assert!(normalizar_ip(Some("http://192.168.1.50".into())).is_err());
        assert!(normalizar_ip(Some("192.168.1.50:abc".into())).is_err());
        assert!(normalizar_ip(Some("192.168.1.50:70000".into())).is_err());
        assert!(normalizar_ip(Some(".local".into())).is_err());
    }

    #[test]
    fn sesiones_cerradas_incluyen_devoluciones_en_total_egresos() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE cajas_sesiones (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                nombre TEXT NOT NULL DEFAULT 'Caja Principal',
                caja_id INTEGER,
                vendedor_id INTEGER,
                vendedor_nombre TEXT NOT NULL,
                fecha_apertura TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                monto_apertura REAL NOT NULL DEFAULT 0.0,
                fecha_cierre TEXT,
                monto_cierre_efectivo REAL,
                monto_esperado_efectivo REAL,
                diferencia_efectivo REAL,
                total_ventas_efectivo REAL NOT NULL DEFAULT 0.0,
                total_ventas_tarjeta REAL NOT NULL DEFAULT 0.0,
                total_ventas_billetera REAL NOT NULL DEFAULT 0.0,
                total_ventas_transferencia REAL NOT NULL DEFAULT 0.0,
                total_ingresos_manuales REAL NOT NULL DEFAULT 0.0,
                total_egresos_manuales REAL NOT NULL DEFAULT 0.0,
                estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'cerrada')),
                nota_apertura TEXT,
                nota_cierre TEXT
            );
            CREATE TABLE cajas_movimientos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sesion_id INTEGER NOT NULL,
                tipo TEXT NOT NULL CHECK (tipo IN ('ingreso', 'egreso')),
                origen TEXT NOT NULL CHECK (origen IN ('apertura', 'venta', 'pago', 'devolucion', 'manual')),
                metodo_pago TEXT NOT NULL DEFAULT 'Efectivo',
                monto REAL NOT NULL CHECK (monto > 0),
                comprobante_id INTEGER,
                motivo TEXT NOT NULL,
                fecha TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                usuario TEXT
            );
            INSERT INTO cajas_sesiones (
                id, nombre, vendedor_nombre, fecha_apertura, monto_apertura,
                fecha_cierre, monto_cierre_efectivo, monto_esperado_efectivo, diferencia_efectivo,
                total_ventas_efectivo, total_ventas_tarjeta, total_ventas_billetera,
                total_ventas_transferencia, total_ingresos_manuales, total_egresos_manuales,
                estado, nota_apertura, nota_cierre)
            VALUES (
                1, 'Caja 1', 'Admin', '2026-11-13 09:00:00', 100.0,
                '2026-11-13 12:00:00', 120.0, 120.0, 0.0,
                200.0, 0.0, 0.0, 0.0, 0.0, 35.0,
                'cerrada', NULL, NULL
            );
            INSERT INTO cajas_movimientos (sesion_id, tipo, origen, metodo_pago, monto, motivo)
            VALUES (1, 'egreso', 'devolucion', 'Efectivo', 15.0, 'Devolución de venta');",
        )
        .unwrap();

        let sesion = core_get_sesion_por_id(&db, 1).unwrap();

        assert!((sesion.total_egresos - 50.0).abs() < 0.0001);
    }

    #[test]
    fn permite_una_sesion_abierta_por_cada_caja_fisica() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE cajas (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                nombre TEXT NOT NULL UNIQUE COLLATE NOCASE,
                ip TEXT,
                activo INTEGER NOT NULL DEFAULT 1,
                creado_en TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
            );
            INSERT INTO cajas (id, nombre) VALUES (1, 'Admin'), (2, 'CAJA-1'), (3, 'CAJA-2');
            CREATE TABLE vendedores (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                nombres TEXT,
                apellidos TEXT,
                usuario TEXT NOT NULL UNIQUE,
                activo INTEGER NOT NULL DEFAULT 1
            );
            CREATE TABLE cajas_sesiones (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                nombre TEXT NOT NULL DEFAULT 'Caja Principal',
                caja_id INTEGER REFERENCES cajas(id),
                vendedor_id INTEGER,
                vendedor_nombre TEXT NOT NULL,
                fecha_apertura TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                monto_apertura REAL NOT NULL DEFAULT 0.0,
                fecha_cierre TEXT,
                monto_cierre_efectivo REAL,
                monto_esperado_efectivo REAL,
                diferencia_efectivo REAL,
                total_ventas_efectivo REAL NOT NULL DEFAULT 0.0,
                total_ventas_tarjeta REAL NOT NULL DEFAULT 0.0,
                total_ventas_billetera REAL NOT NULL DEFAULT 0.0,
                total_ventas_transferencia REAL NOT NULL DEFAULT 0.0,
                total_ingresos_manuales REAL NOT NULL DEFAULT 0.0,
                total_egresos_manuales REAL NOT NULL DEFAULT 0.0,
                estado TEXT NOT NULL DEFAULT 'abierta' CHECK (estado IN ('abierta', 'cerrada')),
                nota_apertura TEXT,
                nota_cierre TEXT
            );
            CREATE TABLE cajas_movimientos (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                sesion_id INTEGER NOT NULL,
                tipo TEXT NOT NULL CHECK (tipo IN ('ingreso', 'egreso')),
                origen TEXT NOT NULL CHECK (origen IN ('apertura', 'venta', 'pago', 'devolucion', 'manual')),
                metodo_pago TEXT NOT NULL DEFAULT 'Efectivo',
                monto REAL NOT NULL CHECK (monto > 0),
                comprobante_id INTEGER,
                motivo TEXT NOT NULL,
                fecha TEXT NOT NULL DEFAULT (datetime('now', 'localtime')),
                usuario TEXT
            );",
        )
        .unwrap();

        let abrir = |db: &mut Connection, caja_id: i64, cajero: &str| {
            core_abrir_caja(
                db,
                AbrirCajaPayload {
                    caja_id: Some(caja_id),
                    nombre: None,
                    vendedor_id: None,
                    vendedor_nombre: cajero.to_string(),
                    monto_apertura: 50.0,
                    nota_apertura: None,
                },
            )
        };

        let s1 = abrir(&mut db, 2, "Ana").unwrap();
        let s2 = abrir(&mut db, 3, "Luis").unwrap();
        assert_eq!(s1.caja_id, Some(2));
        assert_eq!(s2.caja_id, Some(3));
        assert_eq!(s1.nombre, "CAJA-1");
        assert_eq!(s2.nombre, "CAJA-2");

        let repetida = abrir(&mut db, 2, "Otra").unwrap_err();
        assert!(repetida.contains("Ya existe una caja abierta en CAJA-1"));

        let activa_caja_2 = core_get_sesion_activa(&db, 2).unwrap().unwrap();
        let activa_caja_3 = core_get_sesion_activa(&db, 3).unwrap().unwrap();
        assert_eq!(activa_caja_2.id, s1.id);
        assert_eq!(activa_caja_3.id, s2.id);
    }
}
