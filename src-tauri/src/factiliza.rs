//! Consulta de documentos (DNI/RUC/CE) contra Factiliza.
//!
//! El token vive únicamente en el nodo servidor (`device_config.json`). La caja
//! no lo recibe: su frontend llama a este módulo por HTTP y el servidor agrega
//! la credencial antes de salir a internet.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::AppHandle;

const BASE_URL: &str = "https://api.factiliza.com/v1";
const TOKEN_KEY: &str = "factiliza_token";
const TIEMPO_ESPERA: Duration = Duration::from_secs(15);

/// Datos normalizados que consume el frontend, sin importar el tipo de documento.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentoConsultado {
    pub nombre: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nombre_comercial: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direccion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub departamento: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provincia: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distrito: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RespuestaFactiliza {
    #[serde(default)]
    success: bool,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    data: Option<Value>,
}

/// Indica si el servidor ya tiene configurado el token de Factiliza.
#[tauri::command]
pub fn factiliza_token_configurado(app: AppHandle) -> bool {
    token_guardado(&app).is_some()
}

/// Guarda el token de Factiliza en este equipo.
///
/// Solo el servidor principal debe configurarlo: las cajas consultan a través
/// de su API y nunca ven la credencial. Un valor vacío lo elimina.
#[tauri::command]
pub fn guardar_factiliza_token(app: AppHandle, token: String) -> Result<(), String> {
    let rol = crate::config::load_config(&app).role;
    if rol.as_deref() != Some("server") {
        return Err(
            "El token de Factiliza solo se configura en el servidor principal.".to_string(),
        );
    }

    crate::config::set_device_config(app, TOKEN_KEY.to_string(), token.trim().to_string())
}

/// Consulta un documento y devuelve sus datos normalizados.
#[tauri::command]
pub async fn lookup_documento(
    app: AppHandle,
    tipo: String,
    numero: String,
) -> Result<DocumentoConsultado, String> {
    consultar_documento(&app, &tipo, &numero).await
}

fn token_guardado(app: &AppHandle) -> Option<String> {
    crate::config::load_device_config(app)
        .get(TOKEN_KEY)
        .map(|token| token.trim().to_string())
        .filter(|token| !token.is_empty())
}

/// Consulta Factiliza. Es la parte compartida entre el comando IPC (nodo
/// servidor) y la ruta HTTP (peticiones de las cajas).
pub async fn consultar_documento(
    app: &AppHandle,
    tipo: &str,
    numero: &str,
) -> Result<DocumentoConsultado, String> {
    let tipo = tipo.trim().to_ascii_lowercase();
    let numero = numero.trim();
    validar_documento(&tipo, numero)?;

    let token = token_guardado(app).ok_or_else(|| {
        "Configure el token de Factiliza en Configuración de negocio.".to_string()
    })?;

    let cliente = reqwest::Client::builder()
        .timeout(TIEMPO_ESPERA)
        .build()
        .map_err(|e| format!("No se pudo preparar la consulta a Factiliza: {e}"))?;

    let respuesta = cliente
        .get(format!("{BASE_URL}/{tipo}/info/{numero}"))
        .bearer_auth(token)
        .header(reqwest::header::ACCEPT, "application/json")
        .send()
        .await
        .map_err(|e| {
            format!("No se pudo conectar con Factiliza. Verifique la conexión a internet: {e}")
        })?;

    let estado = respuesta.status();
    let cuerpo = respuesta
        .text()
        .await
        .map_err(|e| format!("No se pudo leer la respuesta de Factiliza: {e}"))?;

    let payload: RespuestaFactiliza = serde_json::from_str(&cuerpo).map_err(|_| {
        let resumen: String = cuerpo.chars().take(200).collect();
        format!(
            "Factiliza respondió con estado {}: {}",
            estado.as_u16(),
            resumen
        )
    })?;

    if estado == reqwest::StatusCode::UNAUTHORIZED || estado == reqwest::StatusCode::FORBIDDEN {
        return Err("El token de Factiliza no es válido o no tiene permisos.".to_string());
    }

    if !estado.is_success() || !payload.success {
        return Err(payload.message.unwrap_or_else(|| {
            format!(
                "Factiliza no pudo consultar el documento (estado {}).",
                estado.as_u16()
            )
        }));
    }

    let data = payload
        .data
        .ok_or_else(|| "Factiliza no devolvió datos para el documento.".to_string())?;

    mapear_documento(&tipo, &data)
}

fn validar_documento(tipo: &str, numero: &str) -> Result<(), String> {
    let solo_digitos = |valor: &str| valor.chars().all(|c| c.is_ascii_digit());

    match tipo {
        "dni" if numero.len() == 8 && solo_digitos(numero) => Ok(()),
        "dni" => Err("El DNI debe tener 8 dígitos.".to_string()),
        "ruc" if numero.len() == 11 && solo_digitos(numero) => Ok(()),
        "ruc" => Err("El RUC debe tener 11 dígitos.".to_string()),
        "cee" if numero.len() >= 8 => Ok(()),
        "cee" => Err("El carnet de extranjería no es válido.".to_string()),
        _ => Err("Tipo de documento no soportado para consulta Factiliza.".to_string()),
    }
}

fn texto(data: &Value, clave: &str) -> Option<String> {
    data.get(clave)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|valor| !valor.is_empty())
        .map(str::to_string)
}

fn nombre_persona(data: &Value) -> String {
    if let Some(completo) = texto(data, "nombre_completo") {
        return completo;
    }

    [
        texto(data, "apellido_paterno"),
        texto(data, "apellido_materno"),
        texto(data, "nombres"),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .trim()
    .to_string()
}

fn mapear_documento(tipo: &str, data: &Value) -> Result<DocumentoConsultado, String> {
    let nombre = match tipo {
        "dni" | "cee" => nombre_persona(data),
        "ruc" => texto(data, "nombre_o_razon_social")
            .or_else(|| texto(data, "razon_social"))
            .unwrap_or_default(),
        _ => String::new(),
    };

    if nombre.is_empty() {
        return Err("Factiliza no devolvió el nombre del documento.".to_string());
    }

    Ok(DocumentoConsultado {
        nombre,
        nombre_comercial: texto(data, "nombre_comercial"),
        direccion: texto(data, "direccion").or_else(|| texto(data, "direccion_completa")),
        departamento: texto(data, "departamento"),
        provincia: texto(data, "provincia"),
        distrito: texto(data, "distrito"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn valida_los_numeros_por_tipo() {
        assert!(validar_documento("dni", "12345678").is_ok());
        assert!(validar_documento("ruc", "20123456789").is_ok());
        assert!(validar_documento("cee", "12345678").is_ok());

        assert!(validar_documento("dni", "1234567").is_err());
        assert!(validar_documento("ruc", "2012345678").is_err());
        assert!(validar_documento("ruc", "2012345678A").is_err());
        assert!(validar_documento("otro", "12345678").is_err());
    }

    #[test]
    fn mapea_dni_con_nombre_completo() {
        let data = json!({
            "numero": "12345678",
            "nombre_completo": "JUAN PEREZ GOMEZ",
            "direccion": "Av. Lima 123",
            "distrito": "LIMA",
            "provincia": "LIMA",
            "departamento": "LIMA"
        });

        let resultado = mapear_documento("dni", &data).unwrap();
        assert_eq!(resultado.nombre, "JUAN PEREZ GOMEZ");
        assert_eq!(resultado.direccion.as_deref(), Some("Av. Lima 123"));
        assert_eq!(resultado.distrito.as_deref(), Some("LIMA"));
    }

    #[test]
    fn mapea_ruc_con_razon_social() {
        let data = json!({
            "numero": "20123456789",
            "nombre_o_razon_social": "EMPRESA DE PRUEBA SAC",
            "direccion_completa": "Av. Javier Prado 456, San Isidro",
            "distrito": "SAN ISIDRO",
            "provincia": "LIMA",
            "departamento": "LIMA"
        });

        let resultado = mapear_documento("ruc", &data).unwrap();
        assert_eq!(resultado.nombre, "EMPRESA DE PRUEBA SAC");
        assert_eq!(
            resultado.direccion.as_deref(),
            Some("Av. Javier Prado 456, San Isidro")
        );
    }

    #[test]
    fn rechaza_respuestas_sin_nombre() {
        let data = json!({ "numero": "12345678" });
        assert!(mapear_documento("dni", &data).is_err());
    }
}
