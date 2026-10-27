//! CouchDB simulado para provocar fallos que son difíciles de reproducir con
//! una base real. Solo abre un puerto efímero de localhost y directorios temporales.
use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Path, State},
    http::{Request, StatusCode},
    routing::{get, post},
};
use ferreteria_api::{
    AppState, app,
    auth::{Auth, Login, NuevoUsuario, Rol},
    couchdb::CouchDb,
    inventario::Inventario,
    movimientos::{Movimiento, NuevoMovimiento},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
};
use tokio::{net::TcpListener, sync::Notify, task::JoinHandle};
use tower::ServiceExt;

#[derive(Default)]
struct Fake {
    docs: Mutex<BTreeMap<String, Value>>,
    // 1: persiste y pierde respuesta; 2: falla antes de persistir;
    // 3: persiste y deja la respuesta en vuelo hasta cancelar la prueba.
    failure: AtomicUsize,
    writes: AtomicUsize,
    queries: AtomicUsize,
    committed: Notify,
}

async fn get_doc(
    State(fake): State<Arc<Fake>>,
    Path(id): Path<String>,
) -> (StatusCode, Json<Value>) {
    match fake.docs.lock().unwrap().get(&id).cloned() {
        Some(doc) => (StatusCode::OK, Json(doc)),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({"error":"not_found", "reason":"missing"})),
        ),
    }
}

async fn put_doc(
    State(fake): State<Arc<Fake>>,
    Path(id): Path<String>,
    Json(mut doc): Json<Value>,
) -> (StatusCode, Json<Value>) {
    let failure = fake.failure.load(Ordering::SeqCst);
    if failure == 2 {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"injected"})),
        );
    }
    {
        let mut docs = fake.docs.lock().unwrap();
        let revision = if let Some(old) = docs.get(&id) {
            if doc.get("_rev").is_none() || doc["_rev"] != old["_rev"] {
                return (StatusCode::CONFLICT, Json(json!({"error":"conflict"})));
            }
            format!(
                "{}-test",
                old["_rev"]
                    .as_str()
                    .unwrap()
                    .split('-')
                    .next()
                    .unwrap()
                    .parse::<u64>()
                    .unwrap()
                    + 1
            )
        } else {
            "1-test".to_owned()
        };
        doc["_rev"] = json!(revision);
        docs.insert(id.clone(), doc);
        fake.writes.fetch_add(1, Ordering::SeqCst);
    }
    if failure == 3 {
        fake.committed.notify_one();
        std::future::pending::<()>().await;
    }
    if failure == 1 {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"response_lost"})),
        );
    }
    let revision = fake.docs.lock().unwrap()[&id]["_rev"].clone();
    (
        StatusCode::CREATED,
        Json(json!({"ok":true,"id":id,"rev":revision})),
    )
}

async fn find_docs(State(fake): State<Arc<Fake>>, Json(query): Json<Value>) -> Json<Value> {
    fake.queries.fetch_add(1, Ordering::SeqCst);
    assert_eq!(query["update"], true);
    assert_eq!(query["conflicts"], true);
    assert_eq!(query["allow_fallback"], false);
    let docs = fake.docs.lock().unwrap();
    let mut found: Vec<_> = docs
        .values()
        .filter(|d| {
            d["tipo"] == query["selector"]["tipo"]
                && d["producto_id"] == query["selector"]["producto_id"]
        })
        .cloned()
        .collect();
    found.sort_by_key(|d| {
        (
            d["creado_en"].as_str().unwrap().to_owned(),
            d["_id"].as_str().unwrap().to_owned(),
        )
    });
    let offset = query["bookmark"]
        .as_str()
        .unwrap_or("0")
        .parse::<usize>()
        .unwrap();
    let limit = query["limit"].as_u64().unwrap() as usize;
    let page: Vec<_> = found.into_iter().skip(offset).take(limit).collect();
    Json(json!({"bookmark":(offset + page.len()).to_string(), "docs":page}))
}

struct Fixture {
    fake: Arc<Fake>,
    db: CouchDb,
    dir: PathBuf,
    server: JoinHandle<()>,
    auth: Auth,
    admin: String,
    lectura: String,
    vendedor: String,
}
impl Fixture {
    async fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "ferreteria-inventory-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = Arc::new(Fake::default());
        fake.docs.lock().unwrap().insert("producto:CEM-001".into(), json!({
            "_id":"producto:CEM-001", "_rev":"1-product", "tipo":"producto", "schema_version":1,
            "codigo":"CEM-001", "descripcion":"Cemento", "descripcion_busqueda":"cemento", "unidad":"bolsa",
            "moneda":"USD", "precio_centavos":925, "stock_minimo_milesimas":1000, "activo":true,
            "creado_en":"2026-10-25T12:00:00.000Z", "actualizado_en":"2026-10-25T12:00:00.000Z"
        }));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let routes = Router::new()
            .route("/db", get(|| async { Json(json!({"db_name":"db"})) }))
            .route("/db/_find", post(find_docs))
            .route("/db/{id}", get(get_doc).put(put_doc))
            .with_state(fake.clone());
        let server = tokio::spawn(async move {
            axum::serve(listener, routes).await.unwrap();
        });
        let db = CouchDb::new(&url, "db".into(), "api".into(), "secret".into()).unwrap();
        let auth = Auth::abrir(&dir, Some(("admin", "password-admin-pruebas"))).unwrap();
        let admin = auth
            .login(Login {
                usuario: "admin".into(),
                password: "password-admin-pruebas".into(),
            })
            .await
            .unwrap()
            .token;
        auth.crear(
            admin.clone(),
            NuevoUsuario {
                usuario: "lector".into(),
                password: "password-lector-pruebas".into(),
                rol: Rol::Lectura,
            },
        )
        .await
        .unwrap();
        auth.crear(
            admin.clone(),
            NuevoUsuario {
                usuario: "vendedor".into(),
                password: "password-vendedor-pruebas".into(),
                rol: Rol::Vendedor,
            },
        )
        .await
        .unwrap();
        let vendedor = auth
            .login(Login {
                usuario: "vendedor".into(),
                password: "password-vendedor-pruebas".into(),
            })
            .await
            .unwrap()
            .token;
        let lectura = auth
            .login(Login {
                usuario: "lector".into(),
                password: "password-lector-pruebas".into(),
            })
            .await
            .unwrap()
            .token;
        Self {
            auth,
            admin,
            lectura,
            vendedor,
            fake,
            db,
            dir,
            server,
        }
    }
    fn inventory(&self) -> Inventario {
        Inventario::abrir(&self.dir, &self.db).unwrap()
    }
    fn router(&self, inventory: Inventario) -> Router {
        let admin = self.admin.clone();
        let lectura = self.lectura.clone();
        let vendedor = self.vendedor.clone();
        // Adaptador exclusivo de pruebas: abrevia sesiones reales como A/B en los casos existentes.
        app(AppState::new(self.db.clone(), self.auth.clone(), inventory)).layer(
            axum::middleware::from_fn(
                move |mut req: axum::extract::Request, next: axum::middleware::Next| {
                    let admin = admin.clone();
                    let lectura = lectura.clone();
                    let vendedor = vendedor.clone();
                    async move {
                        let h = req
                            .headers()
                            .get("Authorization")
                            .and_then(|h| h.to_str().ok());
                        let token = if h == Some(&format!("Bearer {}", "A".repeat(64))) {
                            Some(admin)
                        } else if h == Some(&format!("Bearer {}", "B".repeat(64))) {
                            Some(lectura)
                        } else if h == Some(&format!("Bearer {}", "C".repeat(64))) {
                            Some(vendedor)
                        } else {
                            None
                        };
                        if let Some(token) = token {
                            req.headers_mut().insert(
                                "Authorization",
                                format!("Bearer {token}").parse().unwrap(),
                            );
                        }
                        next.run(req).await
                    }
                },
            ),
        )
    }
    fn pending(&self) -> bool {
        self.dir.join("pendiente.json").exists()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.server.abort();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn payload(id: u64, class: &str, quantity: i64) -> Value {
    json!({"operacion_id":format!("00000000-0000-4000-8000-{id:012x}"), "codigo_producto":"CEM-001", "clase":class,
        "unidad":"bolsa", "cantidad_milesimas":quantity, "motivo":if class == "entrada" { "reposicion" } else { "venta" }})
}
fn movement(id: u64, class: &str, quantity: i64) -> Movimiento {
    serde_json::from_value::<NuevoMovimiento>(payload(id, class, quantity))
        .unwrap()
        .preparar()
        .unwrap()
}
async fn call(
    router: &Router,
    uri: &str,
    token: Option<char>,
    payload: Option<Value>,
) -> (StatusCode, Value) {
    call_method(
        router,
        if payload.is_some() { "POST" } else { "GET" },
        uri,
        token,
        payload,
    )
    .await
}
async fn call_method(
    router: &Router,
    method: &str,
    uri: &str,
    token: Option<char>,
    payload: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().uri(uri).method(method);
    if let Some(token) = token {
        req = req.header(
            "Authorization",
            format!("Bearer {}", token.to_string().repeat(64)),
        );
    }
    req = req.header("Content-Type", "application/json");
    let response = router
        .clone()
        .oneshot(
            req.body(Body::from(
                payload.map(|p| p.to_string()).unwrap_or_default(),
            ))
            .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 100_000).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn dos_salidas_simultaneas_no_venden_mas_del_saldo() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    inventory
        .registrar(&f.db, movement(1, "entrada", 5000))
        .await
        .unwrap();
    let router = f.router(inventory.clone());
    let (a, b) = tokio::join!(
        call(
            &router,
            "/api/movimientos",
            Some('A'),
            Some(payload(2, "salida", 4000))
        ),
        call(
            &router,
            "/api/movimientos",
            Some('A'),
            Some(payload(3, "salida", 4000))
        )
    );
    let mut codes = [a.0.as_u16(), b.0.as_u16()];
    codes.sort();
    assert_eq!(codes, [201, 409]);
    assert_eq!(
        if a.0 == StatusCode::CONFLICT {
            a.1
        } else {
            b.1
        }["error"]["codigo"],
        "stock_insuficiente"
    );
    let stock = inventory.existencias(&f.db, "CEM-001").await.unwrap();
    assert_eq!(stock.saldo_milesimas, 1000);
    assert!(stock.alerta_stock_minimo);
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn diez_reintentos_concurrentes_tienen_un_solo_efecto_y_conservan_fecha() {
    let f = Fixture::new().await;
    let router = f.router(f.inventory());
    let mut tasks = Vec::new();
    for _ in 0..10 {
        let router = router.clone();
        tasks.push(tokio::spawn(async move {
            call(
                &router,
                "/api/movimientos",
                Some('A'),
                Some(payload(1, "entrada", 5000)),
            )
            .await
        }));
    }
    let mut originals = Vec::new();
    let mut created = 0;
    for task in tasks {
        let (status, body) = task.await.unwrap();
        assert!(status == StatusCode::OK || status == StatusCode::CREATED);
        created += usize::from(status == StatusCode::CREATED);
        originals.push(body);
    }
    assert_eq!(created, 1);
    assert!(originals.iter().all(|doc| doc == &originals[0]));
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
    let (status, error) = call(
        &router,
        "/api/movimientos",
        Some('A'),
        Some(payload(1, "entrada", 6000)),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(error["error"]["codigo"], "operacion_reutilizada");
}

#[tokio::test]
async fn recupera_despues_de_persistir_y_perder_la_respuesta_al_reiniciar() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    f.fake.failure.store(1, Ordering::SeqCst);
    assert!(
        inventory
            .registrar(&f.db, movement(1, "entrada", 5000))
            .await
            .is_err()
    );
    assert!(f.pending());
    drop(inventory);
    f.fake.failure.store(0, Ordering::SeqCst);
    let inventory = f.inventory();
    inventory.recuperar(&f.db).await.unwrap();
    assert!(!f.pending());
    let (_, created) = inventory
        .registrar(&f.db, movement(1, "entrada", 5000))
        .await
        .unwrap();
    assert!(!created);
    assert_eq!(
        inventory
            .existencias(&f.db, "CEM-001")
            .await
            .unwrap()
            .saldo_milesimas,
        5000
    );
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn pendiente_sin_persistir_bloquea_otras_operaciones_y_se_reanuda_en_orden() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    inventory
        .registrar(&f.db, movement(1, "entrada", 5000))
        .await
        .unwrap();
    f.fake.failure.store(2, Ordering::SeqCst);
    assert!(
        inventory
            .registrar(&f.db, movement(2, "salida", 4000))
            .await
            .is_err()
    );
    assert!(
        inventory
            .registrar(&f.db, movement(3, "salida", 4000))
            .await
            .is_err()
    );
    assert!(inventory.existencias(&f.db, "CEM-001").await.is_err());
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
    assert!(f.pending());
    drop(inventory);
    f.fake.failure.store(0, Ordering::SeqCst);
    let inventory = f.inventory();
    inventory.recuperar(&f.db).await.unwrap();
    assert!(
        inventory
            .registrar(&f.db, movement(3, "salida", 4000))
            .await
            .is_err()
    );
    assert_eq!(
        inventory
            .existencias(&f.db, "CEM-001")
            .await
            .unwrap()
            .saldo_milesimas,
        1000
    );
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn cancelar_peticion_no_pierde_el_movimiento_pendiente() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    f.fake.failure.store(3, Ordering::SeqCst);
    let copy = inventory.clone();
    let db = f.db.clone();
    let task = tokio::spawn(async move { copy.registrar(&db, movement(1, "entrada", 5000)).await });
    f.fake.committed.notified().await;
    task.abort();
    let _ = task.await;
    assert!(f.pending());
    drop(inventory);
    f.fake.failure.store(0, Ordering::SeqCst);
    let inventory = f.inventory();
    inventory.recuperar(&f.db).await.unwrap();
    assert_eq!(
        inventory
            .existencias(&f.db, "CEM-001")
            .await
            .unwrap()
            .saldo_milesimas,
        5000
    );
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn calcula_todas_las_paginas_y_detecta_conflictos_e_historial_invalido() {
    let f = Fixture::new().await;
    for id in 1..=205 {
        let m = movement(id, "entrada", 1000);
        f.fake
            .docs
            .lock()
            .unwrap()
            .insert(m.id.clone(), serde_json::to_value(m).unwrap());
    }
    let inventory = f.inventory();
    let stock = inventory.existencias(&f.db, "CEM-001").await.unwrap();
    assert_eq!(stock.saldo_milesimas, 205000);
    assert_eq!(stock.cantidad_movimientos, 205);
    assert_eq!(f.fake.queries.load(Ordering::SeqCst), 4);
    let id = movement(205, "entrada", 1000).id;
    f.fake.docs.lock().unwrap().get_mut(&id).unwrap()["_conflicts"] = json!(["2-conflict"]);
    assert!(
        inventory
            .registrar(&f.db, movement(206, "salida", 1000))
            .await
            .is_err()
    );
    f.fake.docs.lock().unwrap().get_mut(&id).unwrap()["_conflicts"] = json!([]);
    f.fake.docs.lock().unwrap().get_mut(&id).unwrap()["unidad"] = json!("metro");
    assert!(inventory.existencias(&f.db, "CEM-001").await.is_err());
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn permisos_validaciones_inactivos_y_lecturas_http() {
    let f = Fixture::new().await;
    let router = f.router(f.inventory());
    assert_eq!(
        call(&router, "/api/productos/CEM-001/existencias", None, None)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(
            &router,
            "/api/movimientos",
            Some('B'),
            Some(payload(1, "entrada", 5000))
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for change in [
        json!({"cantidad_milesimas":0}),
        json!({"cantidad_milesimas":-1}),
        json!({"cantidad_milesimas":1000000001_i64}),
        json!({"cantidad_milesimas":1250}),
        json!({"unidad":"metro"}),
        json!({"motivo":"venta"}),
        json!({"motivo":"correccion"}),
        json!({"observacion":"a\nb"}),
        json!({"operacion_id":"../x"}),
        json!({"actor_id":"usuario:otro"}),
        json!({"_rev":"1-forzada"}),
        json!({"cantidad_milesimas":1.5}),
    ] {
        let mut p = payload(1, "entrada", 5000);
        p.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        let (status, _) = call(&router, "/api/movimientos", Some('A'), Some(p)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{change}");
    }
    let mut initial = payload(1, "entrada", 5000);
    initial["motivo"] = json!("inventario_inicial");
    assert_eq!(
        call(
            &router,
            "/api/movimientos",
            Some('A'),
            Some(initial.clone())
        )
        .await
        .0,
        StatusCode::CREATED
    );
    let mut second = initial.clone();
    second["operacion_id"] = payload(2, "entrada", 5000)["operacion_id"].clone();
    assert_eq!(
        call(&router, "/api/movimientos", Some('A'), Some(second))
            .await
            .0,
        StatusCode::CONFLICT
    );
    f.fake
        .docs
        .lock()
        .unwrap()
        .get_mut("producto:CEM-001")
        .unwrap()["activo"] = json!(false);
    assert_eq!(
        call(&router, "/api/movimientos", Some('A'), Some(initial))
            .await
            .0,
        StatusCode::OK
    );
    assert_eq!(
        call(
            &router,
            "/api/movimientos",
            Some('A'),
            Some(payload(2, "salida", 1000))
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let mut returned = payload(2, "entrada", 1000);
    returned["motivo"] = json!("devolucion");
    assert_eq!(
        call(&router, "/api/movimientos", Some('A'), Some(returned))
            .await
            .0,
        StatusCode::CREATED
    );
    let (status, stock) = call(
        &router,
        "/api/productos/CEM-001/existencias",
        Some('B'),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stock["saldo_milesimas"], 6000);
    let (status, page) = call(
        &router,
        "/api/productos/CEM-001/movimientos?limite=1",
        Some('B'),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["movimientos"].as_array().unwrap().len(), 1);
    let uri = format!(
        "/api/movimientos/{}",
        payload(1, "entrada", 5000)["operacion_id"]
            .as_str()
            .unwrap()
    );
    assert_eq!(call(&router, &uri, Some('B'), None).await.0, StatusCode::OK);
    assert_eq!(
        call(
            &router,
            "/api/productos/CEM-001/movimientos?limite=0",
            Some('B'),
            None
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}

#[tokio::test]
async fn rechaza_segundo_escritor_destino_distinto_y_diario_corrupto() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    assert!(Inventario::abrir(&f.dir, &f.db).is_err());
    drop(inventory);
    let other = CouchDb::new(
        "http://127.0.0.1:1",
        "otra".into(),
        "api".into(),
        "secret".into(),
    )
    .unwrap();
    assert!(Inventario::abrir(&f.dir, &other).is_err());
    std::fs::write(f.dir.join("pendiente.json"), "{incompleto").unwrap();
    assert!(Inventario::abrir(&f.dir, &f.db).is_err());
}

#[tokio::test]
async fn bloquea_recuperacion_si_el_documento_pendiente_fue_alterado() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    f.fake.failure.store(1, Ordering::SeqCst);
    assert!(
        inventory
            .registrar(&f.db, movement(1, "entrada", 5000))
            .await
            .is_err()
    );
    f.fake
        .docs
        .lock()
        .unwrap()
        .get_mut(&movement(1, "entrada", 5000).id)
        .unwrap()["cantidad_milesimas"] = json!(6000);
    drop(inventory);
    let inventory = f.inventory();
    assert!(inventory.recuperar(&f.db).await.is_err());
    assert!(
        inventory
            .registrar(&f.db, movement(2, "salida", 1000))
            .await
            .is_err()
    );
    assert!(f.pending());
}

#[tokio::test]
async fn fallo_del_diario_no_escribe_en_couchdb_y_exige_reiniciar() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    let blocked = f.dir.join("pendiente.json.tmp");
    std::fs::create_dir(&blocked).unwrap();
    assert!(
        inventory
            .registrar(&f.db, movement(1, "entrada", 5000))
            .await
            .is_err()
    );
    std::fs::remove_dir(blocked).unwrap();
    assert!(
        inventory
            .registrar(&f.db, movement(2, "entrada", 5000))
            .await
            .is_err()
    );
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 0);
    drop(inventory);
    f.inventory()
        .registrar(&f.db, movement(1, "entrada", 5000))
        .await
        .unwrap();
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn admite_fracciones_en_metros_y_correcciones_justificadas() {
    let f = Fixture::new().await;
    f.fake
        .docs
        .lock()
        .unwrap()
        .get_mut("producto:CEM-001")
        .unwrap()["unidad"] = json!("metro");
    let router = f.router(f.inventory());
    let mut entry = payload(1, "entrada", 1250);
    entry["unidad"] = json!("metro");
    assert_eq!(
        call(&router, "/api/movimientos", Some('A'), Some(entry))
            .await
            .0,
        StatusCode::CREATED
    );
    let mut correction = payload(2, "salida", 250);
    correction["unidad"] = json!("metro");
    correction["motivo"] = json!("correccion");
    correction["observacion"] = json!("Medición inicial corregida");
    assert_eq!(
        call(&router, "/api/movimientos", Some('A'), Some(correction))
            .await
            .0,
        StatusCode::CREATED
    );
    let (_, stock) = call(
        &router,
        "/api/productos/CEM-001/existencias",
        Some('B'),
        None,
    )
    .await;
    assert_eq!(stock["saldo_milesimas"], 1000);
}

fn quote_payload(id: u64) -> Value {
    json!({"operacion_id":format!("00000000-0000-4000-8000-{id:012x}"),
        "lineas":[{"codigo_producto":"CEM-001", "cantidad_milesimas":5000}]})
}

#[tokio::test]
async fn cotizacion_conserva_precio_fecha_y_no_toca_inventario() {
    let f = Fixture::new().await;
    let router = f.router(f.inventory());
    let input = quote_payload(100);
    let (status, saved) = call(&router, "/api/cotizaciones", Some('A'), Some(input.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(saved["total_centavos"], 4625);
    assert_eq!(saved["actor_id"], "usuario:admin");
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
    {
        let mut docs = f.fake.docs.lock().unwrap();
        assert!(!docs.values().any(|d| d["tipo"] == "movimiento"));
        let product = docs.get_mut("producto:CEM-001").unwrap();
        product["precio_centavos"] = json!(999);
        product["activo"] = json!(false);
    }
    let (status, retry) = call(&router, "/api/cotizaciones", Some('A'), Some(input.clone())).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(retry, saved);
    let (status, read) = call(
        &router,
        "/api/cotizaciones/00000000-0000-4000-8000-000000000064",
        Some('B'),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(read, saved);
    let mut changed = input;
    changed["vigencia_dias"] = json!(8);
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('A'), Some(changed))
            .await
            .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        call(
            &router,
            "/api/cotizaciones",
            Some('A'),
            Some(quote_payload(101))
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cotizaciones_concurrentes_y_reinicio_tras_respuesta_perdida() {
    let f = Fixture::new().await;
    let router = f.router(f.inventory());
    let mut tasks = vec![];
    for _ in 0..10 {
        let router = router.clone();
        tasks.push(tokio::spawn(async move {
            call(
                &router,
                "/api/cotizaciones",
                Some('A'),
                Some(quote_payload(200)),
            )
            .await
        }));
    }
    let mut created = 0;
    let mut responses = vec![];
    for task in tasks {
        let (status, quote) = task.await.unwrap();
        assert!(matches!(status, StatusCode::OK | StatusCode::CREATED));
        created += usize::from(status == StatusCode::CREATED);
        responses.push(quote);
    }
    assert_eq!(created, 1);
    assert!(responses.iter().all(|r| r == &responses[0]));
    f.fake.failure.store(1, Ordering::SeqCst);
    assert_eq!(
        call(
            &router,
            "/api/cotizaciones",
            Some('A'),
            Some(quote_payload(201))
        )
        .await
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    drop(router);
    f.fake.failure.store(0, Ordering::SeqCst);
    let router = f.router(f.inventory());
    let (status, saved) = call(
        &router,
        "/api/cotizaciones",
        Some('A'),
        Some(quote_payload(201)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved["total_centavos"], 4625);
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn cotizaciones_validan_peticion_y_permisos() {
    let f = Fixture::new().await;
    let router = f.router(f.inventory());
    assert_eq!(
        call(&router, "/api/cotizaciones", None, None).await.0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(
            &router,
            "/api/cotizaciones",
            Some('B'),
            Some(quote_payload(300))
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let base = quote_payload(300);
    let mut cases = vec![];
    for (field, value) in [
        ("vigencia_dias", json!(0)),
        ("vigencia_dias", json!(31)),
        ("vigencia_dias", json!(1.5)),
        ("total_centavos", json!(1)),
        ("actor_id", json!("otro")),
        ("operacion_id", json!("invalido")),
        ("lineas", json!([])),
        ("lineas", json!(vec![base["lineas"][0].clone(); 101])),
    ] {
        let mut p = base.clone();
        p[field] = value;
        cases.push(p);
    }
    for value in [
        json!(0),
        json!(-1),
        json!(1000000001_i64),
        json!(1250),
        json!(1.25),
    ] {
        let mut p = base.clone();
        p["lineas"][0]["cantidad_milesimas"] = value;
        cases.push(p);
    }
    let mut p = base.clone();
    p["lineas"][0]["precio_unitario_centavos"] = json!(1);
    cases.push(p);
    let mut p = base;
    p["lineas"]
        .as_array_mut()
        .unwrap()
        .push(json!({"codigo_producto":" cem-001 ", "cantidad_milesimas":1000}));
    cases.push(p);
    for p in cases {
        assert_eq!(
            call(&router, "/api/cotizaciones", Some('A'), Some(p.clone()))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{p}"
        );
    }
    for uri in [
        "/api/cotizaciones?limite=0",
        "/api/cotizaciones?limite=101",
        "/api/cotizaciones?otro=1",
        "/api/cotizaciones?bookmark=",
        "/api/cotizaciones/no-uuid",
    ] {
        assert_eq!(
            call(&router, uri, Some('B'), None).await.0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    let mut absent = quote_payload(301);
    absent["lineas"][0]["codigo_producto"] = json!("NO-EXISTE");
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('A'), Some(absent))
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(f.fake.writes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn cotizaciones_redondeo_limite_total_y_paginacion() {
    let f = Fixture::new().await;
    {
        let mut docs = f.fake.docs.lock().unwrap();
        let product = docs.get_mut("producto:CEM-001").unwrap();
        product["unidad"] = json!("metro");
        product["precio_centavos"] = json!(125);
    }
    let router = f.router(f.inventory());
    let mut input = quote_payload(400);
    input["lineas"][0]["cantidad_milesimas"] = json!(1250);
    let (status, saved) = call(&router, "/api/cotizaciones", Some('A'), Some(input)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(saved["total_centavos"], 156);
    {
        let mut docs = f.fake.docs.lock().unwrap();
        docs.get_mut("producto:CEM-001").unwrap()["precio_centavos"] = json!(100000000);
    }
    let mut input = quote_payload(401);
    input["lineas"][0]["cantidad_milesimas"] = json!(10000000);
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('A'), Some(input.clone()))
            .await
            .0,
        StatusCode::CREATED
    );
    input["operacion_id"] = quote_payload(402)["operacion_id"].clone();
    input["lineas"][0]["cantidad_milesimas"] = json!(10000001);
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('A'), Some(input))
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let mut bookmark = "0".to_owned();
    let mut ids = std::collections::HashSet::new();
    loop {
        let (status, page) = call(
            &router,
            &format!("/api/cotizaciones?limite=1&bookmark={bookmark}"),
            Some('B'),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let quotes = page["cotizaciones"].as_array().unwrap();
        if quotes.is_empty() {
            break;
        }
        assert!(ids.insert(quotes[0]["_id"].as_str().unwrap().to_owned()));
        bookmark = page["bookmark"].as_str().unwrap().to_owned();
    }
    assert_eq!(ids.len(), 2);
}

#[tokio::test]
async fn cotizacion_detecta_conflictos_y_totales_alterados() {
    let f = Fixture::new().await;
    let router = f.router(f.inventory());
    let (_, saved) = call(
        &router,
        "/api/cotizaciones",
        Some('A'),
        Some(quote_payload(500)),
    )
    .await;
    let id = saved["_id"].as_str().unwrap();
    let uri = format!("/api/cotizaciones/{}", id.trim_start_matches("cotizacion:"));
    {
        f.fake.docs.lock().unwrap().get_mut(id).unwrap()["_conflicts"] = json!(["2-other"]);
    }
    assert_eq!(
        call(&router, &uri, Some('B'), None).await.0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('B'), None).await.0,
        StatusCode::CONFLICT
    );
    {
        let mut docs = f.fake.docs.lock().unwrap();
        let quote = docs.get_mut(id).unwrap();
        quote.as_object_mut().unwrap().remove("_conflicts");
        quote["total_centavos"] = json!(1);
    }
    assert_eq!(
        call(&router, &uri, Some('B'), None).await.0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        call(
            &router,
            "/api/cotizaciones",
            Some('A'),
            Some(quote_payload(500))
        )
        .await
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
}

#[tokio::test]
async fn edita_y_desactiva_producto_con_revision_y_preserva_cotizacion() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    let router = f.router(inventory);
    let (status, product) = call(&router, "/api/productos/CEM-001", Some('B'), None).await;
    assert_eq!(status, StatusCode::OK);
    let quote = json!({"operacion_id":"00000000-0000-4000-8000-000000000701","lineas":[{"codigo_producto":"CEM-001","cantidad_milesimas":2000}]});
    let (status, saved) = call(&router, "/api/cotizaciones", Some('A'), Some(quote.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(saved["total_centavos"], 1850);
    let edit = json!({"revision":product["_rev"],"descripcion":"Cemento nuevo","precio_centavos":1100,"stock_minimo_milesimas":2000,"activo":false});
    let (status, updated) = call_method(
        &router,
        "PUT",
        "/api/productos/CEM-001",
        Some('A'),
        Some(edit.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["descripcion"], "Cemento nuevo");
    assert_eq!(updated["actualizado_por"], "usuario:admin");
    assert_eq!(
        call_method(
            &router,
            "PUT",
            "/api/productos/CEM-001",
            Some('A'),
            Some(edit)
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    let (status, retry) = call(&router, "/api/cotizaciones", Some('A'), Some(quote.clone())).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(retry, saved);
    let (status, products) = call(&router, "/api/productos?activo=false", Some('B'), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(products["productos"][0]["codigo"], "CEM-001");
    let mut fresh = quote;
    fresh["operacion_id"] = json!("00000000-0000-4000-8000-000000000702");
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('A'), Some(fresh))
            .await
            .0,
        StatusCode::CONFLICT
    );
    let (stock, _) = call(
        &router,
        "/api/productos/CEM-001/existencias",
        Some('B'),
        None,
    )
    .await;
    assert_eq!(stock, StatusCode::OK);
    assert_eq!(
        call(&router, "/api/usuarios", Some('C'), None).await.0,
        StatusCode::FORBIDDEN
    );
    let create = json!({"usuario":"lector2","password":"password-lector2-pruebas","rol":"lectura"});
    assert_eq!(
        call(&router, "/api/usuarios", Some('A'), Some(create))
            .await
            .0,
        StatusCode::CREATED
    );
}

#[tokio::test]
async fn vendedor_solo_puede_cotizar_y_registrar_salidas_por_venta() {
    let f = Fixture::new().await;
    let inventory = f.inventory();
    inventory
        .registrar(&f.db, movement(800, "entrada", 5000))
        .await
        .unwrap();
    let router = f.router(inventory);
    let quote = json!({"operacion_id":"00000000-0000-4000-8000-000000000801","lineas":[{"codigo_producto":"CEM-001","cantidad_milesimas":1000}]});
    assert_eq!(
        call(&router, "/api/cotizaciones", Some('C'), Some(quote))
            .await
            .0,
        StatusCode::CREATED
    );
    assert_eq!(
        call(&router, "/api/productos", Some('C'), Some(json!({})))
            .await
            .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            &router,
            "/api/movimientos",
            Some('C'),
            Some(payload(802, "entrada", 1000))
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (status, movement) = call(
        &router,
        "/api/movimientos",
        Some('C'),
        Some(payload(803, "salida", 1000)),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(movement["actor_id"], "usuario:vendedor");
    let updated = json!({"revision":"1-product","descripcion":"Cemento","precio_centavos":900,"stock_minimo_milesimas":1000,"activo":true});
    assert_eq!(
        call_method(
            &router,
            "PUT",
            "/api/productos/CEM-001",
            Some('C'),
            Some(updated)
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
}
