use keyring::Entry;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

const KEYRING_SERVICE: &str = "com.taxorium.app";
const KEYRING_USER: &str = "sunat-credentials";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SunatSecrets {
    #[serde(default)]
    pub ruc: String,
    #[serde(default)]
    pub usuario_sol: String,
    #[serde(default)]
    pub clave_sol: String,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default = "ambiente_por_defecto")]
    pub ambiente: String,
}

fn ambiente_por_defecto() -> String {
    "beta".to_string()
}

fn entrada_keyring() -> Result<Entry, String> {
    Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|e| format!("No se pudo acceder al llavero del SO: {e}"))
}

/// Lee las credenciales SOL desde el llavero del sistema operativo.
pub fn leer_sunat_secrets() -> Result<SunatSecrets, String> {
    let entry = entrada_keyring()?;
    let json = match entry.get_password() {
        Ok(valor) => valor,
        Err(keyring::Error::NoEntry) => {
            return Err(
                "No hay credenciales SUNAT configuradas. Guárdalas en Configuración de Empresa."
                    .to_string(),
            );
        }
        Err(e) => return Err(format!("No se pudieron leer las credenciales SUNAT: {e}")),
    };

    let secret: SunatSecrets = serde_json::from_str(&json)
        .map_err(|_| "Las credenciales SUNAT guardadas están corruptas.".to_string())?;

    if secret.ruc.trim().is_empty()
        || secret.usuario_sol.trim().is_empty()
        || secret.clave_sol.trim().is_empty()
    {
        return Err(
            "Faltan configurar las credenciales SOL de la empresa en Configuración de Empresa."
                .to_string(),
        );
    }

    Ok(secret)
}

#[derive(Debug, Deserialize)]
pub struct GuardarSunatSecretsPayload {
    pub ruc: String,
    pub usuario_sol: String,
    pub clave_sol: String,
    #[serde(default)]
    pub ambiente: Option<String>,
}

/// Guarda las credenciales SOL en el llavero del SO. El frontend ya no las
/// envía en cada operación de SUNAT: el backend las lee desde aquí.
#[tauri::command]
pub fn guardar_credenciales_sunat(
    app: AppHandle,
    payload: GuardarSunatSecretsPayload,
) -> Result<(), String> {
    let rol = crate::config::load_config(&app).role;
    if rol.as_deref() != Some("server") {
        return Err(
            "Solo el servidor principal puede configurar las credenciales SUNAT.".to_string(),
        );
    }

    let actual = leer_sunat_secrets().unwrap_or_default();
    let ambiente = payload
        .ambiente
        .map(|valor| valor.trim().to_lowercase())
        .filter(|valor| !valor.is_empty())
        .unwrap_or_else(|| {
            if actual.ambiente.trim().is_empty() {
                "beta".to_string()
            } else {
                actual.ambiente.clone()
            }
        });

    let secret = SunatSecrets {
        ruc: payload.ruc.trim().to_string(),
        usuario_sol: payload.usuario_sol.trim().to_string(),
        clave_sol: payload.clave_sol.trim().to_string(),
        client_id: actual.client_id,
        client_secret: actual.client_secret,
        ambiente,
    };

    let json = serde_json::to_string(&secret)
        .map_err(|e| format!("No se pudieron guardar las credenciales SUNAT: {e}"))?;
    entrada_keyring()?
        .set_password(&json)
        .map_err(|e| format!("No se pudieron guardar las credenciales SUNAT en el llavero: {e}"))
}
