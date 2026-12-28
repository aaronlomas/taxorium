#[cfg(desktop)]
mod api;
#[cfg(desktop)]
mod backup;
#[cfg(desktop)]
pub mod c14n;
mod config;
#[cfg(desktop)]
mod db;
mod emit;
#[cfg(desktop)]
mod factiliza;
#[cfg(desktop)]
mod license;
mod logging;
#[cfg(desktop)]
mod models;
#[cfg(desktop)]
mod printing;
#[cfg(desktop)]
mod realtime;
mod red;
#[cfg(desktop)]
pub mod sunat;
#[cfg(desktop)]
mod sunat_creds;
#[cfg(desktop)]
pub mod validaciones;
#[cfg(desktop)]
pub mod xml_builder;
#[cfg(desktop)]
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
#[cfg(desktop)]
use tauri::State;

/// Puerto HTTP del servidor principal en la red local.
pub const API_PORT: u16 = 3000;

/// Estado compartido del backend. En móvil no existe base local: la caja
/// consulta el servidor por HTTP.
pub struct AppState {
    #[cfg(desktop)]
    pub db: Mutex<Option<rusqlite::Connection>>,
}

#[cfg(desktop)]
#[tauri::command]
fn get_device_id() -> String {
    db::license_device_id()
}

#[cfg(mobile)]
#[tauri::command]
fn get_device_id(app: AppHandle) -> String {
    config::mobile_device_id(&app)
}

/// Datos reales del sistema para el diálogo "Acerca de Taxorium".
#[tauri::command]
fn get_os_info() -> String {
    logging::os_info()
}

#[cfg(desktop)]
#[tauri::command]
fn init_server_db(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    match db::init_db(&app) {
        Ok(conn) => {
            emit::info(&app, "db", "Base de datos inicializada correctamente.");
            log::info!("Database initialized successfully on demand!");
            let mut db_guard = state.db.lock().map_err(|e| {
                let msg = format!("No se pudo adquirir el lock de la DB: {e}");
                emit::error(&app, "db", &msg);
                e.to_string()
            })?;
            *db_guard = Some(conn);
            api::spawn_server(app.clone());
            Ok(())
        }
        Err(e) => {
            let msg = format!("Error al inicializar la base de datos: {e}");
            emit::error(&app, "db", &msg);
            log::error!("Failed to initialize database: {}", e);
            Err(e.to_string())
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // En móvil solo se registran los plugins que la caja realmente usa.
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_os::init())
        .plugin(
            tauri_plugin_log::Builder::default()
                .level(log::LevelFilter::Info)
                .targets([
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                    tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::LogDir {
                        file_name: None,
                    }),
                ])
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(5))
                .max_file_size(10 * 1024 * 1024)
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .build(),
        );

    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init());

    builder
        .invoke_handler(tauri::generate_handler![
            get_device_id,
            get_os_info,
            #[cfg(desktop)]
            logging::export_diagnostics,
            logging::read_audit_logs,
            logging::limpiar_logs_mes_actual,
            logging::limpiar_todos_logs,
            logging::write_ui_log,
            config::get_node_config,
            config::set_node_config,
            config::regenerar_server_token,
            config::get_local_ip,
            config::get_local_ips,
            config::get_device_config,
            config::set_device_config,
            config::get_empresa_local,
            config::guardar_empresa_local,
            config::get_extensiones_locales,
            config::guardar_extensiones_locales,
            #[cfg(desktop)]
            factiliza::factiliza_token_configurado,
            #[cfg(desktop)]
            factiliza::guardar_factiliza_token,
            #[cfg(desktop)]
            factiliza::lookup_documento,
            #[cfg(desktop)]
            license::verificar_lease_licencia,
            red::descubrir_servidores,
            red::probar_servidor,
            red::resolver_servidor_cliente,
            #[cfg(desktop)]
            init_server_db,
            #[cfg(desktop)]
            models::customers::get_customers,
            #[cfg(desktop)]
            models::customers::create_customer,
            #[cfg(desktop)]
            models::customers::update_customer,
            #[cfg(desktop)]
            models::customers::delete_customer,
            #[cfg(desktop)]
            models::vendors::get_vendors,
            #[cfg(desktop)]
            models::vendors::create_vendor,
            #[cfg(desktop)]
            models::vendors::update_vendor,
            #[cfg(desktop)]
            models::vendors::delete_vendor,
            #[cfg(desktop)]
            models::sellers::get_sellers,
            #[cfg(desktop)]
            models::sellers::create_seller,
            #[cfg(desktop)]
            models::sellers::update_seller,
            #[cfg(desktop)]
            models::sellers::delete_seller,
            #[cfg(desktop)]
            models::sellers::login_seller,
            #[cfg(desktop)]
            models::sellers::get_public_sellers,
            #[cfg(desktop)]
            models::sellers::get_seller_password,
            #[cfg(desktop)]
            models::chat::enviar_mensaje_chat,
            #[cfg(desktop)]
            models::chat::get_chat_mensajes,
            #[cfg(desktop)]
            models::chat::get_usuarios_chat_conectados,
            #[cfg(desktop)]
            models::chat::limpiar_todos_mensajes_chat,
            #[cfg(desktop)]
            models::chat::limpiar_mensajes_chat_mes_actual,
            #[cfg(desktop)]
            models::products::get_products,
            #[cfg(desktop)]
            models::products::create_product,
            #[cfg(desktop)]
            models::products::update_product,
            #[cfg(desktop)]
            models::products::delete_product,
            #[cfg(desktop)]
            models::purchases::get_purchases,
            #[cfg(desktop)]
            models::purchases::create_purchase,
            #[cfg(desktop)]
            models::purchases::update_purchase,
            #[cfg(desktop)]
            models::purchases::delete_purchase,
            #[cfg(desktop)]
            models::catalogs::get_monedas,
            #[cfg(desktop)]
            models::catalogs::get_unidades,
            #[cfg(desktop)]
            models::catalogs::get_sedes,
            #[cfg(desktop)]
            models::catalogs::update_sede,
            #[cfg(desktop)]
            models::catalogs::get_afectaciones_venta,
            #[cfg(desktop)]
            models::catalogs::get_afectaciones_compra,
            #[cfg(desktop)]
            models::catalogs::get_tipos_operacion,
            #[cfg(desktop)]
            models::catalogs::get_tipos_pago,
            #[cfg(desktop)]
            models::catalogs::get_tipos_comprobante,
            #[cfg(desktop)]
            models::ubigeos::get_ubigeos,
            #[cfg(desktop)]
            models::series::get_series,
            #[cfg(desktop)]
            models::series::create_serie,
            #[cfg(desktop)]
            models::series::update_serie,
            #[cfg(desktop)]
            models::series::delete_serie,
            #[cfg(desktop)]
            models::vouchers::get_vouchers,
            #[cfg(desktop)]
            models::vouchers::get_voucher_detalles,
            #[cfg(desktop)]
            models::vouchers::create_voucher,
            #[cfg(desktop)]
            models::vouchers::preview_voucher_hash,
            #[cfg(desktop)]
            models::vouchers::get_next_correlativo,
            #[cfg(desktop)]
            models::drafts::get_borradores,
            #[cfg(desktop)]
            models::drafts::get_borrador,
            #[cfg(desktop)]
            models::drafts::create_borrador,
            #[cfg(desktop)]
            models::drafts::update_borrador,
            #[cfg(desktop)]
            models::drafts::delete_borrador,
            #[cfg(desktop)]
            models::drafts::convertir_borrador_a_comprobante,
            #[cfg(desktop)]
            models::payments::get_cobranza,
            #[cfg(desktop)]
            models::payments::create_cuota,
            #[cfg(desktop)]
            models::payments::delete_cuota,
            #[cfg(desktop)]
            models::payments::create_pago,
            #[cfg(desktop)]
            models::payments::delete_pago,
            #[cfg(desktop)]
            models::inventory::get_stock_status,
            #[cfg(desktop)]
            models::inventory::get_inventory_movements,
            #[cfg(desktop)]
            models::inventory::get_tipos_operacion_kardex,
            #[cfg(desktop)]
            models::inventory::create_inventory_movement,
            #[cfg(desktop)]
            sunat::enviar_a_sunat,
            #[cfg(desktop)]
            sunat::firmar_factura_sunat,
            #[cfg(desktop)]
            sunat::descargar_documento_sunat,
            #[cfg(desktop)]
            sunat_creds::guardar_credenciales_sunat,
            #[cfg(desktop)]
            sunat::anular_voucher,
            #[cfg(desktop)]
            sunat::enviar_baja_sunat,
            #[cfg(desktop)]
            sunat::consultar_baja_sunat,
            #[cfg(desktop)]
            sunat::descartar_baja_pendiente,
            #[cfg(desktop)]
            sunat::obtener_anulacion_voucher,
            #[cfg(desktop)]
            sunat::emitir_nota_credito_anulacion,
            #[cfg(desktop)]
            sunat::emitir_nota_debito,
            #[cfg(desktop)]
            models::reports::get_ventas_periodo,
            #[cfg(desktop)]
            models::reports::get_top_productos,
            #[cfg(desktop)]
            models::reports::get_estado_cpe,
            #[cfg(desktop)]
            models::reports::get_registro_ventas_sire,
            #[cfg(desktop)]
            models::reports::get_ventas_metodo_pago,
            #[cfg(desktop)]
            models::reports::get_anulaciones_cpe,
            #[cfg(desktop)]
            models::reports::get_auditoria_stock,
            #[cfg(desktop)]
            models::reports::get_rotacion_kardex,
            #[cfg(desktop)]
            models::cash::get_sesion_caja_activa,
            #[cfg(desktop)]
            models::cash::abrir_caja,
            #[cfg(desktop)]
            models::cash::cerrar_caja,
            #[cfg(desktop)]
            models::cash::registrar_movimiento_caja,
            #[cfg(desktop)]
            models::cash::get_movimientos_caja,
            #[cfg(desktop)]
            models::cash::get_historial_cajas,
            #[cfg(desktop)]
            models::cash::get_resumen_caja,
            #[cfg(desktop)]
            models::cash::get_cajas,
            #[cfg(desktop)]
            models::cash::create_caja,
            #[cfg(desktop)]
            models::cash::update_caja,
            #[cfg(desktop)]
            models::cash::delete_caja,
            #[cfg(desktop)]
            models::cash::get_sesiones_caja,
            #[cfg(desktop)]
            models::cash::delete_sesion_caja,
            #[cfg(desktop)]
            printing::listar_impresoras,
            #[cfg(desktop)]
            printing::imprimir_pdf,
            #[cfg(desktop)]
            printing::imprimir_raw,
            #[cfg(desktop)]
            backup::exportar_copia_seguridad,
            #[cfg(desktop)]
            backup::importar_copia_seguridad
        ])
        .setup(|app| {
            #[cfg(desktop)]
            {
                let mut node_config = config::load_config(app.handle());

                // Los servidores actualizados desde una versión sin código de
                // acceso deben recibir uno antes de abrir la API; de lo contrario
                // el middleware rechazaría todas las peticiones de las cajas.
                // También se asegura una identidad estable para que las cajas lo
                // encuentren aunque su IP cambie por DHCP.
                if node_config.role.as_deref() == Some("server") {
                    let mut cambio = false;
                    if node_config
                        .api_token
                        .as_deref()
                        .map(config::normalizar_token)
                        .unwrap_or_default()
                        .is_empty()
                    {
                        node_config.api_token = Some(config::generar_token());
                        cambio = true;
                    }
                    if node_config
                        .server_id
                        .as_deref()
                        .map(str::trim)
                        .unwrap_or_default()
                        .is_empty()
                    {
                        node_config.server_id = Some(config::generar_token());
                        cambio = true;
                    }
                    if cambio {
                        if let Err(e) = config::save_config(app.handle(), &node_config) {
                            log::error!(
                                "No se pudo guardar la identidad/código del servidor: {}",
                                e
                            );
                        }
                    }
                }

                let mut db_conn = None;
                if node_config.role.as_deref() == Some("server") {
                    match db::init_db(app.handle()) {
                        Ok(conn) => {
                            emit::info(
                                app.handle(),
                                "db",
                                "Base de datos inicializada correctamente al arrancar.",
                            );
                            log::info!("Database initialized successfully!");
                            db_conn = Some(conn);
                            api::spawn_server(app.handle().clone());
                        }
                        Err(e) => {
                            let msg =
                                format!("Error al inicializar la base de datos al arrancar: {e}");
                            emit::error(app.handle(), "db", &msg);
                            log::error!("Failed to initialize database: {}", e);
                        }
                    }
                } else if node_config.role.is_none() {
                    emit::warn(
                        app.handle(),
                        "config",
                        "Rol de nodo no configurado. Ve a Configuración de Red.",
                    );
                    log::warn!("Node role not configured — redirecting to setup.");
                }

                app.manage(AppState {
                    db: Mutex::new(db_conn),
                });
            }

            #[cfg(mobile)]
            {
                // En móvil solo existe el rol de caja/terminal cliente. Si una
                // configuración heredada dijera "server", se descarta.
                let mut node_config = config::load_config(app.handle());
                if node_config.role.as_deref() == Some("server") {
                    node_config.role = None;
                    if let Err(e) = config::save_config(app.handle(), &node_config) {
                        log::error!("No se pudo limpiar el rol inválido en móvil: {}", e);
                    }
                }
                if node_config.role.is_none() {
                    emit::warn(
                        app.handle(),
                        "config",
                        "Caja móvil sin servidor configurado. Ve a Configuración de Red.",
                    );
                }
                app.manage(AppState {});
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
