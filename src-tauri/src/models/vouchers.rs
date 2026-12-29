use crate::validaciones::{
    normalizar_fecha_hora, parse_fecha_emision_iso, validar_comprobante, DatosValidacion,
};
use crate::xml_builder::{
    canonicalize_signed_info, canonicalize_xml, generate_xml, hash_xml_sha256, items_de_venta,
    remove_signature, totales_de, FacturaCuota, FacturaPayload, ItemVenta, Monto, TotalesDocumento,
};
use crate::sunat::EstadoSunat;
use crate::AppState;
use base64::{engine::general_purpose, Engine as _};
use criptor::{parse_pkcs12, sign_hash_with_key};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use super::cash::core_vincular_venta_a_caja_activa;
use super::customers::{CLIENTES_VARIOS_NOMBRE, CLIENTES_VARIOS_NUM_DOC};
use super::series::is_valid_serie;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Voucher {
    pub id: i64,
    pub fecha_de_emision: String,
    pub cliente: String,
    pub numero_comprobante: String,
    pub estado_validez: String,
    pub estado_pago: String,
    pub moneda: String,
    /// Tipo de cambio a soles; `None` para comprobantes emitidos en soles.
    pub tipo_cambio: Option<f64>,
    pub gravado: f64,
    pub igv: f64,
    pub total: f64,
    /// Saldo pendiente de cobro; `None` en comprobantes antiguos sin el dato.
    pub monto_neto_pendiente: Option<f64>,
    pub estado: bool,
    pub hash_cpe: Option<String>,
    pub estado_sunat: i64,
    pub codigo_cdr: Option<String>,
    pub descripcion_cdr: Option<String>,
    #[serde(default = "forma_pago_default")]
    pub forma_pago: String,
    pub fecha_vencimiento: Option<String>,
}

/// Línea de detalle de un comprobante.
///
/// Las notas de venta no guardan XML firmado ni escriben en
/// `comprobantes_detalles`; sus líneas viven en la comanda de restaurante
/// asociada (`comandas.comprobante_id`). Este struct unifica ambos orígenes
/// para que la previsualización pueda mostrar el detalle real.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VoucherDetalle {
    pub descripcion: String,
    pub cantidad: f64,
    pub precio_unitario: f64,
    pub total: f64,
    pub unidad: String,
    /// Código de afectación del catálogo 07 de SUNAT.
    pub afectacion: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateVoucherPayload {
    pub fecha_de_emision: String,
    pub cliente: String,
    pub numero_comprobante: String,
    pub serie: String,
    pub correlativo: i64,
    /// Código de local anexo del emisor (catálogo 22 de SUNAT). Si un payload
    /// antiguo no lo envía, se usa "0000" (oficina principal).
    #[serde(default = "establecimiento_default")]
    pub establecimiento: String,
    pub tipo_comprobante: String,
    pub moneda: String,
    /// Tipo de cambio a soles. Obligatorio cuando `moneda` no es `PEN`.
    #[serde(default)]
    pub tipo_cambio: Option<Monto>,
    pub estado_pago: Option<String>,
    /// Importe que el cliente deja como pago inicial al emitir (0 si no hay).
    #[serde(default)]
    pub pago_inicial: Option<Monto>,
    /// Medio del pago inicial (texto libre: Efectivo, Yape, Transferencia...).
    #[serde(default = "metodo_pago_default")]
    pub metodo_pago: String,
    /// Forma de pago SUNAT: "Contado" o "Credito".
    #[serde(default = "forma_pago_default")]
    pub forma_pago: String,
    /// Fecha de vencimiento ("YYYY-MM-DD" o "DD/MM/YYYY") si aplica.
    #[serde(default)]
    pub fecha_vencimiento: Option<String>,
    // Campos para validaciones SUNAT
    pub emisor_ruc: String,
    pub emisor_razon_social: String,
    pub emisor_ubigeo: String,
    pub emisor_direccion: String,
    pub receptor_tipo_doc: String,
    pub receptor_num_doc: String,
    pub tipo_operacion: String,
    /// Bytes del certificado PKCS#12. En una caja se omiten: el nodo servidor
    /// completa el payload con su propio certificado antes de firmar.
    #[serde(default)]
    pub p12_bytes: Vec<u8>,
    #[serde(default)]
    pub p12_password: String,
    /// Tarifa vigente del ICBPER por bolsa. La envía el frontend desde Ajustes para
    /// que el importe que vio el usuario sea el mismo que se declara ante SUNAT; si
    /// no viene (payloads antiguos) se usa S/ 0.50.
    #[serde(default = "tasa_icbper_default")]
    pub tasa_icbper: f64,
    /// Las líneas tal como las capturó el usuario: precios con IGV incluido y la
    /// afectación de cada ítem. Los totales del comprobante no se reciben, se derivan
    /// de aquí para que el frontend no pueda declarar una base que no cuadre con sus
    /// propias líneas.
    pub items: Vec<ItemVenta>,
    /// Cronograma de cuotas cuando la venta se realiza al crédito.
    #[serde(default)]
    pub cuotas: Vec<CreateCuotaItem>,
    /// Caja física que origina la venta, para vincularla al turno correcto.
    #[serde(default)]
    pub caja_id: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CreateCuotaItem {
    pub numero: i64,
    pub monto: f64,
    pub fecha_vencimiento: String,
}

/// Tarifa por defecto del ICBPER (S/ 0.50 por bolsa), usada si el payload no la trae.
fn tasa_icbper_default() -> f64 {
    0.5
}

/// Código de local anexo por defecto: oficina principal.
fn establecimiento_default() -> String {
    "0000".to_string()
}

fn forma_pago_default() -> String {
    "Contado".to_string()
}

fn metodo_pago_default() -> String {
    "Efectivo".to_string()
}

// --- CORE LOGIC ---

/// Devuelve el siguiente correlativo disponible para una serie, tomado de la
/// tabla `series.numero_actual` (fuente de verdad para la numeración).
pub fn core_next_correlativo(db: &Connection, serie: &str) -> Result<i64, String> {
    db.query_row(
        "SELECT numero_actual FROM series WHERE codigo = ?1 AND activo = 1",
        params![serie.to_uppercase()],
        |row| row.get(0),
    )
    .map_err(|e| format!("La serie {serie} no existe en la base de datos: {e}"))
}

pub fn core_get_vouchers(db: &Connection) -> Result<Vec<Voucher>, String> {
    let mut stmt = db
        .prepare(
            "SELECT id, fecha_de_emision, cliente, numero_comprobante, estado_validez, estado_pago, moneda, tipo_cambio, gravado, igv, total, monto_neto_pendiente, estado, hash_cpe, estado_sunat, codigo_cdr, descripcion_cdr, forma_pago, fecha_vencimiento FROM comprobantes WHERE estado = 1 ORDER BY numero_comprobante DESC",
        )
        .map_err(|e| e.to_string())?;

    let voucher_iter = stmt
        .query_map([], |row| {
            Ok(Voucher {
                id: row.get(0)?,
                fecha_de_emision: row.get(1)?,
                cliente: row.get(2)?,
                numero_comprobante: row.get(3)?,
                estado_validez: row.get(4)?,
                estado_pago: row.get(5)?,
                moneda: row.get(6)?,
                tipo_cambio: row.get(7)?,
                gravado: row.get(8)?,
                igv: row.get(9)?,
                total: row.get(10)?,
                monto_neto_pendiente: row.get(11)?,
                estado: row.get(12)?,
                hash_cpe: row.get(13)?,
                estado_sunat: row.get(14)?,
                codigo_cdr: row.get(15)?,
                descripcion_cdr: row.get(16)?,
                forma_pago: row.get(17).unwrap_or_else(|_| "Contado".to_string()),
                fecha_vencimiento: row.get(18).unwrap_or(None),
            })
        })
        .map_err(|e| e.to_string())?;

    let mut vouchers = Vec::new();
    for voucher in voucher_iter {
        vouchers.push(voucher.map_err(|e| e.to_string())?);
    }
    Ok(vouchers)
}

/// Obtiene las líneas de un comprobante.
///
/// Primero intenta `comprobantes_detalles`. Si no hay filas (caso de las notas
/// de venta emitidas desde restaurante), recurre a los detalles de la comanda
/// vinculada al comprobante. En ese caso el precio de la comanda ya incluye
/// IGV y la afectación es siempre gravada (`10`).
pub fn core_get_voucher_detalles(
    db: &Connection,
    voucher_id: i64,
) -> Result<Vec<VoucherDetalle>, String> {
    let mut stmt = db
        .prepare(
            "SELECT COALESCE(NULLIF(cd.descripcion, ''), p.nombre, 'Producto'),
                    cd.cantidad, cd.precio_unitario, cd.total,
                    COALESCE(p.codigo_unidad, 'NIU'), cd.afectacion_venta
             FROM comprobantes_detalles cd
             LEFT JOIN productos p ON p.id = cd.producto_id
             WHERE cd.comprobante_id = ?1
             ORDER BY cd.id",
        )
        .map_err(|e| e.to_string())?;

    let detalles = stmt
        .query_map(params![voucher_id], |row| {
            Ok(VoucherDetalle {
                descripcion: row.get(0)?,
                cantidad: row.get(1)?,
                precio_unitario: row.get(2)?,
                total: row.get(3)?,
                unidad: row.get(4)?,
                afectacion: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect::<Vec<_>>();

    if !detalles.is_empty() {
        return Ok(detalles);
    }

    // Fallback retrocompatible para bases con comandas de restaurante legacy
    let existe_comandas: bool = db
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'comandas'",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false);

    if existe_comandas {
        if let Ok(mut stmt) = db.prepare(
            "SELECT COALESCE(p.nombre, 'Producto'), d.cantidad, d.precio_unitario, d.importe
             FROM comandas_detalles d
             JOIN comandas c ON c.id = d.comanda_id
             LEFT JOIN productos p ON p.id = d.producto_id
             WHERE c.comprobante_id = ?1 AND d.estado != 'anulado'
             ORDER BY d.id",
        ) {
            let detalles: Vec<VoucherDetalle> = stmt
                .query_map(params![voucher_id], |row| {
                    Ok(VoucherDetalle {
                        descripcion: row.get(0)?,
                        cantidad: row.get(1)?,
                        precio_unitario: row.get(2)?,
                        total: row.get(3)?,
                        unidad: "NIU".to_string(),
                        afectacion: "10".to_string(),
                    })
                })
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();

            if !detalles.is_empty() {
                return Ok(detalles);
            }
        }
    }

    Ok(Vec::new())
}

/// Resultado de validar un payload de comprobante y armar su documento UBL.
///
/// Es la parte común entre registrar (`core_create_voucher`) y previsualizar
/// (`core_preview_voucher_hash`): así el XML —y por tanto el digest que alimenta
/// el QR— es exactamente el mismo en ambos caminos.
struct FacturaPreparada {
    f_payload: FacturaPayload,
    fecha_emision: String,
    fecha_de_emision_db: String,
    fecha_vencimiento: Option<String>,
    forma_pago: String,
    estado_pago: String,
    monto_neto_pendiente: Option<Monto>,
    pago_inicial: f64,
    totales: TotalesDocumento,
    tipo_cambio: Option<Monto>,
}

/// UBL 2.1 no admite los tags del receptor vacíos. Cuando el cliente es el
/// genérico "Clientes Varios" (documento '-', sin número o sin nombre), se
/// completan automáticamente con los valores que SUNAT acepta: catálogo 06 = '0',
/// número '0' y razón social 'CLIENTES VARIOS'. Se aplica ANTES de validar y de
/// renderizar para que la vista previa y el registro firmen el mismo XML.
fn normalizar_receptor_clientes_varios(
    tipo: &str,
    numero: &str,
    nombre: &str,
) -> (String, String, String) {
    let tipo = tipo.trim();
    let numero = numero.trim();
    let nombre = nombre.trim();

    let es_varios = tipo.is_empty()
        || tipo == "-"
        || tipo == "0"
        || numero.is_empty()
        || numero == CLIENTES_VARIOS_NUM_DOC
        || nombre.eq_ignore_ascii_case(CLIENTES_VARIOS_NOMBRE)
        || nombre.eq_ignore_ascii_case("Sin Nombre");

    if es_varios {
        (
            "0".to_string(),
            "0".to_string(),
            CLIENTES_VARIOS_NOMBRE.to_string(),
        )
    } else {
        (tipo.to_string(), numero.to_string(), nombre.to_string())
    }
}

/// Valida el payload y construye el documento UBL que se va a firmar.
///
/// No toca la base de datos ni el certificado: solo reglas de negocio, totales
/// y el XML sin firma. Es determinista respecto al payload (incluida la hora de
/// emisión), requisito para que el digest de la vista previa coincida con el
/// del comprobante registrado.
fn preparar_factura(payload: &CreateVoucherPayload) -> Result<FacturaPreparada, String> {
    if !is_valid_serie(&payload.serie, &payload.tipo_comprobante) {
        return Err(format!(
            "La serie {} no es válida para el tipo de comprobante {}.",
            payload.serie, payload.tipo_comprobante
        ));
    }

    // --- Validaciones de Reglas de Negocio SUNAT ---
    // Las líneas se normalizan primero: de ahí salen la base imponible, el IGV de
    // cada ítem y los totales, todos con el mismo criterio (`tributo_de`).
    let items = items_de_venta(payload.items.clone(), payload.tasa_icbper)?;
    if items.is_empty() {
        return Err("Un comprobante no puede emitirse sin ítems.".into());
    }
    let totales = totales_de(&items);

    let (receptor_tipo_doc, receptor_num_doc, cliente_receptor) =
        normalizar_receptor_clientes_varios(
            &payload.receptor_tipo_doc,
            &payload.receptor_num_doc,
            &payload.cliente,
        );

    let datos = DatosValidacion {
        tipo_comprobante: &payload.tipo_comprobante,
        emisor_ruc: &payload.emisor_ruc,
        receptor_tipo_doc: &receptor_tipo_doc,
        receptor_num_doc: &receptor_num_doc,
        total_gravado: totales.base_gravada,
        total_igv: totales.igv,
        total_pagar: totales.total_pagar,
        op_exoneradas: totales.base_no_gravada,
        op_icbper: totales.icbper,
        fecha_emision: &payload.fecha_de_emision,
        tipo_operacion: &payload.tipo_operacion,
        lineas_gravadas: totales.lineas_gravadas,
    };
    validar_comprobante(&datos)?;
    // ------------------------------------------------

    // --- ORQUESTACIÓN DE FIRMA XML ---
    // `cbc:IssueDate` es de tipo `xs:date`, así que debe ir siempre en `YYYY-MM-DD`.
    // La fecha que se guarda en la BD conserva la hora y también queda en ISO.
    let fecha_emision = parse_fecha_emision_iso(&payload.fecha_de_emision)?;
    let fecha_de_emision_db = normalizar_fecha_hora(&payload.fecha_de_emision)?;

    // Un comprobante en moneda extranjera debe declarar el tipo de cambio a soles.
    // En soles no aplica y se omite del XML.
    let tipo_cambio = match (payload.moneda.as_str(), payload.tipo_cambio) {
        ("PEN", _) => None,
        (_, Some(rate)) if rate.0 > 0.0 => Some(rate),
        _ => {
            return Err(format!(
                "Debe indicar un tipo de cambio mayor a 0 para el comprobante en {}.",
                payload.moneda
            ))
        }
    };

    // SUNAT exige que el XML declare el código de local anexo del emisor.
    let establecimiento = payload.establecimiento.trim().to_string();
    if establecimiento.len() != 4 || !establecimiento.chars().all(|c| c.is_ascii_digit()) {
        return Err(
            "El código de establecimiento debe tener 4 dígitos (por ejemplo, 0000).".into(),
        );
    }

    // Normalizar forma de pago ("Contado" o "Credito")
    let forma_pago = if payload.forma_pago.trim().eq_ignore_ascii_case("credito") {
        "Credito".to_string()
    } else {
        "Contado".to_string()
    };

    let fecha_vencimiento = if forma_pago == "Credito" {
        let fv = payload
            .fecha_vencimiento
            .as_deref()
            .unwrap_or(&payload.fecha_de_emision);
        Some(parse_fecha_emision_iso(fv).unwrap_or_else(|_| fecha_emision.clone()))
    } else {
        payload
            .fecha_vencimiento
            .as_deref()
            .and_then(|fv| parse_fecha_emision_iso(fv).ok())
    };

    // Estado de pago solicitado por el frontend, corregido con el pago inicial:
    // un abono menor al total deja la venta en 'parcial' y uno que cubre el
    // total la deja en 'pagado', sin importar lo que se haya enviado.
    let estado_pago_solicitado = payload
        .estado_pago
        .clone()
        .unwrap_or_else(|| "pendiente".to_string());
    if !matches!(
        estado_pago_solicitado.as_str(),
        "pendiente" | "parcial" | "pagado"
    ) {
        return Err(format!("Estado de pago inválido: {estado_pago_solicitado}"));
    }

    let pago_inicial = payload
        .pago_inicial
        .map(|m| (m.0 * 100.0).round() / 100.0)
        .unwrap_or(0.0);
    if !pago_inicial.is_finite() || pago_inicial < 0.0 {
        return Err("El pago inicial no puede ser negativo.".to_string());
    }
    if pago_inicial > totales.total_pagar + 0.005 {
        return Err(format!(
            "El pago inicial ({pago_inicial:.2}) supera el total del comprobante ({:.2}).",
            totales.total_pagar
        ));
    }

    let estado_pago = if pago_inicial <= 0.0 {
        estado_pago_solicitado
    } else if pago_inicial + 0.005 >= totales.total_pagar {
        "pagado".to_string()
    } else {
        "parcial".to_string()
    };

    // Saldo que se declara en el XML; los triggers de cobranza lo mantendrán al
    // día con cada abono posterior. Las ventas al contado sin abono digitado se
    // consideran cobradas en el acto y quedan saldadas (0.00).
    let monto_neto_pendiente = if estado_pago == "pagado" && pago_inicial <= 0.0 {
        Some(0.0.into())
    } else {
        Some((totales.total_pagar - pago_inicial).max(0.0).into())
    };

    let f_cuotas: Vec<FacturaCuota> = if forma_pago == "Credito" {
        payload
            .cuotas
            .iter()
            .map(|c| {
                let fv = parse_fecha_emision_iso(&c.fecha_vencimiento).unwrap_or_else(|_| {
                    fecha_vencimiento
                        .clone()
                        .unwrap_or_else(|| fecha_emision.clone())
                });
                FacturaCuota {
                    codigo: format!("Cuota{:03}", c.numero),
                    monto: Monto(c.monto),
                    fecha_vencimiento: fv,
                }
            })
            .collect()
    } else {
        Vec::new()
    };

    // La hora de emisión viaja en `fecha_de_emision`; no se toma del reloj para
    // que la vista previa y el registro produzcan el mismo XML (y el mismo
    // digest). Así el QR de la boleta/factura no cambia entre ambos pasos.
    let hora_emision = fecha_de_emision_db
        .split_whitespace()
        .nth(1)
        .map(|hora| format!("{hora}:00"))
        .unwrap_or_else(|| "00:00:00".to_string());

    let f_payload = FacturaPayload {
        hash_xml: String::new(),
        firma: String::new(),
        certificado: String::new(),
        serie: payload.serie.clone(),
        correlativo: format!("{:08}", payload.correlativo),
        establecimiento,
        fecha_emision: fecha_emision.clone(),
        hora_emision,
        forma_pago: forma_pago.clone(),
        fecha_vencimiento: fecha_vencimiento.clone(),
        monto_neto_pendiente,
        tipo_comprobante: payload.tipo_comprobante.clone(),
        tipo_operacion: payload.tipo_operacion.clone(),
        moneda: payload.moneda.clone(),
        tipo_cambio,
        emisor_ruc: payload.emisor_ruc.clone(),
        emisor_razon_social: payload.emisor_razon_social.clone(),
        emisor_ubigeo: payload.emisor_ubigeo.clone(),
        emisor_direccion: payload.emisor_direccion.clone(),
        cliente_tipo_doc: receptor_tipo_doc,
        cliente_num_doc: receptor_num_doc,
        cliente_nombre: cliente_receptor,
        // `LineExtensionAmount` es la suma de las bases de todas las líneas, con
        // IGV incluido el de las exoneradas e inafectas.
        total_gravado: totales.base_total.into(),
        total_igv: totales.igv.into(),
        total_pagar: totales.total_pagar.into(),
        items,
        cuotas: f_cuotas,
        tipo_nota: None,
        motivo: None,
        doc_referencia_numero: None,
        doc_referencia_tipo: None,
    };

    Ok(FacturaPreparada {
        f_payload,
        fecha_emision,
        fecha_de_emision_db,
        fecha_vencimiento,
        forma_pago,
        estado_pago,
        monto_neto_pendiente,
        pago_inicial,
        totales,
        tipo_cambio,
    })
}

/// Calcula el digest SHA-256 del XML sin firmar de un comprobante que todavía
/// no se ha registrado. Es lo que alimenta el QR de la vista previa: el mismo
/// valor que `core_create_voucher` guardará en `hash_cpe` al confirmar.
pub fn core_preview_voucher_hash(payload: CreateVoucherPayload) -> Result<String, String> {
    if payload.tipo_comprobante == "NV"
        || payload.serie.to_uppercase().starts_with("NV")
        || payload.serie.to_uppercase().starts_with('N')
    {
        return Ok(format!("NV-{}", payload.numero_comprobante));
    }
    let preparada = preparar_factura(&payload)?;
    let raw_xml = generate_xml(&preparada.f_payload)?;
    let c14n_xml = canonicalize_xml(&raw_xml)?;
    Ok(hash_xml_sha256(&c14n_xml))
}

fn insertar_detalles_comprobante(
    tx: &rusqlite::Transaction,
    comprobante_id: i64,
    items: &[ItemVenta],
) -> Result<(), String> {
    for item in items {
        let producto_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM productos WHERE nombre = ?1 LIMIT 1",
                params![item.descripcion],
                |row| row.get(0),
            )
            .ok();

        let igv_linea = if item.afectacion == "10" {
            let base = item.total.0 / 1.18;
            (item.total.0 - base).max(0.0)
        } else {
            0.0
        };

        tx.execute(
            "INSERT INTO comprobantes_detalles (comprobante_id, producto_id, descripcion, cantidad, precio_unitario, afectacion_venta, igv, total) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                comprobante_id,
                producto_id,
                item.descripcion,
                item.cantidad.0,
                item.precio_unitario.0,
                item.afectacion,
                igv_linea,
                item.total.0,
            ],
        )
        .map_err(|e| format!("No se pudo registrar la línea del comprobante: {e}"))?;
    }
    Ok(())
}

fn core_create_nota_venta(
    db: &mut Connection,
    payload: CreateVoucherPayload,
) -> Result<Voucher, String> {
    if !is_valid_serie(&payload.serie, "NV") {
        return Err(format!(
            "La serie {} no es válida para Nota de Venta.",
            payload.serie
        ));
    }

    let items = items_de_venta(payload.items.clone(), payload.tasa_icbper)?;
    if items.is_empty() {
        return Err("Una nota de venta no puede emitirse sin ítems.".into());
    }
    let totales = totales_de(&items);

    let fecha_emision = parse_fecha_emision_iso(&payload.fecha_de_emision)
        .unwrap_or_else(|_| payload.fecha_de_emision.clone());
    let fecha_de_emision_db = normalizar_fecha_hora(&payload.fecha_de_emision)
        .unwrap_or_else(|_| payload.fecha_de_emision.clone());

    let forma_pago = if payload.forma_pago.trim().is_empty() {
        "Contado".to_string()
    } else {
        payload.forma_pago.clone()
    };
    let pago_inicial = payload.pago_inicial.map(|m| m.0).unwrap_or(0.0);
    let (estado_pago, monto_neto_pendiente) = if forma_pago == "Credito" {
        let saldo = (totales.total_pagar - pago_inicial).max(0.0);
        if saldo == 0.0 {
            ("pagado".to_string(), None)
        } else if pago_inicial > 0.0 {
            ("parcial".to_string(), Some(Monto(saldo)))
        } else {
            ("pendiente".to_string(), Some(Monto(saldo)))
        }
    } else {
        ("pagado".to_string(), None)
    };

    let hash_cpe = format!("NV-{}", payload.numero_comprobante);

    let tx = db.transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, estado_pago, moneda, tipo_cambio, gravado, igv, total, forma_pago, monto_neto_pendiente, fecha_vencimiento, hash_cpe, xml_firmado, estado_sunat, estado_validez) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, NULL, ?14, ?15)",
        params![
            fecha_de_emision_db.clone(),
            payload.cliente,
            payload.numero_comprobante,
            estado_pago,
            payload.moneda,
            payload.tipo_cambio.map(|t| t.0),
            totales.base_gravada,
            totales.igv,
            totales.total_pagar,
            forma_pago,
            monto_neto_pendiente.map(|m| m.0),
            payload.fecha_vencimiento,
            hash_cpe,
            EstadoSunat::Aceptado.codigo(),
            EstadoSunat::Aceptado.validez(),
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = tx.last_insert_rowid();

    // Guardar detalles del comprobante de forma consistente en el core
    insertar_detalles_comprobante(&tx, id, &payload.items)?;

    // Guardar cuotas si la venta es al crédito
    if forma_pago == "Credito" {
        if !payload.cuotas.is_empty() {
            for cuota in &payload.cuotas {
                let fv = parse_fecha_emision_iso(&cuota.fecha_vencimiento).unwrap_or_else(|_| {
                    payload
                        .fecha_vencimiento
                        .clone()
                        .unwrap_or_else(|| fecha_emision.clone())
                });
                tx.execute(
                    "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento, estado) \
                     VALUES (?1, ?2, ?3, ?4, 'pendiente')",
                    params![id, cuota.numero, cuota.monto, fv],
                )
                .map_err(|e| format!("No se pudo registrar la cuota {}: {e}", cuota.numero))?;
            }
        } else if let Some(ref fv) = payload.fecha_vencimiento {
            let saldo_credito = (totales.total_pagar - pago_inicial).max(0.0);
            if saldo_credito > 0.0 {
                tx.execute(
                    "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento, estado) \
                     VALUES (?1, 1, ?2, ?3, 'pendiente')",
                    params![id, saldo_credito, fv],
                )
                .map_err(|e| format!("No se pudo registrar la cuota única de crédito: {e}"))?;
            }
        }
    }

    if pago_inicial > 0.0 {
        tx.execute(
            "INSERT INTO pagos (comprobante_id, monto, fecha_pago, metodo_pago, nota) \
             VALUES (?1, ?2, ?3, ?4, 'Pago inicial')",
            params![id, pago_inicial, fecha_emision.clone(), payload.metodo_pago],
        )
        .map_err(|e| format!("No se pudo registrar el pago inicial: {e}"))?;
    }

    // Avanza el número actual de la serie si el correlativo emitido lo supera.
    tx.execute(
        "UPDATE series SET numero_actual = ?1 WHERE codigo = ?2 AND numero_actual <= ?1",
        params![payload.correlativo + 1, payload.serie.to_uppercase()],
    )
    .map_err(|e| e.to_string())?;

    // Si hay una caja abierta, registrar el cobro en el arqueo del turno
    let monto_cobrado = if forma_pago == "Credito" || pago_inicial > 0.0 {
        pago_inicial
    } else {
        totales.total_pagar
    };
    if monto_cobrado > 0.0 {
        let _ = core_vincular_venta_a_caja_activa(
            &tx,
            id,
            &payload.numero_comprobante,
            &payload.cliente,
            monto_cobrado,
            &payload.metodo_pago,
            &payload.emisor_razon_social,
            payload.caja_id,
        );
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(Voucher {
        id,
        fecha_de_emision: fecha_de_emision_db,
        cliente: payload.cliente,
        numero_comprobante: payload.numero_comprobante,
        estado_validez: EstadoSunat::Aceptado.validez().to_string(),
        estado_pago,
        moneda: payload.moneda,
        tipo_cambio: payload.tipo_cambio.map(|t| t.0),
        gravado: totales.base_gravada,
        igv: totales.igv,
        total: totales.total_pagar,
        monto_neto_pendiente: monto_neto_pendiente.map(|m| m.0),
        forma_pago,
        fecha_vencimiento: payload.fecha_vencimiento,
        estado: true,
        hash_cpe: Some(hash_cpe),
        estado_sunat: EstadoSunat::Aceptado.codigo(),
        codigo_cdr: None,
        descripcion_cdr: None,
    })
}

/// Inserta un comprobante en la tabla `comprobantes` y avanza el correlativo de
/// su serie de forma atómica (transacción).
pub fn core_create_voucher(
    db: &mut Connection,
    payload: CreateVoucherPayload,
) -> Result<Voucher, String> {
    if payload.tipo_comprobante == "NV"
        || payload.serie.to_uppercase().starts_with("NV")
        || payload.serie.to_uppercase().starts_with('N')
    {
        return core_create_nota_venta(db, payload);
    }
    let FacturaPreparada {
        mut f_payload,
        fecha_emision,
        fecha_de_emision_db,
        fecha_vencimiento,
        forma_pago,
        estado_pago,
        monto_neto_pendiente,
        pago_inicial,
        totales,
        tipo_cambio,
    } = preparar_factura(&payload)?;

    let raw_xml = generate_xml(&f_payload)?;
    let c14n_xml = canonicalize_xml(&raw_xml)?;
    let hash_b64 = hash_xml_sha256(&c14n_xml);

    let (cert_info, private_key) = parse_pkcs12(&payload.p12_bytes, &payload.p12_password)
        .map_err(|e| format!("Error procesando el certificado: {}", e))?;

    if !cert_info.is_valid_now() {
        return Err("El certificado se encuentra vencido.".into());
    }

    f_payload.hash_xml = hash_b64.clone();
    f_payload.firma = "DUMMY".to_string();
    f_payload.certificado = cert_info.x509_base64.clone();

    let temp_xml = generate_xml(&f_payload)?;

    let c14n_signed_info = canonicalize_signed_info(&temp_xml)?;
    let hash_signed_info_b64 = hash_xml_sha256(&c14n_signed_info);

    let hash_array: [u8; 32] = general_purpose::STANDARD
        .decode(&hash_signed_info_b64)
        .map_err(|_| "Error decodificando hash base64".to_string())?
        .try_into()
        .map_err(|_| "Hash debe ser de 32 bytes".to_string())?;

    let firma_b64 = sign_hash_with_key(&private_key, &hash_array)
        .map_err(|e| format!("Error firmando XML: {}", e))?;

    f_payload.firma = firma_b64;

    let xml_firmado = generate_xml(&f_payload)?;

    // El digest se calculó sobre el documento sin `ds:Signature`. Recomputarlo sobre
    // el XML que realmente se envía detecta cualquier divergencia entre la
    // plantilla y el cálculo; sin esto, SUNAT respondería "Incorrect reference
    // digest value" sin más detalle.
    let digest_recalculado = hash_xml_sha256(&canonicalize_xml(&remove_signature(&xml_firmado)?)?);
    if digest_recalculado != hash_b64 {
        return Err(format!(
            "El digest del comprobante no es consistente con el XML firmado (esperado {hash_b64}, obtenido {digest_recalculado}). No se enviará a SUNAT."
        ));
    }

    let tx = db.transaction().map_err(|e| e.to_string())?;

    tx.execute(
        "INSERT INTO comprobantes (fecha_de_emision, cliente, numero_comprobante, estado_pago, moneda, tipo_cambio, gravado, igv, total, forma_pago, monto_neto_pendiente, fecha_vencimiento, hash_cpe, xml_firmado, estado_sunat) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            fecha_de_emision_db.clone(),
            payload.cliente,
            payload.numero_comprobante,
            estado_pago,
            payload.moneda,
            tipo_cambio.map(|t| t.0),
            totales.base_gravada,
            totales.igv,
            totales.total_pagar,
            forma_pago,
            monto_neto_pendiente.map(|m| m.0),
            fecha_vencimiento,
            hash_b64,
            xml_firmado,
            EstadoSunat::Pendiente.codigo()
        ],
    )
    .map_err(|e| e.to_string())?;

    let id = tx.last_insert_rowid();

    // Guardar detalles del comprobante de forma consistente en el core
    insertar_detalles_comprobante(&tx, id, &payload.items)?;

    // Guardar cuotas si la venta es al crédito
    if forma_pago == "Credito" {
        if !payload.cuotas.is_empty() {
            for cuota in &payload.cuotas {
                let fv = parse_fecha_emision_iso(&cuota.fecha_vencimiento).unwrap_or_else(|_| {
                    fecha_vencimiento
                        .clone()
                        .unwrap_or_else(|| fecha_emision.clone())
                });
                tx.execute(
                    "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento, estado) \
                     VALUES (?1, ?2, ?3, ?4, 'pendiente')",
                    params![id, cuota.numero, cuota.monto, fv],
                )
                .map_err(|e| format!("No se pudo registrar la cuota {}: {e}", cuota.numero))?;
            }
        } else if let Some(ref fv) = fecha_vencimiento {
            let saldo_credito = (totales.total_pagar - pago_inicial).max(0.0);
            if saldo_credito > 0.0 {
                tx.execute(
                    "INSERT INTO cuotas (comprobante_id, numero, monto, fecha_vencimiento, estado) \
                     VALUES (?1, 1, ?2, ?3, 'pendiente')",
                    params![id, saldo_credito, fv],
                )
                .map_err(|e| format!("No se pudo registrar la cuota única de crédito: {e}"))?;
            }
        }
    }

    // El pago inicial forma parte de la misma transacción: si algo falla no
    // queda un comprobante "parcial" sin su abono correspondiente.
    if pago_inicial > 0.0 {
        tx.execute(
            "INSERT INTO pagos (comprobante_id, monto, fecha_pago, metodo_pago, nota) \
             VALUES (?1, ?2, ?3, ?4, 'Pago inicial')",
            params![id, pago_inicial, fecha_emision.clone(), payload.metodo_pago],
        )
        .map_err(|e| format!("No se pudo registrar el pago inicial: {e}"))?;
    }

    // Avanza el número actual de la serie si el correlativo emitido lo supera.
    tx.execute(
        "UPDATE series SET numero_actual = ?1 WHERE codigo = ?2 AND numero_actual <= ?1",
        params![payload.correlativo + 1, payload.serie.to_uppercase()],
    )
    .map_err(|e| e.to_string())?;

    // Si hay una caja abierta, registrar el cobro en el arqueo del turno
    let monto_cobrado = if forma_pago == "Credito" || pago_inicial > 0.0 {
        pago_inicial
    } else {
        totales.total_pagar
    };
    if monto_cobrado > 0.0 {
        let _ = core_vincular_venta_a_caja_activa(
            &tx,
            id,
            &payload.numero_comprobante,
            &payload.cliente,
            monto_cobrado,
            &payload.metodo_pago,
            &payload.emisor_razon_social,
            payload.caja_id,
        );
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(Voucher {
        id,
        fecha_de_emision: fecha_de_emision_db,
        cliente: payload.cliente,
        numero_comprobante: payload.numero_comprobante,
        estado_validez: EstadoSunat::Pendiente.validez().to_string(),
        estado_pago,
        moneda: payload.moneda,
        tipo_cambio: tipo_cambio.map(|t| t.0),
        gravado: totales.base_gravada,
        igv: totales.igv,
        total: totales.total_pagar,
        monto_neto_pendiente: monto_neto_pendiente.map(|m| m.0),
        forma_pago,
        fecha_vencimiento,
        estado: true,
        hash_cpe: Some(hash_b64),
        estado_sunat: EstadoSunat::Pendiente.codigo(),
        codigo_cdr: None,
        descripcion_cdr: None,
    })
}

// --- TAURI COMMANDS ---

#[tauri::command]
pub fn get_next_correlativo(serie: String, state: State<'_, AppState>) -> Result<i64, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_next_correlativo(db, &serie)
}

#[tauri::command]
pub fn get_vouchers(state: State<'_, AppState>) -> Result<Vec<Voucher>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_vouchers(db)
}

#[tauri::command]
pub fn get_voucher_detalles(
    id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<VoucherDetalle>, String> {
    let db_guard = state.db.lock().map_err(|e| e.to_string())?;
    let db = db_guard.as_ref().ok_or("Database not initialized.")?;
    core_get_voucher_detalles(db, id)
}

/// Completa el payload con el certificado `.p12` configurado en este equipo.
///
/// El frontend ya no lee el archivo: en una caja el certificado vive únicamente
/// en el servidor. Tanto el comando IPC (nodo servidor) como la ruta HTTP (que
/// se ejecuta en el servidor) llaman aquí antes de firmar, de modo que el
/// comprobante se emite sin exigir internet ni el certificado en la caja.
///
/// Los payloads antiguos que ya traen bytes se respetan para no romper
/// compatibilidad.
/// Lee el certificado `.p12` y su contraseña desde la configuración local del
/// backend. Nunca deben venir del WebView en cada operación.
pub fn leer_certificado_local(app: &AppHandle) -> Result<(Vec<u8>, String), String> {
    let config = crate::config::load_device_config(app);
    let ruta = config
        .get("certificado_path")
        .map(|valor| valor.trim())
        .filter(|valor| !valor.is_empty())
        .ok_or_else(|| {
            "Este equipo no tiene un certificado digital (.p12) configurado. Configúralo en Ajustes de Empresa antes de emitir comprobantes.".to_string()
        })?;

    let bytes = std::fs::read(ruta)
        .map_err(|e| format!("No se pudo leer el certificado digital ({ruta}): {e}"))?;
    let password = config.get("clave_cert").cloned().unwrap_or_default();
    Ok((bytes, password))
}

pub fn completar_certificado(
    app: &AppHandle,
    mut payload: CreateVoucherPayload,
) -> Result<CreateVoucherPayload, String> {
    if !payload.p12_bytes.is_empty() {
        return Ok(payload);
    }

    let (bytes, password) = leer_certificado_local(app)?;
    payload.p12_bytes = bytes;
    payload.p12_password = password;
    Ok(payload)
}

/// Calcula el digest del comprobante sin registrarlo, para que la ventana de
/// vista previa pueda mostrar el QR desde el primer render.
#[tauri::command]
pub async fn preview_voucher_hash(payload: CreateVoucherPayload) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || core_preview_voucher_hash(payload))
        .await
        .map_err(|e| format!("La tarea de previsualización no se pudo ejecutar: {e}"))?
}

/// Registra el comprobante desde el frontend.
///
/// `core_create_voucher` es trabajo pesado y bloqueante: parsea el `.p12`,
/// canonicaliza el XML tres veces y firma con RSA. Como comando **síncrono**
/// Tauri lo ejecutaba en el hilo principal, que es el mismo que despacha la
/// respuesta del `invoke`; si ese hilo quedaba bloqueado, el frontend nunca
/// recibía respuesta y el botón se quedaba en «Generando...» para siempre.
///
/// Por eso el comando es `async` y delega en `spawn_blocking`, igual que hace
/// `api::run_db_task_mut` en la ruta HTTP: el hilo principal queda libre y el
/// invoke siempre resuelve (con `Ok` o con `Err`).
#[tauri::command]
pub async fn create_voucher(
    app: AppHandle,
    payload: CreateVoucherPayload,
) -> Result<Voucher, String> {
    let numero = payload.numero_comprobante.clone();
    log::info!("vouchers: create_voucher iniciado para {numero}");

    // El nodo que ejecuta el comando firma con su propio certificado. En el
    // servidor es el mismo equipo donde está configurado en Ajustes de Empresa.
    let payload = completar_certificado(&app, payload)?;

    let resultado = tauri::async_runtime::spawn_blocking(move || {
        let app_state = app.state::<AppState>();
        let mut db_guard = app_state.db.lock().map_err(|e| e.to_string())?;
        let db = db_guard.as_mut().ok_or("Database not initialized.")?;
        core_create_voucher(db, payload)
    })
    .await
    .map_err(|e| format!("La tarea de registro no se pudo ejecutar: {e}"))?;

    match &resultado {
        Ok(v) => log::info!(
            "vouchers: {} registrado con id {}",
            v.numero_comprobante,
            v.id
        ),
        Err(e) => log::error!("vouchers: create_voucher fallo para {numero}: {e}"),
    }

    resultado
}

#[cfg(test)]
mod tests {
    use super::{normalizar_receptor_clientes_varios, CreateVoucherPayload};
    use crate::models::customers::CLIENTES_VARIOS_NOMBRE;
    use crate::xml_builder::{generate_xml, items_de_venta};

    /// Reproduce el JSON que manda `VoucherModal.svelte`. Los importes viajan como
    /// números JS, así que un precio sin decimales llega como entero (`8`, no `8.0`)
    /// y antes fallaba con `invalid type: integer 8, expected un número o una cadena
    /// numérica`, abortando la creación del comprobante.
    ///
    /// El payload ya no lleva los totales: el backend los deduce de las líneas, que
    /// llegan con el importe con IGV incluido.
    #[test]
    fn el_payload_del_frontend_se_deserializa() {
        let json = r#"{
            "fecha_de_emision": "27/09/2026 00:00",
            "cliente": "CLIENTE DE PRUEBA SRL",
            "numero_comprobante": "F001-00000001",
            "serie": "F001",
            "correlativo": 1,
            "tipo_comprobante": "01",
            "moneda": "PEN",
            "estado_pago": "Pagado",
            "emisor_ruc": "20123456789",
            "emisor_razon_social": "EMPRESA DE PRUEBA SAC",
            "emisor_ubigeo": "150101",
            "emisor_direccion": "AV LIMA 123",
            "receptor_tipo_doc": "6",
            "receptor_num_doc": "20987654321",
            "tipo_operacion": "0101",
            "p12_bytes": [],
            "p12_password": "",
            "items": [
                { "unidad": "NIU", "cantidad": 8, "precio_unitario": 9.44, "total": 75.52,
                  "afectacion": "10", "descripcion": "PRODUCTO" }
            ]
        }"#;

        let payload: CreateVoucherPayload = serde_json::from_str(json).unwrap();

        assert_eq!(payload.fecha_de_emision, "27/09/2026 00:00");
        assert_eq!(payload.items[0].cantidad.0, 8.0);
        assert_eq!(payload.items[0].total.0, 75.52);

        // 75.52 con IGV incluido son 64.00 de base y 11.52 de IGV: el reparto lo hace
        // el backend a partir de la afectación, no el frontend.
        let items = items_de_venta(payload.items, 0.5).unwrap();
        assert_eq!(items[0].subtotal.to_string(), "64.00");
        assert_eq!(items[0].igv.to_string(), "11.52");
        assert_eq!(items[0].valor_unitario.to_string(), "8.00");
    }

    #[test]
    fn clientes_varios_se_autocompleta_para_el_xml() {
        let (tipo, numero, nombre) =
            normalizar_receptor_clientes_varios("-", "-", "CLIENTES VARIOS");
        assert_eq!(tipo, "0");
        assert_eq!(numero, "0");
        assert_eq!(nombre, CLIENTES_VARIOS_NOMBRE);

        // El cliente sin seleccionar también llega con campos vacíos desde la UI.
        let (tipo, numero, nombre) =
            normalizar_receptor_clientes_varios("0", "", "Clientes Varios");
        assert_eq!(
            (tipo.as_str(), numero.as_str(), nombre.as_str()),
            ("0", "0", CLIENTES_VARIOS_NOMBRE)
        );
    }

    #[test]
    fn un_cliente_identificado_no_se_modifica() {
        let (tipo, numero, nombre) =
            normalizar_receptor_clientes_varios("1", "12345678", "JUAN PEREZ");
        assert_eq!(
            (tipo.as_str(), numero.as_str(), nombre.as_str()),
            ("1", "12345678", "JUAN PEREZ")
        );
    }

    #[test]
    fn la_boleta_de_clientes_varios_lleva_los_tags_del_receptor_llenos() {
        let fecha = chrono::Local::now().format("%d/%m/%Y %H:%M");
        let json = format!(
            r#"{{
            "fecha_de_emision": "{fecha}",
            "cliente": "CLIENTES VARIOS",
            "numero_comprobante": "B001-00000001",
            "serie": "B001",
            "correlativo": 1,
            "tipo_comprobante": "03",
            "moneda": "PEN",
            "emisor_ruc": "20131312955",
            "emisor_razon_social": "EMPRESA DE PRUEBA SAC",
            "emisor_ubigeo": "150101",
            "emisor_direccion": "AV LIMA 123",
            "receptor_tipo_doc": "-",
            "receptor_num_doc": "-",
            "tipo_operacion": "0101",
            "p12_bytes": [],
            "p12_password": "",
            "items": [
                {{ "unidad": "NIU", "cantidad": 1, "precio_unitario": 9.44, "total": 9.44,
                  "afectacion": "10", "descripcion": "PRODUCTO" }}
            ]
        }}"#
        );
        let payload: CreateVoucherPayload = serde_json::from_str(&json).unwrap();
        let preparado = super::preparar_factura(&payload).unwrap();
        let xml = generate_xml(&preparado.f_payload).unwrap();

        assert!(xml.contains("schemeID=\"0\""));
        assert!(xml.contains(">0</cbc:ID>"));
        assert!(xml.contains(CLIENTES_VARIOS_NOMBRE));
        assert!(!xml.contains("Sin Nombre"));
    }
}
