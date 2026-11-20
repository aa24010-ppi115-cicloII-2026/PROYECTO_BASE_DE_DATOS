# Ferretería El Progreso

## Presentación del proyecto

La exposición está en [`presentacion/`](presentacion/):
[PowerPoint editable](presentacion/El_Progreso.pptx),
[presentación HTML autónoma](presentacion/El_Progreso.html) y
[presentación PDF](presentacion/El_Progreso.pdf).
El [guion en Word](presentacion/Guion_El_Progreso.docx) y
su [versión PDF](presentacion/Guion_El_Progreso.pdf) incluyen texto para exponer,
tiempos, indicaciones y preguntas posibles. Son 17 diapositivas para unos 15 minutos.
Para usar el HTML, descargarlo y abrirlo en el navegador; funciona sin internet.
Las cifras de pruebas corresponden a resultados documentados, no a una nueva
ejecución. Consultar [las instrucciones](presentacion/LEEME.txt).

Proyecto académico de inventario y cotizaciones de la UES.
La base principal es CouchDB. La API Rust permite gestionar productos y movimientos,
consultar existencias e historial, detectar stock mínimo y emitir cotizaciones con
precios conservados. La primera interfaz TypeScript permite iniciar sesión y
gestionar productos, inventario y cotizaciones. Las cotizaciones guardadas se pueden descargar como PDF.

## Abrir las pantallas

En una instalación ya preparada, desde la raíz del repositorio:

```bash
docker compose up -d --build
```

En la PC de Rodrigo abrir **http://127.0.0.1:4174** (`FRONTEND_PORT=4174` en
`.env`; el puerto predeterminado de una instalación nueva es 4173).
Este comando incluye frontend, API y ambas
instancias CouchDB. Para una computadora nueva primero ejecutar
`python3 scripts/iniciar_local.py`, que prepara cuentas, bases e índices.
La [guía de Docker](docs/DOCKER_FRONTEND.md) explica el orden, los puertos y
cómo pasar del servidor Node anterior al contenedor sin conflictos.
**Estado:** imagen construida por Rodrigo y frontend saludable en Docker. Se
comprobó `/health` en 4174 y las pantallas de ambos idiomas con una API simulada.

El diseño aprobado combina gris y grafito, acciones moradas y acentos amarillos,
con textos más legibles. Las capturas están en
[IDENTIDAD_VISUAL.md](docs/IDENTIDAD_VISUAL.md). Para aplicar cambios de estilos
a un contenedor ya construido, ejecutar `docker compose up -d --build frontend`.

Las pantallas permiten elegir **Español / English** y **Claro / Oscuro** arriba a
la derecha. La [guía de idiomas](docs/IDIOMAS.md) explica las traducciones,
persistencia, conservación de formularios y PDF en el idioma elegido.

Para desarrollar con Node directamente, con el backend encendido en 3010:

```bash
cd frontend
npm ci
npm run dev
```

Este modo usa también el 4173: no ejecutar ambos servidores en el mismo puerto.
Las cuentas de acceso son las de la aplicación. Las credenciales bootstrap del
`.env` solo sirven para crear la primera cuenta; si cambiaste la contraseña,
utiliza la actual. Las claves de CouchDB corresponden a otro servicio.

Después del primer acceso, **Mi cuenta** permite elegir una contraseña personal.
Los administradores crean y gestionan cuentas desde **Usuarios**. La contraseña
de `.env` no cambia al actualizarla en la web: se utiliza la nueva para entrar.
Consultar [la guía de cuentas personales](docs/USUARIOS.md).

La [guía del frontend](docs/FRONTEND.md) explica los requisitos, comandos, pantallas,
sesiones y pruebas en orden. El backend completó sus 33 pruebas, permisos,
indisponibilidad remota, reinicios y respaldo/restauración; el frontend pasó
18 pruebas del cliente, incluidas 5 del PDF y 3 de cuentas, y comprobaciones en navegador contra la API real.

También se comprobó paginación con 61 productos ficticios, recuperación de una
edición con revisión antigua y una respuesta de búsqueda retrasada. Véase
[PRUEBAS_FRONTEND.md](docs/PRUEBAS_FRONTEND.md). Para repetir con la contraseña
actual: `python3 scripts/verificar_frontend.py --usuario admin --pedir-password`.

Para descargar: **Cotizaciones → Ver detalle → Descargar PDF**. La
[guía de cotizaciones PDF](docs/COTIZACIONES_PDF.md) explica los datos utilizados,
los recursos locales y las comprobaciones.

## Punto de avance — 26 de octubre de 2026

1. **Entorno del prototipo:** CouchDB local y réplica simulada en Docker; PostgreSQL
   opcional para la comparación pendiente de revisión docente.
2. **Modelo y ejemplos completados:** cuatro productos, tres movimientos y una
   cotización, con índices y replicación configurados.
3. **API Rust:** catálogo, inventario, cotizaciones y cuentas individuales implementados.
   Incluye entradas, salidas, historial, existencias, alertas y roles por usuario.
   Las cotizaciones calculan totales, conservan precios y vigencia y admiten reintentos.

El módulo de inventario conserva un diario persistente para resolver escrituras
inciertas antes de aceptar otra operación. Repetir el mismo ID y contenido devuelve
el movimiento original. Se rechazan salidas sin existencias y reutilizar un ID con
otro contenido. La garantía requiere un único escritor local y conservar su volumen;
no admite ventas simultáneas desde la réplica remota. Véase [API](docs/API.md).

La API 0.4.0 está encendida en Docker. Incluye edición de catálogo con control de
revisión, cuentas individuales y roles administrador/vendedor/lectura. Las
contraseñas se guardan como hash Argon2id; las sesiones vencen y pueden revocarse.

Pasaron 33 pruebas Rust, formato y Clippy. También comprobé el login, permisos,
consultas y cierre de sesión por HTTP. Los datos originales siguen intactos: cuatro
productos, tres movimientos, una cotización y las mismas 95 bolsas de cemento.

**El paso 3 quedó completado en este corte.** La primera interfaz TypeScript se
añadió el 17 de noviembre y la descarga PDF se incorporó el 18 de noviembre.

Para iniciar sesión como administrador usa el usuario `admin` y la contraseña de
`API_BOOTSTRAP_PASSWORD` en `.env`. Cambia la contraseña desde `/api/auth/password`
cuando estés listo; el valor de bootstrap solo crea la primera cuenta.

Se conserva la decisión de preparar datos e índices directamente en CouchDB,
sin volver a añadir al proyecto los scripts de carga de un solo uso.

## Encender y detener

### Preparar una computadora nueva

Desde la carpeta del repositorio, con Python 3, Docker y Compose disponibles:

```bash
python3 scripts/iniciar_local.py
```

El script crea `.env` con contraseñas aleatorias si no existe y conserva uno ya
preparado. Utiliza el formato simple `CLAVE=valor` de `.env.example`, sin comillas
ni expansiones. Arranca las dos instancias CouchDB, crea las bases internas y
`ferreteria`, prepara la cuenta de servicio como miembro y los tres índices que
requiere la API. Configura replicación continua de local a remoto usando los
nombres de servicio de Compose. No carga productos ni movimientos de ejemplo.

Después construye y arranca la API y el frontend y comprueba salud, login, perfil, listado de
productos, listado de cotizaciones y logout. Una configuración de replicación
existente diferente detiene la preparación sin sobrescribirla. Tampoco cambia
contraseñas de cuentas existentes. La comprobación de login usa la contraseña
de bootstrap por defecto. Si ya la cambiaste, usa `--usuario admin --pedir-password`
para introducir la actual de forma oculta, sin modificar `.env`.

Las credenciales permanecen en `.env`, excluido de Git, y en el documento de
replicación protegido por CouchDB. No compartas esos archivos/documentos.
Configurar la replicación no verifica su convergencia: queda comprobarla con un
flujo de datos. Las pruebas Rust y los flujos de escritura se verifican aparte.

Para comprobar o detener los servicios:

```bash
docker compose ps
docker compose logs --tail=80 api
docker compose stop
```

No uses `docker compose down -v`: elimina los datos persistidos.

Para comprobar pruebas Rust, permisos, indisponibilidad de la réplica, reinicios
y respaldo/restauración en un entorno separado:

```bash
python3 scripts/verificar_backend_local.py
```

Este comando utiliza datos ficticios, pausa brevemente los servicios de la
ferretería y guarda el informe y respaldo privados en `backups/`. Consulta
[el registro de instalación y verificación](docs/INSTALACION_LOCAL.md) para conocer
los pasos, los resultados ya comprobados y las verificaciones aún pendientes.

### Arranques posteriores

```bash
docker compose up -d --build
```

Este comando construye lo que cambió y enciende frontend, API Rust y CouchDB local
y remoto en segundo plano. Consultar los registros con `docker compose logs`;
para apagarlos conservando sus datos usar `docker compose stop`.

```bash
docker compose ps -a
docker compose stop
```

Las bases, documentos, índices y configuraciones de replicación ya se crearon
directamente en CouchDB. Se conservan en los volúmenes de Docker; no hay un script
que vuelva a crearlos en cada arranque. No uses `docker compose down -v`: elimina
los volúmenes y sus datos.

## API de productos, inventario y cotizaciones

Abre http://localhost:3000/health para comprobar la conexión de la API con la base.
La primera vez, `.env` incluye `API_BOOTSTRAP_USER` y `API_BOOTSTRAP_PASSWORD` para
crear la cuenta administradora. Luego inicia sesión en `POST /api/auth/login`; la
respuesta contiene un token válido por 8 horas. Envía ese token como
`Authorization: Bearer ...` a las rutas. Un administrador gestiona cuentas en
`/api/usuarios`, asignando roles `administrador`, `vendedor` o `lectura`.

Consulta la [guía de la API](docs/API.md) para las rutas, ejemplos de peticiones,
validaciones y explicación de los archivos Rust. Tras modificar código, reconstruye
con `docker compose up --build`.

## Abrir la base

- Local: http://localhost:5984/_utils/
- Remoto simulado: http://localhost:5985/_utils/

Entra con `COUCHDB_USER` y `COUCHDB_PASSWORD` del archivo oculto `.env`.
Ambas instancias están en esta computadora; la segunda todavía no está alojada en
internet. Los puertos solo son accesibles desde esta computadora.

Abre **ferreteria** y después **All Documents**. Contiene datos ficticios:

| Tipo | Cantidad | Contenido |
|---|---:|---|
| Producto | 4 | Cemento, tubo PVC, pintura y cable |
| Movimiento | 3 | Entrada de 100 bolsas, salida de 5 y entrada de 100 metros de cable |
| Cotización | 1 | Cuatro productos, total $95.31 |

También aparecen tres documentos `_design/` que corresponden a índices de
búsqueda; no son productos ni movimientos. CouchDB almacena documentos JSON, no
tablas SQL. El campo `tipo` distingue productos, movimientos y cotizaciones.

La base **ferreteria_demo** conserva los tres ejemplos antiguos de infraestructura.
Las bases que comienzan por `_` son internas. `_replicator` contiene la configuración
persistente de replicación; no compartas su contenido, porque incluye credenciales.

El [modelo de datos](docs/MODELO_DATOS.md) explica los campos y las reglas.
La API ya valida productos, inventario y cotizaciones, y aplica los roles por cuenta.
La primera interfaz está en `frontend/`; véase [su guía](docs/FRONTEND.md).

## Archivos del proyecto

| Archivo | Para qué se conserva |
|---|---|
| `compose.yaml` | Encender servicios, conectar puertos y utilizar volúmenes |
| `.env` | Credenciales y puertos de esta computadora; no subir al repositorio |
| `.env.example` | Plantilla de configuración sin contraseñas |
| `infra/couchdb/single-node.ini` | Configuración de cada instancia de CouchDB |
| `docs/MODELO_DATOS.md` | Explicación del modelo y sus reglas |
| `docs/API.md` | Cómo utilizar la API y sus permisos |
| `backend/` | Código Rust, dependencias y construcción de la API |
| `.gitignore` | Excluir credenciales y respaldos del repositorio |

Los archivos de carga, ejemplos, esquemas y verificación usados en la preparación
se retiraron de la carpeta del proyecto después de cargar y comprobar los datos.
Su copia está fuera del proyecto, en `../RESPALDOS_FERRETERIA/`. Ese ZIP es un
respaldo de archivos de preparación, no un respaldo completo de la base de datos.

## PostgreSQL opcional para la comparación futura

La referencia relacional sigue pendiente de acuerdo con el docente y todavía no
implementa la API equivalente requerida para comparar arquitecturas. Para levantar
PostgreSQL como servicio auxiliar:

```bash
docker compose --profile comparacion up
```

Completa `POSTGRES_PASSWORD` en `.env` antes de usar esa opción.

- PostgreSQL: `localhost:5433`, base `ferreteria`, usuario `ferreteria_admin`.

Fauxton administra CouchDB. No hay sincronización entre PostgreSQL y CouchDB. Los
datos SQL de demostración ya existentes se conservan pero no se vuelven a cargar
por archivos de inicialización.

Para apagar solo las herramientas SQL conservando sus datos:

```bash
docker compose --profile comparacion stop postgres
```

Cambiar de perfil no apaga servicios que ya estaban funcionando. Los servicios SQL
no vuelven a arrancar automáticamente al reiniciar Docker.

## Si cambias de computadora

Copiar esta carpeta no copia las bases: los datos están en volúmenes Docker.
En una computadora nueva, completa `.env` a partir de `.env.example` y restaura un
respaldo de las bases si necesitas conservar las operaciones anteriores. Para un
entorno vacío, `python3 scripts/iniciar_local.py` prepara bases, cuenta de servicio,
permisos, índices y replicación. `docker compose up` por sí solo no realiza esa
preparación y ninguno de los dos comandos restaura los datos del otro equipo.

Cambiar una contraseña en `.env` no actualiza todas las credenciales guardadas:
también deben actualizarse las cuentas persistidas y los documentos de replicación
según el servicio. Antes de migrar versiones o volúmenes, prepara un respaldo.

## Comprobación realizada

Se insertaron ocho documentos en `ferreteria` local y se verificó su contenido en
la réplica remota, sin conflictos. Se probaron las consultas de productos,
movimientos y cotizaciones y sus índices. El ejemplo deja 95 bolsas de cemento y
una cotización de $95.31. Esto comprueba la carga y replicación de los datos de ejemplo.

Las 33 pruebas Rust (15 unitarias y 18 de integración) cubren catálogo, permisos,
validaciones, doble salida simultánea, diez reintentos sin duplicados, pérdida de
respuesta, cancelación, recuperación al reiniciar, historial paginado, conflictos,
fracciones y fallos del diario. Usan un servidor temporal de prueba y no modifican
tus bases. La indisponibilidad del servicio remoto, su reconexión y los reinicios
se comprobaron el 17 de noviembre; véase [el registro local](docs/INSTALACION_LOCAL.md).
Las pruebas de cotizaciones cubren redondeo, límites, permisos, conservación de
precios, reintentos y paginación.
