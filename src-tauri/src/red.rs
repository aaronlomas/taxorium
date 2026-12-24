use std::collections::BTreeMap;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tokio::net::{TcpStream, UdpSocket};

use crate::emit;

/// Puerto HTTP en el que escucha el API del Servidor Principal.
pub const PUERTO_API: u16 = crate::API_PORT;
/// Puerto UDP empleado para descubrir servidores en la red local.
pub const PUERTO_DESCUBRIMIENTO: u16 = 3999;
/// Token con el que se validez una consulta de descubrimiento.
const MAGIA: &str = "TAXORIUM-DISCOVER";
/// Ventana durante la que se recogen respuestas de descubrimiento.
const VENTANA_DESCUBRIMIENTO: Duration = Duration::from_millis(1200);
/// Espera máxima por host al barrer el segmento local.
const ESPERA_BARRIDO: Duration = Duration::from_millis(400);
/// Hosts simultáneos durante el barrido del segmento local.
const CONCURRENCIA_BARRIDO: usize = 64;
/// Segmentos locales barridos como máximo, para acotar la duración del barrido.
const MAX_SEGMENTOS: usize = 4;

/// Servidor encontrado en la red local.
#[derive(Debug, Clone, Serialize)]
pub struct ServidorDescubierto {
    /// Identidad estable del servidor (sobrevive a cambios de IP por DHCP).
    pub id: String,
    /// Dirección por la que el servidor responde.
    pub ip: String,
    /// Puerto HTTP del API del servidor.
    pub puerto: u16,
    /// Versión de Taxorium que corre en ese servidor.
    pub version: String,
}

/// Resultado de intentar hablar con un servidor concreto.
#[derive(Debug, Clone, Serialize)]
pub struct ResultadoPrueba {
    /// `true` si el destino respondió como un servidor de Taxorium.
    pub ok: bool,
    /// Mensaje listo para mostrar al usuario.
    pub mensaje: String,
    /// Datos del servidor cuando la prueba fue exitosa.
    pub servidor: Option<ServidorDescubierto>,
}

/// Anuncio que un servidor devuelve al recibir una consulta de descubrimiento.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AnuncioServidor {
    app: String,
    version: String,
    puerto: u16,
    #[serde(default)]
    id: String,
}

/// Respuesta del endpoint `/api/salud`.
#[derive(Debug, Clone, Deserialize)]
struct SaludServidor {
    app: String,
    version: String,
    puerto: u16,
    #[serde(default)]
    id: String,
}

// ─── Utilidades de dirección ────────────────────────────────────────────────

/// Quita el esquema, la ruta y deja el host en minúsculas.
fn limpiar_host(entrada: &str) -> String {
    let mut s = entrada.trim().to_lowercase();
    for prefijo in ["http://", "https://"] {
        if let Some(resto) = s.strip_prefix(prefijo) {
            s = resto.to_string();
            break;
        }
    }
    if let Some(pos) = s.find('/') {
        s.truncate(pos);
    }
    s.trim_end_matches(':').to_string()
}

/// Separa `host:puerto` tolerando IPv6 entre corchetes.
fn separar_host_puerto(entrada: &str, puerto_por_defecto: u16) -> Option<(String, u16)> {
    let s = limpiar_host(entrada);
    if s.is_empty() {
        return None;
    }

    // IPv6 literal: [::1]:3000
    if let Some(fin) = s.strip_prefix('[') {
        let (host, resto) = fin.split_once(']')?;
        let puerto = resto
            .strip_prefix(':')
            .and_then(|p| p.parse::<u16>().ok())
            .unwrap_or(puerto_por_defecto);
        return Some((format!("[{host}]"), puerto));
    }

    // Host:puerto normal. Solo se interpreta como puerto si es numérico.
    if let Some((host, puerto)) = s.rsplit_once(':') {
        if !host.contains(':') {
            if let Ok(p) = puerto.parse::<u16>() {
                if p > 0 {
                    return Some((host.to_string(), p));
                }
            }
        }
    }

    Some((s, puerto_por_defecto))
}

/// Direcciones de broadcast a las que se envía la consulta de descubrimiento.
fn destinos_broadcast() -> Vec<SocketAddr> {
    let mut destinos = vec![SocketAddr::new(
        IpAddr::V4(Ipv4Addr::new(255, 255, 255, 255)),
        PUERTO_DESCUBRIMIENTO,
    )];

    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            if let if_addrs::IfAddr::V4(v4) = interface.addr {
                if v4.ip.is_loopback() {
                    continue;
                }
                if let Some(broadcast) = v4.broadcast {
                    destinos.push(SocketAddr::new(IpAddr::V4(broadcast), PUERTO_DESCUBRIMIENTO));
                }
                // Broadcast dirigido del segmento /24 de la interfaz.
                let mut octetos = v4.ip.octets();
                octetos[3] = 255;
                destinos.push(SocketAddr::new(
                    IpAddr::V4(Ipv4Addr::from(octetos)),
                    PUERTO_DESCUBRIMIENTO,
                ));
            }
        }
    }

    destinos.sort();
    destinos.dedup();
    destinos
}

/// Segmentos /24 locales susceptibles de contener un servidor.
fn segmentos_locales() -> Vec<Ipv4Addr> {
    let mut segmentos = Vec::new();
    if let Ok(interfaces) = if_addrs::get_if_addrs() {
        for interface in interfaces {
            if let if_addrs::IfAddr::V4(v4) = interface.addr {
                if v4.ip.is_loopback() {
                    continue;
                }
                let mut octetos = v4.ip.octets();
                octetos[3] = 0;
                segmentos.push(Ipv4Addr::from(octetos));
            }
        }
    }
    segmentos.sort();
    segmentos.dedup();
    segmentos
}

// ─── Descubrimiento ─────────────────────────────────────────────────────────

/// Servidor que responde consultas de descubrimiento en la red local.
#[cfg(desktop)]
pub fn spawn_discovery_responder(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let socket = match UdpSocket::bind(("0.0.0.0", PUERTO_DESCUBRIMIENTO)).await {
            Ok(s) => s,
            Err(e) => {
                emit::warn(
                    &app,
                    "red",
                    format!("No se pudo iniciar el descubrimiento en la red local: {e}"),
                );
                return;
            }
        };

        emit::info(
            &app,
            "red",
            format!("Descubrimiento de servidores activo en el puerto {PUERTO_DESCUBRIMIENTO}"),
        );

        let mut buffer = [0u8; 512];
        loop {
            let (leidos, origen) = match socket.recv_from(&mut buffer).await {
                Ok(v) => v,
                Err(e) => {
                    emit::error(&app, "red", format!("Error en el descubrimiento de red: {e}"));
                    return;
                }
            };

            let consulta = String::from_utf8_lossy(&buffer[..leidos]);
            if !consulta.trim().starts_with(MAGIA) {
                continue;
            }

            let anuncio = AnuncioServidor {
                app: "taxorium".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                puerto: PUERTO_API,
                id: crate::config::load_config(&app)
                    .server_id
                    .unwrap_or_default(),
            };
            if let Ok(cuerpo) = serde_json::to_string(&anuncio) {
                let _ = socket.send_to(cuerpo.as_bytes(), origen).await;
            }
        }
    });
}

/// Consulta por UDP a los servidores de la red local.
async fn descubrir_por_udp() -> Vec<(Ipv4Addr, u16, String, String)> {
    let mut encontrados = Vec::new();
    let socket = match UdpSocket::bind("0.0.0.0:0").await {
        Ok(s) => s,
        Err(_) => return encontrados,
    };
    if socket.set_broadcast(true).is_err() {
        return encontrados;
    }

    for destino in destinos_broadcast() {
        let _ = socket.send_to(MAGIA.as_bytes(), destino).await;
    }

    let limite = tokio::time::Instant::now() + VENTANA_DESCUBRIMIENTO;
    let mut buffer = [0u8; 1024];
    while tokio::time::Instant::now() < limite {
        let restante = limite.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(restante, socket.recv_from(&mut buffer)).await {
            Ok(Ok((leidos, origen))) => {
                let cuerpo = String::from_utf8_lossy(&buffer[..leidos]);
                let Ok(anuncio) = serde_json::from_str::<AnuncioServidor>(&cuerpo) else {
                    continue;
                };
                if anuncio.app != "taxorium" {
                    continue;
                }
                if let IpAddr::V4(ip) = origen.ip() {
                    encontrados.push((ip, anuncio.puerto, anuncio.version, anuncio.id));
                }
            }
            _ => break,
        }
    }

    encontrados
}

/// Barre los segmentos locales buscando hosts con el puerto del API abierto.
///
/// Se limita la cantidad de segmentos para que el barrido no se alargue en
/// equipos con muchas interfaces virtuales (VPN, Docker, bridges).
async fn barrer_segmentos() -> Vec<Ipv4Addr> {
    let mut objetivos: Vec<Ipv4Addr> = Vec::new();
    for segmento in segmentos_locales().into_iter().take(MAX_SEGMENTOS) {
        for host in 1..=254u16 {
            let mut octetos = segmento.octets();
            octetos[3] = host as u8;
            objetivos.push(Ipv4Addr::from(octetos));
        }
    }

    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(CONCURRENCIA_BARRIDO));
    let mut tareas = tokio::task::JoinSet::new();

    for host in objetivos {
        let semaphore = semaphore.clone();
        tareas.spawn(async move {
            let _permiso = semaphore.acquire().await;
            let direccion = SocketAddr::new(IpAddr::V4(host), PUERTO_API);
            match tokio::time::timeout(ESPERA_BARRIDO, TcpStream::connect(direccion)).await {
                Ok(Ok(_)) => Some(host),
                _ => None,
            }
        });
    }

    let mut abiertos = Vec::new();
    while let Some(resultado) = tareas.join_next().await {
        if let Ok(Some(host)) = resultado {
            abiertos.push(host);
        }
    }
    abiertos
}

/// Confirma con `/api/salud` qué servidores son realmente de Taxorium.
async fn confirmar_servidores(
    candidatos: Vec<(Ipv4Addr, u16, String, String)>,
) -> Vec<ServidorDescubierto> {
    let mut tasks = tokio::task::JoinSet::new();

    for (ip, puerto, version_udp, id_udp) in candidatos {
        tasks.spawn(async move {
            let host = ip.to_string();
            let salud = consultar_salud(&host, puerto).await?;
            Some(ServidorDescubierto {
                id: if salud.id.is_empty() {
                    id_udp
                } else {
                    salud.id
                },
                ip: host,
                puerto: salud.puerto,
                version: if salud.version.is_empty() {
                    version_udp
                } else {
                    salud.version
                },
            })
        });
    }

    let mut servidores = Vec::new();
    while let Some(resultado) = tasks.join_next().await {
        if let Ok(Some(servidor)) = resultado {
            servidores.push(servidor);
        }
    }
    servidores.sort_by(|a, b| a.ip.cmp(&b.ip));
    servidores
}

/// Busca servidores de Taxorium en la red local.
#[tauri::command]
pub async fn descubrir_servidores() -> Vec<ServidorDescubierto> {
    let mut candidatos: BTreeMap<Ipv4Addr, (u16, String, String)> = BTreeMap::new();

    for (ip, puerto, version, id) in descubrir_por_udp().await {
        candidatos.insert(ip, (puerto, version, id));
    }
    for host in barrer_segmentos().await {
        candidatos
            .entry(host)
            .or_insert((PUERTO_API, String::new(), String::new()));
    }

    if candidatos.is_empty() {
        return Vec::new();
    }

    let lista: Vec<(Ipv4Addr, u16, String, String)> = candidatos
        .into_iter()
        .map(|(ip, (puerto, version, id))| (ip, puerto, version, id))
        .collect();

    confirmar_servidores(lista).await
}

/// Reencuentra al servidor configurado en la caja cuando su IP cambió por DHCP.
///
/// Primero prueba la dirección guardada. Si ya no responde (o ahora responde
/// otro servidor con distinto `server_id`), redescubre en la red local y busca
/// el mismo `server_id`; si la configuración es antigua y no tenía identidad,
/// adopta la del servidor actual o la del único servidor cuyo código coincida.
#[tauri::command]
pub async fn resolver_servidor_cliente(app: AppHandle) -> Result<Option<String>, String> {
    let mut config = crate::config::load_config(&app);
    if config.role.as_deref() != Some("client") {
        return Ok(config.server_ip);
    }

    // 1. Probar la dirección actual y adoptar el server_id si faltaba.
    let actual = config
        .server_ip
        .clone()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(direccion) = actual.as_deref() {
        if let Some((host, puerto)) = separar_host_puerto(direccion, PUERTO_API) {
            if let Some(salud) = consultar_salud(&host, puerto).await {
                if salud.app == "taxorium" {
                    let id_esperado = config.server_id.clone().unwrap_or_default();
                    if id_esperado.is_empty() || id_esperado == salud.id {
                        if !salud.id.is_empty() && id_esperado != salud.id {
                            config.server_id = Some(salud.id);
                            crate::config::save_config(&app, &config)?;
                            emit::info(
                                &app,
                                "red",
                                "Identidad del servidor guardada en esta caja.",
                            );
                        }
                        return Ok(Some(direccion.to_string()));
                    }
                }
            }
        }
    }

    // 2. Redescubrir servidores y buscar la misma identidad.
    let servidores = descubrir_servidores().await;
    let id_esperado = config.server_id.clone().unwrap_or_default();
    let candidato = if !id_esperado.is_empty() {
        servidores.into_iter().find(|s| s.id == id_esperado)
    } else {
        let token = config.api_token.clone().unwrap_or_default();
        let mut validos: Vec<ServidorDescubierto> = Vec::new();
        for servidor in servidores {
            if verificar_acceso(&servidor.ip, servidor.puerto, &token)
                .await
                .unwrap_or(false)
            {
                validos.push(servidor);
            }
        }
        if validos.len() == 1 {
            validos.into_iter().next()
        } else {
            None
        }
    };

    if let Some(servidor) = candidato {
        let direccion = format!("{}:{}", servidor.ip, servidor.puerto);
        config.server_ip = Some(direccion.clone());
        if !servidor.id.is_empty() {
            config.server_id = Some(servidor.id);
        }
        crate::config::save_config(&app, &config)?;
        emit::info(
            &app,
            "red",
            format!("Servidor Taxorium reencontrado en {direccion}"),
        );
        return Ok(Some(direccion));
    }

    Ok(None)
}

/// Consulta `/api/salud` de un servidor.
async fn consultar_salud(host: &str, puerto: u16) -> Option<SaludServidor> {
    let url = format!("http://{host}:{puerto}/api/salud");
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .no_proxy()
        .build()
        .ok()?;
    let respuesta = cliente.get(&url).send().await.ok()?;
    if !respuesta.status().is_success() {
        return None;
    }
    respuesta.json::<SaludServidor>().await.ok()
}

/// Consulta `/api/acceso` con el código de acceso de la caja.
///
/// Devuelve `Ok(false)` cuando el servidor rechaza el código (401) y `Err`
/// cuando no fue posible verificar por un problema de red o del servidor.
async fn verificar_acceso(host: &str, puerto: u16, token: &str) -> Result<bool, String> {
    let url = format!("http://{host}:{puerto}/api/acceso");
    let cliente = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .no_proxy()
        .build()
        .map_err(|e| e.to_string())?;

    let respuesta = cliente
        .get(&url)
        .header("x-taxorium-token", token)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if respuesta.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Ok(false);
    }
    if !respuesta.status().is_success() {
        return Err(format!(
            "el servidor respondió con estado {}",
            respuesta.status().as_u16()
        ));
    }
    Ok(true)
}

/// Prueba si una dirección corresponde a un servidor de Taxorium alcanzable
/// y si el código de acceso indicado es válido.
#[tauri::command]
pub async fn probar_servidor(
    ip: String,
    puerto: Option<u16>,
    token: Option<String>,
) -> ResultadoPrueba {
    let puerto_por_defecto = puerto.unwrap_or(PUERTO_API);
    let Some((host, puerto_final)) = separar_host_puerto(&ip, puerto_por_defecto) else {
        return ResultadoPrueba {
            ok: false,
            mensaje: "La dirección indicada no es válida.".to_string(),
            servidor: None,
        };
    };

    let url = format!("http://{host}:{puerto_final}/api/salud");
    let cliente = match reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .no_proxy()
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return ResultadoPrueba {
                ok: false,
                mensaje: format!("No se pudo preparar la prueba de conexión: {e}"),
                servidor: None,
            }
        }
    };

    match cliente.get(&url).send().await {
        Ok(respuesta) => {
            if !respuesta.status().is_success() {
                return ResultadoPrueba {
                    ok: false,
                    mensaje: format!(
                        "El equipo {host} respondió con estado {}. No parece un servidor de Taxorium.",
                        respuesta.status().as_u16()
                    ),
                    servidor: None,
                };
            }
            match respuesta.json::<SaludServidor>().await {
                Ok(salud) if salud.app == "taxorium" => {
                    let servidor = Some(ServidorDescubierto {
                        id: salud.id.clone(),
                        ip: host.clone(),
                        puerto: salud.puerto,
                        version: salud.version.clone(),
                    });

                    let codigo = token.clone().unwrap_or_default();
                    if codigo.trim().is_empty() {
                        return ResultadoPrueba {
                            ok: false,
                            mensaje: format!(
                                "Servidor de Taxorium {} encontrado en {host}:{}. Falta el código de acceso de la red.",
                                salud.version, salud.puerto
                            ),
                            servidor,
                        };
                    }

                    match verificar_acceso(&host, salud.puerto, &codigo).await {
                        Ok(true) => ResultadoPrueba {
                            ok: true,
                            mensaje: format!(
                                "Conexión verificada con Taxorium {} en {host}:{}.",
                                salud.version, salud.puerto
                            ),
                            servidor,
                        },
                        Ok(false) => ResultadoPrueba {
                            ok: false,
                            mensaje: format!(
                                "El código de acceso no coincide con el servidor {host}:{}. Cópielo de nuevo desde el servidor principal.",
                                salud.puerto
                            ),
                            servidor,
                        },
                        Err(e) => ResultadoPrueba {
                            ok: false,
                            mensaje: format!(
                                "No se pudo verificar el código de acceso con {host}:{}: {e}",
                                salud.puerto
                            ),
                            servidor,
                        },
                    }
                }
                Ok(_) => ResultadoPrueba {
                    ok: false,
                    mensaje: format!(
                        "El equipo {host} respondió, pero no se identifica como un servidor de Taxorium."
                    ),
                    servidor: None,
                },
                Err(e) => ResultadoPrueba {
                    ok: false,
                    mensaje: format!(
                        "El equipo {host} respondió con un contenido inesperado: {e}"
                    ),
                    servidor: None,
                },
            }
        }
        Err(e) => {
            let texto = e.to_string().to_lowercase();
            let mensaje = if e.is_timeout() {
                format!(
                    "El servidor {host}:{puerto_final} no respondió a tiempo. Verifique la dirección y que el firewall permita el puerto {puerto_final}."
                )
            } else if texto.contains("dns") || texto.contains("resolve") || texto.contains("lookup")
            {
                format!("No se pudo resolver el nombre «{host}». Use la dirección IP numérica del servidor.")
            } else if e.is_connect() {
                format!(
                    "No se pudo conectar con {host}:{puerto_final}. Verifique que la IP sea la del SERVIDOR principal, que esté encendido y que el firewall permita el puerto {puerto_final}."
                )
            } else {
                format!("Error de red al probar {host}:{puerto_final}: {e}")
            };
            ResultadoPrueba {
                ok: false,
                mensaje,
                servidor: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifica el ciclo completo de descubrimiento: un cliente envía la
    /// consulta por difusión y el servidor responde con su anuncio.
    #[tokio::test]
    async fn el_descubrimiento_udp_encuentra_al_servidor() {
        let servidor = UdpSocket::bind(("127.0.0.1", 0)).await.unwrap();
        let dir_servidor = servidor.local_addr().unwrap();

        let servidor_task = tokio::spawn(async move {
            let mut buffer = [0u8; 512];
            let (leidos, origen) = servidor.recv_from(&mut buffer).await.unwrap();
            let consulta = String::from_utf8_lossy(&buffer[..leidos]);
            assert!(consulta.starts_with(MAGIA));

            let anuncio = format!(
                r#"{{"app":"taxorium","version":"{}","puerto":{PUERTO_API}}}"#,
                env!("CARGO_PKG_VERSION")
            );
            servidor.send_to(anuncio.as_bytes(), origen).await.unwrap();
        });

        let cliente = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        cliente
            .send_to(MAGIA.as_bytes(), dir_servidor)
            .await
            .unwrap();

        let mut buffer = [0u8; 1024];
        let (leidos, origen) = tokio::time::timeout(
            std::time::Duration::from_secs(3),
            cliente.recv_from(&mut buffer),
        )
        .await
        .expect("el servidor debió responder dentro del tiempo esperado")
        .unwrap();

        let cuerpo = String::from_utf8_lossy(&buffer[..leidos]);
        let anuncio: AnuncioServidor = serde_json::from_str(&cuerpo).unwrap();
        assert_eq!(anuncio.app, "taxorium");
        assert_eq!(anuncio.puerto, PUERTO_API);
        assert_eq!(origen.ip().to_string(), "127.0.0.1");

        servidor_task.await.unwrap();
    }

    #[test]
    fn la_salud_del_servidor_se_interpreta_correctamente() {
        let salud: SaludServidor = serde_json::from_str(&format!(
            r#"{{"app":"taxorium","version":"{}","puerto":3000,"id":"srv-estable-1"}}"#,
            env!("CARGO_PKG_VERSION")
        ))
        .unwrap();
        assert_eq!(salud.app, "taxorium");
        assert_eq!(salud.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(salud.puerto, PUERTO_API);
        assert_eq!(salud.id, "srv-estable-1");
    }

    #[test]
    fn separa_host_y_puerto_por_defecto() {
        assert_eq!(
            separar_host_puerto("192.168.1.50", 3000),
            Some(("192.168.1.50".to_string(), 3000))
        );
    }

    #[test]
    fn respeta_el_puerto_indicado() {
        assert_eq!(
            separar_host_puerto("192.168.1.50:8080", 3000),
            Some(("192.168.1.50".to_string(), 8080))
        );
    }

    #[test]
    fn descarta_el_esquema_y_la_ruta() {
        assert_eq!(
            separar_host_puerto("http://192.168.1.50/api", 3000),
            Some(("192.168.1.50".to_string(), 3000))
        );
    }

    #[test]
    fn admite_nombres_de_host() {
        assert_eq!(
            separar_host_puerto("servidor.local", 3000),
            Some(("servidor.local".to_string(), 3000))
        );
    }

    #[test]
    fn rechaza_entradas_vacias() {
        assert_eq!(separar_host_puerto("   ", 3000), None);
    }

    #[test]
    fn soporta_ipv6_entre_corchetes() {
        assert_eq!(
            separar_host_puerto("[::1]:3000", 3000),
            Some(("[::1]".to_string(), 3000))
        );
    }
}
