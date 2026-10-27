use reqwest::{Client, Method, StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

use crate::cotizaciones::{Cotizacion, incierta};
use crate::movimientos::{Existencias, Movimiento};
use crate::{ApiError, productos::Producto};

#[derive(Serialize, Deserialize)]
pub struct ListaCotizaciones {
    pub cotizaciones: Vec<Cotizacion>,
    pub bookmark: String,
}

#[derive(Clone)]
pub struct CouchDb {
    client: Client,
    base: Url,
    database: String,
    username: String,
    password: String,
}

#[derive(Serialize, Deserialize)]
pub struct ListaProductos {
    pub productos: Vec<Producto>,
    pub bookmark: String,
}

#[derive(Serialize, Deserialize)]
pub struct ListaMovimientos {
    pub movimientos: Vec<Movimiento>,
    pub bookmark: String,
}

impl CouchDb {
    pub async fn cotizacion(&self, id: &str) -> Result<Option<Cotizacion>, ApiError> {
        let response = self
            .request(Method::GET, Some(id))
            .query(&[("conflicts", "true")])
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        if response.status() == StatusCode::NOT_FOUND {
            let error: Value = response.json().await.map_err(|_| ApiError::database())?;
            if error["reason"] == "deleted" {
                return Err(ApiError::conflict(
                    "cotizacion_eliminada",
                    "La cotización se eliminó fuera de la API; no se permite reutilizar su ID.",
                ));
            }
            self.ready().await?;
            return Ok(None);
        }
        if response.status() != StatusCode::OK {
            return Err(ApiError::database());
        }
        let quote: Cotizacion = response.json().await.map_err(|_| ApiError::database())?;
        quote.comprobar_lectura()?;
        if quote.id != id {
            return Err(ApiError::database());
        }
        Ok(Some(quote))
    }

    pub async fn guardar_cotizacion(
        &self,
        quote: &Cotizacion,
    ) -> Result<(Cotizacion, bool), ApiError> {
        // ID único y PUT sin _rev: concurrentes compiten por el mismo documento.
        let response = self
            .request(Method::PUT, Some(&quote.id))
            .json(quote)
            .send()
            .await
            .map_err(|_| incierta())?;
        let created = response.status() == StatusCode::CREATED;
        if !created && response.status() != StatusCode::CONFLICT {
            return Err(incierta());
        }
        response.bytes().await.map_err(|_| incierta())?;
        let saved = self.cotizacion(&quote.id).await?.ok_or_else(incierta)?;
        Ok((saved, created))
    }

    pub async fn cotizaciones(
        &self,
        limit: u32,
        bookmark: Option<&str>,
    ) -> Result<ListaCotizaciones, ApiError> {
        let mut query = json!({
            "selector":{"tipo":"cotizacion", "creado_en":{"$gte":""}},
            "sort":["tipo", "creado_en"],
            "use_index":["cotizaciones-fecha-v1", "cotizaciones-fecha-v1"],
            "allow_fallback":false, "update":true, "conflicts":true, "limit":limit
        });
        if let Some(bookmark) = bookmark {
            query["bookmark"] = json!(bookmark);
        }
        let response = self
            .request(Method::POST, Some("_find"))
            .json(&query)
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        if response.status() == StatusCode::BAD_REQUEST && bookmark.is_some() {
            return Err(ApiError::validation(
                "El bookmark no es válido para esta consulta.",
            ));
        }
        if response.status() != StatusCode::OK {
            return Err(ApiError::database());
        }
        #[derive(Deserialize)]
        struct Found {
            docs: Vec<Cotizacion>,
            bookmark: String,
            warning: Option<Value>,
        }
        let found: Found = response.json().await.map_err(|_| ApiError::database())?;
        if found.warning.is_some() {
            return Err(ApiError::unavailable(
                "Falta el índice de cotizaciones requerido o no puede utilizarse.",
            ));
        }
        for quote in &found.docs {
            quote.comprobar_lectura()?;
        }
        Ok(ListaCotizaciones {
            cotizaciones: found.docs,
            bookmark: found.bookmark,
        })
    }

    pub fn identidad(&self) -> String {
        format!("{}{}", self.base, self.database)
    }

    pub async fn movimiento(&self, id: &str) -> Result<Option<Movimiento>, ApiError> {
        let response = self
            .request(Method::GET, Some(id))
            .query(&[("conflicts", "true")])
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        if response.status() == StatusCode::NOT_FOUND {
            // Una eliminación manual no permite reutilizar una operación ya utilizada.
            let error: Value = response.json().await.map_err(|_| ApiError::database())?;
            if error["reason"] == "deleted" {
                return Err(ApiError::conflict(
                    "movimiento_eliminado",
                    "El movimiento fue eliminado fuera de la API; requiere revisión.",
                ));
            }
            // Distinguir un ID ausente de una base ausente.
            self.ready().await?;
            return Ok(None);
        }
        if response.status() != StatusCode::OK {
            return Err(ApiError::database());
        }
        let movement: Movimiento = response.json().await.map_err(|_| ApiError::database())?;
        movement.comprobar_lectura()?;
        if movement.id != id {
            return Err(ApiError::database());
        }
        Ok(Some(movement))
    }

    /// PUT sin _rev: nunca reemplaza una operación aceptada. Toda respuesta se
    /// confirma por ID; ante cualquier incertidumbre el diario sigue pendiente.
    pub async fn guardar_movimiento(&self, movement: &Movimiento) -> Result<Movimiento, ApiError> {
        let response = self
            .request(Method::PUT, Some(&movement.id))
            .json(movement)
            .send()
            .await
            .map_err(|_| ApiError::movimiento_incierto())?;
        if !matches!(
            response.status(),
            StatusCode::CREATED | StatusCode::CONFLICT
        ) {
            return Err(ApiError::movimiento_incierto());
        }
        // Consumir el cuerpo antes de confirmar; una respuesta truncada tampoco
        // autoriza a avanzar al siguiente movimiento.
        response
            .bytes()
            .await
            .map_err(|_| ApiError::movimiento_incierto())?;
        self.movimiento(&movement.id)
            .await?
            .ok_or_else(ApiError::movimiento_incierto)
    }

    pub async fn movimientos(
        &self,
        product_id: &str,
        limit: u32,
        bookmark: Option<&str>,
    ) -> Result<ListaMovimientos, ApiError> {
        let mut query = json!({
            "selector": {"tipo":"movimiento", "producto_id":product_id, "creado_en":{"$gte":""}},
            "sort":["tipo", "producto_id", "creado_en"],
            "use_index":["movimientos-producto-v1", "movimientos-producto-v1"],
            "allow_fallback":false, "update":true, "conflicts":true, "limit":limit
        });
        if let Some(bookmark) = bookmark {
            query["bookmark"] = json!(bookmark);
        }
        let response = self
            .request(Method::POST, Some("_find"))
            .json(&query)
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        if response.status() == StatusCode::BAD_REQUEST && bookmark.is_some() {
            return Err(ApiError::validation(
                "El bookmark no es válido para esta consulta.",
            ));
        }
        if response.status() != StatusCode::OK {
            return Err(ApiError::database());
        }
        #[derive(Deserialize)]
        struct Found {
            docs: Vec<Movimiento>,
            bookmark: String,
            warning: Option<Value>,
        }
        let found: Found = response.json().await.map_err(|_| ApiError::database())?;
        if found.warning.is_some() {
            return Err(ApiError::unavailable(
                "Falta el índice de movimientos requerido o no puede utilizarse.",
            ));
        }
        for movement in &found.docs {
            movement.comprobar_lectura()?;
            if movement.producto_id != product_id {
                return Err(ApiError::database());
            }
        }
        Ok(ListaMovimientos {
            movimientos: found.docs,
            bookmark: found.bookmark,
        })
    }

    pub async fn existencias(&self, product: &Producto) -> Result<Existencias, ApiError> {
        let mut stock = Existencias::nuevas(product);
        let mut bookmark = None;
        let mut seen = std::collections::HashSet::new();
        loop {
            let page = self
                .movimientos(&product.id, 100, bookmark.as_deref())
                .await?;
            if page.movimientos.is_empty() {
                break;
            }
            for movement in page.movimientos {
                if !seen.insert(movement.id.clone()) {
                    return Err(ApiError::unavailable(
                        "El historial cambió durante la consulta; no se puede confirmar el saldo.",
                    ));
                }
                stock.agregar(&movement)?;
            }
            if page.bookmark.is_empty() || bookmark.as_ref() == Some(&page.bookmark) {
                return Err(ApiError::database());
            }
            bookmark = Some(page.bookmark);
        }
        if stock.saldo_milesimas < 0 {
            return Err(ApiError::conflict(
                "historial_inconsistente",
                "El historial existente tiene saldo negativo; requiere revisión.",
            ));
        }
        Ok(stock)
    }

    pub fn new(
        base: &str,
        database: String,
        username: String,
        password: String,
    ) -> Result<Self, String> {
        let base = Url::parse(base).map_err(|_| "COUCHDB_URL inválida")?;
        if !matches!(base.scheme(), "http" | "https")
            || base.host_str().is_none()
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
            || base.path() != "/"
        {
            return Err(
                "COUCHDB_URL debe contener solo protocolo, host y puerto, sin credenciales".into(),
            );
        }
        if database.is_empty() || username.is_empty() || password.is_empty() {
            return Err("Faltan las credenciales o la base de CouchDB".into());
        }
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .map_err(|_| "No se pudo configurar el cliente HTTP")?;
        Ok(Self {
            client,
            base,
            database,
            username,
            password,
        })
    }

    fn request(&self, method: Method, endpoint: Option<&str>) -> reqwest::RequestBuilder {
        let mut url = self.base.clone();
        let mut path = url.path_segments_mut().expect("URL HTTP validada");
        path.clear().push(&self.database);
        if let Some(endpoint) = endpoint {
            path.push(endpoint);
        }
        drop(path);
        self.client
            .request(method, url)
            .basic_auth(&self.username, Some(&self.password))
    }

    pub async fn ready(&self) -> Result<(), ApiError> {
        let response = self
            .request(Method::GET, None)
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        if response.status() != StatusCode::OK {
            return Err(ApiError::database());
        }
        Ok(())
    }

    pub async fn get(&self, code: &str) -> Result<Producto, ApiError> {
        let response = self
            .request(Method::GET, Some(&format!("producto:{code}")))
            .query(&[("conflicts", "true")])
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        match response.status() {
            StatusCode::NOT_FOUND => return Err(ApiError::not_found()),
            StatusCode::OK => (),
            _ => return Err(ApiError::database()),
        }
        let product: Producto = response.json().await.map_err(|_| ApiError::database())?;
        product.comprobar_lectura()?;
        Ok(product)
    }

    pub async fn editar_producto(&self, mut product: Producto) -> Result<Producto, ApiError> {
        let uncertain = || {
            ApiError::unavailable(
                "No se pudo confirmar la edición. Consulta el producto y su revisión antes de volver a editar.",
            )
        };
        let response = self
            .request(Method::PUT, Some(&product.id))
            .json(&product)
            .send()
            .await
            .map_err(|_| uncertain())?;
        if response.status() == StatusCode::CONFLICT {
            return Err(ApiError::conflict(
                "revision_desactualizada",
                "El producto cambió; vuelve a consultarlo antes de editar.",
            ));
        }
        if response.status() != StatusCode::CREATED {
            return Err(uncertain());
        }
        let saved: Value = response.json().await.map_err(|_| uncertain())?;
        if saved["ok"] != true || saved["id"] != product.id {
            return Err(uncertain());
        }
        product.revision = Some(saved["rev"].as_str().ok_or_else(uncertain)?.to_owned());
        Ok(product)
    }

    pub async fn create(&self, mut product: Producto) -> Result<Producto, ApiError> {
        let response = self
            .request(Method::PUT, Some(&product.id))
            .json(&product)
            .send()
            .await
            .map_err(|_| ApiError::uncertain())?;
        match response.status() {
            StatusCode::CONFLICT => {
                return Err(ApiError::conflict(
                    "codigo_existente",
                    "Ya existe un producto con ese código. Consulta el producto antes de reintentar.",
                ));
            }
            StatusCode::CREATED => (),
            StatusCode::ACCEPTED => return Err(ApiError::uncertain()),
            _ => return Err(ApiError::database()),
        }
        #[derive(Deserialize)]
        struct Saved {
            ok: bool,
            id: String,
            rev: String,
        }
        let saved: Saved = response.json().await.map_err(|_| ApiError::uncertain())?;
        if !saved.ok || saved.id != product.id {
            return Err(ApiError::uncertain());
        }
        product.revision = Some(saved.rev);
        Ok(product)
    }

    pub async fn list(
        &self,
        search: &str,
        active: bool,
        limit: u32,
        bookmark: Option<&str>,
    ) -> Result<ListaProductos, ApiError> {
        let mut query = json!({
            "selector": {"tipo":"producto", "activo":active,
                "descripcion_busqueda": if search.is_empty() { json!({"$gte":""}) } else { json!({"$beginsWith":search}) }},
            "sort":["tipo", "activo", "descripcion_busqueda"],
            "use_index":["productos-descripcion-v1", "productos-descripcion-v1"],
            "allow_fallback":false, "update":true, "conflicts":true, "limit":limit
        });
        if let Some(bookmark) = bookmark {
            query["bookmark"] = json!(bookmark);
        }
        let response = self
            .request(Method::POST, Some("_find"))
            .json(&query)
            .send()
            .await
            .map_err(|_| ApiError::database())?;
        if response.status() == StatusCode::BAD_REQUEST && bookmark.is_some() {
            return Err(ApiError::validation(
                "El bookmark no es válido para esta consulta.",
            ));
        }
        if response.status() != StatusCode::OK {
            return Err(ApiError::database());
        }
        #[derive(Deserialize)]
        struct Found {
            docs: Vec<Producto>,
            bookmark: String,
            warning: Option<Value>,
        }
        let found: Found = response.json().await.map_err(|_| ApiError::database())?;
        if found.warning.is_some() {
            return Err(ApiError::unavailable(
                "Falta el índice de productos requerido o no puede utilizarse.",
            ));
        }
        for p in &found.docs {
            p.comprobar_lectura()?;
        }
        Ok(ListaProductos {
            productos: found.docs,
            bookmark: found.bookmark,
        })
    }
}
