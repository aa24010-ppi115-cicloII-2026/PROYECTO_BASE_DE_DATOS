//! Cuentas locales persistentes; sesiones opacas en memoria, revocables y con vencimiento.
use crate::ApiError;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fs::{self, File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Rol {
    Administrador,
    Vendedor,
    Lectura,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Usuario {
    pub usuario: String,
    pub rol: Rol,
    pub activo: bool,
}
impl Usuario {
    pub fn actor(&self) -> String {
        format!("usuario:{}", self.usuario)
    }
}
#[derive(Clone, Deserialize, Serialize)]
struct Cuenta {
    #[serde(flatten)]
    info: Usuario,
    hash: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub usuario: String,
    pub password: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NuevoUsuario {
    pub usuario: String,
    pub password: String,
    pub rol: Rol,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditarUsuario {
    pub rol: Rol,
    pub activo: bool,
    pub password: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CambiarPassword {
    pub password_actual: String,
    pub password_nuevo: String,
}
#[derive(Debug, Serialize)]
pub struct Sesion {
    pub token: String,
    pub expira_en_segundos: u64,
    pub usuario: Usuario,
}
struct Ticket {
    usuario: String,
    vence: Instant,
}
struct Store {
    dir: PathBuf,
    _lock: File,
    cuentas: BTreeMap<String, Cuenta>,
    sesiones: HashMap<String, Ticket>,
    intentos: VecDeque<(Instant, String)>,
    dummy: String,
    averiado: bool,
}
#[derive(Clone)]
pub struct Auth(Arc<Mutex<Store>>, Arc<tokio::sync::Semaphore>);
pub fn no_autorizado() -> ApiError {
    ApiError {
        status: axum::http::StatusCode::UNAUTHORIZED,
        code: "no_autorizado",
        message: "Credenciales incorrectas o sesión no válida.",
    }
}
pub fn prohibido() -> ApiError {
    ApiError {
        status: axum::http::StatusCode::FORBIDDEN,
        code: "permiso_denegado",
        message: "Tu usuario no tiene permiso para esta operación.",
    }
}
fn ocupado() -> ApiError {
    ApiError {
        status: axum::http::StatusCode::TOO_MANY_REQUESTS,
        code: "demasiados_intentos",
        message: "Demasiados intentos; espera un minuto antes de volver a intentar.",
    }
}
fn storage() -> ApiError {
    ApiError::unavailable(
        "No se puede confirmar el almacenamiento de usuarios; revisa el volumen y reinicia la API.",
    )
}
fn nombre(s: &str) -> Result<String, ApiError> {
    let s = s.trim().to_ascii_lowercase();
    if !(3..=32).contains(&s.len())
        || !s
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-')
    {
        return Err(ApiError::validation(
            "El usuario debe tener de 3 a 32 letras ASCII, números, guiones o guiones bajos.",
        ));
    }
    Ok(s)
}
fn password(s: &str) -> Result<(), ApiError> {
    if s.chars().count() < 12 || s.len() > 128 || s.chars().any(char::is_control) {
        return Err(ApiError::validation(
            "La contraseña requiere al menos 12 caracteres, hasta 128 bytes y sin caracteres de control.",
        ));
    }
    Ok(())
}
fn azar() -> Result<[u8; 32], ApiError> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| storage())?;
    Ok(bytes)
}
fn hash(s: &str) -> Result<String, ApiError> {
    password(s)?;
    let salt = SaltString::encode_b64(&azar()?[..16]).map_err(|_| storage())?;
    Argon2::default()
        .hash_password(s.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| storage())
}
fn verifica(s: &str, h: &str) -> bool {
    PasswordHash::new(h).is_ok_and(|h| Argon2::default().verify_password(s.as_bytes(), &h).is_ok())
}
impl Store {
    fn guardar(&mut self, cuentas: BTreeMap<String, Cuenta>) -> Result<(), ApiError> {
        let result = (|| -> std::io::Result<()> {
            use std::os::unix::fs::OpenOptionsExt;
            let mut f = OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(self.dir.join("usuarios.tmp"))?;
            f.write_all(&serde_json::to_vec(&cuentas)?)?;
            f.sync_all()?;
            fs::rename(
                self.dir.join("usuarios.tmp"),
                self.dir.join("usuarios.json"),
            )?;
            File::open(&self.dir)?.sync_all()
        })();
        if result.is_err() {
            self.averiado = true;
            self.sesiones.clear();
            return Err(storage());
        }
        self.cuentas = cuentas;
        Ok(())
    }
    fn usuario(&mut self, token: &str) -> Result<Usuario, ApiError> {
        if self.averiado {
            return Err(storage());
        }
        self.sesiones.retain(|_, t| t.vence > Instant::now());
        let ticket = self.sesiones.get(token).ok_or_else(no_autorizado)?;
        self.cuentas
            .get(&ticket.usuario)
            .filter(|u| u.info.activo)
            .map(|u| u.info.clone())
            .ok_or_else(no_autorizado)
    }
    fn admin(&mut self, token: &str) -> Result<Usuario, ApiError> {
        let u = self.usuario(token)?;
        if u.rol != Rol::Administrador {
            return Err(prohibido());
        }
        Ok(u)
    }
    fn limitar(&mut self, usuario: &str) -> Result<(), ApiError> {
        let now = Instant::now();
        self.intentos
            .retain(|(t, _)| now.duration_since(*t) < Duration::from_secs(60));
        if self.intentos.len() >= 60
            || self.intentos.iter().filter(|(_, u)| u == usuario).count() >= 5
        {
            return Err(ocupado());
        }
        self.intentos.push_back((now, usuario.to_owned()));
        Ok(())
    }
}
impl Auth {
    pub fn abrir(dir: &Path, bootstrap: Option<(&str, &str)>) -> Result<Self, String> {
        fs::create_dir_all(dir).map_err(|_| "No se pudo crear el directorio de usuarios")?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("usuarios.lock"))
            .map_err(|_| "No se pudo bloquear usuarios")?;
        lock.try_lock()
            .map_err(|_| "Ya existe otro proceso gestionando usuarios")?;
        let mut nuevo = false;
        let cuentas = match fs::read(dir.join("usuarios.json")) {
            Ok(bytes) => serde_json::from_slice::<BTreeMap<String, Cuenta>>(&bytes)
                .map_err(|_| "Usuarios almacenados inválidos")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                nuevo = true;
                BTreeMap::new()
            }
            Err(_) => return Err("No se pudieron leer los usuarios".into()),
        };
        if !nuevo
            && (!cuentas
                .values()
                .any(|c| c.info.activo && c.info.rol == Rol::Administrador)
                || cuentas.iter().any(|(key, c)| {
                    nombre(key).ok().as_ref() != Some(key)
                        || c.info.usuario != *key
                        || PasswordHash::new(&c.hash).is_err()
                }))
        {
            return Err("Usuarios almacenados inconsistentes".into());
        }
        let mut store = Store {
            dir: dir.to_owned(),
            _lock: lock,
            cuentas,
            sesiones: HashMap::new(),
            intentos: VecDeque::new(),
            dummy: hash("usuario-inexistente-no-accesible")
                .map_err(|_| "No se pudo configurar Argon2")?,
            averiado: false,
        };
        if nuevo {
            let (user, pass) = bootstrap.ok_or(
                "Primera ejecución: configura API_BOOTSTRAP_USER y API_BOOTSTRAP_PASSWORD",
            )?;
            let user = nombre(user).map_err(|_| "Usuario inicial inválido")?;
            let cuenta = Cuenta {
                info: Usuario {
                    usuario: user.clone(),
                    rol: Rol::Administrador,
                    activo: true,
                },
                hash: hash(pass).map_err(|_| "Contraseña inicial inválida")?,
            };
            store
                .guardar(BTreeMap::from([(user, cuenta)]))
                .map_err(|_| "No se pudo guardar el administrador inicial")?;
        }
        Ok(Self(
            Arc::new(Mutex::new(store)),
            Arc::new(tokio::sync::Semaphore::new(4)),
        ))
    }
    async fn run<T: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Store) -> Result<T, ApiError> + Send + 'static,
    ) -> Result<T, ApiError> {
        let permit = self.1.clone().try_acquire_owned().map_err(|_| ocupado())?;
        let shared = self.0.clone();
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let mut s = shared.lock().map_err(|_| storage())?;
            if s.averiado {
                return Err(storage());
            }
            f(&mut s)
        })
        .await
        .map_err(|_| storage())?
    }
    pub async fn login(&self, input: Login) -> Result<Sesion, ApiError> {
        // Limitar tamaño antes de usar Argon2. Mismo error para cuentas ausentes/inactivas.
        let user = nombre(&input.usuario).map_err(|_| no_autorizado())?;
        if input.password.len() > 128 {
            return Err(no_autorizado());
        }
        self.run(move |s| {
            s.limitar(&user)?;
            let c = s.cuentas.get(&user);
            let valid = verifica(
                &input.password,
                c.map(|c| c.hash.as_str()).unwrap_or(&s.dummy),
            );
            if !valid || !c.is_some_and(|c| c.info.activo) {
                return Err(no_autorizado());
            }
            let info = c.unwrap().info.clone();
            s.sesiones.retain(|_, t| t.vence > Instant::now());
            if s.sesiones.len() >= 1000 {
                return Err(ocupado());
            }
            let token = azar()?
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            s.sesiones.insert(
                token.clone(),
                Ticket {
                    usuario: user.clone(),
                    vence: Instant::now() + Duration::from_secs(8 * 3600),
                },
            );
            // Éxitos no acumulan bloqueos de cuenta; el límite global sigue contando.
            s.intentos.retain(|(_, u)| u != &user);
            Ok(Sesion {
                token,
                expira_en_segundos: 8 * 3600,
                usuario: info,
            })
        })
        .await
    }
    pub async fn autenticar(&self, token: String) -> Result<Usuario, ApiError> {
        self.run(move |s| s.usuario(&token)).await
    }
    pub async fn logout(&self, token: String) -> Result<(), ApiError> {
        self.run(move |s| {
            s.usuario(&token)?;
            s.sesiones.remove(&token);
            Ok(())
        })
        .await
    }
    pub async fn listar(&self, token: String) -> Result<Vec<Usuario>, ApiError> {
        self.run(move |s| {
            s.admin(&token)?;
            Ok(s.cuentas.values().map(|c| c.info.clone()).collect())
        })
        .await
    }
    pub async fn crear(&self, token: String, input: NuevoUsuario) -> Result<Usuario, ApiError> {
        self.run(move |s| {
            s.admin(&token)?;
            let user = nombre(&input.usuario)?;
            if s.cuentas.contains_key(&user) {
                return Err(ApiError::conflict(
                    "usuario_existente",
                    "Ya existe ese usuario.",
                ));
            }
            if s.cuentas.len() >= 1000 {
                return Err(ApiError::validation(
                    "Máximo de 1000 usuarios por instalación.",
                ));
            }
            let info = Usuario {
                usuario: user.clone(),
                rol: input.rol,
                activo: true,
            };
            let c = Cuenta {
                info: info.clone(),
                hash: hash(&input.password)?,
            };
            let mut cuentas = s.cuentas.clone();
            cuentas.insert(user, c);
            s.guardar(cuentas)?;
            Ok(info)
        })
        .await
    }
    pub async fn editar(
        &self,
        token: String,
        user: String,
        input: EditarUsuario,
    ) -> Result<Usuario, ApiError> {
        self.run(move |s| {
            s.admin(&token)?;
            let user = nombre(&user)?;
            let mut c = s
                .cuentas
                .get(&user)
                .cloned()
                .ok_or_else(ApiError::not_found)?;
            if c.info.rol == Rol::Administrador
                && c.info.activo
                && (input.rol != Rol::Administrador || !input.activo)
                && s.cuentas
                    .values()
                    .filter(|c| c.info.activo && c.info.rol == Rol::Administrador)
                    .count()
                    == 1
            {
                return Err(ApiError::conflict(
                    "ultimo_administrador",
                    "No puedes desactivar ni quitar el rol al último administrador activo.",
                ));
            }
            c.info.rol = input.rol;
            c.info.activo = input.activo;
            if let Some(pass) = input.password {
                c.hash = hash(&pass)?;
            }
            let info = c.info.clone();
            let mut cuentas = s.cuentas.clone();
            cuentas.insert(user.clone(), c);
            s.guardar(cuentas)?;
            s.sesiones.retain(|_, t| t.usuario != user);
            Ok(info)
        })
        .await
    }
    pub async fn password(&self, token: String, input: CambiarPassword) -> Result<(), ApiError> {
        self.run(move |s| {
            let u = s.usuario(&token)?;
            s.limitar(&u.usuario)?;
            let mut c = s.cuentas[&u.usuario].clone();
            if input.password_actual.len() > 128 || !verifica(&input.password_actual, &c.hash) {
                return Err(no_autorizado());
            }
            c.hash = hash(&input.password_nuevo)?;
            let mut cuentas = s.cuentas.clone();
            cuentas.insert(u.usuario.clone(), c);
            s.guardar(cuentas)?;
            s.sesiones.retain(|_, t| t.usuario != u.usuario);
            Ok(())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture {
        dir: PathBuf,
    }
    impl Fixture {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!(
                "auth-{}",
                azar()
                    .unwrap()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>()
            ));
            Self { dir }
        }
        fn open(&self) -> Auth {
            Auth::abrir(&self.dir, Some(("admin", "password-admin-pruebas"))).unwrap()
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
    async fn entrar(a: &Auth) -> String {
        a.login(Login {
            usuario: "admin".into(),
            password: "password-admin-pruebas".into(),
        })
        .await
        .unwrap()
        .token
    }
    #[tokio::test]
    async fn persiste_hash_no_password_y_reinicio_revoca_sesiones() {
        let f = Fixture::new();
        let auth = f.open();
        let token = entrar(&auth).await;
        assert!(Auth::abrir(&f.dir, None).is_err());
        let disk = fs::read_to_string(f.dir.join("usuarios.json")).unwrap();
        assert!(!disk.contains("password-admin-pruebas"));
        assert!(disk.contains("$argon2id$"));
        drop(auth);
        let auth = Auth::abrir(&f.dir, Some(("otro", "password-ignorado"))).unwrap();
        assert!(auth.autenticar(token).await.is_err());
        assert_eq!(auth.listar(entrar(&auth).await).await.unwrap().len(), 1);
    }
    #[tokio::test]
    async fn vencimiento_logout_cambio_password_y_ultimo_administrador() {
        let f = Fixture::new();
        let auth = f.open();
        let token = entrar(&auth).await;
        assert!(
            auth.editar(
                token.clone(),
                "admin".into(),
                EditarUsuario {
                    rol: Rol::Lectura,
                    activo: true,
                    password: None
                }
            )
            .await
            .is_err()
        );
        let expired = entrar(&auth).await;
        auth.0
            .lock()
            .unwrap()
            .sesiones
            .get_mut(&expired)
            .unwrap()
            .vence = Instant::now() - Duration::from_secs(1);
        assert!(auth.autenticar(expired).await.is_err());
        let closed = entrar(&auth).await;
        auth.logout(closed.clone()).await.unwrap();
        assert!(auth.autenticar(closed).await.is_err());
        auth.password(
            token.clone(),
            CambiarPassword {
                password_actual: "password-admin-pruebas".into(),
                password_nuevo: "password-nuevo-pruebas".into(),
            },
        )
        .await
        .unwrap();
        assert!(auth.autenticar(token).await.is_err());
        assert!(
            auth.login(Login {
                usuario: "admin".into(),
                password: "password-admin-pruebas".into()
            })
            .await
            .is_err()
        );
        assert!(
            auth.login(Login {
                usuario: "admin".into(),
                password: "password-nuevo-pruebas".into()
            })
            .await
            .is_ok()
        );
    }
    #[tokio::test]
    async fn limita_intentos_y_revoca_cambio_rol_desactivacion() {
        let f = Fixture::new();
        let auth = f.open();
        let admin = entrar(&auth).await;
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
        let user = auth
            .login(Login {
                usuario: "vendedor".into(),
                password: "password-vendedor-pruebas".into(),
            })
            .await
            .unwrap()
            .token;
        assert!(auth.listar(user.clone()).await.is_err());
        auth.editar(
            admin.clone(),
            "vendedor".into(),
            EditarUsuario {
                rol: Rol::Lectura,
                activo: false,
                password: None,
            },
        )
        .await
        .unwrap();
        assert!(auth.autenticar(user).await.is_err());
        assert!(
            auth.login(Login {
                usuario: "vendedor".into(),
                password: "password-vendedor-pruebas".into()
            })
            .await
            .is_err()
        );
        for _ in 0..5 {
            assert_eq!(
                auth.login(Login {
                    usuario: "ausente".into(),
                    password: "password-incorrecto".into()
                })
                .await
                .unwrap_err()
                .status,
                axum::http::StatusCode::UNAUTHORIZED
            );
        }
        assert_eq!(
            auth.login(Login {
                usuario: "ausente".into(),
                password: "password-incorrecto".into()
            })
            .await
            .unwrap_err()
            .status,
            axum::http::StatusCode::TOO_MANY_REQUESTS
        );
    }
    #[tokio::test]
    async fn almacenamiento_invalido_no_reinicia_cuentas_y_fallo_bloquea() {
        let f = Fixture::new();
        let auth = f.open();
        let admin = entrar(&auth).await;
        fs::create_dir(f.dir.join("usuarios.tmp")).unwrap();
        assert!(
            auth.crear(
                admin.clone(),
                NuevoUsuario {
                    usuario: "lector".into(),
                    password: "password-lector-pruebas".into(),
                    rol: Rol::Lectura
                }
            )
            .await
            .is_err()
        );
        assert!(auth.autenticar(admin).await.is_err());
        drop(auth);
        fs::write(f.dir.join("usuarios.json"), "{}").unwrap();
        assert!(Auth::abrir(&f.dir, Some(("admin", "password-admin-pruebas"))).is_err());
    }
}
