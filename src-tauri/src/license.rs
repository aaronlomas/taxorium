use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use rsa::{pkcs8::DecodePublicKey, Pkcs1v15Sign, RsaPublicKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Clave pública RSA (SPKI PEM) que verifica los leases emitidos por las Edge
/// Functions. La clave privada correspondiente vive únicamente en los secrets
/// de Supabase (`LICENSE_PRIVATE_KEY_PEM`).
const LICENSE_PUBLIC_KEY_PEM: &str = include_str!("../keys/license_public.pem");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeasePayload {
    pub license_id: String,
    pub tenant_id: String,
    pub device_id: String,
    pub expires_at: String,
    pub issued_at: String,
    #[serde(default)]
    pub license_expiry_at: Option<String>,
}

/// Verifica la firma RSASSA-PKCS1-v1_5/SHA-256 del lease y devuelve su payload.
///
/// El formato del token es `base64url(payload_json).base64url(firma)`. La firma
/// se calcula sobre los bytes del JSON, no sobre el base64.
pub fn verificar_lease_token(token: &str) -> Result<LeasePayload, String> {
    let (payload_b64, firma_b64) = token
        .trim()
        .split_once('.')
        .ok_or_else(|| "El token de licencia no está firmado.".to_string())?;

    if payload_b64.is_empty() || firma_b64.is_empty() {
        return Err("El token de licencia está mal formado.".to_string());
    }

    let payload_bytes = URL_SAFE_NO_PAD
        .decode(payload_b64)
        .map_err(|_| "El token de licencia está mal formado.".to_string())?;
    let firma = URL_SAFE_NO_PAD
        .decode(firma_b64)
        .map_err(|_| "La firma del token de licencia está mal formada.".to_string())?;

    let clave = RsaPublicKey::from_public_key_pem(LICENSE_PUBLIC_KEY_PEM)
        .map_err(|e| format!("No se pudo cargar la clave pública de licencias: {e}"))?;
    let digest = Sha256::digest(&payload_bytes);

    clave
        .verify(Pkcs1v15Sign::new::<Sha256>(), &digest, &firma)
        .map_err(|_| "La firma del token de licencia no es válida.".to_string())?;

    serde_json::from_slice(&payload_bytes)
        .map_err(|_| "El contenido del token de licencia es inválido.".to_string())
}

fn verificar_lease_para_dispositivo(
    token: &str,
    device_id_esperado: &str,
) -> Result<LeasePayload, String> {
    let payload = verificar_lease_token(token)?;
    if payload.device_id != device_id_esperado {
        return Err("El token de licencia no corresponde a este dispositivo.".to_string());
    }
    Ok(payload)
}

#[tauri::command]
pub fn verificar_lease_licencia(token: String) -> Result<LeasePayload, String> {
    verificar_lease_para_dispositivo(&token, &crate::db::license_device_id())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Token de prueba firmado con la clave privada de desarrollo.
    const TOKEN_VALIDO: &str = "eyJsaWNlbnNlX2lkIjoibGljLTEiLCJ0ZW5hbnRfaWQiOiJ0ZW5hbnQtMSIsImRldmljZV9pZCI6ImRldi0xIiwiZXhwaXJlc19hdCI6IjIwMzAtMDEtMDFUMDA6MDA6MDAuMDAwWiIsImlzc3VlZF9hdCI6IjIwMjYtMDEtMDFUMDA6MDA6MDAuMDAwWiIsImxpY2Vuc2VfZXhwaXJ5X2F0IjpudWxsfQ.WiZaqjcrtFBNcORe6UP1SE2KJr5Hui8Eafc6cfI9Ii1leABamHECXT_bhb3rPoXwr28QyWR5Fjo2qOIAww2jD3oQZLBkDlO6DgbZylHBtMpEcDKiOUBgi-x0-kmiS-HFvCPC5p2Kfq5MZxMQ5wStR4Kwk6tjN-SDITiXbfdgzglG0t6BNule6qDpSUd_gKTFoFU4cind2AvxIcqbL6_m0rNeOnc1zImmWFHBVZaz8CREnQop_OxvFPMzAFouFR-0AhJkXb79kVImEewHvWhIIRqlZ1jZjWSRwtUc0bH0P85hzcuIxZi9SagVVhnscgkxtVPGlud4rSgtvY00Dw3Qkg";

    #[test]
    fn acepta_un_lease_firmado_de_este_dispositivo() {
        let payload = verificar_lease_para_dispositivo(TOKEN_VALIDO, "dev-1")
            .expect("el token firmado debe ser válido");
        assert_eq!(payload.license_id, "lic-1");
        assert_eq!(payload.tenant_id, "tenant-1");
        assert_eq!(payload.device_id, "dev-1");
        assert!(payload.license_expiry_at.is_none());

        assert!(verificar_lease_para_dispositivo(TOKEN_VALIDO, "otro-equipo").is_err());
    }

    #[test]
    fn rechaza_tokens_manipulados_o_sin_firma() {
        assert!(verificar_lease_token("eyJsaWNlbnNlX2lkIjoibGljLTEifQ==").is_err());

        let mut partes = TOKEN_VALIDO.split('.');
        let payload = partes.next().unwrap();
        let firma = partes.next().unwrap();
        let mut firma_alterada = firma.as_bytes().to_vec();
        firma_alterada[0] = if firma_alterada[0] == b'A' {
            b'B'
        } else {
            b'A'
        };
        let token_alterado = format!("{payload}.{}", String::from_utf8(firma_alterada).unwrap());
        assert!(verificar_lease_token(&token_alterado).is_err());
    }
}
