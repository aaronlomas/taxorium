use base64::{engine::general_purpose, Engine as _};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read, Write};
use tauri::{AppHandle, State};
use zip::CompressionMethod;
use zip::ZipArchive;
use zip::ZipWriter;

// =============================================================================
// MÓDULO 1: EMPAQUETADO ZIP
// =============================================================================

/// Empaqueta el XML en un archivo ZIP en memoria, usando la nomenclatura exacta que exige SUNAT.
/// Nomenclatura: {RUC}-{TipoDoc}-{Serie}-{Correlativo}.zip
/// El ZIP contendrá un archivo XML con el mismo nombre base.
///
/// Retorna una tupla con (nombre_del_zip, contenido_binario_zip).
pub fn empaquetar_xml_sunat(
    ruc: &str,
    tipo_doc: &str,
    serie: &str,
    correlativo: &str,
    xml_content: &str,
) -> Result<(String, Vec<u8>), String> {
    let base_name = format!("{}-{}-{}-{}", ruc, tipo_doc, serie, correlativo);
    let xml_filename = format!("{}.xml", base_name);
    let zip_filename = format!("{}.zip", base_name);

    let mut buffer = Vec::new();

    {
        let mut zip = ZipWriter::new(Cursor::new(&mut buffer));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated);

        zip.start_file(xml_filename, options)
            .map_err(|e| format!("Error al iniciar archivo zip: {}", e))?;
        zip.write_all(xml_content.as_bytes())
            .map_err(|e| format!("Error al escribir xml en zip: {}", e))?;
        zip.finish()
            .map_err(|e| format!("Error al finalizar zip: {}", e))?;
    }

    Ok((zip_filename, buffer))
}

// =============================================================================
// MÓDULO 1-bis: NÚMERO DEL COMPROBANTE
// =============================================================================

/// Extrae el `cbc:ID` del comprobante, que es la única fuente de verdad del número.
///
/// El nombre del ZIP tiene que coincidir carácter por carácter con este valor, o
/// SUNAT responde con la observación 1036: *"Número de documento en el nombre del
/// archivo no coincide con el consignado en el contenido del XML"*. Por eso no se
/// puede armar desde la columna `numero_comprobante`: esa la genera el frontend con
/// otro relleno de ceros (`padStart(7)`) que el que usa el backend al firmar el XML
/// (`{:08}`), así que ambos producían `B001-0000003` y `B001-00000003`.
pub fn extraer_id_comprobante(xml: &str) -> Result<String, String> {
    const APERTURA: &str = "<cbc:ID>";
    const CIERRE: &str = "</cbc:ID>";

    let inicio = xml.find(APERTURA).ok_or_else(|| {
        "El XML no contiene el elemento cbc:ID, no se puede nombrar el archivo.".to_string()
    })? + APERTURA.len();
    let fin = xml[inicio..]
        .find(CIERRE)
        .ok_or_else(|| "El cbc:ID del XML está mal formado.".to_string())?
        + inicio;

    let id = xml[inicio..fin].trim();
    if id.is_empty() {
        return Err("El cbc:ID del XML está vacío.".to_string());
    }
    Ok(id.to_string())
}

/// Divide un `cbc:ID` en (serie, tipo de comprobante, correlativo).
///
/// Valida el formato `F001-00000001` / `B001-00000001` que exige SUNAT, en vez de
/// deducir el tipo por el prefijo sin comprobar nada.
pub fn partir_id_comprobante(id: &str) -> Result<(String, String, String), String> {
    let mut partes = id.splitn(2, '-');
    let serie = partes.next().unwrap_or_default().to_string();
    let correlativo = partes.next().unwrap_or_default().to_string();

    if partes.next().is_some() || serie.len() != 4 || correlativo.is_empty() {
        return Err(format!(
            "El número de comprobante '{id}' no tiene el formato F001-00000001."
        ));
    }

    let (tipo_doc, serie_valida) = if serie.starts_with("FC") || serie.starts_with("BC") {
        ("07", serie[2..].chars().all(|c| c.is_ascii_digit()))
    } else if serie.starts_with("FD") || serie.starts_with("BD") {
        ("08", serie[2..].chars().all(|c| c.is_ascii_digit()))
    } else {
        match serie.as_bytes()[0] {
            b'F' => ("01", serie[1..].chars().all(|c| c.is_ascii_digit())),
            b'B' => ("03", serie[1..].chars().all(|c| c.is_ascii_digit())),
            otro => {
                return Err(format!(
                "La serie '{}' no corresponde a una factura (F), boleta (B) o nota (FC/BC/FD/BD).",
                otro as char
            ))
            }
        }
    };

    if !serie_valida || !correlativo.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!(
            "El número de comprobante '{id}' contiene caracteres no válidos."
        ));
    }

    Ok((serie, tipo_doc.to_string(), correlativo))
}

// =============================================================================
// MÓDULO 2: CLIENTE REST SUNAT
// =============================================================================

/// Entorno de conexión a SUNAT
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AmbienteSunat {
    Beta,
    Produccion,
}

impl AmbienteSunat {
    /// URL base del endpoint SOAP CPE
    fn cpe_url(&self) -> &'static str {
        match self {
            AmbienteSunat::Beta => "https://e-beta.sunat.gob.pe/ol-ti-itcpfegem-beta/billService",
            AmbienteSunat::Produccion => {
                "https://e-factura.sunat.gob.pe/ol-ti-itcpfegem/billService"
            }
        }
    }
}

/// Credenciales del emisor para autenticarse con SUNAT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredencialesSunat {
    pub ruc: String,
    pub usuario_sol: String,
    pub clave_sol: String,
    pub client_id: String, // Ya no se usa para SOAP, pero lo mantenemos por compatibilidad de struct
    pub client_secret: String,
}

/// Carga credenciales SOL y ambiente desde el llavero del backend.
fn cargar_credenciales_sunat() -> Result<(CredencialesSunat, AmbienteSunat), String> {
    let secret = crate::sunat_creds::leer_sunat_secrets()?;
    let ambiente = if secret.ambiente.trim().eq_ignore_ascii_case("produccion") {
        AmbienteSunat::Produccion
    } else {
        AmbienteSunat::Beta
    };
    Ok((
        CredencialesSunat {
            ruc: secret.ruc,
            usuario_sol: secret.usuario_sol,
            clave_sol: secret.clave_sol,
            client_id: secret.client_id,
            client_secret: secret.client_secret,
        },
        ambiente,
    ))
}

/// Lee el `.p12` y su contraseña desde la configuración local del backend.
fn cargar_certificado_sunat(app: &AppHandle) -> Result<(Vec<u8>, String), String> {
    crate::models::vouchers::leer_certificado_local(app)
}

/// Estados SUNAT canónicos de un comprobante.
///
/// Se persisten en `comprobantes.estado_sunat` y mantienen la compatibilidad
/// numérica histórica (0..4), agregando 5 para las observaciones de SUNAT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum EstadoSunat {
    Pendiente = 0,
    EnProceso = 1,
    Aceptado = 2,
    Rechazado = 3,
    Anulado = 4,
    Observado = 5,
}

impl EstadoSunat {
    pub fn codigo(self) -> i64 {
        self as i64
    }

    pub fn desde_codigo(codigo: i64) -> Option<Self> {
        match codigo {
            0 => Some(Self::Pendiente),
            1 => Some(Self::EnProceso),
            2 => Some(Self::Aceptado),
            3 => Some(Self::Rechazado),
            4 => Some(Self::Anulado),
            5 => Some(Self::Observado),
            _ => None,
        }
    }

    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::Pendiente => "Pendiente",
            Self::EnProceso => "En proceso",
            Self::Aceptado => "Aceptado",
            Self::Rechazado => "Rechazado",
            Self::Anulado => "Anulado",
            Self::Observado => "Observado",
        }
    }

    /// Valor de `comprobantes.estado_validez` que corresponde al estado SUNAT.
    ///
    /// Una observación de SUNAT es un comprobante aceptado con advertencias y
    /// conserva validez tributaria, por eso su `estado_validez` es `aceptado`.
    pub fn validez(self) -> &'static str {
        match self {
            Self::Pendiente | Self::EnProceso => "registrado",
            Self::Aceptado | Self::Observado => "aceptado",
            Self::Rechazado => "rechazado",
            Self::Anulado => "anulado",
        }
    }

    /// El comprobante ya fue reconocido por SUNAT (sin observaciones o con ellas).
    pub fn es_valido(self) -> bool {
        matches!(self, Self::Aceptado | Self::Observado)
    }
}

/// Clasifica la respuesta de SUNAT como estado canónico.
///
/// Acepta tanto códigos CDR como etiquetas textuales (`ACEPTADO`, `OBSERVADO`,
/// `EN_PROCESO`, etc.). Según el Manual del Programador de SUNAT:
/// - `0`: aceptado.
/// - `4000` en adelante: observación (aceptado con advertencias).
/// - `98`: ticket aún en proceso.
/// - Cualquier otro código: rechazo (o excepción no procesada).
pub fn estado_desde_cdr(codigo: &str) -> EstadoSunat {
    let valor = codigo.trim();
    if valor.is_empty() {
        return EstadoSunat::Pendiente;
    }

    let normalizado = valor
        .to_uppercase()
        .replace([' ', '-'], "_")
        .replace("__", "_");
    match normalizado.as_str() {
        "PENDIENTE" => return EstadoSunat::Pendiente,
        "EN_PROCESO" | "ENPROCESO" | "ENVIADO" | "PROCESANDO" => return EstadoSunat::EnProceso,
        "ACEPTADO" | "ACEPTADA" => return EstadoSunat::Aceptado,
        "OBSERVADO"
        | "OBSERVADA"
        | "ACEPTADO_CON_OBSERVACION"
        | "ACEPTADO_CON_OBSERVACIONES"
        | "ACEPTADA_CON_OBSERVACION"
        | "ACEPTADA_CON_OBSERVACIONES" => return EstadoSunat::Observado,
        "RECHAZADO" | "RECHAZADA" => return EstadoSunat::Rechazado,
        "ANULADO" | "ANULADA" => return EstadoSunat::Anulado,
        _ => {}
    }

    match valor.parse::<i64>() {
        Ok(0) => EstadoSunat::Aceptado,
        Ok(98) => EstadoSunat::EnProceso,
        Ok(codigo) if codigo >= 4000 => EstadoSunat::Observado,
        Ok(_) => EstadoSunat::Rechazado,
        Err(_) => EstadoSunat::Rechazado,
    }
}

/// Resultado del CDR (Constancia de Recepción) devuelto por SUNAT
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CdrSunat {
    /// Código de respuesta. "0" = aceptado, 4000+ = observado, otro = rechazado
    pub codigo: String,
    /// Descripción humana de la respuesta de SUNAT
    pub descripcion: String,
    /// Contenido XML del CDR (para guardarlo en BD)
    pub xml_cdr: String,
    /// `true` si el CDR trae observaciones SUNAT (códigos 4000+ en notas o
    /// `StatusReasonCode`) aunque su `ResponseCode` sea `0`.
    #[serde(default)]
    pub observado: bool,
}

/// Estado canónico resultante de un CDR, combinando su código y observaciones.
pub fn estado_cdr(cdr: &CdrSunat) -> EstadoSunat {
    let estado = estado_desde_cdr(&cdr.codigo);
    if estado == EstadoSunat::Aceptado && cdr.observado {
        EstadoSunat::Observado
    } else {
        estado
    }
}

/// Envía un comprobante a SUNAT via SOAP y retorna el CDR parseado.
pub async fn enviar_comprobante_sunat(
    creds: &CredencialesSunat,
    ambiente: AmbienteSunat,
    ruc: &str,
    tipo_doc: &str,
    serie: &str,
    correlativo: &str,
    xml_firmado: &str,
) -> Result<CdrSunat, String> {
    // 1. Empaquetar en ZIP
    let (zip_filename, zip_bytes) =
        empaquetar_xml_sunat(ruc, tipo_doc, serie, correlativo, xml_firmado)?;

    // 2. ZIP → Base64
    let zip_b64 = general_purpose::STANDARD.encode(&zip_bytes);

    // 3. Preparar sobre SOAP
    let username = format!("{}{}", creds.ruc, creds.usuario_sol);
    let soap_request = format!(
        r#"<soapenv:Envelope xmlns:soapenv="http://schemas.xmlsoap.org/soap/envelope/" xmlns:ser="http://service.sunat.gob.pe" xmlns:wsse="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd">
   <soapenv:Header>
      <wsse:Security>
         <wsse:UsernameToken>
            <wsse:Username>{}</wsse:Username>
            <wsse:Password>{}</wsse:Password>
         </wsse:UsernameToken>
      </wsse:Security>
   </soapenv:Header>
   <soapenv:Body>
      <ser:sendBill>
         <fileName>{}</fileName>
         <contentFile>{}</contentFile>
      </ser:sendBill>
   </soapenv:Body>
</soapenv:Envelope>"#,
        username, creds.clave_sol, zip_filename, zip_b64
    );

    let endpoint = ambiente.cpe_url();
    let client = reqwest::Client::new();
    let response = client
        .post(endpoint)
        .header("Content-Type", "text/xml; charset=utf-8")
        .body(soap_request)
        .send()
        .await
        .map_err(|e| format!("Error de red al enviar a SUNAT: {}", e))?;

    let response_xml = response
        .text()
        .await
        .map_err(|e| format!("Error leyendo respuesta SOAP: {}", e))?;

    // 4. Parsear respuesta SOAP
    if let Some(fault_idx) = response_xml.find("<faultstring>") {
        let end_idx = response_xml[fault_idx..]
            .find("</faultstring>")
            .unwrap_or(response_xml.len() - fault_idx);
        let raw_msg = &response_xml[fault_idx + 13..fault_idx + end_idx];
        let fault_msg = decode_html_entities(raw_msg);

        return Err(format!("Error de SUNAT (Fault): {}", fault_msg));
    }

    let cdr_start = response_xml
        .find("<applicationResponse>")
        .ok_or("No se encontró applicationResponse en la respuesta de SUNAT")?;
    let cdr_end = response_xml[cdr_start..]
        .find("</applicationResponse>")
        .ok_or("Formato de applicationResponse inválido")?;

    let cdr_b64 = &response_xml[cdr_start + 21..cdr_start + cdr_end];
    let cdr_b64_clean: String = cdr_b64.chars().filter(|c| !c.is_whitespace()).collect();

    // 5. Decodificar CDR Base64 → ZIP → XML
    let cdr_zip_bytes = general_purpose::STANDARD
        .decode(&cdr_b64_clean)
        .map_err(|e| format!("Error al decodificar CDR base64: {}", e))?;

    let cdr_xml = extraer_xml_de_zip(&cdr_zip_bytes)?;

    // 6. Parsear XML del CDR
    parsear_cdr(&cdr_xml)
}

/// Decodifica entidades HTML básicas en strings de error SUNAT.
fn decode_html_entities(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// Extrae el contenido XML de la respuesta CDR de SUNAT.
///
/// SUNAT puede devolver el CDR en tres formatos distintos:
///  1. ZIP en memoria que contiene un archivo .xml  (formato estándar sendBill)
///  2. XML en texto plano codificado en UTF-8       (beta/getStatus a veces)
///  3. Bytes corruptos o formato no reconocido      (error)
///
/// Se intenta primero como ZIP; si falla, se intenta como UTF-8 directo.
fn extraer_xml_de_zip(zip_bytes: &[u8]) -> Result<String, String> {
    // --- Intento 1: tratar como ZIP ---
    if let Ok(mut archive) = ZipArchive::new(Cursor::new(zip_bytes)) {
        for i in 0..archive.len() {
            if let Ok(mut file) = archive.by_index(i) {
                if file.name().ends_with(".xml") {
                    let mut contenido = String::new();
                    if file.read_to_string(&mut contenido).is_ok() {
                        return Ok(contenido);
                    }
                }
            }
        }
        // ZIP válido pero sin .xml adentro — probar igual como UTF-8 por si acaso
    }

    // --- Intento 2: tratar los bytes como XML UTF-8 directo ---
    if let Ok(texto) = std::str::from_utf8(zip_bytes) {
        let trimmed = texto.trim();
        if trimmed.starts_with("<?xml") || trimmed.starts_with('<') {
            return Ok(trimmed.to_string());
        }
    }

    Err(
        "El CDR devuelto por SUNAT no es un ZIP válido ni XML UTF-8. \
         Puede ser que el ambiente beta no haya procesado la respuesta aún."
            .to_string(),
    )
}

/// Parsea el XML del CDR de SUNAT para extraer código, descripción y si trae
/// observaciones. Busca `<cbc:ResponseCode>`, `<cbc:Description>`, `<cbc:Note>`
/// y `<StatusReasonCode>` sin depender de un parser completo.
///
/// Un CDR aceptado con observaciones normalmente trae `ResponseCode = 0` y las
/// observaciones (códigos 4000+) en `<cbc:Note>` o `StatusReasonCode`. Los
/// códigos 2xxx/3xxx en `ResponseCode` son rechazos.
pub fn parsear_cdr(cdr_xml: &str) -> Result<CdrSunat, String> {
    // El ResponseCode puede no estar si SUNAT devuelve un statusCode en su lugar
    let codigo = extraer_texto_etiqueta(cdr_xml, "ResponseCode")
        .or_else(|| extraer_texto_etiqueta(cdr_xml, "statusCode"))
        .unwrap_or_else(|| "0".to_string())
        .trim()
        .to_string();

    let descripcion = extraer_texto_etiqueta(cdr_xml, "Description")
        .or_else(|| extraer_texto_etiqueta(cdr_xml, "statusMessage"))
        .unwrap_or_else(|| "Procesado por SUNAT".to_string())
        .trim()
        .to_string();

    let estado_base = estado_desde_cdr(&codigo);
    let observado = match estado_base {
        EstadoSunat::Observado => true,
        EstadoSunat::Aceptado => contiene_observacion_sunat(cdr_xml, &descripcion),
        _ => false,
    };

    Ok(CdrSunat {
        codigo,
        descripcion,
        xml_cdr: cdr_xml.to_string(),
        observado,
    })
}

fn buscar_apertura_etiqueta(xml: &str, local_name: &str) -> Option<usize> {
    let mut desde = 0;
    while let Some(rel) = xml[desde..].find('<') {
        let inicio = desde + rel;
        let resto = &xml[inicio..];
        if resto.starts_with("</") || resto.starts_with("<?") || resto.starts_with("<!") {
            desde = inicio + 2;
            continue;
        }
        let fin_rel = resto.find('>')?;
        let dentro = &resto[1..fin_rel];
        if !dentro.ends_with('/') {
            let nombre = dentro.split_whitespace().next().unwrap_or("");
            let nombre_local = nombre.rsplit(':').next().unwrap_or(nombre);
            if nombre_local == local_name {
                return Some(inicio + fin_rel + 1);
            }
        }
        desde = inicio + fin_rel + 1;
    }
    None
}

fn buscar_cierre_etiqueta(xml: &str, local_name: &str) -> Option<(usize, usize)> {
    let mut desde = 0;
    while let Some(rel) = xml[desde..].find("</") {
        let inicio = desde + rel;
        let resto = &xml[inicio..];
        let fin_rel = resto.find('>')?;
        let dentro = resto[2..fin_rel].trim();
        let nombre = dentro.split_whitespace().next().unwrap_or("");
        let nombre_local = nombre.rsplit(':').next().unwrap_or(nombre);
        if nombre_local == local_name {
            return Some((inicio, inicio + fin_rel + 1));
        }
        desde = inicio + 1;
    }
    None
}

/// Extrae todos los textos de las etiquetas con `local_name` (ignorando prefijos).
fn extraer_textos_etiqueta(xml: &str, local_name: &str) -> Vec<String> {
    let mut textos = Vec::new();
    let mut resto = xml;
    while let Some(inicio_contenido) = buscar_apertura_etiqueta(resto, local_name) {
        let tail = &resto[inicio_contenido..];
        let Some((cierre_ini, cierre_fin)) = buscar_cierre_etiqueta(tail, local_name) else {
            break;
        };
        textos.push(tail[..cierre_ini].trim().to_string());
        resto = &tail[cierre_fin..];
    }
    textos
}

fn es_codigo_observacion(texto: &str) -> bool {
    let digitos: String = texto
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digitos
        .parse::<i64>()
        .map(|codigo| codigo >= 4000)
        .unwrap_or(false)
}

fn contiene_observacion_sunat(cdr_xml: &str, descripcion: &str) -> bool {
    if extraer_textos_etiqueta(cdr_xml, "Note")
        .iter()
        .any(|nota| es_codigo_observacion(nota) || nota.to_lowercase().contains("observaci"))
    {
        return true;
    }
    if extraer_textos_etiqueta(cdr_xml, "StatusReasonCode")
        .iter()
        .any(|codigo| es_codigo_observacion(codigo))
    {
        return true;
    }
    if extraer_textos_etiqueta(cdr_xml, "StatusReason")
        .iter()
        .any(|motivo| !motivo.trim().is_empty())
    {
        return true;
    }
    descripcion.to_lowercase().contains("observaci")
}

/// Extrae el texto de una etiqueta XML por su nombre local, ignorando el prefijo de namespace.
/// Ej: encuentra el contenido de `<cbc:ResponseCode>0</cbc:ResponseCode>` buscando "ResponseCode".
fn extraer_texto_etiqueta(xml: &str, local_name: &str) -> Option<String> {
    // --- APERTURA: buscar `:LocalName>` (con prefijo) o `<LocalName>` (sin prefijo) ---
    let with_ns = format!(":{}>", local_name);
    let without_ns = format!("<{}>", local_name);

    let start = xml
        .find(&with_ns)
        .map(|i| i + with_ns.len())
        .or_else(|| xml.find(&without_ns).map(|i| i + without_ns.len()))?;

    let tail = &xml[start..];

    // --- CIERRE: la etiqueta de cierre `</cbc:LocalName>` también contiene `:LocalName>`.
    //     Buscamos esa subcadena en tail y retrocedemos hasta el `<` más cercano.
    //     Fallback: buscar `</LocalName>` sin prefijo. ---
    let close_ns_marker = format!(":{}>", local_name); // presente en `</cbc:LocalName>`
    let close_simple = format!("</{}>", local_name); // sin namespace

    let content_end = if let Some(i) = tail.find(&close_ns_marker) {
        // Retroceder desde la posición de `:LocalName>` hasta encontrar `</`
        tail[..i].rfind('<').unwrap_or(i)
    } else { tail.find(&close_simple)? };

    Some(xml[start..start + content_end].to_string())
}

// =============================================================================
// COMANDO TAURI: enviar_a_sunat
// =============================================================================

/// Payload recibido desde el frontend para enviar un comprobante a SUNAT.
/// Las credenciales SOL y el ambiente se leen del almacenamiento seguro en Rust.
#[derive(Debug, Deserialize)]
pub struct EnviarSunatPayload {
    pub voucher_id: i64,
}

/// Comando Tauri que el frontend invoca para enviar un comprobante a SUNAT.
/// Retorna el CDR con código, descripción y XML completo.
#[tauri::command]
pub async fn enviar_a_sunat(
    payload: EnviarSunatPayload,
    db_state: State<'_, crate::AppState>,
) -> Result<CdrSunat, String> {
    let (creds, ambiente) = cargar_credenciales_sunat()?;
    let ruc = creds.ruc.clone();

    let (xml_firmado, estado_actual): (String, i64) = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let mut stmt = db
            .prepare("SELECT xml_firmado, estado_sunat FROM comprobantes WHERE id = ?1")
            .map_err(|e| e.to_string())?;

        let mut rows = stmt
            .query([payload.voucher_id])
            .map_err(|e| e.to_string())?;

        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let xml: Option<String> = row.get(0).map_err(|e| e.to_string())?;
            let estado: i64 = row.get(1).map_err(|e| e.to_string())?;

            if let Some(xml_str) = xml {
                (xml_str, estado)
            } else {
                return Err("El comprobante no tiene XML firmado.".to_string());
            }
        } else {
            return Err("Comprobante no encontrado.".to_string());
        }
    };

    let estado_actual = EstadoSunat::desde_codigo(estado_actual)
        .ok_or_else(|| format!("Estado SUNAT desconocido en base de datos: {estado_actual}"))?;
    if !matches!(
        estado_actual,
        EstadoSunat::Pendiente | EstadoSunat::EnProceso
    ) {
        return Err(format!(
            "El comprobante ya fue procesado por SUNAT (estado: {}).",
            estado_actual.etiqueta()
        ));
    }

    // El nombre del ZIP sale del `cbc:ID` del propio XML y no de la columna
    // `numero_comprobante`: es lo que SUNAT contrasta contra el contenido, y ambas
    // cosas se rellenaban con distinta cantidad de ceros (7 en el frontend, 8 al
    // firmar), lo que disparaba la observación 1036.
    let (serie, mut tipo_doc, correlativo) =
        partir_id_comprobante(&extraer_id_comprobante(&xml_firmado)?)?;

    if xml_firmado.contains("<CreditNote") {
        tipo_doc = "07".to_string();
    } else if xml_firmado.contains("<DebitNote") {
        tipo_doc = "08".to_string();
    }

    // Mientras SUNAT procesa la solicitud, el comprobante queda En proceso.
    {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;
        db.execute(
            "UPDATE comprobantes
             SET estado_sunat = ?1, codigo_cdr = NULL, descripcion_cdr = NULL, xml_cdr = NULL
             WHERE id = ?2",
            rusqlite::params![EstadoSunat::EnProceso.codigo(), payload.voucher_id],
        )
        .map_err(|e| e.to_string())?;
    }

    let cdr = match enviar_comprobante_sunat(
        &creds,
        ambiente,
        &ruc,
        &tipo_doc,
        &serie,
        &correlativo,
        &xml_firmado,
    )
    .await
    {
        Ok(cdr) => cdr,
        Err(error) => {
            // Sin CDR no hubo respuesta definitiva: vuelve a Pendiente para
            // permitir el reintento desde la interfaz.
            if let Ok(mut db_guard) = db_state.db.lock() {
                if let Some(db) = db_guard.as_mut() {
                    let _ = db.execute(
                        "UPDATE comprobantes SET estado_sunat = ?1 WHERE id = ?2 AND estado_sunat = ?3",
                        rusqlite::params![
                            EstadoSunat::Pendiente.codigo(),
                            payload.voucher_id,
                            EstadoSunat::EnProceso.codigo()
                        ],
                    );
                }
            }
            return Err(error);
        }
    };

    // Actualizamos la base de datos con el resultado del CDR.
    {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let estado = estado_cdr(&cdr);
        db.execute(
            "UPDATE comprobantes SET estado_validez = ?1, estado_sunat = ?2, codigo_cdr = ?3, descripcion_cdr = ?4, xml_cdr = ?5 WHERE id = ?6",
            rusqlite::params![
                estado.validez(),
                estado.codigo(),
                cdr.codigo,
                cdr.descripcion,
                cdr.xml_cdr,
                payload.voucher_id
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(cdr)
}

/// Información de la anulación o Comunicación de Baja registrada para un comprobante
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Anulacion {
    pub id: i64,
    pub comprobante_id: i64,
    pub tipo: String, // "baja", "nota_credito", "local"
    pub motivo: String,
    pub id_baja: Option<String>,
    pub ticket: Option<String>,
    pub codigo_cdr: Option<String>,
    pub descripcion_cdr: Option<String>,
    pub xml_cdr: Option<String>,
    pub xml_baja_firmado: Option<String>,
    pub fecha_anulacion: String,
}

#[tauri::command]
pub fn descargar_documento_sunat(
    voucher_id: i64,
    tipo: String, // "XML", "CDR", "XML_BAJA", "CDR_BAJA"
    db_state: State<'_, crate::AppState>,
) -> Result<Vec<u8>, String> {
    let mut db_guard = db_state
        .db
        .lock()
        .map_err(|_| "Error al bloquear la base de datos".to_string())?;
    let db = db_guard
        .as_mut()
        .ok_or("Base de datos no inicializada".to_string())?;

    match tipo.as_str() {
        "XML" => {
            let mut stmt = db
                .prepare("SELECT xml_firmado FROM comprobantes WHERE id = ?1")
                .map_err(|e| e.to_string())?;
            let content: Option<String> = stmt
                .query_row([voucher_id], |row| row.get(0))
                .optional()
                .map_err(|e| e.to_string())?
                .flatten();
            content
                .map(|s| s.into_bytes())
                .ok_or_else(|| "El comprobante no tiene XML disponible.".to_string())
        }
        "CDR" => {
            // Intenta obtener el CDR del comprobante
            let mut stmt = db
                .prepare("SELECT xml_cdr FROM comprobantes WHERE id = ?1")
                .map_err(|e| e.to_string())?;
            let content: Option<String> = stmt
                .query_row([voucher_id], |row| row.get(0))
                .optional()
                .map_err(|e| e.to_string())?
                .flatten();

            if let Some(xml_str) = content {
                Ok(xml_str.into_bytes())
            } else {
                // Fallback: si no tiene en comprobantes, revisa en anulaciones
                let mut stmt_anul = db
                    .prepare(
                        "SELECT xml_cdr FROM anulaciones WHERE comprobante_id = ?1 AND xml_cdr IS NOT NULL ORDER BY id DESC LIMIT 1",
                    )
                    .map_err(|e| e.to_string())?;
                let content_anul: Option<String> = stmt_anul
                    .query_row([voucher_id], |row| row.get(0))
                    .optional()
                    .map_err(|e| e.to_string())?
                    .flatten();
                content_anul
                    .map(|s| s.into_bytes())
                    .ok_or_else(|| "El comprobante no tiene CDR disponible.".to_string())
            }
        }
        "CDR_BAJA" => {
            let mut stmt = db
                .prepare(
                    "SELECT xml_cdr FROM anulaciones WHERE comprobante_id = ?1 AND xml_cdr IS NOT NULL ORDER BY id DESC LIMIT 1",
                )
                .map_err(|e| e.to_string())?;
            let content: Option<String> = stmt
                .query_row([voucher_id], |row| row.get(0))
                .optional()
                .map_err(|e| e.to_string())?
                .flatten();
            content.map(|s| s.into_bytes()).ok_or_else(|| {
                "No se encontró CDR de baja/anulación para este comprobante.".to_string()
            })
        }
        "XML_BAJA" => {
            let mut stmt = db
                .prepare(
                    "SELECT xml_baja_firmado FROM anulaciones WHERE comprobante_id = ?1 AND xml_baja_firmado IS NOT NULL ORDER BY id DESC LIMIT 1",
                )
                .map_err(|e| e.to_string())?;
            let content: Option<String> = stmt
                .query_row([voucher_id], |row| row.get(0))
                .optional()
                .map_err(|e| e.to_string())?
                .flatten();
            content.map(|s| s.into_bytes()).ok_or_else(|| {
                "No se encontró XML firmado de la baja para este comprobante.".to_string()
            })
        }
        _ => Err(format!("Tipo de documento desconocido: {}", tipo)),
    }
}

/// Obtiene los datos de anulación (o Comunicación de Baja) asociados a un comprobante
#[tauri::command]
pub fn obtener_anulacion_voucher(
    voucher_id: i64,
    db_state: State<'_, crate::AppState>,
) -> Result<Option<Anulacion>, String> {
    let mut db_guard = db_state
        .db
        .lock()
        .map_err(|_| "Error al bloquear la base de datos".to_string())?;
    let db = db_guard
        .as_mut()
        .ok_or("Base de datos no inicializada".to_string())?;

    let mut stmt = db
        .prepare(
            "SELECT id, comprobante_id, tipo, motivo, id_baja, ticket, codigo_cdr, descripcion_cdr, xml_cdr, xml_baja_firmado, fecha_anulacion
             FROM anulaciones
             WHERE comprobante_id = ?1
             ORDER BY id DESC
             LIMIT 1",
        )
        .map_err(|e| e.to_string())?;

    let anulacion = stmt
        .query_row([voucher_id], |row| {
            Ok(Anulacion {
                id: row.get(0)?,
                comprobante_id: row.get(1)?,
                tipo: row.get(2)?,
                motivo: row.get(3)?,
                id_baja: row.get(4)?,
                ticket: row.get(5)?,
                codigo_cdr: row.get(6)?,
                descripcion_cdr: row.get(7)?,
                xml_cdr: row.get(8)?,
                xml_baja_firmado: row.get(9)?,
                fecha_anulacion: row.get(10)?,
            })
        })
        .optional()
        .map_err(|e| e.to_string())?;

    Ok(anulacion)
}

// =============================================================================
// MÓDULO 4: COMUNICACIÓN DE BAJA / REVERSIÓN
// =============================================================================

lazy_static::lazy_static! {
    static ref TERA_BAJA: tera::Tera = {
        let mut t = tera::Tera::default();
        let tpl = include_str!("../templates/baja.xml");
        t.add_raw_template("baja.xml", tpl)
            .expect("Fallo al cargar plantilla baja.xml");
        t
    };
}

/// Un comprobante a incluir en la Comunicación de Baja.
#[derive(Debug, Deserialize, Serialize)]
pub struct DocBaja {
    /// Tipo de comprobante SUNAT: "01" = Factura, "03" = Boleta.
    pub tipo: String,
    /// Serie (ej. "F001", "B001").
    pub serie: String,
    /// Correlativo numérico (ej. "00000001").
    pub correlativo: String,
    /// Motivo de anulación que ingresó el usuario.
    pub motivo: String,
}

/// Payload para el comando `enviar_baja_sunat`. Las credenciales SOL y el
/// certificado se leen del almacenamiento seguro del backend.
#[derive(Debug, Deserialize)]
pub struct EnviarBajaPayload {
    /// ID del comprobante en la BD local.
    pub voucher_id: i64,
    /// Motivo libre de anulación.
    pub motivo: String,
    /// Nombre de la empresa emisora.
    pub emisor_razon_social: String,
    /// Correlativo del resumen (se incrementa por día; el frontend lo gestiona).
    pub correlativo_baja: u32,
}

/// Respuesta devuelta al frontend tras enviar la baja.
#[derive(Debug, Serialize)]
pub struct ResultadoBaja {
    /// Ticket SUNAT para consultar el estado de forma asíncrona.
    pub ticket: String,
    /// Identificador del resumen enviado (RA-YYYYMMDD-N).
    pub id_baja: String,
    /// Código de CDR una vez consultado el ticket (si está disponible).
    pub codigo: String,
    /// Descripción del CDR.
    pub descripcion: String,
    /// `true` si SUNAT aún no confirma (ticket vigente, reintentar la consulta luego).
    pub pendiente: bool,
    /// `true` si la baja fue aceptada con observaciones SUNAT.
    #[serde(default)]
    pub observado: bool,
}

/// Payload para el comando `consultar_baja_sunat`.
#[derive(Debug, Deserialize)]
pub struct ConsultarBajaPayload {
    /// ID del comprobante en la BD local.
    pub voucher_id: i64,
}

impl AmbienteSunat {
    /// URL del endpoint `sendSummary` (Comunicaciones de Baja y Resúmenes).
    fn summary_url(&self) -> &'static str {
        match self {
            AmbienteSunat::Beta => "https://e-beta.sunat.gob.pe/ol-ti-itcpfegem-beta/billService",
            AmbienteSunat::Produccion => {
                "https://e-factura.sunat.gob.pe/ol-ti-itcpfegem/billService"
            }
        }
    }
}

/// Renderiza la plantilla `baja.xml` con los datos del comprobante y estado de firma.
#[allow(clippy::too_many_arguments)]
fn render_xml_baja(
    id_baja: &str,
    fecha_referencia: &str, // fecha de emisión del comprobante (YYYY-MM-DD)
    fecha_emision: &str,    // hoy (YYYY-MM-DD)
    emisor_ruc: &str,
    emisor_razon_social: &str,
    documentos: &[DocBaja],
    hash_xml: &str,
    firma: &str,
    certificado: &str,
) -> Result<String, String> {
    use tera::Context;

    let mut ctx = Context::new();
    ctx.insert("id_baja", id_baja);
    ctx.insert("fecha_referencia", fecha_referencia);
    ctx.insert("fecha_emision", fecha_emision);
    ctx.insert("emisor_ruc", emisor_ruc);
    ctx.insert("emisor_razon_social", emisor_razon_social);
    ctx.insert("documentos", documentos);
    ctx.insert("hash_xml", hash_xml);
    ctx.insert("firma", firma);
    ctx.insert("certificado", certificado);

    TERA_BAJA
        .render("baja.xml", &ctx)
        .map_err(|e| format!("Error al renderizar baja.xml: {e}"))
}

/// Firma el XML de baja con el certificado .p12 siguiendo el estándar Enveloped Signature de SUNAT.
#[allow(clippy::too_many_arguments)]
fn firmar_xml_baja(
    id_baja: &str,
    fecha_referencia: &str,
    fecha_emision: &str,
    emisor_ruc: &str,
    emisor_razon_social: &str,
    documentos: &[DocBaja],
    p12_bytes: &[u8],
    p12_password: &str,
) -> Result<String, String> {
    use criptor::{parse_pkcs12, sign_hash_with_key};

    // 1. Renderizar XML sin firma (firma = "") para calcular digest del documento
    let raw_xml = render_xml_baja(
        id_baja,
        fecha_referencia,
        fecha_emision,
        emisor_ruc,
        emisor_razon_social,
        documentos,
        "",
        "",
        "",
    )?;

    // 2. Canonizar el XML sin firma y calcular digest SHA-256
    let c14n_xml = crate::xml_builder::canonicalize_xml(&raw_xml)?;
    let hash_b64 = crate::xml_builder::hash_xml_sha256(&c14n_xml);

    let (cert_info, private_key) =
        parse_pkcs12(p12_bytes, p12_password).map_err(|e| e.to_string())?;

    if !cert_info.is_valid_now() {
        return Err("El certificado digital se encuentra vencido.".into());
    }

    // 3. Renderizar XML temporal con hash real, certificado y firma dummy ("DUMMY")
    // Al tener firma no vacía, baja.xml renderiza <ds:Signature> con su <ds:SignedInfo>
    let temp_xml = render_xml_baja(
        id_baja,
        fecha_referencia,
        fecha_emision,
        emisor_ruc,
        emisor_razon_social,
        documentos,
        &hash_b64,
        "DUMMY",
        &cert_info.x509_base64,
    )?;

    // 4. Canonizar únicamente el elemento <ds:SignedInfo>
    let c14n_signed_info = crate::xml_builder::canonicalize_signed_info(&temp_xml)?;
    let hash_signed_info_b64 = crate::xml_builder::hash_xml_sha256(&c14n_signed_info);

    let hash_array: [u8; 32] = general_purpose::STANDARD
        .decode(&hash_signed_info_b64)
        .map_err(|_| "Error decodificando hash base64 de SignedInfo".to_string())?
        .try_into()
        .map_err(|_| "Hash debe ser de 32 bytes".to_string())?;

    // 5. Firmar hash_array con la clave privada RSA
    let firma_b64 = sign_hash_with_key(&private_key, &hash_array)
        .map_err(|e| format!("Error firmando XML de baja: {e}"))?;

    // 6. Renderizar XML final con la firma real
    let xml_firmado = render_xml_baja(
        id_baja,
        fecha_referencia,
        fecha_emision,
        emisor_ruc,
        emisor_razon_social,
        documentos,
        &hash_b64,
        &firma_b64,
        &cert_info.x509_base64,
    )?;

    Ok(xml_firmado)
}

/// Envía un resumen/baja a SUNAT via `sendSummary` y devuelve el ticket.
async fn enviar_summary_sunat(
    creds: &CredencialesSunat,
    ambiente: AmbienteSunat,
    ruc: &str,
    id_baja: &str,
    xml_firmado: &str,
) -> Result<String, String> {
    // El nombre del ZIP para la baja es: {RUC}-{ID_BAJA}.zip
    // donde ID_BAJA = "RA-YYYYMMDD-N" o "RC-YYYYMMDD-N"
    let zip_filename = format!("{}-{}.zip", ruc, id_baja);

    // Empaquetar XML en ZIP
    let zip_bytes = {
        use std::io::{Cursor, Write};
        use zip::CompressionMethod;
        let mut buffer = Vec::new();
        let mut zip = zip::ZipWriter::new(Cursor::new(&mut buffer));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated);
        let xml_filename = format!("{}-{}.xml", ruc, id_baja);
        zip.start_file(xml_filename, opts)
            .map_err(|e| format!("Error al crear ZIP de baja: {e}"))?;
        zip.write_all(xml_firmado.as_bytes())
            .map_err(|e| format!("Error al escribir XML en ZIP de baja: {e}"))?;
        zip.finish()
            .map_err(|e| format!("Error al finalizar ZIP de baja: {e}"))?;
        buffer
    };

    let zip_b64 = general_purpose::STANDARD.encode(&zip_bytes);
    let username = format!("{}{}", creds.ruc, creds.usuario_sol);

    let soap_request = format!(
        r#"<soapenv:Envelope xmlns:soapenv="http://schemas.xmlsoap.org/soap/envelope/" xmlns:ser="http://service.sunat.gob.pe" xmlns:wsse="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd">
   <soapenv:Header>
      <wsse:Security>
         <wsse:UsernameToken>
            <wsse:Username>{}</wsse:Username>
            <wsse:Password>{}</wsse:Password>
         </wsse:UsernameToken>
      </wsse:Security>
   </soapenv:Header>
   <soapenv:Body>
      <ser:sendSummary>
         <fileName>{}</fileName>
         <contentFile>{}</contentFile>
      </ser:sendSummary>
   </soapenv:Body>
</soapenv:Envelope>"#,
        username, creds.clave_sol, zip_filename, zip_b64
    );

    let client = reqwest::Client::new();
    let resp = client
        .post(ambiente.summary_url())
        .header("Content-Type", "text/xml; charset=utf-8")
        .body(soap_request)
        .send()
        .await
        .map_err(|e| format!("Error de red enviando baja a SUNAT: {e}"))?;

    let resp_xml = resp
        .text()
        .await
        .map_err(|e| format!("Error leyendo respuesta sendSummary: {e}"))?;

    // Verificar Fault
    if let Some(fi) = resp_xml.find("<faultstring>") {
        let ei = resp_xml[fi..].find("</faultstring>").unwrap_or(0);
        return Err(format!(
            "Error SUNAT (Fault): {}",
            &resp_xml[fi + 13..fi + ei]
        ));
    }

    // Extraer ticket
    let ticket = extraer_texto_etiqueta(&resp_xml, "ticket")
        .ok_or("SUNAT no devolvió un ticket en la respuesta de sendSummary")?;

    Ok(ticket)
}

/// Consulta el estado de un ticket `sendSummary` usando `getStatus`.
async fn consultar_ticket_sunat(
    creds: &CredencialesSunat,
    ambiente: AmbienteSunat,
    ticket: &str,
) -> Result<CdrSunat, String> {
    let username = format!("{}{}", creds.ruc, creds.usuario_sol);
    let soap_request = format!(
        r#"<soapenv:Envelope xmlns:soapenv="http://schemas.xmlsoap.org/soap/envelope/" xmlns:ser="http://service.sunat.gob.pe" xmlns:wsse="http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd">
   <soapenv:Header>
      <wsse:Security>
         <wsse:UsernameToken>
            <wsse:Username>{}</wsse:Username>
            <wsse:Password>{}</wsse:Password>
         </wsse:UsernameToken>
      </wsse:Security>
   </soapenv:Header>
   <soapenv:Body>
      <ser:getStatus>
         <ticket>{}</ticket>
      </ser:getStatus>
   </soapenv:Body>
</soapenv:Envelope>"#,
        username, creds.clave_sol, ticket
    );

    let client = reqwest::Client::new();
    let resp = client
        .post(ambiente.summary_url())
        .header("Content-Type", "text/xml; charset=utf-8")
        .body(soap_request)
        .send()
        .await
        .map_err(|e| format!("Error de red consultando ticket: {e}"))?;

    let resp_xml = resp
        .text()
        .await
        .map_err(|e| format!("Error leyendo respuesta getStatus: {e}"))?;

    if let Some(fi) = resp_xml.find("<faultstring>") {
        let ei = resp_xml[fi..]
            .find("</faultstring>")
            .unwrap_or(resp_xml.len() - fi);
        let raw = &resp_xml[fi + 13..fi + ei];
        return Err(format!(
            "Error SUNAT (Fault): {}",
            decode_html_entities(raw)
        ));
    }

    // statusCode del getStatus de SUNAT:
    //   "0"   = procesado exitosamente
    //   "98"  = aún en proceso (retry)
    //   "99"  = error de procesamiento
    //   otros = códigos de observación/info como "0127" → también son aceptados
    let status_code =
        extraer_texto_etiqueta(&resp_xml, "statusCode").unwrap_or_else(|| "0".to_string());

    if status_code == "98" {
        return Err(
            "SUNAT aún está procesando el comprobante (código 98). Intente más tarde.".to_string(),
        );
    }

    // Intentar extraer el CDR del campo <content> (puede estar vacío o ausente)
    let cdr_opt: Option<CdrSunat> = (|| -> Option<CdrSunat> {
        let raw = &resp_xml;
        let start = raw.find("<content>")?;
        let end = raw[start..].find("</content>")?;
        let b64_raw = &raw[start + 9..start + end];
        let b64_clean: String = b64_raw.chars().filter(|c| !c.is_whitespace()).collect();

        if b64_clean.is_empty() {
            return None;
        }

        let zip_bytes = general_purpose::STANDARD.decode(&b64_clean).ok()?;
        let cdr_xml = extraer_xml_de_zip(&zip_bytes).ok()?;
        parsear_cdr(&cdr_xml).ok()
    })();

    // Si SUNAT adjuntó el CDR, ese es el resultado real del procesamiento, sea
    // aceptado (0) o rechazado (99, 0127, etc.). Se devuelve como resultado para
    // poder persistir el rechazo en lugar de dejar la baja pendiente para siempre.
    if let Some(cdr) = cdr_opt {
        return Ok(cdr);
    }

    if status_code != "0" {
        return Ok(CdrSunat {
            codigo: status_code.clone(),
            descripcion: format!(
                "SUNAT devolvió el estado {status_code} sin CDR adjunto. Revise la baja en SOL."
            ),
            xml_cdr: resp_xml.clone(),
            observado: false,
        });
    }

    // Éxito sin CDR adjunto: CDR sintético
    Ok(CdrSunat {
        codigo: "0".to_string(),
        descripcion: format!(
            "Aceptado por SUNAT vía procesamiento asíncrono (statusCode: {}).",
            status_code
        ),
        xml_cdr: resp_xml.clone(),
        observado: false,
    })
}

/// Errores de SUNAT que no son un rechazo del comprobante y admiten reintento.
/// El caso típico es el 0135 ("No se pudo encolar el pedido").
fn es_error_transitorio_sunat(mensaje: &str) -> bool {
    let m = mensaje.to_lowercase();
    m.contains("no se pudo encolar el pedido")
        || m.contains("0135")
        || m.contains("error de red")
        || m.contains("timed out")
        || m.contains("tiempo de espera")
        || m.contains("connection")
        || m.contains("502")
        || m.contains("503")
        || m.contains("504")
}

/// Registra en `anulaciones` la baja ya enviada a SUNAT, todavía sin CDR.
///
/// Guardar el ticket permite retomarla después con `consultar_baja_sunat`
/// sin volver a enviar el resumen, evitando duplicados y pérdida del rastro.
fn persistir_baja_pendiente(
    db: &rusqlite::Connection,
    voucher_id: i64,
    motivo: &str,
    id_baja: &str,
    ticket: &str,
    xml_firmado: &str,
) -> Result<(), String> {
    // Si había una anulación local previa, se convierte en la baja en curso.
    let actualizada = db
        .execute(
            "UPDATE anulaciones SET
                tipo = 'baja', motivo = ?1, id_baja = ?2, ticket = ?3,
                codigo_cdr = NULL, descripcion_cdr = NULL, xml_cdr = NULL,
                xml_baja_firmado = ?4, fecha_anulacion = datetime('now')
             WHERE comprobante_id = ?5 AND tipo = 'local'",
            rusqlite::params![motivo, id_baja, ticket, xml_firmado, voucher_id],
        )
        .map_err(|e| e.to_string())?;

    if actualizada > 0 {
        return Ok(());
    }

    db.execute(
        "INSERT INTO anulaciones (
            comprobante_id, tipo, motivo, id_baja, ticket, xml_baja_firmado, fecha_anulacion
        ) VALUES (?1, 'baja', ?2, ?3, ?4, ?5, datetime('now'))",
        rusqlite::params![voucher_id, motivo, id_baja, ticket, xml_firmado],
    )
    .map_err(|e| format!("Error al registrar la baja pendiente: {e}"))?;

    Ok(())
}

/// Persiste el CDR de una baja: actualiza el comprobante y la fila de `anulaciones`.
///
/// Una baja rechazada no invalida el comprobante original: este sigue aceptado y
/// vigente, solo se registra el rechazo de la baja en `anulaciones`.
fn aplicar_cdr_baja(
    db: &rusqlite::Connection,
    voucher_id: i64,
    ticket: &str,
    cdr: &CdrSunat,
) -> Result<(), String> {
    // Una baja aceptada con observaciones también anula el comprobante original.
    if estado_cdr(cdr).es_valido() {
        db.execute(
            "UPDATE comprobantes SET estado_validez = 'anulado', estado_sunat = ?1 WHERE id = ?2",
            rusqlite::params![EstadoSunat::Anulado.codigo(), voucher_id],
        )
        .map_err(|e| e.to_string())?;
    }

    let actualizada = db
        .execute(
            "UPDATE anulaciones SET
                tipo = 'baja', codigo_cdr = ?1, descripcion_cdr = ?2, xml_cdr = ?3,
                fecha_anulacion = datetime('now')
             WHERE comprobante_id = ?4 AND ticket = ?5",
            rusqlite::params![cdr.codigo, cdr.descripcion, cdr.xml_cdr, voucher_id, ticket],
        )
        .map_err(|e| e.to_string())?;

    if actualizada == 0 {
        db.execute(
            "INSERT INTO anulaciones (
                comprobante_id, tipo, motivo, ticket, codigo_cdr, descripcion_cdr, xml_cdr, fecha_anulacion
            ) VALUES (?1, 'baja', 'Anulación procesada por SUNAT', ?2, ?3, ?4, ?5, datetime('now'))",
            rusqlite::params![
                voucher_id,
                ticket,
                cdr.codigo,
                cdr.descripcion,
                cdr.xml_cdr
            ],
        )
        .map_err(|e| format!("Error al registrar el resultado de la baja: {e}"))?;
    }

    Ok(())
}

/// Consulta el ticket de una baja hasta obtener el CDR.
///
/// Si SUNAT sigue procesando (o el servicio no responde), devuelve
/// `pendiente = true` conservando el ticket para reintentar la consulta.
async fn esperar_cdr_baja(
    creds: &CredencialesSunat,
    ambiente: AmbienteSunat,
    voucher_id: i64,
    ticket: &str,
    id_baja: &str,
    db_state: &State<'_, crate::AppState>,
) -> Result<ResultadoBaja, String> {
    let mut cdr_result: Option<CdrSunat> = None;
    let mut ultimo_error = String::new();

    // 5 intentos con pausa creciente (3s, 5s, 7s, 9s, 11s)
    for intento in 0..5u32 {
        tokio::time::sleep(tokio::time::Duration::from_secs(3 + intento as u64 * 2)).await;
        match consultar_ticket_sunat(creds, ambiente, ticket).await {
            Ok(cdr) => {
                cdr_result = Some(cdr);
                break;
            }
            // 98: SUNAT todavía está procesando el resumen.
            Err(e) if e.contains("código 98") || es_error_transitorio_sunat(&e) => {
                ultimo_error = e;
                continue;
            }
            Err(e) => return Err(e),
        }
    }

    let Some(cdr) = cdr_result else {
        return Ok(ResultadoBaja {
            ticket: ticket.to_string(),
            id_baja: id_baja.to_string(),
            codigo: String::new(),
            descripcion: if ultimo_error.is_empty() {
                "SUNAT aún no confirma el procesamiento de la baja.".to_string()
            } else {
                ultimo_error
            },
            pendiente: true,
            observado: false,
        });
    };

    {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;
        aplicar_cdr_baja(db, voucher_id, ticket, &cdr)?;
    }

    let observado = estado_cdr(&cdr) == EstadoSunat::Observado;
    Ok(ResultadoBaja {
        ticket: ticket.to_string(),
        id_baja: id_baja.to_string(),
        codigo: cdr.codigo,
        descripcion: cdr.descripcion,
        pendiente: false,
        observado,
    })
}

/// Comando Tauri: consulta el estado de una baja ya enviada (ticket pendiente).
/// No vuelve a enviar nada a SUNAT; solo consulta y persiste el CDR.
#[tauri::command]
pub async fn consultar_baja_sunat(
    payload: ConsultarBajaPayload,
    db_state: State<'_, crate::AppState>,
) -> Result<ResultadoBaja, String> {
    let (creds, ambiente) = cargar_credenciales_sunat()?;

    let (ticket, id_baja) = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        db.query_row(
            "SELECT ticket, id_baja FROM anulaciones
             WHERE comprobante_id = ?1 AND tipo = 'baja'
               AND ticket IS NOT NULL AND codigo_cdr IS NULL
             ORDER BY id DESC LIMIT 1",
            [payload.voucher_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .map(|(t, id)| (t, id.unwrap_or_default()))
        .ok_or(
            "No hay una Comunicación de Baja pendiente para este comprobante. \
             Vuelva a intentar la anulación."
                .to_string(),
        )?
    };

    esperar_cdr_baja(
        &creds,
        ambiente,
        payload.voucher_id,
        &ticket,
        &id_baja,
        &db_state,
    )
    .await
}

/// Comando Tauri: envía una Comunicación de Baja (RA / RC) a SUNAT,
/// espera el ticket y actualiza el estado del comprobante en la BD.
#[tauri::command]
pub async fn enviar_baja_sunat(
    app: AppHandle,
    payload: EnviarBajaPayload,
    db_state: State<'_, crate::AppState>,
) -> Result<ResultadoBaja, String> {
    use chrono::Local;

    if payload.motivo.trim().is_empty() {
        return Err("El motivo de anulación no puede estar vacío.".to_string());
    }

    let (creds, ambiente) = cargar_credenciales_sunat()?;
    let (p12_bytes, p12_password) = cargar_certificado_sunat(&app)?;
    let ruc = creds.ruc.clone();

    // 1. Leer el comprobante de la BD
    let (numero_comprobante, fecha_emision_str) = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let mut stmt = db
            .prepare(
                "SELECT numero_comprobante, fecha_de_emision
                 FROM comprobantes
                 WHERE id = ?1 AND (estado_sunat IN (2, 5) OR (estado_sunat = 4 AND EXISTS (SELECT 1 FROM anulaciones WHERE comprobante_id = ?1 AND tipo = 'local')))",
            )
            .map_err(|e| e.to_string())?;

        let mut rows = stmt
            .query([payload.voucher_id])
            .map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let nc: String = row.get(0).map_err(|e| e.to_string())?;
            let fe: String = row.get(1).map_err(|e| e.to_string())?;
            (nc, fe)
        } else {
            return Err(
                "Comprobante no encontrado o no está en un estado válido para anular ante SUNAT."
                    .to_string(),
            );
        }
    };

    // 1.b Si ya se envió una baja y SUNAT aún no la confirma, se retoma ese
    // ticket en lugar de enviar un segundo resumen (evita duplicados).
    let baja_pendiente = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        db.query_row(
            "SELECT ticket, id_baja FROM anulaciones
             WHERE comprobante_id = ?1 AND tipo = 'baja'
               AND ticket IS NOT NULL AND codigo_cdr IS NULL
             ORDER BY id DESC LIMIT 1",
            [payload.voucher_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?
    };

    if let Some((ticket, id_baja_previo)) = baja_pendiente {
        let id_baja = id_baja_previo.unwrap_or_default();
        return esperar_cdr_baja(
            &creds,
            ambiente,
            payload.voucher_id,
            &ticket,
            &id_baja,
            &db_state,
        )
        .await;
    }

    // 2. Descomponer el número de comprobante
    let (serie, tipo_doc, correlativo) =
        partir_id_comprobante(&numero_comprobante).or_else(|_| {
            partir_id_comprobante(
                &extraer_id_comprobante(&numero_comprobante).unwrap_or(numero_comprobante.clone()),
            )
        })?;

    // Las Boletas de Venta (tipo "03") NO pueden anularse mediante VoidedDocuments.
    // SUNAT error 2308: DocumentTypeCode "03" no está permitido en VoidedDocumentsLine.
    // La baja de boletas se realiza mediante SummaryDocuments (Resumen Diario),
    // que es un proceso diferente aún no soportado en esta versión.
    if tipo_doc == "03" {
        return Err(
            "Las Boletas de Venta no pueden anularse mediante Comunicación de Baja (VoidedDocuments). \
             SUNAT solo permite anular Facturas, Notas de Crédito y Notas de Débito por este mecanismo. \
             Para anular una boleta, emite una Nota de Crédito electrónica referenciando el comprobante original."
                .to_string(),
        );
    }

    // 3. Calcular fechas
    let hoy = Local::now().format("%Y-%m-%d").to_string();
    let hoy_compact = Local::now().format("%Y%m%d").to_string();

    // Prefijo RA: Comunicación de Baja para Facturas dentro del plazo de 7 días
    let prefix = "RA";

    // Si no se proporcionó correlativo positivo, calcular el siguiente del día
    let correlativo_final = if payload.correlativo_baja > 0 {
        payload.correlativo_baja as i64
    } else {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let patron = format!("{}-{}%", prefix, hoy_compact);
        let count: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM anulaciones WHERE id_baja LIKE ?1",
                [&patron],
                |r| r.get(0),
            )
            .unwrap_or(0);
        count + 1
    };
    let id_baja = format!("{}-{}-{}", prefix, hoy_compact, correlativo_final);

    // fecha_referencia = fecha de emisión del comprobante (formato YYYY-MM-DD para UBL)
    let fecha_ref = crate::validaciones::parse_fecha_emision_iso(&fecha_emision_str)
        .unwrap_or_else(|_| hoy.clone());

    let doc_baja = DocBaja {
        tipo: tipo_doc.clone(),
        serie: serie.clone(),
        correlativo: correlativo.clone(),
        motivo: payload.motivo.clone(),
    };

    // 4. Firmar el XML con el certificado digital .p12
    let xml_firmado = firmar_xml_baja(
        &id_baja,
        &fecha_ref,
        &hoy,
        &ruc,
        &payload.emisor_razon_social,
        &[doc_baja],
        &p12_bytes,
        &p12_password,
    )?;

    // 5. Enviar via sendSummary → obtener ticket
    let ticket = enviar_summary_sunat(&creds, ambiente, &ruc, &id_baja, &xml_firmado).await?;

    // 6. Persistir el ticket antes de consultar: si la consulta se corta, la baja
    // queda recuperable con `consultar_baja_sunat` sin reenviar el resumen.
    {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        persistir_baja_pendiente(
            db,
            payload.voucher_id,
            &payload.motivo,
            &id_baja,
            &ticket,
            &xml_firmado,
        )?;
    }

    // 7. Esperar y consultar el ticket; si no hay confirmación, queda pendiente
    esperar_cdr_baja(
        &creds,
        ambiente,
        payload.voucher_id,
        &ticket,
        &id_baja,
        &db_state,
    )
    .await
}

/// Comando Tauri: descarta una baja pendiente que SUNAT nunca confirmó
/// (por ejemplo, tickets vencidos), para permitir un nuevo envío.
#[tauri::command]
pub fn descartar_baja_pendiente(
    voucher_id: i64,
    db_state: State<'_, crate::AppState>,
) -> Result<(), String> {
    let mut db_guard = db_state
        .db
        .lock()
        .map_err(|_| "Error al bloquear la base de datos".to_string())?;
    let db = db_guard
        .as_mut()
        .ok_or("Base de datos no inicializada".to_string())?;

    let borradas = db
        .execute(
            "DELETE FROM anulaciones
             WHERE comprobante_id = ?1 AND tipo = 'baja'
               AND ticket IS NOT NULL AND codigo_cdr IS NULL",
            [voucher_id],
        )
        .map_err(|e| e.to_string())?;

    if borradas == 0 {
        return Err("No hay una Comunicación de Baja pendiente para este comprobante.".to_string());
    }

    Ok(())
}

/// Anulación local de último recurso (sin conexión a SUNAT).
/// Solo marca el comprobante como anulado en la BD local.
/// Úsese cuando se requiere anular por Nota de Crédito (fuera de plazo)
/// o cuando no hay conectividad y se hará la baja manualmente.
#[tauri::command]
pub fn anular_voucher(
    payload: AnularVoucherPayload,
    db_state: State<'_, crate::AppState>,
) -> Result<(), String> {
    if payload.motivo.trim().is_empty() {
        return Err("El motivo de anulación no puede estar vacío.".to_string());
    }

    let mut db_guard = db_state
        .db
        .lock()
        .map_err(|_| "Error al bloquear la base de datos".to_string())?;
    let db = db_guard
        .as_mut()
        .ok_or("Base de datos no inicializada".to_string())?;

    let rows_affected = db
        .execute(
            "UPDATE comprobantes SET estado_validez = 'anulado', estado_sunat = 4 WHERE id = ?1 AND estado_sunat IN (0, 2, 5)",
            rusqlite::params![payload.voucher_id],
        )
        .map_err(|e| e.to_string())?;

    if rows_affected == 0 {
        return Err(
            "No se pudo anular el comprobante. Verifique que exista y no esté ya anulado.".to_string(),
        );
    }

    // Registrar anulación local en la tabla anulaciones
    db.execute(
        "INSERT INTO anulaciones (
            comprobante_id, tipo, motivo, fecha_anulacion
        ) VALUES (?1, 'local', ?2, datetime('now'))",
        rusqlite::params![payload.voucher_id, payload.motivo],
    )
    .map_err(|e| format!("Error al registrar anulación en tabla anulaciones: {e}"))?;

    Ok(())
}

/// Payload para anular un comprobante localmente en la base de datos.
#[derive(Debug, Deserialize)]
pub struct AnularVoucherPayload {
    pub voucher_id: i64,
    pub motivo: String,
}

// =============================================================================
// MÓDULO: EMISIÓN DE NOTAS DE CRÉDITO PARA ANULACIÓN
// =============================================================================

fn extraer_tag(texto: &str, tag_name: &str) -> Option<String> {
    let open_pat = format!("<{tag_name}");
    let close_pat = format!("</{tag_name}>");
    let pos_open = texto.find(&open_pat)?;
    let pos_close_tag = texto[pos_open..].find('>')? + pos_open + 1;
    let pos_end = texto[pos_close_tag..].find(&close_pat)? + pos_close_tag;
    let val = texto[pos_close_tag..pos_end].trim();
    let val = if val.starts_with("<![CDATA[") && val.ends_with("]]>") {
        &val[9..val.len() - 3]
    } else {
        val
    };
    Some(val.trim().to_string())
}

fn extraer_attr(texto: &str, tag_inicio: &str, attr_nombre: &str) -> Option<String> {
    let pos = texto.find(tag_inicio)?;
    let fin_tag = texto[pos..].find('>')? + pos;
    let tag_str = &texto[pos..fin_tag];
    let attr_pattern = format!("{}=\"", attr_nombre);
    let attr_pos = tag_str.find(&attr_pattern)? + attr_pattern.len();
    let attr_fin = tag_str[attr_pos..].find('"')? + attr_pos;
    Some(tag_str[attr_pos..attr_fin].to_string())
}

struct DatosXmlNota {
    emisor_ubigeo: String,
    emisor_direccion: String,
    establecimiento: String,
    cliente_tipo_doc: String,
    cliente_num_doc: String,
    cliente_nombre: String,
    moneda: String,
    tipo_cambio: Option<crate::xml_builder::Monto>,
    items: Vec<crate::xml_builder::FacturaItem>,
}

fn parsear_xml_para_nota_credito(xml: &str) -> Result<DatosXmlNota, String> {
    // 1. Emisor
    let sup_party = extraer_tag(xml, "cac:AccountingSupplierParty").unwrap_or_default();
    let emisor_ubigeo = extraer_tag(&sup_party, "cbc:ID").unwrap_or_else(|| "150101".to_string());
    let emisor_direccion =
        extraer_tag(&sup_party, "cbc:Line").unwrap_or_else(|| "LIMA".to_string());
    let establecimiento =
        extraer_tag(&sup_party, "cbc:AddressTypeCode").unwrap_or_else(|| "0000".to_string());

    // 2. Cliente
    let cust_party = extraer_tag(xml, "cac:AccountingCustomerParty").unwrap_or_default();
    let cliente_tipo_doc =
        extraer_attr(&cust_party, "<cbc:ID", "schemeID").unwrap_or_else(|| "0".to_string());
    let cliente_num_doc = extraer_tag(&cust_party, "cbc:ID").unwrap_or_else(|| "0".to_string());
    let cliente_nombre = extraer_tag(&cust_party, "cbc:RegistrationName")
        .unwrap_or_else(|| "CLIENTES VARIOS".to_string());

    // 3. Moneda y tipo de cambio
    let moneda = extraer_tag(xml, "cbc:DocumentCurrencyCode").unwrap_or_else(|| "PEN".to_string());
    let tipo_cambio = extraer_tag(xml, "cbc:CalculationRate")
        .and_then(|s| s.parse::<f64>().ok())
        .map(crate::xml_builder::Monto);

    // 4. Items (InvoiceLine)
    let mut items = Vec::new();
    let open_line = "<cac:InvoiceLine>";
    let close_line = "</cac:InvoiceLine>";
    let mut cursor = 0;

    while let Some(start_pos) = xml[cursor..].find(open_line) {
        let abs_start = cursor + start_pos + open_line.len();
        let abs_end = match xml[abs_start..].find(close_line) {
            Some(end) => abs_start + end,
            None => break,
        };
        let line_content = &xml[abs_start..abs_end];
        cursor = abs_end + close_line.len();

        let unidad = extraer_attr(line_content, "<cbc:InvoicedQuantity", "unitCode")
            .unwrap_or_else(|| "NIU".to_string());
        let cantidad: f64 = extraer_tag(line_content, "cbc:InvoicedQuantity")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1.0);
        let subtotal: f64 = extraer_tag(line_content, "cbc:LineExtensionAmount")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);

        let pricing_ref = extraer_tag(line_content, "cac:PricingReference").unwrap_or_default();
        let precio_unitario: f64 = extraer_tag(&pricing_ref, "cbc:PriceAmount")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);

        let price_block = extraer_tag(line_content, "cac:Price").unwrap_or_default();
        let valor_unitario: f64 = extraer_tag(&price_block, "cbc:PriceAmount")
            .and_then(|s| s.parse().ok())
            .unwrap_or(if cantidad > 0.0 {
                subtotal / cantidad
            } else {
                0.0
            });

        let igv: f64 = extraer_tag(line_content, "cbc:TaxAmount")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0);

        let afectacion = extraer_tag(line_content, "cbc:TaxExemptionReasonCode")
            .unwrap_or_else(|| "10".to_string());

        let item_block = extraer_tag(line_content, "cac:Item").unwrap_or_default();
        let descripcion =
            extraer_tag(&item_block, "cbc:Description").unwrap_or_else(|| "Ítem".to_string());

        items.push(crate::xml_builder::FacturaItem {
            unidad,
            cantidad: crate::xml_builder::Monto(cantidad),
            valor_unitario: crate::xml_builder::Monto(valor_unitario),
            precio_unitario: crate::xml_builder::Monto(precio_unitario),
            subtotal: crate::xml_builder::Monto(subtotal),
            igv: crate::xml_builder::Monto(igv),
            icbper: crate::xml_builder::Monto(0.0),
            afectacion,
            descripcion,
        });
    }

    if items.is_empty() {
        return Err(
            "No se encontraron ítems válidos en el XML del comprobante original.".to_string(),
        );
    }

    Ok(DatosXmlNota {
        emisor_ubigeo,
        emisor_direccion,
        establecimiento,
        cliente_tipo_doc,
        cliente_num_doc,
        cliente_nombre,
        moneda,
        tipo_cambio,
        items,
    })
}

#[derive(Debug, Deserialize)]
pub struct EmitirNotaCreditoPayload {
    pub voucher_id: i64,
    pub serie_nota: String,
    pub tipo_nota: String,
    pub motivo: String,
    pub emisor_razon_social: String,
}

#[derive(Debug, Serialize)]
pub struct ResumenNotaCredito {
    pub numero_nota: String,
    pub voucher_referenciado: String,
    pub ticket: Option<String>,
    pub codigo: String,
    pub descripcion: String,
    pub observado: bool,
}

/// Emite una Nota de Crédito electrónica (UBL 2.1) ante SUNAT para anular un comprobante (Factura o Boleta).
#[tauri::command]
pub async fn emitir_nota_credito_anulacion(
    app: AppHandle,
    payload: EmitirNotaCreditoPayload,
    db_state: State<'_, crate::AppState>,
) -> Result<ResumenNotaCredito, String> {
    use crate::xml_builder::{
        canonicalize_signed_info, canonicalize_xml, generate_xml, hash_xml_sha256, totales_de,
        FacturaPayload,
    };
    use criptor::{parse_pkcs12, sign_hash_with_key};

    let (creds, ambiente) = cargar_credenciales_sunat()?;
    let (p12_bytes, p12_password) = cargar_certificado_sunat(&app)?;
    let ruc = creds.ruc.clone();

    // 1. Obtener comprobante original de la BD
    let (orig_numero, orig_xml) = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let mut stmt = db
            .prepare(
                "SELECT numero_comprobante, xml_firmado
                 FROM comprobantes
                 WHERE id = ?1",
            )
            .map_err(|e| e.to_string())?;

        let mut rows = stmt
            .query([payload.voucher_id])
            .map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let nc: String = row.get(0).map_err(|e| e.to_string())?;
            let xml: Option<String> = row.get(1).map_err(|e| e.to_string())?;
            (
                nc,
                xml.ok_or_else(|| "El comprobante no tiene XML firmado.".to_string())?,
            )
        } else {
            return Err("Comprobante no encontrado.".to_string());
        }
    };

    // 2. Extraer tipo del comprobante original
    let (_orig_serie, orig_tipo, _orig_correlativo) = partir_id_comprobante(&orig_numero)?;

    // 3. Determinar y validar la serie de la Nota de Crédito
    let serie_nota = if payload.serie_nota.trim().is_empty() {
        if orig_tipo == "03" {
            "BC01".to_string()
        } else {
            "FC01".to_string()
        }
    } else {
        payload.serie_nota.trim().to_uppercase()
    };

    if orig_tipo == "03" && !serie_nota.starts_with('B') {
        return Err("Para referenciar una Boleta de Venta, la serie de la Nota de Crédito debe comenzar con 'B' (ej: BC01).".to_string());
    }
    if orig_tipo == "01" && !serie_nota.starts_with('F') {
        return Err("Para referenciar una Factura, la serie de la Nota de Crédito debe comenzar con 'F' (ej: FC01).".to_string());
    }

    // 4. Calcular correlativo de la Nota de Crédito
    let correlativo_actual: i64 = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        db.query_row(
            "SELECT numero_actual FROM series
              WHERE codigo = ?1 AND tipo_documento = '07' AND activo = 1",
            [&serie_nota],
            |r| r.get(0),
        )
        .map_err(|_| {
            format!(
                "La serie {serie_nota} no existe, está inactiva o no es una serie de Nota de Crédito. Configúrala en Configuración > Series antes de emitir la nota."
            )
        })?
    };
    let correlativo_str = format!("{:08}", correlativo_actual);
    let numero_nota = format!("{}-{}", serie_nota, correlativo_str);

    // 5. Parsear datos e ítems del XML original
    let datos_xml = parsear_xml_para_nota_credito(&orig_xml)?;
    let totales = totales_de(&datos_xml.items);

    let hoy = chrono::Local::now().format("%Y-%m-%d").to_string();
    let hora = chrono::Local::now().format("%H:%M:%S").to_string();

    let mut nc_payload = FacturaPayload {
        hash_xml: String::new(),
        firma: String::new(),
        certificado: String::new(),
        serie: serie_nota.clone(),
        correlativo: correlativo_str.clone(),
        establecimiento: datos_xml.establecimiento,
        fecha_emision: hoy.clone(),
        hora_emision: hora,
        forma_pago: "Contado".to_string(),
        fecha_vencimiento: None,
        monto_neto_pendiente: None,
        tipo_comprobante: "07".to_string(),
        tipo_operacion: "0101".to_string(),
        moneda: datos_xml.moneda,
        tipo_cambio: datos_xml.tipo_cambio,
        emisor_ruc: ruc.clone(),
        emisor_razon_social: payload.emisor_razon_social.clone(),
        emisor_ubigeo: datos_xml.emisor_ubigeo,
        emisor_direccion: datos_xml.emisor_direccion,
        cliente_tipo_doc: datos_xml.cliente_tipo_doc,
        cliente_num_doc: datos_xml.cliente_num_doc,
        cliente_nombre: datos_xml.cliente_nombre.clone(),
        total_gravado: totales.base_total.into(),
        total_igv: totales.igv.into(),
        total_pagar: totales.total_pagar.into(),
        items: datos_xml.items,
        cuotas: Vec::new(),
        tipo_nota: Some(payload.tipo_nota.clone()),
        motivo: Some(payload.motivo.clone()),
        doc_referencia_numero: Some(orig_numero.clone()),
        doc_referencia_tipo: Some(orig_tipo.clone()),
    };

    // 6. Generar XML y firmar con el certificado digital .p12
    let raw_xml = generate_xml(&nc_payload)?;
    let c14n_xml = canonicalize_xml(&raw_xml)?;
    let hash_b64 = hash_xml_sha256(&c14n_xml);

    let (cert_info, private_key) = parse_pkcs12(&p12_bytes, &p12_password)
        .map_err(|e| format!("Error procesando el certificado: {}", e))?;

    if !cert_info.is_valid_now() {
        return Err("El certificado se encuentra vencido.".into());
    }

    nc_payload.hash_xml = hash_b64.clone();
    nc_payload.firma = "DUMMY".to_string();
    nc_payload.certificado = cert_info.x509_base64.clone();

    let temp_xml = generate_xml(&nc_payload)?;
    let c14n_signed_info = canonicalize_signed_info(&temp_xml)?;
    let hash_signed_info_b64 = hash_xml_sha256(&c14n_signed_info);

    let hash_array: [u8; 32] = general_purpose::STANDARD
        .decode(&hash_signed_info_b64)
        .map_err(|_| "Error decodificando hash base64".to_string())?
        .try_into()
        .map_err(|_| "Hash debe ser de 32 bytes".to_string())?;

    let firma_b64 = sign_hash_with_key(&private_key, &hash_array)
        .map_err(|e| format!("Error firmando XML de Nota de Crédito: {}", e))?;

    nc_payload.firma = firma_b64;
    let xml_firmado = generate_xml(&nc_payload)?;

    // 7. Enviar a SUNAT via sendBill
    let cdr = enviar_comprobante_sunat(
        &creds,
        ambiente,
        &ruc,
        "07",
        &serie_nota,
        &correlativo_str,
        &xml_firmado,
    )
    .await?;

    let estado_resultado = estado_cdr(&cdr);
    if !estado_resultado.es_valido() {
        return Err(format!(
            "SUNAT rechazó la Nota de Crédito (código {}): {}",
            cdr.codigo, cdr.descripcion
        ));
    }

    // 8. Registrar en BD: Guardar la Nota de Crédito, anular el comprobante original y registrar en historial
    {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let tx = db.transaction().map_err(|e| e.to_string())?;

        tx.execute(
            "INSERT INTO comprobantes (
                fecha_de_emision, cliente, numero_comprobante, estado_validez,
                estado_pago, moneda, tipo_cambio, gravado, igv, total,
                forma_pago, monto_neto_pendiente, hash_cpe, xml_firmado,
                estado_sunat, codigo_cdr, descripcion_cdr, xml_cdr
            ) VALUES (?1, ?2, ?3, ?13, 'pagado', ?4, ?5, ?6, ?7, ?8, 'Contado', 0, ?9, ?10, ?14, ?11, ?12, ?15)",
            rusqlite::params![
                hoy,
                datos_xml.cliente_nombre,
                numero_nota,
                nc_payload.moneda,
                nc_payload.tipo_cambio.map(|m| m.0),
                totales.base_gravada,
                totales.igv,
                totales.total_pagar,
                hash_b64,
                xml_firmado,
                cdr.codigo,
                cdr.descripcion,
                estado_resultado.validez(),
                estado_resultado.codigo(),
                cdr.xml_cdr
            ],
        )
        .map_err(|e| format!("Error guardando Nota de Crédito en comprobantes: {e}"))?;

        tx.execute(
            "UPDATE comprobantes
             SET estado_validez = 'anulado', estado_sunat = ?1
             WHERE id = ?2",
            rusqlite::params![EstadoSunat::Anulado.codigo(), payload.voucher_id],
        )
        .map_err(|e| format!("Error actualizando estado del comprobante original: {e}"))?;

        tx.execute(
            "INSERT INTO anulaciones (
                comprobante_id, tipo, motivo, id_baja, codigo_cdr, descripcion_cdr, xml_cdr, xml_baja_firmado, fecha_anulacion
            ) VALUES (?1, 'nota_credito', ?2, ?3, ?4, ?5, ?6, ?7, datetime('now'))",
            rusqlite::params![
                payload.voucher_id,
                payload.motivo,
                numero_nota,
                cdr.codigo,
                cdr.descripcion,
                cdr.xml_cdr,
                xml_firmado
            ],
        )
        .map_err(|e| format!("Error registrando anulación en historial: {e}"))?;

        tx.execute(
            "UPDATE series SET numero_actual = ?1 WHERE codigo = ?2",
            rusqlite::params![correlativo_actual + 1, serie_nota],
        )
        .map_err(|e| format!("Error actualizando correlativo de serie: {e}"))?;

        tx.commit().map_err(|e| e.to_string())?;
    }

    Ok(ResumenNotaCredito {
        numero_nota,
        voucher_referenciado: orig_numero,
        ticket: None,
        codigo: cdr.codigo,
        descripcion: cdr.descripcion,
        observado: estado_resultado == EstadoSunat::Observado,
    })
}

#[derive(Debug, Deserialize)]
pub struct EmitirNotaDebitoPayload {
    pub voucher_id: i64,
    pub serie_nota: String,
    pub tipo_nota: String,
    pub motivo: String,
    #[serde(default)]
    pub monto: Option<f64>,
    pub emisor_razon_social: String,
}

#[derive(Debug, Serialize)]
pub struct ResumenNotaDebito {
    pub numero_nota: String,
    pub voucher_referenciado: String,
    pub ticket: Option<String>,
    pub codigo: String,
    pub descripcion: String,
    pub observado: bool,
}

/// Emite una Nota de Débito electrónica (UBL 2.1) ante SUNAT para incrementar
/// o ajustar un comprobante (Factura o Boleta).
#[tauri::command]
pub async fn emitir_nota_debito(
    app: AppHandle,
    payload: EmitirNotaDebitoPayload,
    db_state: State<'_, crate::AppState>,
) -> Result<ResumenNotaDebito, String> {
    use crate::xml_builder::{
        canonicalize_signed_info, canonicalize_xml, generate_xml, hash_xml_sha256, totales_de,
        FacturaPayload,
    };
    use criptor::{parse_pkcs12, sign_hash_with_key};

    let (creds, ambiente) = cargar_credenciales_sunat()?;
    let (p12_bytes, p12_password) = cargar_certificado_sunat(&app)?;
    let ruc = creds.ruc.clone();

    // 1. Obtener comprobante original de la BD
    let (orig_numero, orig_xml) = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let mut stmt = db
            .prepare(
                "SELECT numero_comprobante, xml_firmado
                 FROM comprobantes
                 WHERE id = ?1",
            )
            .map_err(|e| e.to_string())?;

        let mut rows = stmt
            .query([payload.voucher_id])
            .map_err(|e| e.to_string())?;
        if let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let nc: String = row.get(0).map_err(|e| e.to_string())?;
            let xml: Option<String> = row.get(1).map_err(|e| e.to_string())?;
            (
                nc,
                xml.ok_or_else(|| "El comprobante no tiene XML firmado.".to_string())?,
            )
        } else {
            return Err("Comprobante no encontrado.".to_string());
        }
    };

    // 2. Extraer tipo del comprobante original
    let (_orig_serie, orig_tipo, _orig_correlativo) = partir_id_comprobante(&orig_numero)?;

    // 3. Determinar y validar la serie de la Nota de Débito
    let serie_nota = if payload.serie_nota.trim().is_empty() {
        if orig_tipo == "03" {
            "BD01".to_string()
        } else {
            "FD01".to_string()
        }
    } else {
        payload.serie_nota.trim().to_uppercase()
    };

    if orig_tipo == "03" && !serie_nota.starts_with('B') {
        return Err("Para referenciar una Boleta de Venta, la serie de la Nota de Débito debe comenzar con 'B' (ej: BD01).".to_string());
    }
    if orig_tipo == "01" && !serie_nota.starts_with('F') {
        return Err("Para referenciar una Factura, la serie de la Nota de Débito debe comenzar con 'F' (ej: FD01).".to_string());
    }

    // 4. Calcular correlativo de la Nota de Débito
    let correlativo_actual: i64 = {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        db.query_row(
            "SELECT numero_actual FROM series
              WHERE codigo = ?1 AND tipo_documento = '08' AND activo = 1",
            [&serie_nota],
            |r| r.get(0),
        )
        .map_err(|_| {
            format!(
                "La serie {serie_nota} no existe, está inactiva o no es una serie de Nota de Débito. Configúrala en Configuración > Series antes de emitir la nota."
            )
        })?
    };
    let correlativo_str = format!("{:08}", correlativo_actual);
    let numero_nota = format!("{}-{}", serie_nota, correlativo_str);

    // 5. Parsear datos del XML original y preparar ítems de la nota de débito
    let datos_xml = parsear_xml_para_nota_credito(&orig_xml)?;
    let items = if let Some(monto) = payload.monto {
        if monto > 0.0 {
            let base = (monto / 1.18 * 100.0).round() / 100.0;
            let igv = monto - base;
            vec![crate::xml_builder::FacturaItem {
                unidad: "NIU".to_string(),
                cantidad: crate::xml_builder::Monto(1.0),
                valor_unitario: crate::xml_builder::Monto(base),
                precio_unitario: crate::xml_builder::Monto(monto),
                subtotal: crate::xml_builder::Monto(base),
                igv: crate::xml_builder::Monto(igv),
                icbper: crate::xml_builder::Monto(0.0),
                afectacion: "10".to_string(),
                descripcion: payload.motivo.clone(),
            }]
        } else {
            datos_xml.items
        }
    } else {
        datos_xml.items
    };
    let totales = totales_de(&items);

    let hoy = chrono::Local::now().format("%Y-%m-%d").to_string();
    let hora = chrono::Local::now().format("%H:%M:%S").to_string();

    let mut nd_payload = FacturaPayload {
        hash_xml: String::new(),
        firma: String::new(),
        certificado: String::new(),
        serie: serie_nota.clone(),
        correlativo: correlativo_str.clone(),
        establecimiento: datos_xml.establecimiento,
        fecha_emision: hoy.clone(),
        hora_emision: hora,
        forma_pago: "Contado".to_string(),
        fecha_vencimiento: None,
        monto_neto_pendiente: None,
        tipo_comprobante: "08".to_string(),
        tipo_operacion: "0101".to_string(),
        moneda: datos_xml.moneda,
        tipo_cambio: datos_xml.tipo_cambio,
        emisor_ruc: ruc.clone(),
        emisor_razon_social: payload.emisor_razon_social.clone(),
        emisor_ubigeo: datos_xml.emisor_ubigeo,
        emisor_direccion: datos_xml.emisor_direccion,
        cliente_tipo_doc: datos_xml.cliente_tipo_doc,
        cliente_num_doc: datos_xml.cliente_num_doc,
        cliente_nombre: datos_xml.cliente_nombre.clone(),
        total_gravado: totales.base_total.into(),
        total_igv: totales.igv.into(),
        total_pagar: totales.total_pagar.into(),
        items,
        cuotas: Vec::new(),
        tipo_nota: Some(payload.tipo_nota.clone()),
        motivo: Some(payload.motivo.clone()),
        doc_referencia_numero: Some(orig_numero.clone()),
        doc_referencia_tipo: Some(orig_tipo.clone()),
    };

    // 6. Generar XML y firmar con certificado
    let raw_xml = generate_xml(&nd_payload)?;
    let c14n_xml = canonicalize_xml(&raw_xml)?;
    let hash_b64 = hash_xml_sha256(&c14n_xml);

    let (cert_info, private_key) = parse_pkcs12(&p12_bytes, &p12_password)
        .map_err(|e| format!("Error procesando el certificado: {}", e))?;

    if !cert_info.is_valid_now() {
        return Err("El certificado se encuentra vencido.".into());
    }

    nd_payload.hash_xml = hash_b64.clone();
    nd_payload.firma = "DUMMY".to_string();
    nd_payload.certificado = cert_info.x509_base64.clone();

    let temp_xml = generate_xml(&nd_payload)?;
    let c14n_signed_info = canonicalize_signed_info(&temp_xml)?;
    let hash_signed_info_b64 = hash_xml_sha256(&c14n_signed_info);

    let hash_array: [u8; 32] = general_purpose::STANDARD
        .decode(&hash_signed_info_b64)
        .map_err(|_| "Error decodificando hash base64".to_string())?
        .try_into()
        .map_err(|_| "Hash debe ser de 32 bytes".to_string())?;

    let firma_b64 = sign_hash_with_key(&private_key, &hash_array)
        .map_err(|e| format!("Error firmando XML de Nota de Débito: {}", e))?;

    nd_payload.firma = firma_b64;
    let xml_firmado = generate_xml(&nd_payload)?;

    // 7. Enviar a SUNAT via sendBill
    let cdr = enviar_comprobante_sunat(
        &creds,
        ambiente,
        &ruc,
        "08",
        &serie_nota,
        &correlativo_str,
        &xml_firmado,
    )
    .await?;

    let estado_resultado = estado_cdr(&cdr);
    if !estado_resultado.es_valido() {
        return Err(format!(
            "SUNAT rechazó la Nota de Débito (código {}): {}",
            cdr.codigo, cdr.descripcion
        ));
    }

    // 8. Registrar en BD: Guardar la Nota de Débito
    {
        let mut db_guard = db_state
            .db
            .lock()
            .map_err(|_| "Error al bloquear la base de datos".to_string())?;
        let db = db_guard
            .as_mut()
            .ok_or("Base de datos no inicializada".to_string())?;

        let tx = db.transaction().map_err(|e| e.to_string())?;

        tx.execute(
            "INSERT INTO comprobantes (
                fecha_de_emision, cliente, numero_comprobante, estado_validez,
                estado_pago, moneda, tipo_cambio, gravado, igv, total,
                forma_pago, monto_neto_pendiente, hash_cpe, xml_firmado,
                estado_sunat, codigo_cdr, descripcion_cdr, xml_cdr
            ) VALUES (?1, ?2, ?3, ?13, 'pagado', ?4, ?5, ?6, ?7, ?8, 'Contado', 0, ?9, ?10, ?14, ?11, ?12, ?15)",
            rusqlite::params![
                hoy,
                datos_xml.cliente_nombre,
                numero_nota,
                nd_payload.moneda,
                nd_payload.tipo_cambio.map(|m| m.0),
                totales.base_gravada,
                totales.igv,
                totales.total_pagar,
                hash_b64,
                xml_firmado,
                cdr.codigo,
                cdr.descripcion,
                estado_resultado.validez(),
                estado_resultado.codigo(),
                cdr.xml_cdr
            ],
        )
        .map_err(|e| format!("Error guardando Nota de Débito en comprobantes: {e}"))?;

        tx.execute(
            "UPDATE series SET numero_actual = ?1 WHERE codigo = ?2",
            rusqlite::params![correlativo_actual + 1, serie_nota],
        )
        .map_err(|e| format!("Error actualizando correlativo de serie: {e}"))?;

        tx.commit().map_err(|e| e.to_string())?;
    }

    Ok(ResumenNotaDebito {
        numero_nota,
        voucher_referenciado: orig_numero,
        ticket: None,
        codigo: cdr.codigo,
        descripcion: cdr.descripcion,
        observado: estado_resultado == EstadoSunat::Observado,
    })
}

/// Comando Tauri para firmar un XML (o su hash) con el certificado .p12
#[tauri::command]
pub fn firmar_factura_sunat(
    app: AppHandle,
    hash_xml: Vec<u8>,
) -> Result<(String, String), String> {
    use criptor::{parse_pkcs12, sign_hash_with_key};

    let (p12_bytes, p12_password) = cargar_certificado_sunat(&app)?;
    let (cert_info, private_key) =
        parse_pkcs12(&p12_bytes, &p12_password).map_err(|e| e.to_string())?;

    if !cert_info.is_valid_now() {
        return Err("Certificado vencido".into());
    }

    let hash_array: [u8; 32] = hash_xml
        .try_into()
        .map_err(|_| "El hash debe ser exactamente 32 bytes".to_string())?;

    let firma = sign_hash_with_key(&private_key, &hash_array).map_err(|e| e.to_string())?;

    Ok((firma, cert_info.x509_base64))
}

// =============================================================================
// TESTS
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// El nombre del ZIP tiene que salir del `cbc:ID` del XML, no de otra fuente.
    /// Con el desfase anterior (`numero_comprobante` a 7 dígitos, XML a 8) SUNAT
    /// devolvía la observación 1036.
    #[test]
    fn el_nombre_del_zip_coincide_con_el_cbc_id() {
        for (serie, tipo, xml_id) in [
            ("B001", "03", "B001-00000003"),
            ("F001", "01", "F001-00000001"),
            ("B999", "03", "B999-00012345"),
        ] {
            let xml = format!("<cbc:ID>{xml_id}</cbc:ID>");
            let (serie_extraida, tipo_extraido, correlativo) =
                partir_id_comprobante(&extraer_id_comprobante(&xml).unwrap()).unwrap();

            assert_eq!(serie_extraida, serie);
            assert_eq!(tipo_extraido, tipo);
            // El número que SUNAT extrae del nombre (la parte tras el tipo de
            // comprobante) debe ser idéntico al `cbc:ID`.
            assert_eq!(format!("{}-{}", serie_extraida, correlativo), xml_id);

            // Y el nombre final del ZIP contiene exactamente el cbc:ID.
            let (zip, _bytes) = empaquetar_xml_sunat(
                "1790550077682",
                &tipo_extraido,
                &serie_extraida,
                &correlativo,
                &xml,
            )
            .unwrap();
            assert!(zip.contains(xml_id), "{zip} no contiene {xml_id}");
            assert!(zip.ends_with(".zip"));
        }
    }

    #[test]
    fn extraer_id_comprobante_tolera_espacios() {
        let xml = "<cbc:ID>\n  F001-00000009\n</cbc:ID>";
        assert_eq!(extraer_id_comprobante(xml).unwrap(), "F001-00000009");
    }

    #[test]
    fn extraer_id_comprobante_falla_si_no_hay_id() {
        assert!(extraer_id_comprobante("<Invoice><cbc:IDPago/></Invoice>").is_err());
        assert!(extraer_id_comprobante("<cbc:ID></cbc:ID>").is_err());
        assert!(extraer_id_comprobante("no hay xml aqui").is_err());
        // El ID de la línea no debe confundirse con el del comprobante.
        let con_dos = "<cbc:ID>B001-00000003</cbc:ID>...<cbc:ID>1</cbc:ID>";
        assert_eq!(extraer_id_comprobante(con_dos).unwrap(), "B001-00000003");
    }

    #[test]
    fn partir_id_comprobante_rechaza_numeros_malos() {
        // Sin correlativo, serie corta, letras donde van dígitos, serie inválida.
        for malo in [
            "B001",
            "B001-",
            "B01-00000001",
            "B001-0000A001",
            "X001-00000001",
            "B00A-00000001",
            "B001-00000001-extra",
            "",
        ] {
            assert!(
                partir_id_comprobante(malo).is_err(),
                "{malo} debió ser rechazado"
            );
        }
    }

    #[test]
    fn test_empaquetar_xml_sunat() {
        let xml_mock = "<Invoice>Contenido de prueba</Invoice>";
        let (filename, zip_bytes) =
            empaquetar_xml_sunat("20123456789", "01", "F001", "00000001", xml_mock).unwrap();

        assert_eq!(filename, "20123456789-01-F001-00000001.zip");
        assert!(zip_bytes.len() > 20);

        let mut archive = ZipArchive::new(Cursor::new(zip_bytes)).unwrap();
        assert_eq!(archive.len(), 1);

        let mut file = archive.by_index(0).unwrap();
        assert_eq!(file.name(), "20123456789-01-F001-00000001.xml");

        let mut extracted = String::new();
        file.read_to_string(&mut extracted).unwrap();
        assert_eq!(extracted, xml_mock);
    }

    #[test]
    fn test_nombre_archivo_boleta() {
        let (filename, _) =
            empaquetar_xml_sunat("20123456789", "03", "B001", "00000042", "<Invoice/>").unwrap();
        assert_eq!(filename, "20123456789-03-B001-00000042.zip");
    }

    #[test]
    fn mapea_estado_sunat_segun_la_respuesta_de_sunat() {
        assert_eq!(estado_desde_cdr("0"), EstadoSunat::Aceptado);
        assert_eq!(estado_desde_cdr("2335"), EstadoSunat::Rechazado);
        assert_eq!(estado_desde_cdr("4012"), EstadoSunat::Observado);
        assert_eq!(estado_desde_cdr("4000"), EstadoSunat::Observado);
        assert_eq!(estado_desde_cdr("98"), EstadoSunat::EnProceso);
        assert_eq!(estado_desde_cdr(""), EstadoSunat::Pendiente);

        assert_eq!(estado_desde_cdr("ACEPTADO"), EstadoSunat::Aceptado);
        assert_eq!(estado_desde_cdr("aceptada"), EstadoSunat::Aceptado);
        assert_eq!(estado_desde_cdr("EN_PROCESO"), EstadoSunat::EnProceso);
        assert_eq!(estado_desde_cdr("en proceso"), EstadoSunat::EnProceso);
        assert_eq!(estado_desde_cdr("OBSERVADO"), EstadoSunat::Observado);
        assert_eq!(estado_desde_cdr("RECHAZADO"), EstadoSunat::Rechazado);
        assert_eq!(estado_desde_cdr("PENDIENTE"), EstadoSunat::Pendiente);
        assert_eq!(estado_desde_cdr("ANULADO"), EstadoSunat::Anulado);
    }

    #[test]
    fn observado_es_valido_y_conserva_estado_propio() {
        let observado = estado_desde_cdr("4012");
        assert_eq!(observado.codigo(), 5);
        assert_eq!(observado.validez(), "aceptado");
        assert!(observado.es_valido());

        let rechazado = estado_desde_cdr("2335");
        assert_eq!(rechazado.codigo(), 3);
        assert_eq!(rechazado.validez(), "rechazado");
        assert!(!rechazado.es_valido());

        let en_proceso = EstadoSunat::desde_codigo(1).unwrap();
        assert_eq!(en_proceso, EstadoSunat::EnProceso);
        assert_eq!(en_proceso.validez(), "registrado");
        assert_eq!(EstadoSunat::Observado.codigo(), 5);
        assert!(EstadoSunat::desde_codigo(6).is_none());
    }

    #[test]
    fn test_parsear_cdr_aceptado() {
        let cdr_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <ApplicationResponse>
            <cbc:ResponseCode>0</cbc:ResponseCode>
            <cbc:Description>La Factura numero F001-00000001, ha sido aceptada</cbc:Description>
        </ApplicationResponse>"#;

        let cdr = parsear_cdr(cdr_xml).unwrap();
        assert_eq!(cdr.codigo, "0");
        assert!(cdr.descripcion.contains("aceptada"));
        assert!(!cdr.observado);
        assert_eq!(estado_cdr(&cdr), EstadoSunat::Aceptado);
    }

    #[test]
    fn test_parsear_cdr_aceptado_con_observaciones_en_notas() {
        let cdr_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <ApplicationResponse xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
            <cbc:ResponseCode>0</cbc:ResponseCode>
            <cbc:Description>La Factura numero F001-00000001, ha sido aceptada</cbc:Description>
            <cbc:Note>4000: El comprobante fue registrado con observaciones tributarias</cbc:Note>
            <cbc:Note>4012: El ubigeo indicado no coincide con el registrado</cbc:Note>
        </ApplicationResponse>"#;

        let cdr = parsear_cdr(cdr_xml).unwrap();
        assert_eq!(cdr.codigo, "0");
        assert!(cdr.observado);
        assert_eq!(estado_cdr(&cdr), EstadoSunat::Observado);
        assert_eq!(estado_cdr(&cdr).validez(), "aceptado");
    }

    #[test]
    fn test_parsear_cdr_observacion_en_status_reason_code() {
        let cdr_xml = r#"<ApplicationResponse>
            <cbc:ResponseCode>0</cbc:ResponseCode>
            <cbc:Description>Aceptada</cbc:Description>
            <cac:Status><cbc:StatusReasonCode>4093</cbc:StatusReasonCode><cbc:StatusReason>Observacion</cbc:StatusReason></cac:Status>
        </ApplicationResponse>"#;

        let cdr = parsear_cdr(cdr_xml).unwrap();
        assert!(cdr.observado);
        assert_eq!(estado_cdr(&cdr), EstadoSunat::Observado);
    }

    #[test]
    fn test_parsear_cdr_rechazado() {
        let cdr_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <ApplicationResponse>
            <cbc:ResponseCode>2335</cbc:ResponseCode>
            <cbc:Description>El valor del campo firma digital es invalido</cbc:Description>
        </ApplicationResponse>"#;

        let cdr = parsear_cdr(cdr_xml).unwrap();
        assert_eq!(cdr.codigo, "2335");
        assert!(cdr.descripcion.contains("firma digital"));
    }

    #[test]
    fn test_render_xml_baja_tags_namespace() {
        use super::DocBaja;

        let doc = DocBaja {
            tipo: "01".to_string(),
            serie: "F001".to_string(),
            correlativo: "00000002".to_string(),
            motivo: "ERROR EN RUC".to_string(),
        };

        let xml = super::render_xml_baja(
            "RA-20261022-1",
            "2026-10-22",
            "2026-10-22",
            "20123456789",
            "EMPRESA DE PRUEBA SAC",
            &[doc],
            "",
            "",
            "",
        )
        .unwrap();

        assert!(xml.contains("<sac:VoidedDocumentsLine>"));
        assert!(xml.contains("<cbc:DocumentTypeCode>01</cbc:DocumentTypeCode>"));
        assert!(xml.contains("<sac:DocumentSerialID>F001</sac:DocumentSerialID>"));
        assert!(xml.contains("<sac:DocumentNumberID>00000002</sac:DocumentNumberID>"));
        assert!(xml.contains(
            "<sac:VoidReasonDescription><![CDATA[ERROR EN RUC]]></sac:VoidReasonDescription>"
        ));
        assert!(!xml.contains("<cbc:DocumentSerialID>"));
        assert!(!xml.contains("<cbc:DocumentNumberID>"));
    }

    /// El 0135 ("No se pudo encolar el pedido") no es rechazo: se reintenta.
    #[test]
    fn errores_transitorios_de_sunat_se_reconocen() {
        assert!(es_error_transitorio_sunat(
            "Error SUNAT (Fault): El sistema no puede responder su solicitud. (No se pudo encolar el pedido) - Detalle: value='ticket: 1794877974852 error: Encolar archivo Error (2059)'"
        ));
        assert!(es_error_transitorio_sunat(
            "Error de red consultando ticket: timeout"
        ));
        assert!(!es_error_transitorio_sunat(
            "SUNAT rechazó el comprobante (statusCode 99)"
        ));
        assert!(!es_error_transitorio_sunat(
            "SUNAT rechazó la Nota de Crédito (código 2335): la firma digital no es válida"
        ));
    }

    fn db_de_prueba() -> rusqlite::Connection {
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        crate::db::obtener_migraciones()
            .to_latest(&mut conn)
            .unwrap();
        conn.execute(
            "INSERT OR IGNORE INTO tipos_pago (codigo, descripcion) VALUES ('Contado', 'Pago al contado')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO comprobantes (
                fecha_de_emision, cliente, numero_comprobante, estado_pago,
                moneda, gravado, igv, total, forma_pago, estado_sunat, estado_validez
            ) VALUES ('2026-11-16', 'CLIENTE', 'F001-00000002', 'pagado',
                'PEN', 15.68, 2.82, 18.5, 'Contado', 2, 'aceptado')",
            [],
        )
        .unwrap();
        conn
    }

    /// El ticket se guarda antes de consultar: así la baja se puede retomar.
    #[test]
    fn la_baja_pendiente_se_guarda_y_se_cierra_con_el_cdr() {
        let conn = db_de_prueba();

        persistir_baja_pendiente(
            &conn,
            1,
            "ERROR EN RUC",
            "RA-20261116-1",
            "TICKET-1",
            "<baja/>",
        )
        .unwrap();

        let (ticket, codigo_cdr): (Option<String>, Option<String>) = conn
            .query_row(
                "SELECT ticket, codigo_cdr FROM anulaciones WHERE comprobante_id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(ticket.as_deref(), Some("TICKET-1"));
        assert!(codigo_cdr.is_none(), "aún no hay CDR");

        let cdr = CdrSunat {
            codigo: "0".to_string(),
            descripcion: "Aceptada".to_string(),
            xml_cdr: "<cdr/>".to_string(),
            observado: false,
        };
        aplicar_cdr_baja(&conn, 1, "TICKET-1", &cdr).unwrap();

        let (validez, estado_sunat): (String, i64) = conn
            .query_row(
                "SELECT estado_validez, estado_sunat FROM comprobantes WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(validez, "anulado");
        assert_eq!(estado_sunat, 4);

        let codigo: String = conn
            .query_row(
                "SELECT codigo_cdr FROM anulaciones WHERE comprobante_id = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(codigo, "0");
    }

    /// Si SUNAT rechaza la baja, el comprobante original sigue vigente.
    #[test]
    fn una_baja_rechazada_no_invalida_el_comprobante() {
        let conn = db_de_prueba();
        persistir_baja_pendiente(&conn, 1, "motivo", "RA-20261116-1", "T-2", "<baja/>").unwrap();

        let cdr = CdrSunat {
            codigo: "2335".to_string(),
            descripcion: "La firma digital no es válida".to_string(),
            xml_cdr: "<cdr/>".to_string(),
            observado: false,
        };
        aplicar_cdr_baja(&conn, 1, "T-2", &cdr).unwrap();

        let (validez, estado_sunat): (String, i64) = conn
            .query_row(
                "SELECT estado_validez, estado_sunat FROM comprobantes WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(validez, "aceptado");
        assert_eq!(estado_sunat, 2);

        let codigo: String = conn
            .query_row(
                "SELECT codigo_cdr FROM anulaciones WHERE comprobante_id = 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(codigo, "2335");
    }

    /// Una baja aceptada con observaciones también anula el comprobante.
    #[test]
    fn una_baja_con_observaciones_anula_el_comprobante() {
        let conn = db_de_prueba();
        persistir_baja_pendiente(&conn, 1, "motivo", "RA-20261116-1", "T-3", "<baja/>").unwrap();

        let cdr = CdrSunat {
            codigo: "4012".to_string(),
            descripcion: "Aceptada con observaciones".to_string(),
            xml_cdr: "<cdr/>".to_string(),
            observado: true,
        };
        aplicar_cdr_baja(&conn, 1, "T-3", &cdr).unwrap();

        let (validez, estado_sunat): (String, i64) = conn
            .query_row(
                "SELECT estado_validez, estado_sunat FROM comprobantes WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(validez, "anulado");
        assert_eq!(estado_sunat, 4);
    }
}
