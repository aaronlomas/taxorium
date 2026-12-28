use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        ConnectInfo, Extension, Path, Query, Request, State,
    },
    http::{header, HeaderMap, HeaderName, Method, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::Deserialize;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use tokio::sync::broadcast::error::RecvError;
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::config::EmpresaEmisor;
use crate::emit;
use crate::models::cash::{
    core_abrir_caja, core_actualizar_caja, core_cerrar_caja, core_crear_caja, core_eliminar_caja,
    core_eliminar_sesion_caja, core_get_cajas, core_get_movimientos, core_get_resumen_sesion,
    core_get_sesion_activa, core_get_sesion_por_id, core_get_sesiones, core_get_sesiones_filtradas,
    core_registrar_movimiento, AbrirCajaPayload, ActualizarCajaTerminalPayload, CajaMovimiento,
    CajaSesion, CajaTerminal, CerrarCajaPayload, CrearCajaTerminalPayload, CrearMovimientoPayload,
    ResumenCaja,
};
use crate::models::catalogs::{
    core_get_afectaciones_compra, core_get_afectaciones_venta, core_get_monedas, core_get_sedes,
    core_get_tipos_comprobante, core_get_tipos_operacion, core_get_tipos_pago, core_get_unidades,
    core_update_sede, CatalogoAfectacion, CatalogoMoneda, CatalogoSede, CatalogoTipoComprobante,
    CatalogoTipoOperacion, CatalogoTipoPago, CatalogoUnidad, UpdateSedePayload,
};
use crate::models::chat::{
    core_enviar_y_publicar, core_get_mensajes, CrearMensajeChat, MensajeChat,
};
use crate::models::customers::{
    core_create_customer, core_delete_customer, core_get_customers, core_update_customer,
    CreateCustomerPayload, Customer,
};
use crate::models::drafts::{
    core_convertir_borrador_a_comprobante, core_create_borrador, core_delete_borrador,
    core_get_borrador_by_id, core_get_borradores, core_update_borrador, Borrador,
    CreateBorradorPayload, UpdateBorradorPayload,
};
use crate::models::inventory::{
    core_create_inventory_movement, core_get_inventory_movements, core_get_stock_status,
    core_get_tipos_operacion_kardex, CreateMovementPayload, InventoryMovement, StockStatus,
    TipoOperacionKardex,
};
use crate::models::payments::{
    core_create_cuota, core_create_pago, core_delete_cuota, core_delete_pago, core_get_cobranza,
    CobranzaResumen, CreateCuotaPayload, CreatePagoPayload, Cuota, Pago,
};
use crate::models::products::{
    core_create_product, core_delete_product, core_get_products, core_update_product,
    CreateProductPayload, Product,
};
use crate::models::purchases::{
    core_create_purchase, core_delete_purchase, core_get_purchases, core_update_purchase,
    CreatePurchasePayload, Purchase,
};
use crate::models::sellers::{
    core_create_seller, core_delete_seller, core_get_public_sellers, core_get_seller_by_id,
    core_login_seller_con_sesion, core_update_seller, core_validar_sesion_vendedor,
    CreateSellerPayload, LoginSellerPayload, LoginSellerResponse, PublicSeller, Seller,
    SessionVendedor, UpdateSellerPayload,
};
use crate::models::series::{
    core_create_serie, core_delete_serie, core_get_series, core_update_serie, CreateSeriePayload,
    Serie,
};
use crate::models::ubigeos::{core_get_ubigeos, Ubigeo};
use crate::models::vouchers::{
    completar_certificado, core_create_voucher, core_get_voucher_detalles, core_get_vouchers,
    core_next_correlativo, core_preview_voucher_hash, CreateVoucherPayload, Voucher,
    VoucherDetalle,
};
use crate::AppState;

#[derive(Clone)]
struct ApiState {
    app: AppHandle,
}

/// Cabecera que transporta el código de acceso compartido de la red.
const TOKEN_HEADER: &str = "x-taxorium-token";
/// Cabecera que transporta el token de sesión del vendedor en una caja.
const SESSION_HEADER: &str = "x-taxorium-session";

/// Middleware que exige el código de acceso en todas las rutas protegidas.
async fn exigir_token(
    State(state): State<ApiState>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Las verificaciones CORS no llevan cabeceras propias.
    if request.method() == Method::OPTIONS {
        return Ok(next.run(request).await);
    }

    let esperado = crate::config::load_config(&state.app)
        .api_token
        .unwrap_or_default();

    if crate::config::normalizar_token(&esperado).is_empty() {
        // Sin código no se expone nada: es preferible que la caja muestre un
        // error de conexión a dejar toda la base de datos abierta en la red.
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }

    let recibido = request
        .headers()
        .get(TOKEN_HEADER)
        .and_then(|valor| valor.to_str().ok())
        .unwrap_or("");

    if !crate::config::token_coincide(&esperado, recibido) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    Ok(next.run(request).await)
}

const MOD_NINGUNO: &[&str] = &[];
const MOD_VENTAS: &[&str] = &["sales"];
const MOD_COMPROBANTES: &[&str] = &["vouchers"];
const MOD_VENTAS_COMPROBANTES: &[&str] = &["sales", "vouchers"];
const MOD_VENTAS_CLIENTES: &[&str] = &["sales", "customers"];
const MOD_VENTAS_CAJA: &[&str] = &["sales", "cash"];
const MOD_CAJA_REPORTES: &[&str] = &["cash", "reports"];
const MOD_CAJA: &[&str] = &["cash"];
const MOD_PRODUCTOS: &[&str] = &["products"];
const MOD_COMPRAS: &[&str] = &["shop"];
const MOD_INVENTARIO: &[&str] = &["inventory"];

fn parse_accesos(raw: Option<&str>) -> Vec<String> {
    let Some(raw) = raw else {
        return Vec::new();
    };

    let texto = raw.trim();
    if texto.is_empty() {
        return Vec::new();
    }

    let mut valores: Vec<String> = Vec::new();
    if texto.starts_with('[') {
        if let Ok(lista) = serde_json::from_str::<Vec<serde_json::Value>>(texto) {
            for item in lista {
                if let Some(valor) = item.as_str() {
                    valores.push(valor.trim().to_ascii_lowercase());
                }
            }
        }
    } else {
        for item in texto.split(',') {
            valores.push(item.trim().to_ascii_lowercase());
        }
    }

    valores.retain(|valor| !valor.is_empty());
    valores
}

/// Un vendedor sin accesos configurados conserva acceso a todos los módulos,
/// igual que en el frontend. Con accesos definidos, basta con que coincida uno
/// de los módulos aceptados por la ruta.
fn permite_modulos(accesos: Option<&str>, requeridos: &[&str]) -> bool {
    if requeridos.is_empty() {
        return true;
    }

    let permitidos = parse_accesos(accesos);
    if permitidos.is_empty() {
        return true;
    }

    requeridos
        .iter()
        .any(|requerido| permitidos.iter().any(|modulo| modulo == requerido))
}

fn es_ruta_solo_codigo(metodo: &Method, path: &str) -> bool {
    (metodo == Method::GET
        && matches!(
            path,
            "/api/acceso" | "/api/company" | "/api/sellers/public" | "/api/caja/cajas"
        ))
        || (metodo == Method::POST && path == "/api/sellers/login")
}

/// Rutas administrativas que nunca se exponen por HTTP: el servidor las
/// ejecuta localmente por IPC. Antes compartían el mismo `api_token` que una
/// caja, permitiendo escalar privilegios desde un terminal.
fn es_ruta_solo_servidor(metodo: &Method, path: &str) -> bool {
    if path == "/api/sellers" && metodo == Method::POST {
        return true;
    }
    if path.starts_with("/api/sellers/")
        && !matches!(
            path,
            "/api/sellers/login" | "/api/sellers/public" | "/api/sellers/me"
        )
        && matches!(*metodo, Method::PUT | Method::DELETE)
    {
        return true;
    }
    if path == "/api/series" && metodo == Method::POST {
        return true;
    }
    if path.starts_with("/api/series/") && matches!(*metodo, Method::PUT | Method::DELETE) {
        return true;
    }
    if path.starts_with("/api/sedes/") && metodo == Method::PUT {
        return true;
    }
    if path == "/api/caja/cajas" && metodo == Method::POST {
        return true;
    }
    if path.starts_with("/api/caja/cajas/") && matches!(*metodo, Method::PUT | Method::DELETE) {
        return true;
    }
    if path.starts_with("/api/caja/sesiones/") && metodo == Method::DELETE {
        return true;
    }
    false
}

/// Módulos que autorizan una ruta HTTP. `None` significa que la ruta no está
/// mapeada y se rechaza por defecto.
fn modulos_para(metodo: &Method, path: &str) -> Option<&'static [&'static str]> {
    if path == "/api/sellers"
        || path == "/api/sellers/me"
        || path == "/api/extensions"
        || path.starts_with("/api/chat/")
    {
        return Some(MOD_NINGUNO);
    }
    if path.starts_with("/api/customers") {
        return Some(if metodo == Method::GET {
            MOD_NINGUNO
        } else {
            MOD_VENTAS_CLIENTES
        });
    }
    if path.starts_with("/api/factiliza/") {
        return Some(MOD_VENTAS_CLIENTES);
    }
    if path.starts_with("/api/products") {
        return Some(if metodo == Method::GET {
            MOD_NINGUNO
        } else {
            MOD_PRODUCTOS
        });
    }
    if path.starts_with("/api/purchases") {
        return Some(MOD_COMPRAS);
    }
    if path.starts_with("/api/inventory") {
        return Some(MOD_INVENTARIO);
    }
    if path.starts_with("/api/drafts") {
        return Some(MOD_VENTAS);
    }
    if path == "/api/vouchers" {
        return Some(if metodo == Method::POST {
            MOD_VENTAS
        } else {
            MOD_COMPROBANTES
        });
    }
    if path == "/api/vouchers/preview_hash" || path.starts_with("/api/vouchers/next_correlativo/") {
        return Some(MOD_VENTAS);
    }
    if path.starts_with("/api/vouchers/") && path.ends_with("/detalles") {
        return Some(MOD_VENTAS_COMPROBANTES);
    }
    if path.starts_with("/api/vouchers/")
        || path.starts_with("/api/cuotas/")
        || path.starts_with("/api/pagos/")
    {
        return Some(MOD_VENTAS_COMPROBANTES);
    }
    if path == "/api/caja/activa" {
        return Some(MOD_NINGUNO);
    }
    if path == "/api/caja/abrir"
        || path == "/api/caja/cerrar"
        || path == "/api/caja/movimientos"
        || path.starts_with("/api/caja/movimientos/")
    {
        return Some(MOD_VENTAS_CAJA);
    }
    if path == "/api/caja/sesiones" {
        return Some(MOD_CAJA_REPORTES);
    }
    if path.starts_with("/api/caja/") {
        return Some(MOD_CAJA);
    }

    const CATALOGOS: &[&str] = &[
        "/api/monedas",
        "/api/unidades",
        "/api/sedes",
        "/api/afectaciones/",
        "/api/tipos_",
        "/api/ubigeos",
        "/api/series",
    ];
    if CATALOGOS
        .iter()
        .any(|prefijo| path == *prefijo || path.starts_with(prefijo))
    {
        return Some(MOD_NINGUNO);
    }

    None
}

async fn validar_sesion_http(
    app: &AppHandle,
    token: &str,
) -> Result<Option<SessionVendedor>, String> {
    let app = app.clone();
    let token = token.to_string();
    tokio::task::spawn_blocking(move || {
        let app_state = app.state::<AppState>();
        let db_guard = app_state.db.lock().map_err(|e| e.to_string())?;
        let db = db_guard
            .as_ref()
            .ok_or_else(|| "Database not initialized".to_string())?;
        core_validar_sesion_vendedor(db, &token)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Middleware dedicado de autorización por vendedor.
///
/// El `api_token` compartido solo identifica a la red. Este middleware exige
/// además una sesión emitida en el login y valida los permisos del vendedor
/// según el módulo al que pertenece la ruta.
async fn exigir_autorizacion(
    State(state): State<ApiState>,
    mut request: Request,
    next: Next,
) -> Result<Response, Response> {
    if request.method() == Method::OPTIONS {
        return Ok(next.run(request).await);
    }

    let metodo = request.method().clone();
    let path = request.uri().path().to_string();

    if es_ruta_solo_codigo(&metodo, &path) {
        return Ok(next.run(request).await);
    }

    if es_ruta_solo_servidor(&metodo, &path) {
        return Err((StatusCode::FORBIDDEN, "operacion_solo_servidor").into_response());
    }

    let token = request
        .headers()
        .get(SESSION_HEADER)
        .and_then(|valor| valor.to_str().ok())
        .map(str::trim)
        .unwrap_or("")
        .to_string();

    if token.is_empty() {
        return Err((StatusCode::UNAUTHORIZED, "sesion_vendedor_invalida").into_response());
    }

    let sesion = match validar_sesion_http(&state.app, &token).await {
        Ok(Some(sesion)) => sesion,
        Ok(None) => {
            return Err((StatusCode::UNAUTHORIZED, "sesion_vendedor_invalida").into_response());
        }
        Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR.into_response()),
    };

    let Some(modulos) = modulos_para(&metodo, &path) else {
        return Err((StatusCode::FORBIDDEN, "ruta_no_autorizada").into_response());
    };

    if !permite_modulos(sesion.accesos.as_deref(), modulos) {
        return Err((StatusCode::FORBIDDEN, "permiso_modulo_denegado").into_response());
    }

    request.extensions_mut().insert(sesion);
    Ok(next.run(request).await)
}

/// Orígenes que pueden consumir la API y abrir el WebSocket: la propia app
/// Tauri y el servidor de desarrollo de Vite. Cualquier otra página web abierta
/// en la red no recibe permiso CORS ni puede completar el handshake.
const ORIGENES_PERMITIDOS: [&str; 8] = [
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
    // Algunos webviews tratan el esquema `tauri://` como origen opaco.
    "null",
    "http://localhost:1420",
    "http://127.0.0.1:1420",
    "http://localhost:3000",
    "http://127.0.0.1:3000",
];

fn origen_permitido(origen: &str) -> bool {
    if ORIGENES_PERMITIDOS.contains(&origen) {
        return true;
    }

    // En desarrollo el wrapper de Tauri puede levantar Vite en cualquier
    // puerto libre (1420, 1421, ...). Solo se aceptan orígenes loopback.
    let Some(puerto) = origen
        .strip_prefix("http://localhost:")
        .or_else(|| origen.strip_prefix("http://127.0.0.1:"))
    else {
        return false;
    };
    puerto
        .parse::<u16>()
        .map(|numero| numero > 0)
        .unwrap_or(false)
}

pub fn build_router(app: AppHandle) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(|origin, _| {
            origin
                .to_str()
                .map(origen_permitido)
                .unwrap_or(false)
        }))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            HeaderName::from_static(TOKEN_HEADER),
            HeaderName::from_static(SESSION_HEADER),
        ]);

    let estado = ApiState { app };

    let protegidas = Router::new()
        .route("/api/customers", get(get_customers).post(create_customer))
        .route(
            "/api/customers/:id",
            put(update_customer).delete(delete_customer),
        )
        .route("/api/sellers", get(get_sellers).post(create_seller))
        .route("/api/sellers/public", get(get_public_sellers_api))
        .route("/api/sellers/me", get(get_seller_me_api))
        .route("/api/sellers/login", post(login_seller))
        .route("/api/sellers/:id", put(update_seller).delete(delete_seller))
        .route(
            "/api/products",
            get(get_products_api).post(create_product_api),
        )
        .route(
            "/api/products/:id",
            put(update_product_api).delete(delete_product_api),
        )
        .route(
            "/api/purchases",
            get(get_purchases_api).post(create_purchase_api),
        )
        .route(
            "/api/purchases/:id",
            put(update_purchase_api).delete(delete_purchase_api),
        )
        .route("/api/monedas", get(get_monedas_api))
        .route("/api/unidades", get(get_unidades_api))
        .route("/api/sedes", get(get_sedes_api))
        .route("/api/sedes/:id", put(update_sede_api))
        .route("/api/afectaciones/venta", get(get_afectaciones_venta_api))
        .route("/api/afectaciones/compra", get(get_afectaciones_compra_api))
        .route("/api/tipos_operacion", get(get_tipos_operacion_api))
        .route("/api/tipos_pago", get(get_tipos_pago_api))
        .route("/api/tipos_comprobante", get(get_tipos_comprobante_api))
        .route("/api/ubigeos", get(get_ubigeos_api))
        .route("/api/series", get(get_series_api).post(create_serie_api))
        .route(
            "/api/series/:id",
            put(update_serie_api).delete(delete_serie_api),
        )
        .route(
            "/api/vouchers",
            get(get_vouchers_api).post(create_voucher_api),
        )
        .route("/api/vouchers/preview_hash", post(preview_voucher_hash_api))
        .route(
            "/api/vouchers/next_correlativo/:serie",
            get(get_next_correlativo_api),
        )
        .route("/api/vouchers/:id/cobranza", get(get_cobranza_api))
        .route("/api/vouchers/:id/cuotas", post(create_cuota_api))
        .route("/api/vouchers/:id/pagos", post(create_pago_api))
        .route("/api/vouchers/:id/detalles", get(get_voucher_detalles_api))
        .route("/api/cuotas/:id", delete(delete_cuota_api))
        .route("/api/pagos/:id", delete(delete_pago_api))
        .route("/api/inventory/stock", get(get_stock_status_api))
        .route(
            "/api/inventory/tipos_operacion",
            get(get_tipos_operacion_kardex_api),
        )
        .route(
            "/api/inventory/movements",
            get(get_inventory_movements_api).post(create_inventory_movement_api),
        )
        // Caja / Control de Turnos
        .route("/api/caja/activa", get(get_sesion_caja_activa_api))
        .route("/api/caja/abrir", post(abrir_caja_api))
        .route("/api/caja/cerrar", post(cerrar_caja_api))
        .route("/api/caja/cajas", get(get_cajas_api).post(create_caja_api))
        .route(
            "/api/caja/cajas/:id",
            put(update_caja_api).delete(delete_caja_api),
        )
        .route("/api/caja/movimientos", post(registrar_movimiento_caja_api))
        .route(
            "/api/caja/movimientos/:sesion_id",
            get(get_movimientos_caja_api),
        )
        .route("/api/caja/historial", get(get_historial_cajas_api))
        .route("/api/caja/resumen/:sesion_id", get(get_resumen_caja_api))
        .route("/api/caja/sesiones", get(get_sesiones_caja_api))
        .route("/api/caja/sesiones/:id", delete(delete_sesion_caja_api))
        // Core Taxor: Borradores / Cotizaciones / Proformas
        .route(
            "/api/drafts",
            get(get_borradores_api).post(create_borrador_api),
        )
        .route(
            "/api/drafts/:id",
            get(get_borrador_api)
                .put(update_borrador_api)
                .delete(delete_borrador_api),
        )
        .route("/api/drafts/:id/convertir", post(convertir_borrador_api))
        // Chat interno con los vendedores.
        .route(
            "/api/chat/mensajes",
            get(get_chat_mensajes_api).post(enviar_mensaje_chat_api),
        )
        .route("/api/chat/usuarios", get(get_chat_usuarios_api))
        // Verificación del código de acceso. Solo responde si el token es válido.
        .route("/api/acceso", get(get_acceso))
        // Identidad del emisor para que las cajas impriman sin depender de
        // Supabase ni de internet. No expone credenciales ni el certificado.
        .route("/api/company", get(get_company_api))
        // Extensiones instaladas en el servidor que las cajas pueden usar.
        .route("/api/extensions", get(get_extensiones_api))
        // Consulta de DNI/RUC/CE. El token de Factiliza vive solo en el servidor.
        .route("/api/factiliza/:tipo/:numero", get(lookup_documento_api))
        // La autorización por vendedor corre dentro del código de acceso: el
        // token de red se valida primero y la sesión/módulo después.
        .route_layer(middleware::from_fn_with_state(
            estado.clone(),
            exigir_autorizacion,
        ))
        .route_layer(middleware::from_fn_with_state(estado.clone(), exigir_token));

    Router::new()
        // `/api/salud` queda abierta: solo identifica al servidor y permite a
        // las cajas descubrirlo antes de pedirles el código de acceso.
        .route("/api/salud", get(get_salud))
        // WebSocket global. Valida token y Origin antes de hacer el upgrade.
        .route("/ws", get(realtime_ws))
        .merge(protegidas)
        .with_state(estado)
        .layer(cors)
}

pub use crate::API_PORT;

// --- Salud / diagnóstico de conectividad ---

/// Identidad del servidor. Permite que un terminal confirme que alcanzó un
/// servidor de Taxorium antes de intentar autenticarse.
#[derive(serde::Serialize)]
struct SaludServidor {
    app: String,
    version: String,
    puerto: u16,
    id: String,
}

async fn get_salud(State(state): State<ApiState>) -> Json<SaludServidor> {
    let id = crate::config::load_config(&state.app)
        .server_id
        .unwrap_or_default();
    Json(SaludServidor {
        app: "taxorium".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        puerto: API_PORT,
        id,
    })
}

/// Respuesta de una petición que pasó el middleware del código de acceso.
#[derive(serde::Serialize)]
struct AccesoAutorizado {
    ok: bool,
}

/// Confirma que el código de acceso enviado en `X-Taxorium-Token` es válido.
/// Se usa desde la configuración de la caja para verificar el código antes de
/// guardarlo, sin exponer ningún dato de la base.
async fn get_acceso() -> Json<AccesoAutorizado> {
    Json(AccesoAutorizado { ok: true })
}

/// Devuelve la identidad del emisor configurada en el servidor.
///
/// La caja la usa para armar el comprobante (RUC, razón social, dirección) y
/// para imprimirlo; el certificado y la firma siguen siendo locales al servidor.
async fn get_company_api(
    State(state): State<ApiState>,
) -> Result<Json<EmpresaEmisor>, (StatusCode, String)> {
    crate::config::empresa_local(&state.app).map(Json).ok_or((
        StatusCode::NOT_FOUND,
        "El servidor todavía no tiene configurados los datos de la empresa.".to_string(),
    ))
}

/// Filtra las extensiones instaladas según los accesos del vendedor.
///
/// Se usa la misma convención que el frontend: `extension:<id>`. Un vendedor
/// sin accesos configurados conserva acceso a todas las extensiones.
fn filtrar_extensiones_por_accesos(
    extensiones: &serde_json::Value,
    accesos: Option<&str>,
) -> serde_json::Value {
    let Some(lista) = extensiones.as_array() else {
        return serde_json::Value::Array(Vec::new());
    };

    let permitidos = parse_accesos(accesos);
    if permitidos.is_empty() {
        return serde_json::Value::Array(lista.clone());
    }

    let filtradas = lista
        .iter()
        .filter(|extension| {
            let Some(id) = extension.get("id").and_then(|valor| valor.as_str()) else {
                return false;
            };
            let clave = format!("extension:{}", id.trim().to_ascii_lowercase());
            permitidos.iter().any(|acceso| acceso == &clave)
        })
        .cloned()
        .collect();

    serde_json::Value::Array(filtradas)
}

/// Devuelve los metadatos de las extensiones instaladas en el servidor que el
/// vendedor de la sesión tiene asignadas.
///
/// Requiere sesión de vendedor válida. Solo viajan metadatos del manifest
/// (iconos, vistas, permisos), nunca rutas ni archivos del equipo.
async fn get_extensiones_api(
    State(state): State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
) -> Json<serde_json::Value> {
    let extensiones = crate::config::extensiones_locales(&state.app);
    Json(filtrar_extensiones_por_accesos(
        &extensiones,
        sesion.accesos.as_deref(),
    ))
}

/// Consulta un documento en Factiliza usando el token configurado en el
/// servidor. La caja nunca recibe ni envía la credencial.
async fn lookup_documento_api(
    State(state): State<ApiState>,
    Path((tipo, numero)): Path<(String, String)>,
) -> Result<Json<crate::factiliza::DocumentoConsultado>, (StatusCode, String)> {
    crate::factiliza::consultar_documento(&state.app, &tipo, &numero)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))
}

#[derive(Deserialize)]
struct ChatQuery {
    #[serde(default)]
    desde_id: i64,
}

async fn get_chat_mensajes_api(
    state: State<ApiState>,
    Query(query): Query<ChatQuery>,
    Extension(sesion): Extension<SessionVendedor>,
) -> Result<Json<Vec<MensajeChat>>, (StatusCode, String)> {
    let usuario = sesion.usuario;
    let mensajes = run_db_task(state, move |db| {
        core_get_mensajes(db, usuario, query.desde_id)
    })
    .await?;
    Ok(Json(mensajes))
}

async fn enviar_mensaje_chat_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Json(mut payload): Json<CrearMensajeChat>,
) -> Result<Json<MensajeChat>, (StatusCode, String)> {
    payload.emisor = sesion.usuario;
    let mensaje = run_db_task(state, move |db| core_enviar_y_publicar(db, payload)).await?;
    Ok(Json(mensaje))
}

async fn get_chat_usuarios_api() -> Json<Vec<String>> {
    Json(crate::realtime::usuarios_conectados())
}

fn publicar_usuarios_conectados_chat() {
    let usuarios = crate::realtime::usuarios_conectados();
    crate::realtime::hub().publish("chat.usuarios", serde_json::json!({ "usuarios": usuarios }));
}

#[derive(Deserialize)]
struct WsQuery {
    token: Option<String>,
    usuario: Option<String>,
    session: Option<String>,
}

/// Handshake del WebSocket global.
///
/// El token viaja por query string porque el navegador no permite agregar
/// cabeceras personalizadas al handshake. Se valida antes del `on_upgrade`.
/// Las cajas deben presentar además la sesión del vendedor; solo las conexiones
/// locales del propio servidor pueden usar el canal sin sesión.
async fn realtime_ws(
    State(state): State<ApiState>,
    Query(query): Query<WsQuery>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> Result<Response, StatusCode> {
    let origen = headers
        .get(header::ORIGIN)
        .and_then(|valor| valor.to_str().ok())
        .unwrap_or("");

    if !origen_permitido(origen) {
        return Err(StatusCode::FORBIDDEN);
    }

    let esperado = crate::config::load_config(&state.app)
        .api_token
        .unwrap_or_default();

    if crate::config::normalizar_token(&esperado).is_empty() {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    }

    let recibido = query.token.as_deref().unwrap_or("");
    if !crate::config::token_coincide(&esperado, recibido) {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let mut usuario: String = query
        .usuario
        .unwrap_or_default()
        .trim()
        .chars()
        .take(120)
        .collect();

    let sesion_query = query
        .session
        .as_deref()
        .map(str::trim)
        .filter(|token| !token.is_empty());

    if let Some(token_sesion) = sesion_query {
        match validar_sesion_http(&state.app, token_sesion).await {
            Ok(Some(sesion)) => usuario = sesion.usuario,
            Ok(None) => return Err(StatusCode::UNAUTHORIZED),
            Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
        }
    } else if !addr.ip().is_loopback() {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let usuario = if usuario.is_empty() {
        "Administrador".to_string()
    } else {
        usuario
    };

    Ok(ws
        .max_message_size(64 * 1024)
        .max_frame_size(64 * 1024)
        .on_upgrade(move |socket| atender_socket(socket, usuario)))
}

/// Bucle de una conexión WebSocket.
///
/// Filtra los eventos de chat por destinatario para no enviar mensajes
/// privados a otras cajas. Los demás topics son globales.
async fn atender_socket(mut socket: WebSocket, usuario: String) {
    let mut eventos = crate::realtime::hub().subscribe();
    crate::realtime::registrar_usuario_conectado(&usuario);
    publicar_usuarios_conectados_chat();
    let mut latido = tokio::time::interval(Duration::from_secs(20));
    latido.tick().await;

    let mut ultimo_pong = Instant::now();
    let mut inicio_ventana = Instant::now();
    let mut mensajes_ventana = 0u32;

    loop {
        tokio::select! {
            evento = eventos.recv() => {
                match evento {
                    Ok(evento) => {
                        if evento.topic == "chat.mensaje" {
                            let destino = evento.payload.get("destino").and_then(|v| v.as_str()).unwrap_or("");
                            let emisor = evento.payload.get("emisor").and_then(|v| v.as_str()).unwrap_or("");
                            if destino != "todos" && destino != usuario && emisor != usuario {
                                continue;
                            }
                        }

                        let texto = match serde_json::to_string(&evento) {
                            Ok(texto) => texto,
                            Err(_) => continue,
                        };

                        if socket.send(Message::Text(texto)).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Lagged(perdidos)) => {
                        let aviso = serde_json::json!({
                            "topic": "system.resync",
                            "payload": { "perdidos": perdidos }
                        });
                        if socket.send(Message::Text(aviso.to_string())).await.is_err() {
                            break;
                        }
                    }
                    Err(RecvError::Closed) => break,
                }
            }
            mensaje = socket.recv() => {
                match mensaje {
                    Some(Ok(Message::Text(texto))) => {
                        if inicio_ventana.elapsed() >= Duration::from_secs(60) {
                            inicio_ventana = Instant::now();
                            mensajes_ventana = 0;
                        }

                        let es_pong = serde_json::from_str::<serde_json::Value>(&texto)
                            .ok()
                            .and_then(|valor| valor.get("topic").and_then(|v| v.as_str()).map(str::to_string))
                            .as_deref()
                            == Some("system.pong");

                        if es_pong {
                            ultimo_pong = Instant::now();
                            continue;
                        }

                        mensajes_ventana += 1;
                        if mensajes_ventana > 60 {
                            break;
                        }
                    }
                    Some(Ok(Message::Pong(_))) => ultimo_pong = Instant::now(),
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
            _ = latido.tick() => {
                if ultimo_pong.elapsed() > Duration::from_secs(70) {
                    break;
                }

                if socket.send(Message::Ping(Vec::new())).await.is_err() {
                    break;
                }

                let ping = serde_json::json!({
                    "topic": "system.ping",
                    "payload": {}
                });
                if socket.send(Message::Text(ping.to_string())).await.is_err() {
                    break;
                }
            }
        }
    }

    crate::realtime::quitar_usuario_conectado(&usuario);
    publicar_usuarios_conectados_chat();
}

pub fn spawn_server(app: AppHandle) {
    // El servidor responde consultas de descubrimiento para que los terminales
    // puedan encontrarlo en la red local sin escribir la IP a mano.
    crate::red::spawn_discovery_responder(app.clone());

    tauri::async_runtime::spawn(async move {
        let addr = format!("0.0.0.0:{}", API_PORT);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(listener) => {
                let msg = format!("Servidor local iniciado en {}", addr);
                emit::info(&app, "api", &msg);
                log::info!("Axum server listening on {}", addr);
                let router = build_router(app.clone());
                if let Err(e) = axum::serve(
                    listener,
                    router.into_make_service_with_connect_info::<SocketAddr>(),
                )
                .await
                {
                    let err_msg = format!("Error en el servidor local: {}", e);
                    emit::error(&app, "api", &err_msg);
                    log::error!("Axum server error: {}", e);
                }
            }
            Err(e) => {
                let err_msg = format!("No se pudo vincular el servidor local en {}: {}", addr, e);
                emit::error(&app, "api", &err_msg);
                log::error!("Failed to bind Axum server to {}: {}", addr, e);
            }
        }
    });
}

// Helper to run blocking DB operations
async fn run_db_task<F, R>(state: State<ApiState>, task: F) -> Result<R, (StatusCode, String)>
where
    F: FnOnce(&rusqlite::Connection) -> Result<R, String> + Send + 'static,
    R: Send + 'static,
{
    let app = state.app.clone();

    let result = tokio::task::spawn_blocking(move || {
        let app_state = app.state::<AppState>();
        let db_guard = app_state.db.lock().map_err(|e| e.to_string())?;
        let db = db_guard.as_ref().ok_or("Database not initialized")?;
        task(db)
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    result.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
}

// Helper to run blocking DB operations that require a mutable connection (transacciones)
async fn run_db_task_mut<F, R>(state: State<ApiState>, task: F) -> Result<R, (StatusCode, String)>
where
    F: FnOnce(&mut rusqlite::Connection) -> Result<R, String> + Send + 'static,
    R: Send + 'static,
{
    let app = state.app.clone();

    let result = tokio::task::spawn_blocking(move || {
        let app_state = app.state::<AppState>();
        let mut db_guard = app_state.db.lock().map_err(|e| e.to_string())?;
        let db = db_guard.as_mut().ok_or("Database not initialized")?;
        task(db)
    })
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    result.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))
}

async fn get_customers(
    state: State<ApiState>,
) -> Result<Json<Vec<Customer>>, (StatusCode, String)> {
    let customers = run_db_task(state, core_get_customers).await?;
    Ok(Json(customers))
}

async fn create_customer(
    state: State<ApiState>,
    Json(payload): Json<CreateCustomerPayload>,
) -> Result<Json<Customer>, (StatusCode, String)> {
    let customer = run_db_task(state, move |db| core_create_customer(db, payload)).await?;
    Ok(Json(customer))
}

async fn update_customer(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateCustomerPayload>,
) -> Result<Json<Customer>, (StatusCode, String)> {
    let customer = run_db_task(state, move |db| core_update_customer(db, id, payload)).await?;
    Ok(Json(customer))
}

async fn delete_customer(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_customer(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Sellers handlers ---

async fn get_sellers(
    state: State<ApiState>,
) -> Result<Json<Vec<PublicSeller>>, (StatusCode, String)> {
    let sellers = run_db_task(state, core_get_public_sellers).await?;
    Ok(Json(sellers))
}

async fn get_public_sellers_api(
    state: State<ApiState>,
) -> Result<Json<Vec<PublicSeller>>, (StatusCode, String)> {
    let sellers = run_db_task(state, core_get_public_sellers).await?;
    Ok(Json(sellers))
}

async fn get_seller_me_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
) -> Result<Json<crate::models::sellers::Seller>, (StatusCode, String)> {
    let id = sesion.vendedor_id;
    let seller = run_db_task(state, move |db| core_get_seller_by_id(db, id)).await?;
    seller.map(Json).ok_or((
        StatusCode::UNAUTHORIZED,
        "sesion_vendedor_invalida".to_string(),
    ))
}

async fn create_seller(
    state: State<ApiState>,
    Json(payload): Json<CreateSellerPayload>,
) -> Result<Json<Seller>, (StatusCode, String)> {
    let device_id = crate::db::current_device_key();
    let seller = run_db_task(state, move |db| core_create_seller(db, payload, &device_id)).await?;
    Ok(Json(seller))
}

async fn update_seller(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateSellerPayload>,
) -> Result<Json<Seller>, (StatusCode, String)> {
    let device_id = crate::db::current_device_key();
    let seller = run_db_task(state, move |db| {
        core_update_seller(db, id, payload, &device_id)
    })
    .await?;
    Ok(Json(seller))
}

async fn delete_seller(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_seller(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn login_seller(
    state: State<ApiState>,
    Json(payload): Json<LoginSellerPayload>,
) -> Result<Json<LoginSellerResponse>, (StatusCode, String)> {
    let device_id = crate::db::current_device_key();
    let respuesta = run_db_task(state, move |db| {
        core_login_seller_con_sesion(db, payload, &device_id)
    })
    .await?;
    Ok(Json(respuesta))
}

// --- Products handlers ---

async fn get_products_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Product>>, (StatusCode, String)> {
    let products = run_db_task(state, core_get_products).await?;
    Ok(Json(products))
}

async fn create_product_api(
    state: State<ApiState>,
    Json(payload): Json<CreateProductPayload>,
) -> Result<Json<Product>, (StatusCode, String)> {
    let product = run_db_task(state, move |db| core_create_product(db, payload)).await?;
    Ok(Json(product))
}

async fn update_product_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateProductPayload>,
) -> Result<Json<Product>, (StatusCode, String)> {
    let product = run_db_task(state, move |db| core_update_product(db, id, payload)).await?;
    Ok(Json(product))
}

async fn delete_product_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_product(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Purchases handlers ---

async fn get_purchases_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Purchase>>, (StatusCode, String)> {
    let purchases = run_db_task(state, core_get_purchases).await?;
    Ok(Json(purchases))
}

async fn create_purchase_api(
    state: State<ApiState>,
    Json(payload): Json<CreatePurchasePayload>,
) -> Result<Json<Purchase>, (StatusCode, String)> {
    let purchase = run_db_task_mut(state, move |db| core_create_purchase(db, payload)).await?;
    Ok(Json(purchase))
}

async fn update_purchase_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<CreatePurchasePayload>,
) -> Result<Json<Purchase>, (StatusCode, String)> {
    let purchase = run_db_task_mut(state, move |db| core_update_purchase(db, id, payload)).await?;
    Ok(Json(purchase))
}

async fn delete_purchase_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task_mut(state, move |db| core_delete_purchase(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Catálogos (sembrados desde la base de datos) ---

async fn get_monedas_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoMoneda>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_monedas).await?;
    Ok(Json(items))
}

async fn get_unidades_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoUnidad>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_unidades).await?;
    Ok(Json(items))
}

async fn get_sedes_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoSede>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_sedes).await?;
    Ok(Json(items))
}

async fn update_sede_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateSedePayload>,
) -> Result<Json<CatalogoSede>, (StatusCode, String)> {
    let sede = run_db_task(state, move |db| core_update_sede(db, id, payload)).await?;
    Ok(Json(sede))
}

async fn get_afectaciones_venta_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoAfectacion>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_afectaciones_venta).await?;
    Ok(Json(items))
}

async fn get_afectaciones_compra_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoAfectacion>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_afectaciones_compra).await?;
    Ok(Json(items))
}

async fn get_tipos_operacion_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoTipoOperacion>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_tipos_operacion).await?;
    Ok(Json(items))
}

async fn get_tipos_pago_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoTipoPago>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_tipos_pago).await?;
    Ok(Json(items))
}

async fn get_tipos_comprobante_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoTipoComprobante>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_tipos_comprobante).await?;
    Ok(Json(items))
}

async fn get_ubigeos_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Ubigeo>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_ubigeos).await?;
    Ok(Json(items))
}

async fn get_series_api(state: State<ApiState>) -> Result<Json<Vec<Serie>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_series).await?;
    Ok(Json(items))
}

async fn create_serie_api(
    state: State<ApiState>,
    Json(payload): Json<CreateSeriePayload>,
) -> Result<Json<Serie>, (StatusCode, String)> {
    let serie = run_db_task(state, move |db| core_create_serie(db, payload)).await?;
    Ok(Json(serie))
}

async fn update_serie_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateSeriePayload>,
) -> Result<Json<Serie>, (StatusCode, String)> {
    let serie = run_db_task(state, move |db| core_update_serie(db, id, payload)).await?;
    Ok(Json(serie))
}

async fn delete_serie_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_serie(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Comprobantes handlers ---

async fn get_vouchers_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Voucher>>, (StatusCode, String)> {
    let items = run_db_task(state, core_get_vouchers).await?;
    Ok(Json(items))
}

async fn get_next_correlativo_api(
    state: State<ApiState>,
    Path(serie): Path<String>,
) -> Result<Json<i64>, (StatusCode, String)> {
    let correlativo = run_db_task(state, move |db| core_next_correlativo(db, &serie)).await?;
    Ok(Json(correlativo))
}

async fn get_voucher_detalles_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<Json<Vec<VoucherDetalle>>, (StatusCode, String)> {
    let items = run_db_task(state, move |db| core_get_voucher_detalles(db, id)).await?;
    Ok(Json(items))
}

async fn create_voucher_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Json(mut payload): Json<CreateVoucherPayload>,
) -> Result<Json<Voucher>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    payload.caja_id = Some(caja_id);
    // La caja no tiene el .p12: la petición llega sin bytes y se firma aquí,
    // en el nodo servidor, con el certificado configurado localmente.
    let payload = completar_certificado(&state.app, payload)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    let voucher = run_db_task_mut(state, move |db| core_create_voucher(db, payload)).await?;
    Ok(Json(voucher))
}

/// Calcula el digest del comprobante sin registrarlo (para el QR de la vista previa).
async fn preview_voucher_hash_api(
    Json(payload): Json<CreateVoucherPayload>,
) -> Result<Json<String>, (StatusCode, String)> {
    let hash = tokio::task::spawn_blocking(move || core_preview_voucher_hash(payload))
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(Json(hash))
}

// --- Cobranza (cuotas y pagos) handlers ---

async fn get_cobranza_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<Json<CobranzaResumen>, (StatusCode, String)> {
    let resumen = run_db_task(state, move |db| core_get_cobranza(db, id)).await?;
    Ok(Json(resumen))
}

async fn create_cuota_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<CreateCuotaPayload>,
) -> Result<Json<Cuota>, (StatusCode, String)> {
    let cuota = run_db_task_mut(state, move |db| core_create_cuota(db, id, payload)).await?;
    Ok(Json(cuota))
}

async fn delete_cuota_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_cuota(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_pago_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Path(id): Path<i64>,
    Json(mut payload): Json<CreatePagoPayload>,
) -> Result<Json<Pago>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    payload.caja_id = Some(caja_id);
    let pago = run_db_task_mut(state, move |db| core_create_pago(db, id, payload)).await?;
    Ok(Json(pago))
}

async fn delete_pago_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_pago(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_stock_status_api(
    state: State<ApiState>,
) -> Result<Json<Vec<StockStatus>>, (StatusCode, String)> {
    let status = run_db_task(state, core_get_stock_status).await?;
    Ok(Json(status))
}

async fn get_inventory_movements_api(
    state: State<ApiState>,
) -> Result<Json<Vec<InventoryMovement>>, (StatusCode, String)> {
    let movements = run_db_task(state, |db| core_get_inventory_movements(db, None)).await?;
    Ok(Json(movements))
}

async fn create_inventory_movement_api(
    state: State<ApiState>,
    Json(payload): Json<CreateMovementPayload>,
) -> Result<Json<InventoryMovement>, (StatusCode, String)> {
    let mov = run_db_task_mut(state, move |db| core_create_inventory_movement(db, payload)).await?;
    Ok(Json(mov))
}

async fn get_tipos_operacion_kardex_api(
    state: State<ApiState>,
) -> Result<Json<Vec<TipoOperacionKardex>>, (StatusCode, String)> {
    let tipos = run_db_task(state, core_get_tipos_operacion_kardex).await?;
    Ok(Json(tipos))
}

// --- Cash / Caja handlers ---

fn caja_de_sesion(sesion: &SessionVendedor) -> Result<i64, (StatusCode, String)> {
    sesion.caja_id.ok_or((
        StatusCode::FORBIDDEN,
        "Tu usuario no tiene una caja física asignada. Pide al administrador que te asigne una en Configuración → Administrar Cuentas.".to_string(),
    ))
}

async fn get_sesion_caja_activa_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
) -> Result<Json<Option<CajaSesion>>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    let sesion = run_db_task(state, move |db| core_get_sesion_activa(db, caja_id)).await?;
    Ok(Json(sesion))
}

async fn abrir_caja_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Json(mut payload): Json<AbrirCajaPayload>,
) -> Result<Json<CajaSesion>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    payload.caja_id = Some(caja_id);
    payload.vendedor_id = Some(sesion.vendedor_id);
    if payload.vendedor_nombre.trim().is_empty() {
        payload.vendedor_nombre = sesion.usuario;
    }
    let sesion = run_db_task_mut(state, move |db| core_abrir_caja(db, payload)).await?;
    Ok(Json(sesion))
}

async fn cerrar_caja_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Json(mut payload): Json<CerrarCajaPayload>,
) -> Result<Json<CajaSesion>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    payload.caja_id = Some(caja_id);
    let sesion = run_db_task_mut(state, move |db| core_cerrar_caja(db, payload)).await?;
    Ok(Json(sesion))
}

async fn registrar_movimiento_caja_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Json(mut payload): Json<CrearMovimientoPayload>,
) -> Result<Json<CajaMovimiento>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    payload.caja_id = Some(caja_id);
    let mov = run_db_task(state, move |db| core_registrar_movimiento(db, payload)).await?;
    Ok(Json(mov))
}

async fn get_movimientos_caja_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Path(sesion_id): Path<i64>,
) -> Result<Json<Vec<CajaMovimiento>>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    let movs = run_db_task(state, move |db| {
        let sesion_caja = core_get_sesion_por_id(db, sesion_id)?;
        if sesion_caja.caja_id != Some(caja_id) {
            return Err("La sesión de caja pertenece a otra terminal.".to_string());
        }
        core_get_movimientos(db, sesion_id)
    })
    .await?;
    Ok(Json(movs))
}

async fn get_historial_cajas_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
) -> Result<Json<Vec<CajaSesion>>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    let sesiones = run_db_task(state, move |db| {
        let mut lista = core_get_sesiones(db, Some(30))?;
        lista.retain(|s| s.caja_id == Some(caja_id));
        Ok(lista)
    })
    .await?;
    Ok(Json(sesiones))
}

async fn get_resumen_caja_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Path(sesion_id): Path<i64>,
) -> Result<Json<ResumenCaja>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    let resumen = run_db_task(state, move |db| {
        let sesion_caja = core_get_sesion_por_id(db, sesion_id)?;
        if sesion_caja.caja_id != Some(caja_id) {
            return Err("La sesión de caja pertenece a otra terminal.".to_string());
        }
        core_get_resumen_sesion(db, sesion_id)
    })
    .await?;
    Ok(Json(resumen))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FiltroSesionesCaja {
    fecha_inicio: Option<String>,
    fecha_fin: Option<String>,
}

async fn get_sesiones_caja_api(
    state: State<ApiState>,
    Extension(sesion): Extension<SessionVendedor>,
    Query(filtro): Query<FiltroSesionesCaja>,
) -> Result<Json<Vec<CajaSesion>>, (StatusCode, String)> {
    let caja_id = caja_de_sesion(&sesion)?;
    let sesiones = run_db_task(state, move |db| {
        let mut lista = core_get_sesiones_filtradas(
            db,
            filtro.fecha_inicio.as_deref(),
            filtro.fecha_fin.as_deref(),
        )?;
        lista.retain(|s| s.caja_id == Some(caja_id));
        Ok(lista)
    })
    .await?;
    Ok(Json(sesiones))
}

async fn delete_sesion_caja_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_eliminar_sesion_caja(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_cajas_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CajaTerminal>>, (StatusCode, String)> {
    let cajas = run_db_task(state, core_get_cajas).await?;
    Ok(Json(cajas))
}

async fn create_caja_api(
    state: State<ApiState>,
    Json(payload): Json<CrearCajaTerminalPayload>,
) -> Result<Json<CajaTerminal>, (StatusCode, String)> {
    let caja = run_db_task_mut(state, move |db| core_crear_caja(db, payload)).await?;
    Ok(Json(caja))
}

async fn update_caja_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<ActualizarCajaTerminalPayload>,
) -> Result<Json<CajaTerminal>, (StatusCode, String)> {
    let caja = run_db_task(state, move |db| core_actualizar_caja(db, id, payload)).await?;
    Ok(Json(caja))
}

async fn delete_caja_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_eliminar_caja(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Borradores / Cotizaciones / Proformas API ---

#[derive(Debug, Deserialize)]
pub struct BorradoresQuery {
    pub tipo: Option<String>,
    pub estado: Option<String>,
}

async fn get_borradores_api(
    state: State<ApiState>,
    Query(query): Query<BorradoresQuery>,
) -> Result<Json<Vec<Borrador>>, (StatusCode, String)> {
    let borradores = run_db_task(state, move |db| {
        core_get_borradores(db, query.tipo, query.estado)
    })
    .await?;
    Ok(Json(borradores))
}

async fn get_borrador_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<Json<Borrador>, (StatusCode, String)> {
    let borrador = run_db_task(state, move |db| core_get_borrador_by_id(db, id)).await?;
    Ok(Json(borrador))
}

async fn create_borrador_api(
    state: State<ApiState>,
    Json(payload): Json<CreateBorradorPayload>,
) -> Result<Json<Borrador>, (StatusCode, String)> {
    let borrador = run_db_task_mut(state, move |db| core_create_borrador(db, payload)).await?;
    Ok(Json(borrador))
}

async fn update_borrador_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateBorradorPayload>,
) -> Result<Json<Borrador>, (StatusCode, String)> {
    let borrador = run_db_task_mut(state, move |db| core_update_borrador(db, id, payload)).await?;
    Ok(Json(borrador))
}

async fn delete_borrador_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task_mut(state, move |db| core_delete_borrador(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct ConvertirBorradorPayload {
    pub comprobante_id: i64,
}

async fn convertir_borrador_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<ConvertirBorradorPayload>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task_mut(state, move |db| core_convertir_borrador_a_comprobante(db, id, payload.comprobante_id)).await?;
    Ok(StatusCode::OK)
}

#[cfg(test)]
mod auth_tests {
    use super::*;

    #[test]
    fn rutas_publicas_y_administrativas() {
        assert!(es_ruta_solo_codigo(&Method::POST, "/api/sellers/login"));
        assert!(es_ruta_solo_codigo(&Method::GET, "/api/sellers/public"));
        assert!(es_ruta_solo_codigo(&Method::GET, "/api/company"));
        assert!(es_ruta_solo_codigo(&Method::GET, "/api/caja/cajas"));
        assert!(!es_ruta_solo_codigo(&Method::GET, "/api/sellers"));
        assert!(!es_ruta_solo_codigo(&Method::GET, "/api/customers"));
        assert!(!es_ruta_solo_codigo(&Method::GET, "/api/extensions"));

        assert!(es_ruta_solo_servidor(&Method::POST, "/api/sellers"));
        assert!(es_ruta_solo_servidor(&Method::PUT, "/api/sellers/2"));
        assert!(es_ruta_solo_servidor(&Method::DELETE, "/api/sellers/2"));
        assert!(es_ruta_solo_servidor(
            &Method::DELETE,
            "/api/caja/sesiones/5"
        ));
        assert!(es_ruta_solo_servidor(&Method::PUT, "/api/series/3"));
        assert!(!es_ruta_solo_servidor(&Method::GET, "/api/sellers"));
        assert!(!es_ruta_solo_servidor(&Method::GET, "/api/sellers/me"));
        assert!(!es_ruta_solo_servidor(&Method::GET, "/api/extensions"));
    }

    #[test]
    fn origenes_locales_de_desarrollo() {
        assert!(origen_permitido("http://localhost:1420"));
        assert!(origen_permitido("http://localhost:1421"));
        assert!(origen_permitido("http://127.0.0.1:5173"));
        assert!(origen_permitido("http://tauri.localhost"));
        assert!(origen_permitido("tauri://localhost"));

        assert!(!origen_permitido("http://localhost"));
        assert!(!origen_permitido("http://localhost:"));
        assert!(!origen_permitido("http://localhost:1421.evil.com"));
        assert!(!origen_permitido("http://localhost.evil.com:1421"));
        assert!(!origen_permitido("http://192.168.1.50:1421"));
        assert!(!origen_permitido("https://evil.com"));
    }

    #[test]
    fn permisos_por_modulo_y_compatibilidad() {
        assert!(permite_modulos(Some("sales,customers"), MOD_VENTAS));
        assert!(!permite_modulos(Some("sales"), MOD_COMPROBANTES));
        assert!(permite_modulos(None, MOD_CAJA));
        assert!(permite_modulos(Some(""), MOD_PRODUCTOS));
        assert!(permite_modulos(Some(r#"["sales","customers"]"#), MOD_VENTAS_CLIENTES));

        assert_eq!(
            modulos_para(&Method::POST, "/api/vouchers"),
            Some(MOD_VENTAS)
        );
        assert_eq!(
            modulos_para(&Method::GET, "/api/vouchers"),
            Some(MOD_COMPROBANTES)
        );
        assert_eq!(
            modulos_para(&Method::GET, "/api/customers"),
            Some(MOD_NINGUNO)
        );
        assert_eq!(
            modulos_para(&Method::POST, "/api/customers"),
            Some(MOD_VENTAS_CLIENTES)
        );
        assert_eq!(
            modulos_para(&Method::GET, "/api/extensions"),
            Some(MOD_NINGUNO)
        );
        assert_eq!(modulos_para(&Method::GET, "/api/desconocida"), None);
    }

    #[test]
    fn filtra_extensiones_segun_accesos_del_vendedor() {
        let extensiones = serde_json::json!([
            { "id": "tx-comensal", "nombre": "Comensal" },
            { "id": "tx-otra", "nombre": "Otra" }
        ]);

        assert_eq!(
            filtrar_extensiones_por_accesos(&extensiones, None),
            extensiones
        );
        assert_eq!(
            filtrar_extensiones_por_accesos(&extensiones, Some("sales")),
            serde_json::json!([])
        );
        assert_eq!(
            filtrar_extensiones_por_accesos(
                &extensiones,
                Some("sales, EXTENSION:TX-COMENSAL")
            ),
            serde_json::json!([{ "id": "tx-comensal", "nombre": "Comensal" }])
        );
    }
}
