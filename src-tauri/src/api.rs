use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::Deserialize;
use tauri::{AppHandle, Manager};
use tower_http::cors::{Any, CorsLayer};

use crate::emit;
use crate::models::cash::{
    core_abrir_caja, core_actualizar_caja, core_cerrar_caja, core_crear_caja, core_eliminar_caja,
    core_eliminar_sesion_caja, core_get_cajas, core_get_movimientos, core_get_resumen_sesion,
    core_get_sesion_activa, core_get_sesiones, core_get_sesiones_filtradas,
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
use crate::models::customers::{
    core_create_customer, core_delete_customer, core_get_customers, core_update_customer,
    CreateCustomerPayload, Customer,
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
use crate::models::restaurant::{
    core_add_detalle, core_create_ambiente, core_create_comanda, core_create_mesa,
    core_delete_mesa, core_finalizar_comanda, core_get_ambientes_con_mesas,
    core_get_comanda_activa, core_update_detalle_estado, core_update_mesa, core_update_mesa_estado,
    AddDetallePayload, Ambiente, Comanda, ComandaDetalle, CreateAmbientePayload,
    CreateComandaPayload, CreateMesaPayload, FinalizarComandaPayload, Mesa,
    UpdateDetalleEstadoPayload, UpdateMesaEstadoPayload, UpdateMesaPayload,
};
use crate::models::sellers::{
    core_create_seller, core_delete_seller, core_get_seller_password, core_get_sellers,
    core_login_seller, core_update_seller, CreateSellerPayload, LoginSellerPayload, Seller,
    UpdateSellerPayload,
};
use crate::models::series::{
    core_create_serie, core_delete_serie, core_get_series, core_update_serie, CreateSeriePayload,
    Serie,
};
use crate::models::ubigeos::{core_get_ubigeos, Ubigeo};
use crate::models::vouchers::{
    core_create_voucher, core_get_voucher_detalles, core_get_vouchers, core_next_correlativo,
    core_preview_voucher_hash, CreateVoucherPayload, Voucher, VoucherDetalle,
};
use crate::AppState;

#[derive(Clone)]
struct ApiState {
    app: AppHandle,
}

pub fn build_router(app: AppHandle) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/customers", get(get_customers).post(create_customer))
        .route(
            "/api/customers/:id",
            put(update_customer).delete(delete_customer),
        )
        .route("/api/sellers", get(get_sellers).post(create_seller))
        .route("/api/sellers/login", post(login_seller))
        .route("/api/sellers/:id", put(update_seller).delete(delete_seller))
        .route("/api/sellers/:id/password", get(get_seller_password))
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
        // Restaurant / Pollería
        .route(
            "/api/restaurant/ambientes",
            get(get_ambientes_api).post(create_ambiente_api),
        )
        .route("/api/restaurant/mesas", post(create_mesa_api))
        .route(
            "/api/restaurant/mesas/:id",
            put(update_mesa_api).delete(delete_mesa_api),
        )
        .route(
            "/api/restaurant/mesas/:id/estado",
            put(update_mesa_estado_api),
        )
        .route(
            "/api/restaurant/mesas/:id/comanda",
            get(get_comanda_activa_api),
        )
        .route("/api/restaurant/comandas", post(create_comanda_api))
        .route(
            "/api/restaurant/comandas/:id/detalles",
            post(add_detalle_api),
        )
        .route(
            "/api/restaurant/comandas/:id/finalizar",
            post(finalizar_comanda_api),
        )
        .route(
            "/api/restaurant/detalles/:id/estado",
            put(update_detalle_estado_api),
        )
        .with_state(ApiState { app })
        .layer(cors)
}

pub const API_PORT: u16 = 3000;

pub fn spawn_server(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let addr = format!("0.0.0.0:{}", API_PORT);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(listener) => {
                let msg = format!("Servidor local iniciado en {}", addr);
                emit::info(&app, "api", &msg);
                log::info!("Axum server listening on {}", addr);
                let router = build_router(app.clone());
                if let Err(e) = axum::serve(listener, router).await {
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
    let customers = run_db_task(state, |db| core_get_customers(db)).await?;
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

async fn get_sellers(state: State<ApiState>) -> Result<Json<Vec<Seller>>, (StatusCode, String)> {
    let sellers = run_db_task(state, |db| core_get_sellers(db)).await?;
    Ok(Json(sellers))
}

async fn create_seller(
    state: State<ApiState>,
    Json(payload): Json<CreateSellerPayload>,
) -> Result<Json<Seller>, (StatusCode, String)> {
    let device_id =
        machine_uid::get().unwrap_or_else(|_| "default_secure_password_123!".to_string());
    let seller = run_db_task(state, move |db| core_create_seller(db, payload, &device_id)).await?;
    Ok(Json(seller))
}

async fn update_seller(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateSellerPayload>,
) -> Result<Json<Seller>, (StatusCode, String)> {
    let device_id =
        machine_uid::get().unwrap_or_else(|_| "default_secure_password_123!".to_string());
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
) -> Result<Json<Seller>, (StatusCode, String)> {
    let device_id =
        machine_uid::get().unwrap_or_else(|_| "default_secure_password_123!".to_string());
    let seller = run_db_task(state, move |db| core_login_seller(db, payload, &device_id)).await?;
    Ok(Json(seller))
}

async fn get_seller_password(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<Json<String>, (StatusCode, String)> {
    let device_id =
        machine_uid::get().unwrap_or_else(|_| "default_secure_password_123!".to_string());
    let password = run_db_task(state, move |db| {
        core_get_seller_password(db, id, &device_id)
    })
    .await?;
    Ok(Json(password))
}

// --- Products handlers ---

async fn get_products_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Product>>, (StatusCode, String)> {
    let products = run_db_task(state, |db| core_get_products(db)).await?;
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
    let purchases = run_db_task(state, |db| core_get_purchases(db)).await?;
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
    let items = run_db_task(state, |db| core_get_monedas(db)).await?;
    Ok(Json(items))
}

async fn get_unidades_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoUnidad>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_unidades(db)).await?;
    Ok(Json(items))
}

async fn get_sedes_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoSede>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_sedes(db)).await?;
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
    let items = run_db_task(state, |db| core_get_afectaciones_venta(db)).await?;
    Ok(Json(items))
}

async fn get_afectaciones_compra_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoAfectacion>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_afectaciones_compra(db)).await?;
    Ok(Json(items))
}

async fn get_tipos_operacion_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoTipoOperacion>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_tipos_operacion(db)).await?;
    Ok(Json(items))
}

async fn get_tipos_pago_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoTipoPago>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_tipos_pago(db)).await?;
    Ok(Json(items))
}

async fn get_tipos_comprobante_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CatalogoTipoComprobante>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_tipos_comprobante(db)).await?;
    Ok(Json(items))
}

async fn get_ubigeos_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Ubigeo>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_ubigeos(db)).await?;
    Ok(Json(items))
}

async fn get_series_api(state: State<ApiState>) -> Result<Json<Vec<Serie>>, (StatusCode, String)> {
    let items = run_db_task(state, |db| core_get_series(db)).await?;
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
    Json(payload): Json<CreateVoucherPayload>,
) -> Result<Json<Voucher>, (StatusCode, String)> {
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
    Path(id): Path<i64>,
    Json(payload): Json<CreatePagoPayload>,
) -> Result<Json<Pago>, (StatusCode, String)> {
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
    let status = run_db_task(state, |db| core_get_stock_status(db)).await?;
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
    let tipos = run_db_task(state, |db| core_get_tipos_operacion_kardex(db)).await?;
    Ok(Json(tipos))
}

// ============================================================================
// Restaurant / Pollería handlers
// ============================================================================

async fn get_ambientes_api(
    state: State<ApiState>,
) -> Result<Json<Vec<Ambiente>>, (StatusCode, String)> {
    let ambientes = run_db_task(state, |db| core_get_ambientes_con_mesas(db)).await?;
    Ok(Json(ambientes))
}

async fn get_comanda_activa_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<Json<Option<Comanda>>, (StatusCode, String)> {
    let comanda = run_db_task(state, move |db| core_get_comanda_activa(db, id)).await?;
    Ok(Json(comanda))
}

async fn create_comanda_api(
    state: State<ApiState>,
    Json(payload): Json<CreateComandaPayload>,
) -> Result<Json<Comanda>, (StatusCode, String)> {
    let comanda = run_db_task(state, move |db| core_create_comanda(db, payload)).await?;
    Ok(Json(comanda))
}

async fn add_detalle_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<AddDetallePayload>,
) -> Result<Json<ComandaDetalle>, (StatusCode, String)> {
    let detalle = run_db_task(state, move |db| core_add_detalle(db, id, payload)).await?;
    Ok(Json(detalle))
}

async fn update_detalle_estado_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateDetalleEstadoPayload>,
) -> Result<Json<ComandaDetalle>, (StatusCode, String)> {
    let detalle = run_db_task(state, move |db| core_update_detalle_estado(db, id, payload)).await?;
    Ok(Json(detalle))
}

async fn update_mesa_estado_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateMesaEstadoPayload>,
) -> Result<Json<Mesa>, (StatusCode, String)> {
    let mesa = run_db_task(state, move |db| core_update_mesa_estado(db, id, payload)).await?;
    Ok(Json(mesa))
}

async fn finalizar_comanda_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<FinalizarComandaPayload>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task_mut(state, move |db| core_finalizar_comanda(db, id, payload)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn create_ambiente_api(
    state: State<ApiState>,
    Json(payload): Json<CreateAmbientePayload>,
) -> Result<Json<Ambiente>, (StatusCode, String)> {
    let ambiente = run_db_task(state, move |db| core_create_ambiente(db, payload)).await?;
    Ok(Json(ambiente))
}

async fn create_mesa_api(
    state: State<ApiState>,
    Json(payload): Json<CreateMesaPayload>,
) -> Result<Json<Mesa>, (StatusCode, String)> {
    let mesa = run_db_task(state, move |db| core_create_mesa(db, payload)).await?;
    Ok(Json(mesa))
}

async fn update_mesa_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateMesaPayload>,
) -> Result<Json<Mesa>, (StatusCode, String)> {
    let mesa = run_db_task(state, move |db| core_update_mesa(db, id, payload)).await?;
    Ok(Json(mesa))
}

async fn delete_mesa_api(
    state: State<ApiState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, String)> {
    run_db_task(state, move |db| core_delete_mesa(db, id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --- Cash / Caja handlers ---

async fn get_sesion_caja_activa_api(
    state: State<ApiState>,
) -> Result<Json<Option<CajaSesion>>, (StatusCode, String)> {
    let sesion = run_db_task(state, |db| core_get_sesion_activa(db)).await?;
    Ok(Json(sesion))
}

async fn abrir_caja_api(
    state: State<ApiState>,
    Json(payload): Json<AbrirCajaPayload>,
) -> Result<Json<CajaSesion>, (StatusCode, String)> {
    let sesion = run_db_task_mut(state, move |db| core_abrir_caja(db, payload)).await?;
    Ok(Json(sesion))
}

async fn cerrar_caja_api(
    state: State<ApiState>,
    Json(payload): Json<CerrarCajaPayload>,
) -> Result<Json<CajaSesion>, (StatusCode, String)> {
    let sesion = run_db_task_mut(state, move |db| core_cerrar_caja(db, payload)).await?;
    Ok(Json(sesion))
}

async fn registrar_movimiento_caja_api(
    state: State<ApiState>,
    Json(payload): Json<CrearMovimientoPayload>,
) -> Result<Json<CajaMovimiento>, (StatusCode, String)> {
    let mov = run_db_task(state, move |db| core_registrar_movimiento(db, payload)).await?;
    Ok(Json(mov))
}

async fn get_movimientos_caja_api(
    state: State<ApiState>,
    Path(sesion_id): Path<i64>,
) -> Result<Json<Vec<CajaMovimiento>>, (StatusCode, String)> {
    let movs = run_db_task(state, move |db| core_get_movimientos(db, sesion_id)).await?;
    Ok(Json(movs))
}

async fn get_historial_cajas_api(
    state: State<ApiState>,
) -> Result<Json<Vec<CajaSesion>>, (StatusCode, String)> {
    let sesiones = run_db_task(state, |db| core_get_sesiones(db, Some(30))).await?;
    Ok(Json(sesiones))
}

async fn get_resumen_caja_api(
    state: State<ApiState>,
    Path(sesion_id): Path<i64>,
) -> Result<Json<ResumenCaja>, (StatusCode, String)> {
    let resumen = run_db_task(state, move |db| core_get_resumen_sesion(db, sesion_id)).await?;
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
    Query(filtro): Query<FiltroSesionesCaja>,
) -> Result<Json<Vec<CajaSesion>>, (StatusCode, String)> {
    let sesiones = run_db_task(state, move |db| {
        core_get_sesiones_filtradas(
            db,
            filtro.fecha_inicio.as_deref(),
            filtro.fecha_fin.as_deref(),
        )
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
    let cajas = run_db_task(state, |db| core_get_cajas(db)).await?;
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
