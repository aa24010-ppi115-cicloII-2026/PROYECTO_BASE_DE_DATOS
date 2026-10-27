pub mod auth;
pub mod cotizaciones;
pub mod couchdb;
pub mod inventario;
pub mod movimientos;
pub mod productos;

use auth::{Auth, Rol, Usuario};
use axum::{
    Extension, Json, Router,
    extract::{
        DefaultBodyLimit, Path, Query, Request, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::json;

use couchdb::CouchDb;
use inventario::Inventario;
use movimientos::{NuevoMovimiento, operacion_normalizada};
use productos::{NuevoProducto, codigo_normalizado, normalizar_busqueda};

#[derive(Clone)]
pub struct AppState {
    pub db: CouchDb,
    pub inventario: Inventario,
    pub auth: Auth,
}
impl AppState {
    pub fn new(db: CouchDb, auth: Auth, inventario: Inventario) -> Self {
        Self {
            db,
            auth,
            inventario,
        }
    }
}

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: &'static str,
}

impl ApiError {
    pub fn movimiento_incierto() -> Self {
        Self {
            status: StatusCode::SERVICE_UNAVAILABLE,
            code: "movimiento_pendiente",
            message: "El movimiento quedó pendiente de confirmación. Reintenta con el mismo operacion_id y contenido; no generes otra operación. El inventario se reconciliará antes de aceptar nuevas operaciones.",
        }
    }
    pub fn validation(message: &'static str) -> Self {
        Self {
            status: StatusCode::UNPROCESSABLE_ENTITY,
            code: "datos_invalidos",
            message,
        }
    }
    pub fn conflict(code: &'static str, message: &'static str) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            code,
            message,
        }
    }
    pub fn unavailable(message: &'static str) -> Self {
        Self {
            status: StatusCode::SERVICE_UNAVAILABLE,
            code: "base_no_disponible",
            message,
        }
    }
    pub fn database() -> Self {
        Self::unavailable(
            "No se pudo completar la consulta en CouchDB. Comprueba su disponibilidad, permisos e índices.",
        )
    }
    pub fn uncertain() -> Self {
        Self {
            status: StatusCode::SERVICE_UNAVAILABLE,
            code: "resultado_incierto",
            message: "No se pudo confirmar la creación. Consulta el mismo código antes de reintentar; no uses otro código.",
        }
    }
    pub fn not_found() -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "no_encontrado",
            message: "El recurso solicitado no existe.",
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut response = (
            self.status,
            Json(json!({"error":{"codigo":self.code,"mensaje":self.message}})),
        )
            .into_response();
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("no-store"),
        );
        if self.status == StatusCode::UNAUTHORIZED {
            response.headers_mut().insert(
                header::WWW_AUTHENTICATE,
                header::HeaderValue::from_static("Bearer"),
            );
        }
        response
    }
}

fn bearer(headers: &HeaderMap) -> Result<String, ApiError> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .ok_or_else(auth::no_autorizado)
}
async fn authenticate(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let token = match bearer(request.headers()) {
        Ok(t) => t,
        Err(e) => return e.into_response(),
    };
    let user = match state.auth.autenticar(token).await {
        Ok(u) => u,
        Err(e) => return e.into_response(),
    };
    let path = request.uri().path();
    let method = request.method();
    let personal = path.starts_with("/api/auth/");
    let allowed = if path.starts_with("/api/usuarios") {
        user.rol == Rol::Administrador
    } else if matches!(*method, Method::GET | Method::HEAD) || personal {
        true
    } else {
        user.rol == Rol::Administrador
            || (user.rol == Rol::Vendedor
                && *method == Method::POST
                && matches!(path, "/api/movimientos" | "/api/cotizaciones"))
    };
    if !allowed {
        return auth::prohibido().into_response();
    }
    request.extensions_mut().insert(user);
    next.run(request).await
}
async fn no_cache(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

pub fn app(state: AppState) -> Router {
    let products = Router::new()
        .route("/api/productos", get(list_products).post(create_product))
        .route(
            "/api/productos/{codigo}",
            get(get_product).put(edit_product),
        )
        .route("/api/productos/{codigo}/existencias", get(get_stock))
        .route("/api/productos/{codigo}/movimientos", get(list_movements))
        .route("/api/movimientos", post(create_movement))
        .route("/api/movimientos/{operacion_id}", get(get_movement))
        .route("/api/cotizaciones", get(list_quotes).post(create_quote))
        .route("/api/cotizaciones/{operacion_id}", get(get_quote))
        .route("/api/auth/me", get(me))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/password", post(change_password))
        .route("/api/usuarios", get(list_users).post(create_user))
        .route("/api/usuarios/{usuario}", axum::routing::put(edit_user))
        .route_layer(middleware::from_fn_with_state(state.clone(), authenticate));
    Router::new()
        .route("/", get(|| async { Json(json!({"servicio":"Ferretería El Progreso", "version":"0.4.0", "salud":"/health", "productos":"/api/productos", "movimientos":"/api/movimientos", "cotizaciones":"/api/cotizaciones"})) }))
        .route("/health", get(health))
        .route("/api/auth/login",post(login))
        .merge(products)
        .fallback(|| async { ApiError::not_found() })
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn(no_cache))
        .with_state(state)
}

fn json_error(error: JsonRejection) -> ApiError {
    ApiError {
        status: error.status(),
        code: "json_invalido",
        message: "Revisa los campos obligatorios, tipos y Content-Type application/json; no envíes campos adicionales.",
    }
}
async fn login(
    State(s): State<AppState>,
    body: Result<Json<auth::Login>, JsonRejection>,
) -> Result<Json<auth::Sesion>, ApiError> {
    Ok(Json(s.auth.login(body.map_err(json_error)?.0).await?))
}
async fn me(Extension(user): Extension<Usuario>) -> Json<Usuario> {
    Json(user)
}
async fn logout(State(s): State<AppState>, h: HeaderMap) -> Result<StatusCode, ApiError> {
    s.auth.logout(bearer(&h)?).await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn change_password(
    State(s): State<AppState>,
    h: HeaderMap,
    body: Result<Json<auth::CambiarPassword>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    s.auth
        .password(bearer(&h)?, body.map_err(json_error)?.0)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
async fn list_users(
    State(s): State<AppState>,
    h: HeaderMap,
) -> Result<Json<Vec<Usuario>>, ApiError> {
    Ok(Json(s.auth.listar(bearer(&h)?).await?))
}
async fn create_user(
    State(s): State<AppState>,
    h: HeaderMap,
    body: Result<Json<auth::NuevoUsuario>, JsonRejection>,
) -> Result<(StatusCode, Json<Usuario>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(
            s.auth
                .crear(bearer(&h)?, body.map_err(json_error)?.0)
                .await?,
        ),
    ))
}
async fn edit_user(
    State(s): State<AppState>,
    h: HeaderMap,
    Path(user): Path<String>,
    body: Result<Json<auth::EditarUsuario>, JsonRejection>,
) -> Result<Json<Usuario>, ApiError> {
    Ok(Json(
        s.auth
            .editar(bearer(&h)?, user, body.map_err(json_error)?.0)
            .await?,
    ))
}
async fn edit_product(
    State(s): State<AppState>,
    Extension(user): Extension<Usuario>,
    Path(code): Path<String>,
    body: Result<Json<productos::EditarProducto>, JsonRejection>,
) -> Result<Json<productos::Producto>, ApiError> {
    Ok(Json(
        s.inventario
            .editar_producto(
                &s.db,
                &codigo_normalizado(&code)?,
                body.map_err(json_error)?.0,
                &user.actor(),
            )
            .await?,
    ))
}

async fn health(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    state.db.ready().await?;
    state.inventario.recuperar(&state.db).await?;
    Ok(Json(json!({"status":"ok", "couchdb":"ok"})))
}

async fn create_quote(
    State(state): State<AppState>,
    Extension(user): Extension<Usuario>,
    payload: Result<Json<cotizaciones::NuevaCotizacion>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(input) = payload.map_err(|error| ApiError {
        status: error.status(), code: "json_invalido",
        message: "Envía operacion_id, vigencia_dias opcional y lineas con codigo_producto y cantidad_milesimas; no envíes precios, totales ni actor.",
    })?;
    let (quote, created) = state
        .inventario
        .cotizar(&state.db, input, &user.actor())
        .await?;
    let location = format!(
        "/api/cotizaciones/{}",
        quote.id.trim_start_matches("cotizacion:")
    );
    Ok((
        if created {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        },
        [(header::LOCATION, location)],
        Json(quote),
    )
        .into_response())
}

async fn get_quote(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<cotizaciones::Cotizacion>, ApiError> {
    let id = format!("cotizacion:{}", operacion_normalizada(&id)?);
    Ok(Json(
        state
            .db
            .cotizacion(&id)
            .await?
            .ok_or_else(ApiError::not_found)?,
    ))
}

async fn list_quotes(
    State(state): State<AppState>,
    query: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<couchdb::ListaCotizaciones>, ApiError> {
    let Query(query) =
        query.map_err(|_| ApiError::validation("Parámetros inválidos: usa limite y bookmark."))?;
    let limit = query.limite.unwrap_or(25);
    if !(1..=100).contains(&limit)
        || query
            .bookmark
            .as_ref()
            .is_some_and(|s| s.is_empty() || s.len() > 4096)
    {
        return Err(ApiError::validation(
            "El límite debe estar entre 1 y 100; revisa la longitud del bookmark.",
        ));
    }
    Ok(Json(
        state
            .db
            .cotizaciones(limit, query.bookmark.as_deref())
            .await?,
    ))
}

async fn create_movement(
    State(state): State<AppState>,
    Extension(user): Extension<Usuario>,
    payload: Result<Json<NuevoMovimiento>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(input) = payload.map_err(|error| ApiError {
        status: error.status(), code: "json_invalido",
        message: "Revisa el JSON del movimiento: ID de operación, código, clase, unidad, cantidad entera, motivo y observación. No envíes actor ni campos calculados.",
    })?;
    if user.rol == Rol::Vendedor
        && !(input.clase == movimientos::Clase::Salida
            && input.motivo == movimientos::Motivo::Venta)
    {
        return Err(auth::prohibido());
    }
    let mut prepared = input.preparar()?;
    prepared.actor_id = user.actor();
    let (movement, created) = state.inventario.registrar(&state.db, prepared).await?;
    let location = format!(
        "/api/movimientos/{}",
        movement.id.trim_start_matches("movimiento:")
    );
    Ok((
        if created {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        },
        [(header::LOCATION, location)],
        Json(movement),
    )
        .into_response())
}

async fn get_movement(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<movimientos::Movimiento>, ApiError> {
    let id = format!("movimiento:{}", operacion_normalizada(&id)?);
    Ok(Json(state.inventario.movimiento(&state.db, &id).await?))
}

async fn get_stock(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<movimientos::Existencias>, ApiError> {
    Ok(Json(
        state
            .inventario
            .existencias(&state.db, &codigo_normalizado(&code)?)
            .await?,
    ))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryQuery {
    limite: Option<u32>,
    bookmark: Option<String>,
}

async fn list_movements(
    State(state): State<AppState>,
    Path(code): Path<String>,
    query: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<couchdb::ListaMovimientos>, ApiError> {
    let Query(query) =
        query.map_err(|_| ApiError::validation("Parámetros inválidos: usa limite y bookmark."))?;
    let limit = query.limite.unwrap_or(25);
    if !(1..=100).contains(&limit)
        || query
            .bookmark
            .as_ref()
            .is_some_and(|s| s.is_empty() || s.len() > 4096)
    {
        return Err(ApiError::validation(
            "El límite debe estar entre 1 y 100; revisa la longitud del bookmark.",
        ));
    }
    Ok(Json(
        state
            .inventario
            .movimientos(
                &state.db,
                &codigo_normalizado(&code)?,
                limit,
                query.bookmark.as_deref(),
            )
            .await?,
    ))
}

async fn create_product(
    State(state): State<AppState>,
    Extension(user): Extension<Usuario>,
    payload: Result<Json<NuevoProducto>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(input) = payload.map_err(|error| ApiError { status: error.status(), code: "json_invalido", message: "Revisa el JSON: campos obligatorios, unidades, enteros y Content-Type application/json. No envíes campos adicionales." })?;
    let mut product = input.preparar()?;
    product.creado_por = Some(user.actor());
    product.actualizado_por = Some(user.actor());
    let product = state.db.create(product).await?;
    Ok((
        StatusCode::CREATED,
        [(
            header::LOCATION,
            format!("/api/productos/{}", product.codigo),
        )],
        Json(product),
    )
        .into_response())
}

async fn get_product(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<productos::Producto>, ApiError> {
    Ok(Json(state.db.get(&codigo_normalizado(&code)?).await?))
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct ProductQuery {
    buscar: Option<String>,
    activo: Option<bool>,
    limite: Option<u32>,
    bookmark: Option<String>,
}

async fn list_products(
    State(state): State<AppState>,
    query: Result<Query<ProductQuery>, QueryRejection>,
) -> Result<Json<couchdb::ListaProductos>, ApiError> {
    let Query(query) = query.map_err(|_| {
        ApiError::validation("Parámetros inválidos: usa buscar, activo, limite y bookmark.")
    })?;
    let limit = query.limite.unwrap_or(25);
    if !(1..=100).contains(&limit)
        || query.buscar.as_ref().is_some_and(|s| s.len() > 1280)
        || query
            .bookmark
            .as_ref()
            .is_some_and(|s| s.is_empty() || s.len() > 4096)
    {
        return Err(ApiError::validation(
            "El límite debe estar entre 1 y 100; revisa la longitud de búsqueda y bookmark.",
        ));
    }
    let search = normalizar_busqueda(query.buscar.as_deref().unwrap_or(""));
    if search.chars().count() > 320 || search.chars().any(char::is_control) {
        return Err(ApiError::validation(
            "La búsqueda es demasiado larga o contiene caracteres inválidos.",
        ));
    }
    Ok(Json(
        state
            .db
            .list(
                &search,
                query.activo.unwrap_or(true),
                limit,
                query.bookmark.as_deref(),
            )
            .await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use tower::ServiceExt;

    async fn state() -> (AppState, String) {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let db = CouchDb::new(
            "http://127.0.0.1:1",
            "ferreteria".into(),
            "api".into(),
            "secret".into(),
        )
        .unwrap();
        let dir = std::env::temp_dir().join(format!(
            "ferreteria-http-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let inventory = Inventario::abrir(&dir, &db).unwrap();
        let auth = Auth::abrir(&dir, Some(("admin", "password-admin-pruebas"))).unwrap();
        let token = auth
            .login(auth::Login {
                usuario: "admin".into(),
                password: "password-admin-pruebas".into(),
            })
            .await
            .unwrap()
            .token;
        (AppState::new(db, auth, inventory), token)
    }

    #[tokio::test]
    async fn protege_lecturas_y_escrituras() {
        let (state, _) = state().await;
        for (method, token, expected) in [
            ("GET", None, StatusCode::UNAUTHORIZED),
            (
                "POST",
                Some("incorrecto".to_owned()),
                StatusCode::UNAUTHORIZED,
            ),
            ("POST", Some("B".repeat(64)), StatusCode::UNAUTHORIZED),
        ] {
            let mut request = Request::builder().method(method).uri("/api/productos");
            if let Some(token) = token {
                request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
            }
            let response = app(state.clone())
                .oneshot(request.body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
    }

    #[tokio::test]
    async fn rechaza_datos_antes_de_tocar_la_base() {
        let (state, token) = state().await;
        for (uri, body, expected) in [
            (
                "/api/productos",
                Some(
                    r#"{"codigo":"A","descripcion":"Material","unidad":"bolsa","precio_centavos":-1,"stock_minimo_milesimas":0}"#,
                ),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            ("/api/productos", Some("{invalido"), StatusCode::BAD_REQUEST),
            (
                "/api/productos?limite=0",
                None,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "/api/productos?limite=101",
                None,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (
                "/api/productos?otro=1",
                None,
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
        ] {
            let request = Request::builder()
                .method(if body.is_some() { "POST" } else { "GET" })
                .uri(uri)
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.unwrap_or("")))
                .unwrap();
            assert_eq!(
                app(state.clone()).oneshot(request).await.unwrap().status(),
                expected
            );
        }
    }

    #[tokio::test]
    async fn limita_el_tamano_de_peticion() {
        let (state, token) = state().await;
        let request = Request::builder()
            .method("POST")
            .uri("/api/productos")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(" ".repeat(17 * 1024)))
            .unwrap();
        assert_eq!(
            app(state.clone()).oneshot(request).await.unwrap().status(),
            StatusCode::PAYLOAD_TOO_LARGE
        );
    }
}
