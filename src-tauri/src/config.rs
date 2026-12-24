use serde::{Deserialize, Serialize};
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::fs;
use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
#[cfg(desktop)]
use subtle::ConstantTimeEq;
use tauri::{AppHandle, Manager};

use crate::emit;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct NodeConfig {
    pub role: Option<String>,      // "server" or "client"
    pub server_ip: Option<String>, // e.g., "192.168.1.100:3000"
    /// Código de acceso compartido de la red.
    ///
    /// En el nodo servidor es el secreto que deben presentar las cajas en cada
    /// petición; en una caja es el mismo código, guardado para autenticarse.
    /// `#[serde(default)]` mantiene compatibles los archivos de versiones
    /// anteriores, que no tenían este campo.
    #[serde(default)]
    pub api_token: Option<String>,
    /// Identidad estable del servidor en la red local. Las cajas la guardan
    /// para volver a encontrarlo por descubrimiento si su IP cambia por DHCP.
    #[serde(default)]
    pub server_id: Option<String>,
}

/// Caracteres del código de acceso. Se excluyen los ambiguos (0/O, 1/I/L)
/// porque el código se copia a mano en cada caja.
const ALFABETO_TOKEN: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Genera un código legible de la forma `XXXX-XXXX-XXXX-XXXX`.
///
/// `RandomState` toma su semilla del sistema y avanza en cada instancia, así
/// que no hace falta incorporar un generador aleatorio adicional.
pub fn generar_token() -> String {
    let mut token = String::with_capacity(19);
    for grupo in 0..4 {
        if grupo > 0 {
            token.push('-');
        }
        for posicion in 0..4 {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_usize(grupo * 4 + posicion);
            let indice = (hasher.finish() as usize) % ALFABETO_TOKEN.len();
            token.push(ALFABETO_TOKEN[indice] as char);
        }
    }
    token
}

/// Normaliza un código para compararlo: sin separadores y en mayúsculas.
pub fn normalizar_token(valor: &str) -> String {
    valor
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Presenta un código en bloques de cuatro caracteres para facilitar su copia.
pub fn formatear_token(valor: &str) -> String {
    let limpio = normalizar_token(valor);
    let bloques: Vec<&str> = limpio
        .as_bytes()
        .chunks(4)
        .filter_map(|bloque| std::str::from_utf8(bloque).ok())
        .collect();
    bloques.join("-")
}

/// Compara dos códigos en tiempo constante, ignorando formato y mayúsculas.
#[cfg(desktop)]
pub fn token_coincide(esperado: &str, recibido: &str) -> bool {
    let esperado = normalizar_token(esperado);
    let recibido = normalizar_token(recibido);
    esperado.as_bytes().ct_eq(recibido.as_bytes()).unwrap_u8() == 1
}


fn get_config_path(app: &AppHandle) -> PathBuf {
    let app_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data dir");
    if !app_dir.exists() {
        if let Err(e) = fs::create_dir_all(&app_dir) {
            log::error!("No se pudo crear el directorio de datos de la app: {}", e);
        }
    }
    app_dir.join("node_config.json")
}

pub fn load_config(app: &AppHandle) -> NodeConfig {
    let path = get_config_path(app);
    if path.exists() {
        match fs::read_to_string(&path) {
            Ok(contents) => match serde_json::from_str(&contents) {
                Ok(config) => return config,
                Err(e) => {
                    let msg =
                        format!("node_config.json tiene formato inválido y no se pudo leer: {e}");
                    emit::error(app, "config", &msg);
                    log::error!("{}", msg);
                }
            },
            Err(e) => {
                let msg = format!("No se pudo leer node_config.json: {e}");
                emit::error(app, "config", &msg);
                log::error!("{}", msg);
            }
        }
    }
    NodeConfig::default()
}

pub fn save_config(app: &AppHandle, config: &NodeConfig) -> Result<(), String> {
    let path = get_config_path(app);
    let contents = serde_json::to_string_pretty(config).map_err(|e| {
        let msg = format!("Error al serializar la configuración: {e}");
        emit::error(app, "config", &msg);
        msg
    })?;
    fs::write(&path, contents).map_err(|e| {
        let msg = format!("Error al guardar node_config.json en {:?}: {e}", path);
        emit::error(app, "config", &msg);
        msg
    })?;
    emit::info(
        app,
        "config",
        format!("Configuración guardada: rol = {:?}", config.role),
    );
    Ok(())
}

#[tauri::command]
pub fn get_node_config(app: AppHandle) -> NodeConfig {
    load_config(&app)
}

/// Direcciones IPv4 locales del equipo, sin puerto y sin loopback.
///
/// Se listan todas las interfaces para que el administrador pueda identificar
/// el equipo dentro de la red local. Una tienda puede tener varias interfaces
/// (Wi-Fi, Ethernet, VPN, Docker), por lo que mostrar solo una deja al usuario
/// sin saber qué dirección debe copiar al terminal.
#[tauri::command]
pub fn get_local_ips() -> Vec<String> {
    let mut ips: Vec<String> = Vec::new();

    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            if let if_addrs::IfAddr::V4(v4) = interface.addr {
                if v4.ip.is_loopback() {
                    continue;
                }
                ips.push(v4.ip.to_string());
            }
        }
    }

    ips.sort();
    ips.dedup();
    ips
}

/// Indica si una IPv4 pertenece a un rango privado (RFC 1918).
fn es_ip_privada(ip: &std::net::Ipv4Addr) -> bool {
    ip.is_private() || ip.is_link_local()
}

/// Dirección IPv4 preferida para communicate dentro de la red local.
///
/// Se descartan las interfaces virtuales (VPN, Docker, bridges) porque no son
/// alcanzables desde los demás equipos de la tienda, y se prioriza el rango
/// privado sobre las demás.
pub fn ip_local_preferida() -> Option<std::net::Ipv4Addr> {
    let candidatas: Vec<std::net::Ipv4Addr> = if_addrs::get_if_addrs()
        .ok()?
        .into_iter()
        .filter_map(|interface| match interface.addr {
            if_addrs::IfAddr::V4(v4) if !v4.ip.is_loopback() => Some(v4.ip),
            _ => None,
        })
        .collect();

    candidatas
        .iter()
        .find(|ip| es_ip_privada(ip))
        .or_else(|| candidatas.first())
        .copied()
}

/// Dirección real (`ip:puerto`) en la que este nodo servidor atiende la red local.
#[tauri::command]
pub fn get_local_ip() -> Result<String, String> {
    // Se prefiere una interfaz privada de la red local; el truco de UDP se
    // conserva como respaldo para equipos con una configuración de red inusual.
    if let Some(ip) = ip_local_preferida() {
        return Ok(format!("{}:{}", ip, crate::API_PORT));
    }

    // El connect de un UDP socket no envía paquetes: solo hace que el sistema
    // resuelva la interfaz de la ruta por defecto.
    let socket = std::net::UdpSocket::bind("0.0.0.0:0")
        .map_err(|e| format!("No se pudo abrir el socket: {e}"))?;
    socket
        .connect("8.8.8.8:80")
        .map_err(|e| format!("No se pudo determinar la IP local: {e}"))?;
    let ip = socket
        .local_addr()
        .map_err(|e| format!("No se pudo leer la dirección local: {e}"))?
        .ip();
    Ok(format!("{}:{}", ip, crate::API_PORT))
}

#[tauri::command]
pub fn set_node_config(
    role: String,
    server_ip: Option<String>,
    api_token: Option<String>,
    server_id: Option<String>,
    app: AppHandle,
) -> Result<(), String> {
    // En Android/iOS la app solo funciona como caja/terminal cliente.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    if role == "server" {
        return Err(
            "El servidor principal solo puede ejecutarse en una computadora con Taxorium de escritorio."
                .to_string(),
        );
    }

    let actual = load_config(&app);

    let api_token = match role.as_str() {
        "server" => {
            // El servidor conserva su secreto; si nunca existió, se genera uno
            // nuevo para no exponer la API sin autenticación.
            let token_actual = actual
                .api_token
                .filter(|token| !normalizar_token(token).is_empty());
            match (actual.role.as_deref(), token_actual) {
                (Some("server"), Some(token)) => Some(token),
                _ => Some(generar_token()),
            }
        }
        "client" => api_token
            .map(|token| formatear_token(&token))
            .filter(|token| !token.is_empty()),
        otro => return Err(format!("Rol de nodo desconocido: {otro}")),
    };

    let server_id = match role.as_str() {
        "server" => actual
            .server_id
            .filter(|id| !id.trim().is_empty())
            .or_else(|| Some(generar_token())),
        "client" => server_id
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty()),
        _ => None,
    };

    let config = NodeConfig {
        role: Some(role),
        server_ip,
        api_token,
        server_id,
    };
    save_config(&app, &config)
}

/// Rota el código de acceso del servidor. Las cajas deberán actualizarlo.
#[tauri::command]
pub fn regenerar_server_token(app: AppHandle) -> Result<String, String> {
    let mut config = load_config(&app);
    if config.role.as_deref() != Some("server") {
        return Err("Solo el servidor principal puede regenerar el código de acceso.".to_string());
    }

    let token = generar_token();
    config.api_token = Some(token.clone());
    save_config(&app, &config)?;
    Ok(token)
}

// ─── Configuración local del dispositivo ────────────────────────────────────
//
// A diferencia de NodeConfig (que describe el rol en la red), estos valores son
// intrínsecos de la máquina: la ruta del .p12 y su contraseña solo significan algo
// en el equipo donde está instalado el archivo. Por eso viven en un JSON local y
// se acceden por Tauri IPC, nunca por HTTP — de otro modo un nodo cliente
// recibiría la ruta del certificado del servidor, que no existe en su disco.
//
// La excepción es la identidad del emisor (RUC, razón social, dirección): un
// comprobante debe mostrarla aunque se emita desde una caja, así que se guarda
// aquí y se comparte por HTTP mediante `/api/company`. Nunca incluye
// credenciales SOL ni la clave del certificado.

/// Clave del `device_config.json` donde se guarda la identidad del emisor.
const EMPRESA_KEY: &str = "empresa_info";

/// Datos del emisor que cualquier terminal necesita para emitir e imprimir
/// comprobantes. Es un subconjunto público del tenant: no contiene secretos.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmpresaEmisor {
    #[serde(default)]
    pub ruc: String,
    #[serde(default)]
    pub razon_social: String,
    #[serde(default)]
    pub nombre_comercial: Option<String>,
    #[serde(default)]
    pub ubigeo: Option<String>,
    #[serde(default)]
    pub direccion: Option<String>,
    #[serde(default)]
    pub departamento: Option<String>,
    #[serde(default)]
    pub provincia: Option<String>,
    #[serde(default)]
    pub distrito: Option<String>,
    #[serde(default)]
    pub telefono: Option<String>,
    #[serde(default)]
    pub telefono2: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub logo_url: Option<String>,
}

/// Lee la identidad del emisor guardada en este equipo, si existe.
pub fn empresa_local(app: &AppHandle) -> Option<EmpresaEmisor> {
    load_device_config(app)
        .get(EMPRESA_KEY)
        .and_then(|json| serde_json::from_str(json).ok())
}

fn get_device_config_path(app: &AppHandle) -> PathBuf {
    let app_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data dir");
    if !app_dir.exists() {
        if let Err(e) = fs::create_dir_all(&app_dir) {
            log::error!("No se pudo crear el directorio de datos de la app: {}", e);
        }
    }
    app_dir.join("device_config.json")
}

pub fn load_device_config(app: &AppHandle) -> HashMap<String, String> {
    let path = get_device_config_path(app);
    if !path.exists() {
        return HashMap::new();
    }
    match fs::read_to_string(&path) {
        Ok(contents) => match serde_json::from_str(&contents) {
            Ok(config) => config,
            Err(e) => {
                let msg =
                    format!("device_config.json tiene formato inválido y no se pudo leer: {e}");
                emit::error(app, "config", &msg);
                log::error!("{}", msg);
                HashMap::new()
            }
        },
        Err(e) => {
            let msg = format!("No se pudo leer device_config.json: {e}");
            emit::error(app, "config", &msg);
            log::error!("{}", msg);
            HashMap::new()
        }
    }
}

fn save_device_config(app: &AppHandle, config: &HashMap<String, String>) -> Result<(), String> {
    let path = get_device_config_path(app);
    let contents = serde_json::to_string_pretty(config).map_err(|e| {
        let msg = format!("Error al serializar device_config.json: {e}");
        emit::error(app, "config", &msg);
        msg
    })?;
    fs::write(&path, contents).map_err(|e| {
        let msg = format!("Error al guardar device_config.json en {:?}: {e}", path);
        emit::error(app, "config", &msg);
        msg
    })
}

/// Devuelve toda la configuración local del dispositivo como clave-valor.
///
/// El token de Factiliza se excluye a propósito: solo lo usa el backend y el
/// frontend lo administra mediante `factiliza_token_configurado` /
/// `guardar_factiliza_token`, nunca leyéndolo.
#[tauri::command]
pub fn get_device_config(app: AppHandle) -> HashMap<String, String> {
    let mut config = load_device_config(&app);
    config.remove("factiliza_token");
    config
}

/// Guarda o actualiza un valor de la configuración local del dispositivo.
#[tauri::command]
pub fn set_device_config(app: AppHandle, clave: String, valor: String) -> Result<(), String> {
    let mut config = load_device_config(&app);
    config.insert(clave, valor);
    save_device_config(&app, &config)
}

/// Guarda la identidad del emisor en este equipo.
///
/// El servidor la escribe al cargar/editar la empresa y la sirve a las cajas
/// por `/api/company`; así una caja puede emitir e imprimir aunque no tenga
/// conexión a internet ni sesión en Supabase.
#[tauri::command]
pub fn guardar_empresa_local(app: AppHandle, empresa: EmpresaEmisor) -> Result<(), String> {
    let json = serde_json::to_string(&empresa)
        .map_err(|e| format!("No se pudieron serializar los datos de la empresa: {e}"))?;
    let mut config = load_device_config(&app);
    config.insert(EMPRESA_KEY.to_string(), json);
    save_device_config(&app, &config)
}

/// Devuelve la identidad del emisor guardada en este equipo.
#[tauri::command]
pub fn get_empresa_local(app: AppHandle) -> Option<EmpresaEmisor> {
    empresa_local(&app)
}

/// Identificador local estable para una caja móvil (no existe un
/// `machine_uid` portable en Android/iOS). Se guarda en `device_config.json`.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn mobile_device_id(app: &AppHandle) -> String {
    const MOBILE_DEVICE_KEY: &str = "mobile_device_id";
    let mut config = load_device_config(app);
    if let Some(existente) = config
        .get(MOBILE_DEVICE_KEY)
        .map(|valor| valor.trim().to_string())
        .filter(|valor| !valor.is_empty())
    {
        return existente;
    }

    let generado = generar_token();
    config.insert(MOBILE_DEVICE_KEY.to_string(), generado.clone());
    if let Err(e) = save_device_config(app, &config) {
        log::warn!("No se pudo persistir el id estable del dispositivo móvil: {e}");
    }
    generado
}

/// Clave del `device_config.json` donde el servidor guarda las extensiones
/// instaladas que comparte con las cajas.
const EXTENSIONES_KEY: &str = "extensiones_instaladas";

/// Metadatos de las extensiones instaladas en el servidor.
///
/// Se conservan como JSON tal como los serializa el frontend para reenviarlos a
/// las cajas sin duplicar aquí el esquema de manifests. Nunca incluye rutas del
/// disco ni código de la extensión.
pub fn extensiones_locales(app: &AppHandle) -> serde_json::Value {
    load_device_config(app)
        .get(EXTENSIONES_KEY)
        .and_then(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .filter(|valor| valor.is_array())
        .unwrap_or_else(|| serde_json::Value::Array(Vec::new()))
}

/// Guarda las extensiones instaladas en este equipo para compartirlas por
/// `/api/extensions`. El frontend del servidor lo llama tras sincronizar o
/// cambiar el estado de instalación.
#[tauri::command]
pub fn guardar_extensiones_locales(
    app: AppHandle,
    extensiones: serde_json::Value,
) -> Result<(), String> {
    if !extensiones.is_array() {
        return Err("Las extensiones deben enviarse como una lista.".to_string());
    }

    let json = serde_json::to_string(&extensiones)
        .map_err(|e| format!("No se pudieron serializar las extensiones: {e}"))?;
    let mut config = load_device_config(&app);
    config.insert(EXTENSIONES_KEY.to_string(), json);
    save_device_config(&app, &config)
}

/// Devuelve las extensiones instaladas guardadas localmente en este equipo.
#[tauri::command]
pub fn get_extensiones_locales(app: AppHandle) -> serde_json::Value {
    extensiones_locales(&app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_token_tiene_formato_legible() {
        let token = generar_token();
        let partes: Vec<&str> = token.split('-').collect();
        assert_eq!(partes.len(), 4);
        assert!(partes.iter().all(|parte| parte.len() == 4));
        assert!(token
            .chars()
            .all(|c| c == '-' || ALFABETO_TOKEN.contains(&(c as u8))));
    }

    #[test]
    fn dos_tokens_generados_son_distintos() {
        assert_ne!(generar_token(), generar_token());
    }

    #[test]
    fn normaliza_mayusculas_y_separadores() {
        assert_eq!(normalizar_token(" abcd-efgh 2345-jkMn "), "ABCDEFGH2345JKMN");
    }

    #[test]
    fn formatea_en_bloques_de_cuatro() {
        assert_eq!(formatear_token("abcdefgh2345jkmn"), "ABCD-EFGH-2345-JKMN");
    }

    #[test]
    fn compara_ignorando_formato() {
        assert!(token_coincide("ABCD-EFGH-2345-JKMN", "abcdefgh2345jkmn"));
        assert!(token_coincide("abcd-efgh-2345-jkmn", "ABCD-EFGH-2345-JKMN"));
    }

    #[test]
    fn rechaza_tokens_distintos_o_vacios() {
        assert!(!token_coincide("ABCD-EFGH-2345-JKMN", "ABCD-EFGH-2345-JKM2"));
        assert!(!token_coincide("ABCD-EFGH-2345-JKMN", ""));
    }

    #[test]
    fn la_empresa_se_lee_aunque_falten_campos() {
        // Las cajas de versiones anteriores pueden recibir un JSON parcial; los
        // campos ausentes deben quedar en `None`/vacío en lugar de fallar.
        let empresa: EmpresaEmisor = serde_json::from_str(r#"{"ruc":"20123456789"}"#).unwrap();
        assert_eq!(empresa.ruc, "20123456789");
        assert!(empresa.razon_social.is_empty());
        assert!(empresa.direccion.is_none());

        let json = serde_json::to_string(&empresa).unwrap();
        let releida: EmpresaEmisor = serde_json::from_str(&json).unwrap();
        assert_eq!(releida.ruc, empresa.ruc);
    }

    #[test]
    fn lee_configuraciones_anteriores_sin_token() {
        let config: NodeConfig =
            serde_json::from_str(r#"{"role":"client","server_ip":"192.168.1.10:3000"}"#).unwrap();
        assert_eq!(config.api_token, None);
        assert_eq!(config.server_id, None);
    }
}
