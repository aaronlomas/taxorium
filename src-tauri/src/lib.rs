mod api;
mod backup;
pub mod c14n;
mod config;
mod db;
mod emit;
mod factiliza;
mod license;
mod logging;
mod models;
mod printing;
mod realtime;
mod red;
pub mod sunat;
mod sunat_creds;
pub mod validaciones;
pub mod xml_builder;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};

pub struct AppState {
    pub db: Mutex<Option<rusqlite::Connection>>,
}

#[tauri::command]
fn get_device_id() -> String {
    db::license_device_id()
}

/// Datos reales del sistema para el diálogo "Acerca de Taxorium".
#[tauri::command]
fn get_os_info() -> String {
    logging::os_info()
}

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
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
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
        )
        .invoke_handler(tauri::generate_handler![
            get_device_id,
            get_os_info,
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
            factiliza::factiliza_token_configurado,
            factiliza::guardar_factiliza_token,
            factiliza::lookup_documento,
            license::verificar_lease_licencia,
            red::descubrir_servidores,
            red::probar_servidor,
            red::resolver_servidor_cliente,
            init_server_db,
            models::customers::get_customers,
            models::customers::create_customer,
            models::customers::update_customer,
            models::customers::delete_customer,
            models::vendors::get_vendors,
            models::vendors::create_vendor,
            models::vendors::update_vendor,
            models::vendors::delete_vendor,
            models::sellers::get_sellers,
            models::sellers::create_seller,
            models::sellers::update_seller,
            models::sellers::delete_seller,
            models::sellers::login_seller,
            models::sellers::get_public_sellers,
            models::sellers::get_seller_password,
            models::chat::enviar_mensaje_chat,
            models::chat::get_chat_mensajes,
            models::chat::get_usuarios_chat_conectados,
            models::chat::limpiar_todos_mensajes_chat,
            models::chat::limpiar_mensajes_chat_mes_actual,
            models::products::get_products,
            models::products::create_product,
            models::products::update_product,
            models::products::delete_product,
            models::purchases::get_purchases,
            models::purchases::create_purchase,
            models::purchases::update_purchase,
            models::purchases::delete_purchase,
            models::catalogs::get_monedas,
            models::catalogs::get_unidades,
            models::catalogs::get_sedes,
            models::catalogs::update_sede,
            models::catalogs::get_afectaciones_venta,
            models::catalogs::get_afectaciones_compra,
            models::catalogs::get_tipos_operacion,
            models::catalogs::get_tipos_pago,
            models::catalogs::get_tipos_comprobante,
            models::ubigeos::get_ubigeos,
            models::series::get_series,
            models::series::create_serie,
            models::series::update_serie,
            models::series::delete_serie,
            models::vouchers::get_vouchers,
            models::vouchers::get_voucher_detalles,
            models::vouchers::create_voucher,
            models::vouchers::preview_voucher_hash,
            models::vouchers::get_next_correlativo,
            models::drafts::get_borradores,
            models::drafts::get_borrador,
            models::drafts::create_borrador,
            models::drafts::update_borrador,
            models::drafts::delete_borrador,
            models::drafts::convertir_borrador_a_comprobante,
            models::payments::get_cobranza,
            models::payments::create_cuota,
            models::payments::delete_cuota,
            models::payments::create_pago,
            models::payments::delete_pago,
            models::inventory::get_stock_status,
            models::inventory::get_inventory_movements,
            models::inventory::get_tipos_operacion_kardex,
            models::inventory::create_inventory_movement,
            sunat::enviar_a_sunat,
            sunat::firmar_factura_sunat,
            sunat::descargar_documento_sunat,
            sunat_creds::guardar_credenciales_sunat,
            sunat::anular_voucher,
            sunat::enviar_baja_sunat,
            sunat::consultar_baja_sunat,
            sunat::descartar_baja_pendiente,
            sunat::obtener_anulacion_voucher,
            sunat::emitir_nota_credito_anulacion,
            sunat::emitir_nota_debito,
            models::reports::get_ventas_periodo,
            models::reports::get_top_productos,
            models::reports::get_estado_cpe,
            models::reports::get_registro_ventas_sire,
            models::reports::get_ventas_metodo_pago,
            models::reports::get_anulaciones_cpe,
            models::reports::get_auditoria_stock,
            models::reports::get_rotacion_kardex,
            models::cash::get_sesion_caja_activa,
            models::cash::abrir_caja,
            models::cash::cerrar_caja,
            models::cash::registrar_movimiento_caja,
            models::cash::get_movimientos_caja,
            models::cash::get_historial_cajas,
            models::cash::get_resumen_caja,
            models::cash::get_cajas,
            models::cash::create_caja,
            models::cash::update_caja,
            models::cash::delete_caja,
            models::cash::get_sesiones_caja,
            models::cash::delete_sesion_caja,
            printing::listar_impresoras,
            printing::imprimir_pdf,
            printing::imprimir_raw,
            backup::exportar_copia_seguridad,
            backup::importar_copia_seguridad
        ])
        .setup(|app| {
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
                        let msg = format!("Error al inicializar la base de datos al arrancar: {e}");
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

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
