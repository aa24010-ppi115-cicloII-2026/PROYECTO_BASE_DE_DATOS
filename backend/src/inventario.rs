//! Un escritor por instalación. El diario se guarda antes del PUT y se conserva
//! hasta confirmar el mismo documento. Al reiniciar se reanuda ese ID, sin volver
//! a autorizar su cantidad ni permitir que otra salida lo adelante.
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::sync::Mutex;

use crate::{
    ApiError,
    couchdb::{CouchDb, ListaMovimientos},
    movimientos::{Clase, Existencias, Motivo, Movimiento},
};

struct Diario {
    dir: PathBuf,
    _lock: File,
    pendiente: Option<Movimiento>,
    averiado: bool,
}

fn error_diario() -> ApiError {
    ApiError::unavailable(
        "No se puede confirmar el registro persistente de inventario; las operaciones quedan bloqueadas hasta revisar el almacenamiento y reiniciar.",
    )
}

fn guardar_atomico(dir: &Path, name: &str, bytes: &[u8]) -> std::io::Result<()> {
    let temp = dir.join(format!("{name}.tmp"));
    let mut file = File::create(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(temp, dir.join(name))?;
    File::open(dir)?.sync_all()
}

impl Diario {
    fn abrir(dir: &Path, identity: &str) -> Result<Self, String> {
        fs::create_dir_all(dir).map_err(|_| "No se pudo crear INVENTORY_STATE_DIR")?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("escritor.lock"))
            .map_err(|_| "No se pudo abrir el bloqueo de inventario")?;
        lock.try_lock().map_err(
            |_| "Ya existe otro escritor de inventario o el volumen no permite bloqueo exclusivo",
        )?;
        let destination = dir.join("destino.json");
        match fs::read(&destination) {
            Ok(bytes) => {
                let saved: String =
                    serde_json::from_slice(&bytes).map_err(|_| "Destino del diario inválido")?;
                if saved != identity {
                    return Err("Este diario pertenece a otra base; no cambies su destino".into());
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                guardar_atomico(dir, "destino.json", &serde_json::to_vec(identity).unwrap())
                    .map_err(|_| "No se pudo persistir el destino del diario")?;
            }
            Err(_) => return Err("No se pudo leer el destino del diario".into()),
        }
        let pendiente = match fs::read(dir.join("pendiente.json")) {
            Ok(bytes) => {
                let movement: Movimiento = serde_json::from_slice(&bytes)
                    .map_err(|_| "Diario de inventario inválido; requiere revisión")?;
                movement
                    .comprobar_lectura()
                    .map_err(|_| "Movimiento pendiente inválido; requiere revisión")?;
                if movement.revision.is_some()
                    || !(movement.actor_id == "servicio:api-admin"
                        || movement.actor_id.starts_with("usuario:"))
                {
                    return Err("Movimiento pendiente incompatible; requiere revisión".into());
                }
                Some(movement)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(_) => return Err("No se pudo leer el movimiento pendiente".into()),
        };
        Ok(Self {
            dir: dir.to_owned(),
            _lock: lock,
            pendiente,
            averiado: false,
        })
    }

    fn registrar(&mut self, movement: Movimiento) -> Result<(), ApiError> {
        if self.averiado || self.pendiente.is_some() {
            return Err(error_diario());
        }
        let bytes = serde_json::to_vec(&movement).map_err(|_| error_diario())?;
        if guardar_atomico(&self.dir, "pendiente.json", &bytes).is_err() {
            self.averiado = true;
            return Err(error_diario());
        }
        self.pendiente = Some(movement);
        Ok(())
    }

    fn confirmar(&mut self) -> Result<(), ApiError> {
        if fs::remove_file(self.dir.join("pendiente.json"))
            .and_then(|()| File::open(&self.dir)?.sync_all())
            .is_err()
        {
            self.averiado = true;
            return Err(error_diario());
        }
        self.pendiente = None;
        Ok(())
    }

    async fn recuperar(&mut self, db: &CouchDb) -> Result<Option<Movimiento>, ApiError> {
        if self.averiado {
            return Err(error_diario());
        }
        let Some(pending) = self.pendiente.as_ref() else {
            return Ok(None);
        };
        let saved = async {
            match db.movimiento(&pending.id).await? {
                Some(saved) => Ok(saved),
                None => db.guardar_movimiento(pending).await,
            }
        }
        .await
        .map_err(|error: ApiError| {
            if error.status.is_server_error() {
                ApiError::movimiento_incierto()
            } else {
                error
            }
        })?;
        if !pending.misma_operacion(&saved) || pending.creado_en != saved.creado_en {
            return Err(ApiError::conflict(
                "operacion_pendiente_incompatible",
                "El movimiento pendiente difiere del guardado; inventario bloqueado para revisión.",
            ));
        }
        self.confirmar()?;
        Ok(Some(saved))
    }
}

#[derive(Clone)]
pub struct Inventario {
    diario: Arc<Mutex<Diario>>,
}

impl Inventario {
    pub fn abrir(dir: &Path, db: &CouchDb) -> Result<Self, String> {
        Ok(Self {
            diario: Arc::new(Mutex::new(Diario::abrir(dir, &db.identidad())?)),
        })
    }

    pub async fn recuperar(&self, db: &CouchDb) -> Result<(), ApiError> {
        self.diario.lock().await.recuperar(db).await?;
        Ok(())
    }

    pub async fn registrar(
        &self,
        db: &CouchDb,
        movement: Movimiento,
    ) -> Result<(Movimiento, bool), ApiError> {
        let mut journal = self.diario.lock().await;
        journal.recuperar(db).await?;
        // El reintento precede a las reglas que pueden haber cambiado (saldo o
        // producto inactivo): una operación ya aceptada devuelve su original.
        if let Some(saved) = db.movimiento(&movement.id).await? {
            if !saved.misma_operacion(&movement) {
                return Err(ApiError::conflict(
                    "operacion_reutilizada",
                    "Este operacion_id ya se utilizó con otro contenido; no se modificó el movimiento original.",
                ));
            }
            return Ok((saved, false));
        }
        let code = movement
            .producto_id
            .strip_prefix("producto:")
            .ok_or_else(ApiError::database)?;
        let product = db.get(code).await?;
        movement.validar_producto(&product)?;
        let stock = db.existencias(&product).await?;
        if movement.motivo == Motivo::InventarioInicial && stock.cantidad_movimientos != 0 {
            return Err(ApiError::conflict(
                "inventario_ya_iniciado",
                "El inventario inicial solo se permite como primer movimiento; usa reposición o corrección.",
            ));
        }
        if movement.clase == Clase::Salida && movement.cantidad_milesimas > stock.saldo_milesimas {
            return Err(ApiError::conflict(
                "stock_insuficiente",
                "No hay existencias suficientes para esta salida.",
            ));
        }
        if movement.clase == Clase::Entrada
            && stock
                .entradas_milesimas
                .checked_add(movement.cantidad_milesimas)
                .is_none()
            || movement.clase == Clase::Salida
                && stock
                    .salidas_milesimas
                    .checked_add(movement.cantidad_milesimas)
                    .is_none()
        {
            return Err(ApiError::validation(
                "El movimiento supera el límite acumulado del inventario.",
            ));
        }
        journal.registrar(movement)?;
        // Incluso si el cliente cancela esta tarea, el diario ya contiene el ID.
        // La próxima petición/reanudación lo resolverá antes de avanzar.
        let saved = journal
            .recuperar(db)
            .await?
            .ok_or_else(ApiError::movimiento_incierto)?;
        Ok((saved, true))
    }

    pub async fn editar_producto(
        &self,
        db: &CouchDb,
        codigo: &str,
        input: crate::productos::EditarProducto,
        actor: &str,
    ) -> Result<crate::productos::Producto, ApiError> {
        let mut journal = self.diario.lock().await;
        journal.recuperar(db).await?;
        let product = input.aplicar(db.get(codigo).await?, actor)?;
        db.editar_producto(product).await
    }

    pub async fn cotizar(
        &self,
        db: &CouchDb,
        input: crate::cotizaciones::NuevaCotizacion,
        actor: &str,
    ) -> Result<(crate::cotizaciones::Cotizacion, bool), ApiError> {
        let mut journal = self.diario.lock().await;
        journal.recuperar(db).await?;
        input.emitir(db, actor).await
    }

    pub async fn existencias(&self, db: &CouchDb, code: &str) -> Result<Existencias, ApiError> {
        let mut journal = self.diario.lock().await;
        journal.recuperar(db).await?;
        let product = db.get(code).await?;
        db.existencias(&product).await
    }

    pub async fn movimientos(
        &self,
        db: &CouchDb,
        code: &str,
        limit: u32,
        bookmark: Option<&str>,
    ) -> Result<ListaMovimientos, ApiError> {
        let mut journal = self.diario.lock().await;
        journal.recuperar(db).await?;
        let product = db.get(code).await?;
        let page = db.movimientos(&product.id, limit, bookmark).await?;
        if page.movimientos.iter().any(|m| m.unidad != product.unidad) {
            return Err(ApiError::unavailable(
                "El historial contiene unidades incompatibles.",
            ));
        }
        Ok(page)
    }

    pub async fn movimiento(&self, db: &CouchDb, id: &str) -> Result<Movimiento, ApiError> {
        let mut journal = self.diario.lock().await;
        journal.recuperar(db).await?;
        db.movimiento(id).await?.ok_or_else(ApiError::not_found)
    }
}
