use crate::validaciones::parse_fecha_emision_iso;
use crate::AppState;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

/// Tolerancia para comparar importes monetarios (medio céntimo).
const TOLERANCIA_MONTO: f64 = 0.005;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Cuota {
    pub id: i64,
    pub comprobante_id: i64,
    pub numero: i64,
    pub monto: f64,
    pub fecha_vencimiento: String,
    pub estado: String,
    /// Suma abonos imputados a esta cuota (calculado, no se almacena).
    pub monto_pagado: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Pago {
    pub id: i64,
    pub comprobante_id: i64,
    pub cuota_id: Option<i64>,
    pub monto: f64,
    pub fecha_pago: String,
    pub metodo_pago: String,
    pub referencia: Option<String>,
    pub nota: Option<String>,
}

/// Resumen completo de la cobranza de un comprobante: cabecera, cronograma y
/// abonos. Es lo que consume la UI para mostrar el saldo y el historial.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CobranzaResumen {
    pub comprobante_id: i64,
    pub numero_comprobante: String,
    pub total: f64,
    pub pagado: f64,
    pub saldo: f64,
    pub estado_pago: String,
    pub cuotas: Vec<Cuota>,
    pub pagos: Vec<Pago>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCuotaPayload {
    /// Orden de la cuota. Si se omite se usa el siguiente número libre.
    #[serde(default)]
    pub numero: Option<i64>,
    pub monto: f64,
    pub fecha_vencimiento: String,
}

#[derive(Debug, Deserialize)]
pub struct CreatePagoPayload {
    /// Cuota a la que se imputa el abono. `None` = pago directo al saldo.
    #[serde(default)]
    pub cuota_id: Option<i64>,
    pub monto: f64,
    /// Fecha del abono. Si se omite se usa la fecha/hora actual.
    #[serde(default)]
    pub fecha_pago: Option<String>,
    pub metodo_pago: String,
    #[serde(default)]
    pub referencia: Option<String>,
    #[serde(default)]
    pub nota: Option<String>,
    /// Caja física que registra el cobro (la asigna el backend en cajas HTTP).
    #[serde(default)]
    pub caja_id: Option<i64>,
}

// --- VALIDACIONES ---

fn validar_monto(monto: f64) -> Result<f64, String> {
    if !monto.is_finite() || monto <= 0.0 {
        return Err("El monto debe ser mayor a cero.".to_string());
    }
    Ok((monto * 100.0).round() / 100.0)
}

fn normalizar_fecha_pago(valor: Option<&str>) -> Result<Option<String>, String> {
    match valor.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => Ok(Some(parse_fecha_emision_iso(v)?)),
        None => Ok(None),
    }
}

/// Devuelve el total del comprobante y valida que exista y esté activo.
fn total_comprobante(db: &Connection, comprobante_id: i64) -> Result<f64, String> {
    db.query_row(
        "SELECT total FROM comprobantes WHERE id = ?1 AND estado = 1",
        params![comprobante_id],
        |row| row.get(0),
    )
    .optional()
    .map_err(|e| e.to_string())?
    .ok_or_else(|| format!("El comprobante {comprobante_id} no existe o fue dado de baja."))
}

fn suma_pagos(db: &Connection, comprobante_id: i64) -> Result<f64, String> {
    db.query_row(
        "SELECT COALESCE(SUM(monto), 0) FROM pagos WHERE comprobante_id = ?1",
        params![comprobante_id],
        |row| row.get(0),
    )
    .map_err(|e| e.to_string())
}

fn suma_cuotas(db: &Connection, comprobante_id: i64) -> Result<f64, String> {
    db.query_row(
        "SELECT COALESCE(SUM(monto), 0) FROM cuotas WHERE comprobante_id = ?1",
        params![comprobante_id],
        |row| row.get(0),
    )
    .map_err(|e| e.to_string())
}

/// Saldo real del comprobante.
///
/// `monto_neto_pendiente` es la fuente de verdad cuando la columna tiene valor.
/// Los comprobantes al contado antiguos la dejan en NULL y quedan saldados desde
/// su emisión, por eso se usa el estado de pago como respaldo antes de calcular
/// el saldo a partir de los abonos.
fn saldo_comprobante(db: &Connection, comprobante_id: i64) -> Result<(f64, f64), String> {
    let (total, estado_pago, pendiente): (f64, String, Option<f64>) = db
        .query_row(
            "SELECT total, estado_pago, monto_neto_pendiente FROM comprobantes \
             WHERE id = ?1 AND estado = 1",
            params![comprobante_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("El comprobante {comprobante_id} no existe o fue dado de baja."))?;

    let saldo = match pendiente {
        Some(valor) => valor.max(0.0),
        None if estado_pago == "pagado" => 0.0,
        None => (total - suma_pagos(db, comprobante_id)?).max(0.0),
    };

    Ok((total, saldo))
}

// --- CORE LOGIC ---

pub fn core_get_cuotas(db: &Connection, comprobante_id: i64) -> Result<Vec<Cuota>, String> {
    total_comprobante(db, comprobante_id)?;

    let mut stmt = db
        .prepare(
            "SELECT c.id, c.comprobante_id, c.numero, c.monto, c.fecha_vencimiento, c.estado, \
                    COALESCE((SELECT SUM(p.monto) FROM pagos p WHERE p.cuota_id = c.id), 0) \
             FROM cuotas c WHERE c.comprobante_id = ?1 ORDER BY c.numero",
        )
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map(params![comprobante_id], |row| {
            Ok(Cuota {
                id: row.get(0)?,
                comprobante_id: row.get(1)?,
                numero: row.get(2)?,
                monto: row.get(3)?,
                fecha_vencimiento: row.get(4)?,
                estado: row.get(5)?,
                monto_pagado: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut cuotas = Vec::new();
    for cuota in filas {
        cuotas.push(cuota.map_err(|e| e.to_string())?);
    }
    Ok(cuotas)
}

pub fn core_get_pagos(db: &Connection, comprobante_id: i64) -> Result<Vec<Pago>, String> {
    total_comprobante(db, comprobante_id)?;

    let mut stmt = db
        .prepare(
            "SELECT id, comprobante_id, cuota_id, monto, fecha_pago, metodo_pago, referencia, nota \
             FROM pagos WHERE comprobante_id = ?1 ORDER BY fecha_pago DESC, id DESC",
        )
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map(params![comprobante_id], |row| {
            Ok(Pago {
                id: row.get(0)?,
                comprobante_id: row.get(1)?,
                cuota_id: row.get(2)?,
                monto: row.get(3)?,
                fecha_pago: row.get(4)?,
                metodo_pago: row.get(5)?,
                referencia: row.get(6)?,
                nota: row.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut pagos = Vec::new();
    for pago in filas {
        pagos.push(pago.map_err(|e| e.to_string())?);
    }
    Ok(pagos)
}

fn core_get_pago(db: &Connection, id: i64) -> Result<Pago, String> {
    db.query_row(
        "SELECT id, comprobante_id, cuota_id, monto, fecha_pago, metodo_pago, referencia, nota \
         FROM pagos WHERE id = ?1",
        params![id],
        |row| {
            Ok(Pago {
                id: row.get(0)?,
                comprobante_id: row.get(1)?,
                cuota_id: row.get(2)?,
                monto: row.get(3)?,
                fecha_pago: row.get(4)?,
                metodo_pago: row.get(5)?,
                referencia: row.get(6)?,
                nota: row.get(7)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

fn core_get_cuota(db: &Connection, id: i64) -> Result<Cuota, String> {
    db.query_row(
        "SELECT c.id, c.comprobante_id, c.numero, c.monto, c.fecha_vencimiento, c.estado, \
                COALESCE((SELECT SUM(p.monto) FROM pagos p WHERE p.cuota_id = c.id), 0) \
         FROM cuotas c WHERE c.id = ?1",
        params![id],
        |row| {
            Ok(Cuota {
                id: row.get(0)?,
                comprobante_id: row.get(1)?,
                numero: row.get(2)?,
                monto: row.get(3)?,
                fecha_vencimiento: row.get(4)?,
                estado: row.get(5)?,
                monto_pagado: row.get(6)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn core_get_cobranza(db: &Connection, comprobante_id: i64) -> Result<CobranzaResumen, String> {
    let (numero_comprobante, estado_pago): (String, String) = db
        .query_row(
            "SELECT numero_comprobante, estado_pago FROM comprobantes \
             WHERE id = ?1 AND estado = 1",
            params![comprobante_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("El comprobante {comprobante_id} no existe o fue dado de baja."))?;

    let (total, saldo) = saldo_comprobante(db, comprobante_id)?;
    let pagado = (total - saldo).max(0.0);

    Ok(CobranzaResumen {
        comprobante_id,
        numero_comprobante,
        total,
        pagado: (pagado * 100.0).round() / 100.0,
        saldo: (saldo * 100.0).round() / 100.0,
        estado_pago,
        cuotas: core_get_cuotas(db, comprobante_id)?,
        pagos: core_get_pagos(db, comprobante_id)?,
    })
}

pub fn core_create_cuota(
    db: &mut Connection,
    comprobante_id: i64,
    payload: CreateCuotaPayload,
) -> Result<Cuota, String> {
    let monto = validar_monto(payload.monto)?;
    let fecha_vencimiento = parse_fecha_emision_iso(&payload.fecha_vencimiento)?;
    let total = total_comprobante(db, comprobante_id)?;
    let ya_programado = suma_cuotas(db, comprobante_id)?;

    if ya_programado + monto > total + TOLERANCIA_MONTO {
        return Err(format!(
            "La suma de cuotas ({:.2}) supera el total del comprobante ({:.2}).",
            ya_programado + monto,
            total
        ));
    }

    let numero = match payload.numero {
        Some(n) if n > 0 => n,
        Some(_) => return Err("El número de cuota debe ser mayor a cero.".to_string()),
        None => db
            .query_row(
                "SELECT COALESCE(MAX(numero), 0) + 1 FROM cuotas WHERE comprobante_id = ?1",
                params![comprobante_id],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|e| e.to_string())?,
    };

    let tx = db.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento) \
         VALUES (?1, ?2, ?3, ?4)",
        params![comprobante_id, numero, monto, fecha_vencimiento],
    )
    .map_err(|e| format!("No se pudo crear la cuota: {e}"))?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(|e| e.to_string())?;

    core_get_cuota(db, id)
}

pub fn core_delete_cuota(db: &Connection, id: i64) -> Result<(), String> {
    let existe: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM cuotas WHERE id = ?1)",
            params![id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    if !existe {
        return Err(format!("La cuota {id} no existe."));
    }

    let pagos_imputados: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM pagos WHERE cuota_id = ?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    if pagos_imputados > 0 {
        return Err(
            "No se puede eliminar una cuota que ya tiene pagos registrados. \
             Elimina primero los pagos."
                .to_string(),
        );
    }

    db.execute("DELETE FROM cuotas WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn core_create_pago(
    db: &mut Connection,
    comprobante_id: i64,
    payload: CreatePagoPayload,
) -> Result<Pago, String> {
    let monto = validar_monto(payload.monto)?;
    let metodo_pago = payload.metodo_pago.trim().to_string();
    if metodo_pago.is_empty() {
        return Err("El método de pago es obligatorio.".to_string());
    }

    let fecha_pago = normalizar_fecha_pago(payload.fecha_pago.as_deref())?;
    let caja_id = payload.caja_id;
    let (_, saldo) = saldo_comprobante(db, comprobante_id)?;

    if monto > saldo + TOLERANCIA_MONTO {
        return Err(format!(
            "El pago ({monto:.2}) excede el saldo pendiente ({saldo:.2}) del comprobante."
        ));
    }

    if let Some(cuota_id) = payload.cuota_id {
        let pertenece: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM cuotas WHERE id = ?1 AND comprobante_id = ?2)",
                params![cuota_id, comprobante_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if !pertenece {
            return Err(format!(
                "La cuota {cuota_id} no pertenece al comprobante {comprobante_id}."
            ));
        }
    }

    let tx = db.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO pagos (comprobante_id, cuota_id, monto, fecha_pago, metodo_pago, referencia, nota) \
         VALUES (?1, ?2, ?3, COALESCE(?4, datetime('now')), ?5, ?6, ?7)",
        params![
            comprobante_id,
            payload.cuota_id,
            monto,
            fecha_pago,
            metodo_pago,
            payload.referencia.filter(|r| !r.trim().is_empty()),
            payload.nota.filter(|n| !n.trim().is_empty()),
        ],
    )
    .map_err(|e| format!("No se pudo registrar el pago: {e}"))?;
    let id = tx.last_insert_rowid();

    // Registrar el cobro en la caja física que originó el pago (o Admin).
    let caja_id = match caja_id {
        Some(id) => Some(id),
        None => crate::models::cash::core_caja_admin(&tx).ok().map(|c| c.id),
    };
    if let Some(caja_id) = caja_id {
        if let Ok(Some(sesion_id)) = tx
            .query_row(
                "SELECT id FROM cajas_sesiones
                 WHERE estado = 'abierta' AND caja_id = ?1
                 ORDER BY id DESC LIMIT 1",
                params![caja_id],
                |r| r.get::<_, i64>(0),
            )
            .optional()
        {
            let nro_comp: String = tx
                .query_row(
                    "SELECT numero_comprobante FROM comprobantes WHERE id = ?1",
                    params![comprobante_id],
                    |r| r.get(0),
                )
                .unwrap_or_else(|_| format!("#{comprobante_id}"));
            let metodo_caja = crate::models::cash::normalizar_metodo_caja(&metodo_pago);
            let motivo = format!("Cobro abono cuota - Comprobante {nro_comp}");
            let _ = tx.execute(
                "INSERT INTO cajas_movimientos (sesion_id, tipo, origen, metodo_pago, monto, comprobante_id, motivo) \
                 VALUES (?1, 'ingreso', 'pago', ?2, ?3, ?4, ?5)",
                params![sesion_id, metodo_caja, monto, comprobante_id, motivo],
            );
        }
    }

    tx.commit().map_err(|e| e.to_string())?;

    core_get_pago(db, id)
}

pub fn core_delete_pago(db: &Connection, id: i64) -> Result<(), String> {
    let filas = db
        .execute("DELETE FROM pagos WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    if filas == 0 {
        return Err(format!("El pago {id} no existe."));
    }
    Ok(())
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_cobranza(id: i64, state: State<'_, AppState>) -> Result<CobranzaResumen, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_cobranza(db, id)
}

#[tauri::command]
pub fn create_cuota(
    id: i64,
    payload: CreateCuotaPayload,
    state: State<'_, AppState>,
) -> Result<Cuota, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_create_cuota(db, id, payload)
}

#[tauri::command]
pub fn delete_cuota(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_delete_cuota(db, id)
}

#[tauri::command]
pub fn create_pago(
    id: i64,
    payload: CreatePagoPayload,
    state: State<'_, AppState>,
) -> Result<Pago, String> {
    let mut db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_mut().ok_or("Database not initialized.")?;
    core_create_pago(db, id, payload)
}

#[tauri::command]
pub fn delete_pago(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_delete_pago(db, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::obtener_migraciones;

    fn db_prueba() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        obtener_migraciones().to_latest(&mut conn).unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO tipos_pago (codigo, descripcion) VALUES ('Credito', 'Crédito')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, estado_pago, total, forma_pago) \
             VALUES ('2026-10-28', 'CLIENTE', 'F001-00000001', 'pendiente', 100.0, 'Credito')",
            [],
        )
        .unwrap();
        conn
    }

    fn comprobante_id(conn: &Connection) -> i64 {
        conn.query_row("SELECT id FROM comprobantes LIMIT 1", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn crear_pago_recalcula_saldo_y_estado() {
        let mut conn = db_prueba();
        let id = comprobante_id(&conn);

        let pago = core_create_pago(
            &mut conn,
            id,
            CreatePagoPayload {
                cuota_id: None,
                monto: 30.0,
                fecha_pago: Some("2026-10-29".into()),
                metodo_pago: "Efectivo".into(),
                referencia: None,
                nota: None,
                caja_id: None,
            },
        )
        .unwrap();
        assert_eq!(pago.monto, 30.0);
        assert_eq!(pago.fecha_pago, "2026-10-29");

        let resumen = core_get_cobranza(&conn, id).unwrap();
        assert_eq!(resumen.pagado, 30.0);
        assert_eq!(resumen.saldo, 70.0);
        assert_eq!(resumen.estado_pago, "parcial");

        core_create_pago(
            &mut conn,
            id,
            CreatePagoPayload {
                cuota_id: None,
                monto: 70.0,
                fecha_pago: None,
                metodo_pago: "Yape".into(),
                referencia: Some("OP-1".into()),
                nota: None,
                caja_id: None,
            },
        )
        .unwrap();

        let resumen = core_get_cobranza(&conn, id).unwrap();
        assert_eq!(resumen.saldo, 0.0);
        assert_eq!(resumen.estado_pago, "pagado");
    }

    #[test]
    fn rechaza_pago_que_excede_el_saldo() {
        let mut conn = db_prueba();
        let id = comprobante_id(&conn);

        let error = core_create_pago(
            &mut conn,
            id,
            CreatePagoPayload {
                cuota_id: None,
                monto: 120.0,
                fecha_pago: None,
                metodo_pago: "Efectivo".into(),
                referencia: None,
                nota: None,
                caja_id: None,
            },
        )
        .unwrap_err();

        assert!(error.contains("excede el saldo"));
    }

    #[test]
    fn cuotas_se_marcan_pagadas_y_no_se_borran_con_pagos() {
        let mut conn = db_prueba();
        let id = comprobante_id(&conn);

        let cuota = core_create_cuota(
            &mut conn,
            id,
            CreateCuotaPayload {
                numero: None,
                monto: 100.0,
                fecha_vencimiento: "2026-11-28".into(),
            },
        )
        .unwrap();
        assert_eq!(cuota.numero, 1);
        assert_eq!(cuota.estado, "pendiente");

        core_create_pago(
            &mut conn,
            id,
            CreatePagoPayload {
                cuota_id: Some(cuota.id),
                monto: 100.0,
                fecha_pago: Some("2026-11-28".into()),
                metodo_pago: "Transferencia".into(),
                referencia: Some("TRX-9".into()),
                nota: None,
                caja_id: None,
            },
        )
        .unwrap();

        let cuotas = core_get_cuotas(&conn, id).unwrap();
        assert_eq!(cuotas.len(), 1);
        assert_eq!(cuotas[0].estado, "pagado");
        assert_eq!(cuotas[0].monto_pagado, 100.0);

        let error = core_delete_cuota(&conn, cuota.id).unwrap_err();
        assert!(error.contains("ya tiene pagos"));
    }

    #[test]
    fn no_permite_programar_cuotas_por_encima_del_total() {
        let mut conn = db_prueba();
        let id = comprobante_id(&conn);

        core_create_cuota(
            &mut conn,
            id,
            CreateCuotaPayload {
                numero: None,
                monto: 80.0,
                fecha_vencimiento: "2026-11-28".into(),
            },
        )
        .unwrap();

        let error = core_create_cuota(
            &mut conn,
            id,
            CreateCuotaPayload {
                numero: None,
                monto: 30.0,
                fecha_vencimiento: "2026-12-28".into(),
            },
        )
        .unwrap_err();

        assert!(error.contains("supera el total"));
    }

    #[test]
    fn eliminar_pago_restaura_el_saldo() {
        let conn = db_prueba();
        let id = comprobante_id(&conn);

        conn.execute(
            "INSERT INTO pagos (comprobante_id, monto, metodo_pago) VALUES (?1, 40.0, 'Efectivo')",
            params![id],
        )
        .unwrap();
        let pago_id = conn.last_insert_rowid();

        core_delete_pago(&conn, pago_id).unwrap();

        let resumen = core_get_cobranza(&conn, id).unwrap();
        assert_eq!(resumen.pagado, 0.0);
        assert_eq!(resumen.saldo, 100.0);
        assert_eq!(resumen.estado_pago, "pendiente");
    }

    #[test]
    fn un_contado_saldado_sin_abonos_expone_saldo_cero() {
        let conn = db_prueba();
        conn.execute(
            "INSERT OR IGNORE INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Contado')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, estado_pago, total, forma_pago) \
             VALUES ('2026-10-28', 'CLIENTE', 'B001-00000001', 'pagado', 50.0, 'Contado')",
            [],
        )
        .unwrap();
        let id = conn.last_insert_rowid();

        let resumen = core_get_cobranza(&conn, id).unwrap();
        assert_eq!(resumen.estado_pago, "pagado");
        assert_eq!(resumen.pagado, 50.0);
        assert_eq!(resumen.saldo, 0.0);
        assert!(resumen.pagos.is_empty());
    }
}
