use ferreteria_api::{AppState, app, couchdb::CouchDb, inventario::Inventario};

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .ok()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Falta configurar {name}"))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    let db = CouchDb::new(
        &required("COUCHDB_URL")?,
        required("COUCHDB_DATABASE")?,
        required("COUCHDB_API_USER")?,
        required("COUCHDB_API_PASSWORD")?,
    )?;
    let inventory =
        Inventario::abrir(std::path::Path::new(&required("INVENTORY_STATE_DIR")?), &db)?;
    inventory
        .recuperar(&db)
        .await
        .map_err(|_| "No se pudo reconciliar el inventario pendiente; no se abrirá el servidor")?;
    let bootstrap_user = std::env::var("API_BOOTSTRAP_USER").ok();
    let bootstrap_password = std::env::var("API_BOOTSTRAP_PASSWORD").ok();
    let auth = ferreteria_api::auth::Auth::abrir(
        std::path::Path::new(&required("INVENTORY_STATE_DIR")?),
        bootstrap_user.as_deref().zip(bootstrap_password.as_deref()),
    )?;
    let state = AppState::new(db, auth, inventory);
    let address = std::env::var("API_BIND").unwrap_or_else(|_| "127.0.0.1:3000".into());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(%address, "API de productos, inventario, cotizaciones y usuarios iniciada");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => (), _ = terminate => () }
}
