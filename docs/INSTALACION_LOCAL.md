# Instalación y comprobación de la ferretería en la PC de Rodrigo

Registro iniciado el 17 de noviembre de 2026. Actualizado con Docker, idiomas,
cuentas, PDF y el diseño aprobado en grafito, morado y amarillo industrial.

**Resultado final de las comprobaciones del backend: correcto.** La ejecución
`verificacion-20261117T212830Z-0e63c5` completó pruebas, permisos, desconexión,
reinicios y respaldo con restauración aislada. El informe no registra limpieza pendiente.

Este documento sigue el orden en que se debe preparar y comprobar el proyecto.
Cada paso explica qué hacemos, para qué sirve, cómo se realiza y qué resultado
se verificó. Las correcciones se incluyen en el paso correspondiente.
Los pasos pendientes están identificados; describirlos no significa haberlos ejecutado.

## Cómo utilizar este documento

Archivo principal: `docs/INSTALACION_LOCAL.md`, dentro de
`/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS`.

- **Computadora nueva:** seguir desde el paso 1; la preparación de CouchDB debe
  hacerse antes del arranque habitual.
- **Uso diario:** consultar el paso 12 para encender y detener Docker.
- **Pantallas y diseño:** pasos 14–18; PDF en el 20, cuentas en el 21, pruebas
  adicionales en el 22, Docker en el 24 e idiomas en el 25.
- **Publicaciones y cambios recientes:** paso 26 para Docker/idiomas y paso 27
  para el diseño en grafito y su publicación. Pendientes reales en el 28.

| Referencia actual | Valor |
|---|---|
| Proyecto y rama de Rodrigo | Ferretería El Progreso, `cortez`. |
| Web Docker en esta PC | `http://127.0.0.1:4174`. |
| Vista Node del diseño nuevo | `http://127.0.0.1:4173`. |
| API en esta PC | `http://127.0.0.1:3010`. |
| Acceso | Cuenta personal de la aplicación; Rodrigo confirmó su ingreso. |
| Apariencia de los archivos actuales | Grafito, gris, morado y acentos amarillos; claro/oscuro y español/inglés. |
| Validación del cliente | 18 pruebas del cliente; seis grupos de pruebas de idiomas con API simulada. |
| Respaldo | Copia anterior verificada; actualización y copia externa pendientes. |

La revisión del CSS servido en 4174 confirmó que el contenedor aún conserva la
paleta anterior. Para aplicar el diseño nuevo se reconstruye el frontend, como
explica el paso 27. Publicar código en GitHub no reconstruye ese contenedor.
Las secciones conservan los resultados de cada etapa: los errores y limitaciones
de las primeras versiones se identifican como históricos, junto con su corrección.

## 1. Entender qué vamos a poner en funcionamiento

El objetivo inicial es ejecutar y comprobar el backend de Ferretería El Progreso.
El backend es el programa que aplica las reglas y guarda la información. Al
comenzar no incluía las pantallas; su incorporación se explica desde el paso 14.

| Parte | Para qué sirve |
|---|---|
| Git | Descarga el código y conserva el historial de cambios. |
| Python 3 | Ejecuta los scripts de preparación y comprobación. |
| Docker | Ejecuta los servicios en contenedores. |
| Docker Compose | Organiza contenedores, red, puertos y volúmenes del proyecto. |
| CouchDB local | Guarda productos, movimientos y cotizaciones como documentos JSON. |
| CouchDB remoto simulado | Recibe una copia de los datos; también está en esta PC. |
| API Rust | Recibe solicitudes, valida permisos y operaciones y trabaja con CouchDB. |
| Frontend TypeScript y Node.js | Presenta las pantallas y conecta sus solicitudes con la API; también se ejecuta en Docker. |
| Volúmenes Docker | Conservan la información cuando detenemos los contenedores. |

Durante los pasos de preparación del backend no se instaló un frontend. Abrir
la dirección de la API muestra JSON, un formato de datos, en lugar de formularios
o botones. Las nuevas pantallas se abren en otra dirección, indicada en el paso 16.

## 2. Revisar las herramientas antes de comenzar

**Qué hacemos y para qué:** comprobar las herramientas necesarias antes de descargar
imágenes, preparar bases o ejecutar pruebas.

Para revisar las versiones y el acceso a Docker:

```bash
git --version
python3 --version
docker --version
docker compose version
docker ps
```

Los primeros cuatro comandos muestran las versiones. `docker ps` comprueba que
la terminal puede consultar Docker y muestra los contenedores encendidos.

**Resultado observado:** Git, Python 3, Docker y Compose están disponibles. Se
registraron Git 2.43.0, Docker 29.7.2 y Compose v5.5.0. La terminal de Rodrigo
pudo crear y arrancar los contenedores. La sesión del asistente tiene restricciones:
puede realizar algunas consultas, pero falló al crear contenedores temporales.
Por eso los scripts completos se ejecutan desde la terminal de Rodrigo.

El Rust instalado directamente en la PC es 1.93.1, mientras que el proyecto exige
1.98. La compilación y las pruebas se realizan dentro de Docker con Rust 1.98.1;
no se cambió el Rust de la PC.

## 3. Descargar el repositorio y preparar una rama de trabajo

**Qué hacemos y para qué:** obtener el código y su historial, y trabajar en una
rama local para la preparación.

Repositorio: https://github.com/aa24010-ppi115-cicloII-2026/PROYECTO_BASE_DE_DATOS

El primer intento de `git clone` falló por resolución de nombre desde la sesión
del asistente. La descarga se completó con esta secuencia, partiendo de
`/home/rodrigo/Documentos/Bases de datos`:

```bash
git init PROYECTO_BASE_DE_DATOS
cd PROYECTO_BASE_DE_DATOS
git remote add origin https://github.com/aa24010-ppi115-cicloII-2026/PROYECTO_BASE_DE_DATOS.git
git fetch origin main
git switch -c main --track origin/main
git switch -c preparacion-local
git branch -m cortez
```

| Comando | Qué hace |
|---|---|
| `git init ...` | Crea la carpeta y el repositorio Git local. |
| `cd ...` | Entra en esa carpeta. |
| `git remote add origin ...` | Registra la dirección del repositorio de GitHub. |
| `git fetch origin main` | Descarga el historial y el código de la rama remota. |
| `git switch -c main --track origin/main` | Deja la rama local siguiendo a la rama remota. |
| `git switch -c preparacion-local` | Crea la rama para nuestro trabajo de preparación. |
| `git branch -m cortez` | Renombra esa rama a `cortez`, el nombre elegido por Rodrigo, conservando sus commits. |

**Resultado verificado:** se descargó el commit
`1459af0145c26fae322b3289484914cbf004f25f`. Los cambios de preparación están en
`cortez`, creada inicialmente como `preparacion-local` y renombrada después a
petición de Rodrigo. El cambio de nombre se incluye en este paso para mantener
las instrucciones de ramas juntas. En esa etapa todavía no se había publicado
la rama; las publicaciones posteriores se registran en los pasos 13, 19, 23, 26 y 27.
Esta secuencia registra la descarga realizada; no hay que repetirla en la carpeta existente.

## 4. Configurar credenciales y puerto antes del arranque

**Qué hacemos y para qué:** proporcionar las contraseñas que necesitan los servicios
y elegir un puerto disponible para acceder a la API desde la PC.

Se creó `.env` a partir de `.env.example`, con contraseñas aleatorias y permisos
`600`: únicamente el propietario puede leerlo y escribirlo. Git excluye `.env`.
El script `scripts/iniciar_local.py` también puede crearlo si todavía no existe;
conserva uno ya preparado. Utiliza el formato simple `CLAVE=valor`, sin comillas
ni expansiones, y no requiere paquetes Python adicionales.

| Cuenta | Para qué sirve |
|---|---|
| `COUCHDB_USER` | Administración de CouchDB: bases, permisos e índices. |
| `COUCHDB_API_USER` | Cuenta de servicio que permite a la API trabajar con la base. |
| `API_BOOTSTRAP_USER` | Primera cuenta administradora para iniciar sesión en la aplicación. |

Las contraseñas se guardan en `.env`; este documento no las reproduce.
La contraseña de bootstrap crea la primera cuenta. Cambiarla después en `.env`
no cambia automáticamente la contraseña ya guardada por la aplicación.

### Corrección incorporada: elegir el puerto 3010

En el primer arranque se encontró este error:

```text
failed to bind host port 127.0.0.1:3000/tcp: address already in use
```

Se confirmó la ocupación con:

```bash
ss -ltnp 'sport = :3000'
```

El comando muestra quién escucha en el puerto 3000. Se cambió en `.env`:

```dotenv
API_PORT=3010
```

Antes del cambio, una consulta HTTP al 3010 no encontró un servicio escuchando.
Después, el arranque confirmó que Docker pudo reservar ese puerto. Dentro del
contenedor la API utiliza 3000; desde la PC se accede por 3010. No se detuvo el
programa que ya utilizaba 3000. Esta configuración se coloca aquí para que, al
seguir la guía, el puerto se elija antes de intentar arrancar.

## 5. Descargar las imágenes y preparar CouchDB

**Qué hacemos y para qué:** arrancar las bases y preparar lo que necesita la API
antes de ponerla en funcionamiento.

Desde la terminal de Rodrigo se ejecutó:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS"
python3 scripts/iniciar_local.py
```

`cd` entra en el proyecto. `python3` ejecuta el script de preparación. Este comando
abarca también el arranque y las comprobaciones del paso 6; no se ejecuta de nuevo
para cada explicación interna.

El script primero valida Compose y enciende las dos instancias CouchDB. Luego:

1. Crea las bases internas y la base `ferreteria` si no existen.
2. Prepara la cuenta de servicio y la incorpora como miembro de `ferreteria`.
3. Crea los índices que necesitan las consultas de productos, movimientos y cotizaciones.
4. Configura la replicación continua desde la instancia local hacia la remota simulada.

**Resultado verificado:** se descargó `couchdb:3.5.3`, se creó la red del proyecto
y se crearon los contenedores y sus volúmenes. Ambos servicios quedaron saludables.
Esta preparación no cargó productos ni movimientos de ejemplo.

Las interfaces de administración de CouchDB, llamadas Fauxton, son:

- Local: http://localhost:5984/_utils/.
- Remota simulada: http://localhost:5985/_utils/.

Usan `COUCHDB_USER` y `COUCHDB_PASSWORD` de `.env`. No compartir el contenido
administrativo de `_replicator`, porque contiene credenciales de replicación.
Configurar la réplica todavía no demuestra que haya copiado datos: eso se comprueba en el paso 8.

## 6. Compilar, arrancar y comprobar la salud de la API

**Qué hacemos y para qué:** convertir el código Rust en un programa ejecutable,
encenderlo y comprobar su conexión con la base local.

El mismo script del paso 5 construye la imagen de la API. Utiliza Rust
`1.98.1-trixie` para compilar y `debian:trixie-slim` para la imagen final.
Dentro de Docker se ejecuta:

```bash
cargo build --release --locked
```

`cargo build` compila; `--release` prepara una versión optimizada y `--locked`
utiliza las dependencias fijadas en `Cargo.lock`. No es necesario ejecutar ese
comando directamente en la terminal de la PC.

**Resultado verificado:** la construcción inicial tardó aproximadamente 401 segundos.
Tras corregir el puerto y volver a ejecutar el script, Docker reutilizó las capas
construidas y esa construcción tardó aproximadamente 1.1 segundos. La API arrancó.
El script comprobó login, perfil, catálogo, cotizaciones y logout.

También se ejecutaron estas consultas:

```bash
curl -fsS http://127.0.0.1:3010/health
docker ps --format '{{.Names}}\t{{.Ports}}\t{{.Status}}'
```

`curl` consulta la salud de la API. `docker ps` muestra nombres, puertos y estado
de los contenedores. La respuesta de salud fue:

```json
{"couchdb":"ok","status":"ok"}
```

Los tres contenedores figuraron saludables. Rodrigo también abrió la dirección
principal y `/health` desde el navegador. Las direcciones son:

- Identificación de la API: http://localhost:3010/.
- Salud y acceso a CouchDB local: http://localhost:3010/health.

La salud confirma conexión con la base local; por sí sola no comprueba la réplica.

## 7. Comprobar inventario y cotizaciones con datos ficticios

**Qué hacemos y para qué:** verificar operaciones reales de la API y sus reglas.

Se inició una sesión administradora por `POST /api/auth/login`, leyendo la
contraseña de `.env` sin imprimirla. Se utilizó `curl --config` con archivos
protegidos en un directorio temporal y cabeceras `Authorization: Bearer ...`.
Al terminar se cerró la sesión y se eliminaron esos archivos temporales.

Antes de interpretar las cantidades: la API representa el dinero en centavos y
las cantidades en milésimas de la unidad. Por tanto, 25 significa $0.25 y 1000
significa una unidad de inventario.

**Resultados verificados, en el orden de la comprobación:**

| Operación | Resultado |
|---|---|
| Crear producto con `POST /api/productos` | HTTP 201: `DEMO-PC-20261117`, unidad `unidad`, precio $0.25 y mínimo 2 unidades. |
| Registrar entrada con `POST /api/movimientos` | HTTP 201: inventario inicial de 10 unidades. |
| Registrar salida con `POST /api/movimientos` | HTTP 201: venta ficticia de 3 unidades. |
| Intentar sacar otras 8 unidades | HTTP 409, `stock_insuficiente`: rechazo correcto. |
| Emitir con `POST /api/cotizaciones` | HTTP 201: 2 unidades a $0.25, total $0.50 y vigencia de 7 días. |
| Consultar `/api/productos/DEMO-PC-20261117/existencias` | HTTP 200: saldo de 7000 milésimas, equivalente a 7 unidades, y 2 movimientos. |
| Consultar `/api/productos/DEMO-PC-20261117/movimientos` | HTTP 200: los dos movimientos aceptados. |
| Cerrar sesión con `POST /api/auth/logout` | HTTP 204: cierre correcto. |

El producto, la entrada, la salida y la cotización permanecen como datos ficticios
de comprobación. No se borró el historial de inventario. Los cuerpos JSON y reglas
de las solicitudes están explicados en [API.md](API.md).

## 8. Comprobar que esos datos llegaron a la réplica

**Qué hacemos y para qué:** comparar lo guardado localmente con lo recibido por la
segunda instancia, en lugar de asumir que configurar la replicación es suficiente.

Se consultó con autenticación de administrador en CouchDB remoto, puerto 5985:

```text
GET /ferreteria/_all_docs?include_docs=true
```

Esta es una ruta HTTP, no un comando para pegar directamente en Bash.
Devuelve los documentos de la base para poder compararlos.

También se consultó en CouchDB local, puerto 5984:

```text
GET /_scheduler/docs/_replicator/ferreteria-local-a-remoto
```

La segunda ruta muestra el estado de la tarea de replicación.

**Resultado verificado:** los documentos del producto, entrada, salida y cotización
coincidieron completos con las respuestas de la API, incluidos identificadores y
revisiones. La tarea estaba en `running`, con `error_count: 0` y `changes_pending: 0`.
Esto verifica la réplica de esos datos dentro de esta PC. La indisponibilidad y
reconexión del servicio remoto todavía requieren la prueba del paso 10.

## 9. Ejecutar las pruebas Rust y revisar formato y Clippy

**Qué hacemos y para qué:** comprobar automáticamente la lógica, el formato del
código y los avisos de análisis estático antes de continuar con las pruebas de operación.

Se añadió un verificador completo que empieza por esta etapa y continúa con el paso 10:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS"
python3 scripts/verificar_backend_local.py
```

La compilación inicial puede tardar varios minutos. El detalle de esta etapa se
guarda en `rust-checks.log`, dentro de la carpeta privada anunciada al comenzar.
Para ver ese archivo desde otra terminal se utiliza `tail -f` seguido de su ruta.
`Ctrl+C` en esa segunda terminal deja de mostrar el registro; no detiene el
verificador que está ejecutándose en la primera terminal.

### Preparar las herramientas antes de utilizarlas

El script corregido ejecuta dentro del contenedor, en este orden:

```bash
rustup component add rustfmt clippy
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
```

| Comando | Para qué sirve |
|---|---|
| `rustup component add rustfmt clippy` | Instala las herramientas que necesitan las dos últimas comprobaciones. |
| `cargo test --locked` | Ejecuta las pruebas con las dependencias fijadas. |
| `cargo fmt --all -- --check` | Comprueba el formato sin modificar el código. |
| `cargo clippy --locked --all-targets -- -D warnings` | Analiza el código y considera cualquier aviso como fallo. |

Estos comandos los ejecuta el script dentro de Docker; no cambian el Rust de la PC.
La compilación y dependencias se conservan en volúmenes de verificación para reutilizarlas.

### Resultado observado y corrección de esta etapa

En la primera ejecución de Rodrigo se confirmaron **33 pruebas correctas: 15
unitarias y 18 de integración**. El registro está en:

```text
backups/verificacion-20261117T212047Z-f683d7/rust-checks.log
```

Después, la comprobación de formato se detuvo porque faltaba `rustfmt` en la imagen.
El script había supuesto que venía instalado. Se corrigió añadiendo la preparación
de `rustfmt` y Clippy antes de ejecutar las comprobaciones, como muestra la secuencia anterior.

**Estado al cierre de esta revisión:** las 33 pruebas pasaron; formato y Clippy
también pasaron al repetir el verificador corregido. El informe de la primera
ejecución permanece `incompleto` como registro del fallo de preparación; la
ejecución `verificacion-20261117T212830Z-0e63c5` terminó con resultado `correcto`.

## 10. Verificar permisos, desconexión y reinicios — completado

**Qué hicimos y para qué:** comprobar el backend en funcionamiento con diferentes
roles y con interrupciones de sus servicios. El mismo verificador del paso 9
continuó automáticamente después de pasar las comprobaciones anteriores.

| Orden | Acción realizada | Resultado comprobado |
|---|---|---|
| 1 | Crear un producto y cuentas ficticias con nombres únicos. | Registros identificados para esta ejecución. |
| 2 | Probar administrador, vendedor y lectura. | Operaciones autorizadas aceptadas y las prohibidas rechazadas con HTTP 403. |
| 3 | Registrar movimientos y cotización; repetir solicitudes. | Saldos y total correctos, sin duplicados por reintento. |
| 4 | Detener únicamente CouchDB remoto y registrar una entrada local. | La API siguió saludable y conservó la nueva operación. |
| 5 | Reencender CouchDB remoto y esperar la sincronización. | Todos los documentos locales y remotos coincidieron, sin cambios pendientes. |
| 6 | Reiniciar la API y ambas instancias CouchDB. | Persistieron producto, historial, saldo y cotización; la sesión anterior fue revocada. |
| 7 | Desactivar las cuentas ficticias. | Ambas cuentas quedaron inactivas. |

El script conserva los registros ficticios de inventario para no borrar su historial.
Detener la instancia remota simula indisponibilidad de ese servicio; no representa
por sí solo un corte de internet entre sedes reales.

En esta ejecución se creó el producto ficticio `TEST-PC-7A435ADA72`. Las entradas
fueron de 10 y 2 unidades; la salida fue de 3: quedó un saldo de **9 unidades** y
tres movimientos. La entrada de 2 se aceptó mientras CouchDB remoto estaba
detenido. Al reencenderlo, todos los documentos coincidieron y quedaron cero
cambios pendientes. La cotización fue de **$0.50** y se conservó tras el reinicio.
La sesión anterior quedó invalidada y las dos cuentas de prueba se desactivaron.

## 11. Crear un respaldo y comprobar su restauración — completado

**Qué hicimos y para qué:** verificar que podemos recuperar tanto las bases como
el estado persistente de la API. Guardar un archivo no basta: hay que restaurarlo
y comprobar su contenido.

Esta etapa se ejecutó dentro del mismo verificador, en este orden:

1. Esperar que la réplica coincida con la base local.
2. Detener la API y después las dos bases para evitar escrituras durante la copia.
3. Copiar los tres volúmenes y conservar la configuración y hashes SHA-256.
4. Reencender los servicios originales y comprobar que responden.
5. Restaurar las copias en volúmenes, red y contenedores nuevos, con puertos
   asignados automáticamente y accesibles solo desde esta PC.
6. Comprobar el login, inventario, cotización y todos los documentos restaurados.
7. Retirar únicamente el entorno temporal de restauración y sus volúmenes.

Los volúmenes originales se conservan. El proyecto original nunca debe recibir
el comando de eliminación de volúmenes usado para limpiar el entorno temporal.

**Resultado comprobado:** la copia se restauró en el proyecto temporal
`ferreteria-restore-543f287c27fa`. Su API y sus dos bases arrancaron saludables.
Se verificó el login, el saldo de 9 unidades, la misma cotización y la igualdad
de todos los documentos de ambas bases respecto de los originales.

Compose mostró avisos de que los volúmenes temporales ya existían: el verificador
los había creado antes para extraer las copias. El arranque y la comprobación
terminaron correctamente. Después se retiraron los tres contenedores temporales,
su red y sus tres volúmenes. Los servicios originales permanecieron saludables.

### Archivos generados y conservación del respaldo

Cada ejecución crea una carpeta privada en
`backups/verificacion-<fecha>-<identificador>/`. Los archivos aparecen conforme
se alcanzan las etapas correspondientes; una ejecución interrumpida al comienzo
no contiene todavía un respaldo de las bases.

| Archivo | Contenido |
|---|---|
| `resultado.json` | Resultado global y comprobaciones completadas, sin contraseñas. |
| `rust-checks.log` | Registro de pruebas Rust, formato y Clippy. |
| `api.tar` | Cuentas con hashes, diario y estado persistente de la API. |
| `couchdb-local.tar`, `couchdb-remoto.tar` | Copias en frío de las bases completas. |
| `manifest.json` | Volúmenes originales, imágenes y hashes de los archivos TAR. |
| `.env`, `compose.yaml`, `infra/` | Configuración necesaria para recuperar el entorno. |
| `restore-compose.json` | Configuración del entorno aislado de restauración. |

La carpeta de respaldo contiene credenciales y datos internos: utiliza permisos
privados y está excluida de Git. No compartirla públicamente. Una vez validada,
conservar una copia privada en otro dispositivo para cubrir la pérdida del disco.

El respaldo validado se encuentra en:

```text
backups/verificacion-20261117T212830Z-0e63c5/
```

Se comprobó que los tres archivos TAR coinciden con los hashes SHA-256 del
manifiesto, que la configuración necesaria está presente y que el directorio
tiene permisos `700`. No se ha realizado todavía una copia a otro dispositivo.

Si una etapa falla, el resultado queda como `incompleto`. El script intenta
reencender los servicios y retirar recursos temporales incluso si falla una prueba.
Si se corta forzosamente el proceso o se apaga la PC, revisar el estado y encender
los servicios desde la carpeta original con los comandos del paso 12.

## 12. Encender, consultar y detener el proyecto en el uso diario

**Qué hacemos y para qué:** administrar el proyecto después de la preparación sin
repetir la descarga del repositorio ni generar nuevas credenciales.

Desde la carpeta del proyecto:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS"
docker compose up -d --build
docker compose ps
```

`up -d --build` construye los cambios y enciende los servicios en segundo plano;
`ps` permite revisar su estado. La configuración actual incluye también el frontend.
Antes de migrar desde la web Node anterior, revisar el puerto y construir la imagen
siguiendo [DOCKER_FRONTEND.md](DOCKER_FRONTEND.md); la imagen ya se construyó y se comprobó saludable en el puerto 4174, guardado
en el `.env` privado. En una instalación nueva sigue siendo
necesaria la preparación inicial del paso 5.
Para detenerlos conservando los datos:

```bash
docker compose stop
```

No ejecutar `docker compose down -v` en el proyecto original: elimina sus volúmenes
y los datos persistidos. No es un comando de apagado habitual.

## 13. Estado de cierre y trabajo posterior

| Comprobación | Estado verificado al cierre de esta revisión |
|---|---|
| Preparación de CouchDB y arranque de la API por el puerto 3010 | Completada. |
| Login y consultas iniciales | Completados. |
| Inventario, rechazo por stock insuficiente y cotización de ejemplo | Comprobados con datos ficticios. |
| Réplica de los cuatro documentos de ejemplo | Comprobada, sin errores ni cambios pendientes en esa consulta. |
| Pruebas Rust | 33 correctas: 15 unitarias y 18 de integración. |
| Formato y Clippy | Completados sin fallos. |
| Permisos de administrador, vendedor y lectura en los flujos probados | Comprobados; accesos prohibidos rechazados con HTTP 403. |
| Indisponibilidad remota, reconexión y persistencia tras reinicios | Comprobadas; saldo de 9, historial y cotización conservados. |
| Respaldo y restauración aislada | Comprobados; documentos idénticos y hashes de las copias verificados. |
| Limpieza del entorno temporal y estado del proyecto original | Completada; API y ambas bases originales saludables. |

Las comprobaciones previstas del backend quedan completadas. Como cuidado del
respaldo, queda copiarlo a otro dispositivo privado; esa copia externa no se ha hecho.
El frontend se incorporó después de cerrar estas comprobaciones, como se explica
desde el paso 14. La incorporación del PDF se explica en el paso 20.
La API equivalente con PostgreSQL y las mediciones proceden del alcance escrito
original del repositorio; no se consideran una entrega obligatoria sin confirmar
ese alcance con el docente.

### Guardar la preparación en Git local

Después de completar las comprobaciones, se revisaron los cambios, la sintaxis
de los scripts y la exclusión de credenciales, respaldos y cachés de Python.
Se seleccionaron únicamente estos cinco archivos:

```bash
git add .gitignore README.md docs/INSTALACION_LOCAL.md scripts/iniciar_local.py scripts/verificar_backend_local.py
git commit -m "Prepara y verifica el backend local con respaldo y restauracion"
```

`git add` selecciona los archivos del cambio. `git commit` guarda una versión
en el historial de la rama local, cuyo nombre actual es `cortez`. El commit de los
avances es `070adf3`; cambiar el nombre de la rama lo conserva. No envía archivos a GitHub.
Las credenciales de `.env` y la carpeta `backups/` quedan fuera del commit.
La copia del respaldo a otro dispositivo no forma parte de este paso.

Posteriormente se publicó `cortez` en GitHub con `git push -u origin cortez` y se
verificó que el commit remoto coincidía con `b52b2fd`. Esa primera publicación
incluía la preparación del backend. La publicación del frontend descrito a
continuación se registra en el paso 19.

## 14. Definir las pantallas y su conexión con la API

**Qué hicimos y para qué:** revisar las rutas, datos y roles ya existentes antes
de construir los formularios. Se creó `frontend/` con TypeScript, HTML, CSS y un
servidor Node.js que entrega la web y reenvía sus solicitudes al backend.

La alternativa Node utiliza el **4173**, Docker en esta PC utiliza el **4174**
y la API mantiene el **3010**. El navegador
no recibe contraseñas de CouchDB. Las reglas y permisos siguen validándose en Rust.
El código pertenece únicamente a este proyecto de ferretería y a la rama `cortez`.

### Preparar la identidad visual antes de compilar

**Diseño vigente aprobado:** gris claro continuo y grafito para las superficies,
morado para la marca y las acciones, y amarillo industrial en detalles pequeños.
El acceso conserva su logo y herramientas; los textos tienen mayor tamaño y
contraste. Claro/oscuro comparten esta identidad. Los dos controles de
preferencias miden 112 × 40 píxeles en escritorio y 104 × 40 en móvil.
El paso 27 explica la última revisión y contiene la publicación correspondiente.

**Origen y revisiones anteriores del diseño:**

Se creó un logo para Ferretería El Progreso: una tuerca hexagonal con martillo y
escalones, en dorado sobre el verde de la interfaz. Se generó y refinó con la
herramienta integrada de imágenes y se guardó en
`frontend/assets/logo-el-progreso-v1.png`, con fondo transparente.

La marca compartida del acceso y de la barra lateral utiliza esa imagen junto al
nombre escrito en HTML; también se utiliza como icono de la pestaña. El proceso
de construcción copia el archivo a `dist/assets/` y el servidor lo entrega como
PNG. Se verificó su carga con HTTP 200 y se inspeccionó visualmente en el navegador.
Los detalles y prompts están en [IDENTIDAD_VISUAL.md](IDENTIDAD_VISUAL.md).
Esta explicación se coloca aquí, antes de la compilación, aunque el símbolo se
incorporó después de la primera versión de las pantallas.

**Primera revisión morada solicitada por Rodrigo:** aquella versión sustituyó el
verde por ciruela profundo, violeta y lavanda. El logo se presenta en blanco y
el dibujo de tres cuadrados se reemplaza por una composición tridimensional de
taladro, martillo, llave, cinta métrica y tuercas. La imagen generada se guarda en
`frontend/assets/herramientas-morado-v1.png`. La tarjeta de acceso, los botones y
el panel interior comparten la nueva paleta. Se reconstruyó la web y se comprobó
el acceso y catálogo con la API real, además de ambas vistas a 390 píxeles sin
desbordamiento. Las capturas de la guía se actualizaron. Los pasos funcionales y
los puertos permanecen iguales.

**Refinamiento posterior del acceso:** se eliminó la división morado/lila y se
utilizó un único fondo gris claro, con textos oscuros, tarjeta blanca y morado
solo en acentos. Se retiró el fondo de la ilustración mediante la herramienta
de imágenes para integrarla en el gris. El archivo es
`frontend/assets/herramientas-recorte-v1.png`. Los estilos del acceso se
reorganizaron en `frontend/src/login.css` y se eliminaron sus versiones previas
del CSS general. Se comprobó la construcción y las vistas de escritorio y
móvil de 390 píxeles, sin desbordamiento, y se actualizaron las capturas.

**Preferencias visuales, incorporadas el 18 de noviembre:** se añadieron temas
claro y oscuro. El botón está arriba a la derecha, tanto en acceso como en el
panel; la primera visita es clara y la elección se guarda en `localStorage`.
La inicialización se ejecuta antes del CSS y los estilos se organizan en
`frontend/src/themes.css`. El cambio no reconstruye los formularios ni borra lo
escrito. Se comprobaron ambos temas, su persistencia y las vistas móviles, además
de las pantallas y diálogos con la API real. Después se incorporó el selector
Español / English con traducciones completas de interfaz y PDF. Antes de
compilar, sus textos se preparan en `frontend/src/translations.ts` y su
comportamiento en `frontend/src/i18n.ts`; véase [IDIOMAS.md](IDIOMAS.md).
Los detalles de la identidad visual están en
[IDENTIDAD_VISUAL.md](IDENTIDAD_VISUAL.md).

## 15. Preparar las herramientas y compilar el frontend

**Qué hicimos y para qué:** comprobar Node.js y npm e instalar el compilador de
TypeScript antes de generar los archivos que usará el navegador.

```bash
node --version
npm --version
```

Se verificaron Node.js 24.21.0 y npm 11.19.0. Para una instalación habitual:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm ci
npm run build
```

`npm ci` instala las versiones fijadas de desarrollo: TypeScript 6.0.3 y
Playwright 1.62.1. En el modo Docker se instalan dentro de la imagen. En esta
sesión se utilizó su paquete oficial descargado a una caché temporal por las
restricciones del ejecutor y se comprobó su integridad contra npm. La dependencia
ya quedó instalada en esta PC. `npm run build` comprueba los tipos, compila el
código y copia HTML/CSS a `dist/`. La construcción pasó correctamente.

## 16. Encender y utilizar las pantallas

La forma actual de arranque está en el paso 12: Docker incluye la web. El
procedimiento anterior con Node se conserva como alternativa de desarrollo,
usando un solo servidor en el puerto 4173. Con el backend encendido, desde
la carpeta `frontend`:

```bash
npm run dev
```

Este comando compila y deja el servidor web ejecutándose. Abrir
**http://127.0.0.1:4173**. Para detener solo el frontend, pulsar `Ctrl+C` en esa
terminal. Los contenedores del backend seguirán encendidos. La web no recompila
automáticamente al guardar archivos: reconstruir y recargar después de cambios.

Al aparecer `ERR_CONNECTION_REFUSED`, se comprobó que la API del 3010 seguía
saludable y el frontend del 4173 estaba detenido. Se volvió a ejecutar
`npm run dev`: la web respondió HTTP 200 y su ruta `/health` confirmó la conexión
con CouchDB. En aquella versión el frontend necesitaba su propio proceso Node.js
y aún no existía en Compose. La integración actual y su comprobación
se detallan en [DOCKER_FRONTEND.md](DOCKER_FRONTEND.md).

Iniciar sesión con una cuenta de la aplicación. La cuenta inicial utiliza
`API_BOOTSTRAP_USER` y `API_BOOTSTRAP_PASSWORD` del `.env` privado, salvo que su
contraseña ya se haya cambiado. Las contraseñas de CouchDB son cuentas distintas.
El token se mantiene en memoria: recargar requiere iniciar sesión otra vez.

| Pantalla | Qué permite hacer |
|---|---|
| Productos | Buscar, filtrar activos/inactivos, recorrer páginas y, como administrador, crear y editar productos. |
| Inventario | Consultar saldo e historial por código; registrar movimientos según el rol. |
| Cotizaciones | Preparar líneas, elegir vigencia, emitir y consultar los precios guardados. |

La guía [FRONTEND.md](FRONTEND.md) desarrolla cada paso e incluye capturas de las
pantallas. Si se pierde una respuesta de movimiento o cotización, se conserva
su UUID y contenido en la misma pestaña; el botón **Confirmar operación** permite
reintentar sin duplicados. No se guardan contraseñas ni tokens en ese almacenamiento.

## 17. Comprobar el frontend contra el backend real

**Qué hicimos y para qué:** separar las pruebas del código del cliente de las
operaciones reales desde el navegador.

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm test
```

Pasaron **7 pruebas** de conversiones, límites, redondeo, escape de contenido y
manejo HTTP de sesión, permisos y respuestas inciertas. También pasaron la
comprobación de tipos y la construcción.

En navegador se comprobó login y catálogo, se creó el producto ficticio
`UI-PC-20261117`, se registró una entrada de 10 y una venta de 3 y se emitió una
cotización de 2 unidades por $0.50. Se interrumpió deliberadamente la respuesta
de la venta después de persistirla: el reintento conservó el mismo UUID y no la
duplicó. Se comprobó además una cotización incierta de $0.25 después de recargar
e iniciar sesión de nuevo: se recuperó el pendiente y se confirmó sin duplicados.

Se probaron cuentas reales de vendedor y lectura: los controles correspondieron
a sus roles. Las dos cuentas ficticias se desactivaron y se cerraron las sesiones
de prueba. El acceso y catálogo se revisaron a 390 píxeles sin desbordamiento del
documento; el cierre de sesión está disponible también en móvil. Se comprobó
que el servidor web devuelve 404 al solicitar `/.env`.

Los registros ficticios permanecen en la base. En ese primer corte aún no se
habían ampliado los conflictos de revisión ni la paginación con un catálogo
grande; sus comprobaciones posteriores están documentadas en el paso 22.

## 18. Estado después de la primera interfaz

La primera versión local del frontend está implementada y comprobada en los
flujos anteriores. El PDF se incorpora después, en el paso 20, y las pantallas
de cuentas y contraseñas en el paso 21.
La API ya ofrece esas operaciones. En ese corte el frontend aún no estaba incorporado a Docker; ahora existe
la configuración descrita en el paso 24, construida y comprobada en 4174.

El respaldo verificado anteriormente es anterior a los nuevos datos ficticios del
frontend. Su actualización y copia externa siguen pendientes. En aquel corte los
archivos se conservaron primero en `cortez` y se publicaron siguiendo el paso 19.
La comparación con PostgreSQL continúa sujeta a confirmar el alcance académico.

## 19. Guardar y publicar los avances del frontend en `cortez`

**Qué hacemos y para qué:** conservar las pantallas, imágenes, temas y documentos
en el historial de la rama de Rodrigo y compartir esa misma versión en GitHub.
Publicar el código no despliega el servidor web: el arranque local sigue siendo
el indicado en el paso 16.

Antes del commit se revisan los archivos y se comprueba que `.env`, `backups/`,
`frontend/node_modules/` y `frontend/dist/` estén excluidos. También se comprueban
los tipos TypeScript y las pruebas del cliente sobre la construcción existente.

Desde la carpeta principal del repositorio:

```bash
git add .gitignore README.md docs/API.md docs/ESTADO_PROYECTO.md docs/INSTALACION_LOCAL.md docs/FRONTEND.md docs/IDENTIDAD_VISUAL.md docs/images frontend
git diff --cached --check
git commit -m "Implementa frontend de ferreteria con temas claro y oscuro"
git push origin cortez
git ls-remote --heads origin cortez
git rev-parse HEAD
git status --short --branch
```

`git add` selecciona el código y la documentación respetando las exclusiones.
`git diff --cached --check` comprueba espacios y errores de formato del cambio.
`git commit` guarda la versión local. `git push origin cortez` la envía únicamente
a esa rama. Las dos consultas siguientes permiten comparar el identificador
remoto con el local; `git status` confirma la sincronización y si quedaron cambios.


## 20. Descargar las cotizaciones guardadas como PDF

**Qué hacemos y para qué:** añadir un documento descargable con los datos
comerciales ya persistidos, conservando el precio y la vigencia originales.

Primero se revisó el modelo de cotización de la API. Después se incorporaron
pdf-lib, fontkit y fuentes Noto Sans dentro de `frontend/assets/`, con versiones,
licencias e integridad registradas. Se cargan desde el servidor local cuando
se pide el PDF; no hay dependencia de un CDN durante el uso. No se cambió Rust
ni se agregó una ruta PDF al backend.

`frontend/src/quote-pdf.ts` compone el A4 con logo, referencia, fechas originales,
detalle de productos, total y páginas numeradas. Las descripciones se ajustan
al ancho y continúan en nuevas páginas cuando hace falta. El documento utiliza
una presentación clara para imprimir, independientemente del tema visual.

Para descargar: iniciar sesión en el 4173, entrar en **Cotizaciones**, abrir
**Ver detalle** y pulsar **Descargar PDF**. El cliente consulta de nuevo el
GET de esa cotización y genera `cotizacion-el-progreso-<UUID>.pdf`; no consulta
precios del catálogo ni registra una nueva operación. Si falla, el detalle
muestra el error y permite reintentar.

Antes de las pruebas PDF se comprobó que `pdftotext` ya estaba instalado. Es
una herramienta de Poppler para inspeccionar el contenido del archivo; se
necesita para esas pruebas, no para descargar desde el navegador. Luego se
comprobó TypeScript, la construcción y las pruebas: **11 correctas**, incluidas
4 nuevas sobre PDF, texto acentuado, importes, fechas, caracteres y paginación.
La prueba de 100 líneas con descripciones largas produjo 15 páginas y conservó
todos los productos y un solo total.

Se descargó desde el navegador una cotización real guardada por $0.50. Se
verificó el archivo con `pdfinfo` y `pdftotext`, se inspeccionó su imagen y se
simuló un error HTTP 503 seguido de una descarga correcta al reintentar. También
se revisó el detalle en móvil. No se crearon nuevos datos comerciales para esa
comprobación; los archivos están en `backups/pdf-verificacion-20261118/`.

Los pasos completos, requisitos y limitaciones de caracteres están explicados
en [COTIZACIONES_PDF.md](COTIZACIONES_PDF.md). El guardado y publicación de esta
etapa se registra en el paso 23.


## 21. Crear cuentas personales y cambiar contraseñas desde la página

**Qué hacemos y para qué:** sustituir el manejo técnico de contraseñas iniciales
por pantallas de uso diario, conservando las rutas y permisos de Rust. La
contraseña inicial aleatoria no era un UUID; el usuario puede elegir una frase
personal de al menos 12 caracteres.

Primero se revisaron las rutas de cuentas y sesiones ya implementadas. Después
se añadieron **Mi cuenta**, disponible para cada persona, y **Usuarios**, solo
para administradores. Si Rodrigo es el único administrador, solo él podrá usar
la segunda. No se cambió el código Rust, CouchDB ni Compose.

Desde **Usuarios → Crear usuario**, el administrador elige nombre, rol y
contraseña confirmada. También puede editar accesos, restablecer contraseñas o
desactivar cuentas sin borrar su historial. **Mi cuenta** permite cambiar la
contraseña propia; al guardar se cierran las sesiones y se entra con la nueva.
Una contraseña actual incorrecta se informa sin expulsar una sesión todavía válida.
La protección del último administrador sigue aplicada por el backend.

Los datos secretos no se guardan en el navegador ni se muestran en listados.
Los formularios limpian sus contraseñas después de las solicitudes. Si se pierde
una respuesta de cambio, no se repite a ciegas: se explica cómo comprobar el
acceso con la nueva y, si no funciona, con la anterior.

Se añadieron `--usuario` y `--pedir-password` a las herramientas de preparación
y verificación, para usar la cuenta actual desde una terminal sin modificar
`.env`. Las opciones se comprobaron con credenciales ficticias y sin Docker.
Esto no cambia el arranque habitual con Compose ni el uso del frontend.

La construcción y **14 pruebas del cliente** pasaron. En navegador se probó
una cuenta ficticia: alta, confirmación distinta, cambio propio, contraseña
actual equivocada, revocación de sesiones, edición de rol, restablecimiento,
desactivación y bloqueo 403 de administración para lectura y vendedor. Las
pantallas se revisaron a 390 píxeles sin desbordamiento. La cuenta ficticia
quedó inactiva y las sesiones de prueba se cerraron. La contraseña real del
administrador se conservó y se confirmó que seguía permitiendo el acceso.

La guía [USUARIOS.md](USUARIOS.md) explica todos los pasos. Estos cambios y los
PDF se guardan y publican en `cortez` según el paso 23.


## 22. Ampliar las pruebas de paginación y conflictos de edición

**Qué hacemos y para qué:** verificar la interfaz con varias páginas de productos,
ediciones simultáneas y una respuesta que llega tarde, antes de publicar los avances.

Se añadió Playwright como dependencia de desarrollo, se verificó la integridad
de sus paquetes y se instaló con las versiones fijadas. La prueba utiliza
Google Chrome ya instalado y la API Rust/CouchDB reales. La guía
[PRUEBAS_FRONTEND.md](PRUEBAS_FRONTEND.md) explica sus requisitos y límites.

Como Rodrigo cambió la contraseña inicial, los accesos de bootstrap recibieron
HTTP 401. No se restableció su cuenta ni se guardó su contraseña nueva. Rodrigo
introdujo la contraseña vigente de forma oculta al ejecutar:

```bash
python3 scripts/verificar_frontend.py --usuario admin --pedir-password
```

El comando compila, abre un navegador separado y ejecuta
`frontend/test/browser-regression.mjs`. La contraseña viaja únicamente por la
entrada estándar del ejecutor; no se pasa como argumento ni se escribe en informes.

El resultado fue **correcto**: páginas de 25, 25, 11 y 0 registros, sin duplicados
ni omisiones; regreso correcto; búsqueda y filtros reiniciando sus cursores.
También se comprobó HTTP 409 ante una revisión antigua, manteniendo intacta la
versión reciente y conservando el borrador. El nuevo botón **Recargar datos
actuales** carga la versión vigente de forma explícita y permite guardar después.
Una búsqueda real retrasada tampoco reemplazó los resultados de una más reciente.

El informe verificado es
`backups/frontend-2026-11-19T03-34-52-504Z-6r2m0/resultado.json`. Se crearon 61
productos ficticios de prefijo exclusivo y quedaron los 61 inactivos. No hubo
limpieza pendiente ni cambios en productos anteriores, contraseñas o roles.
Las 14 pruebas del cliente y la comprobación de tipos también pasaron.

## 23. Guardar y publicar PDF, cuentas y pruebas en GitHub

**Qué hacemos y para qué:** conservar los avances verificados en la rama de
Rodrigo. Se revisan el estado, los cambios y las exclusiones antes del commit.
Las credenciales, informes privados, respaldos, dependencias instaladas y
construcciones quedan fuera de Git.

Desde la carpeta principal se seleccionan los archivos de frontend, scripts
y documentación; después se ejecuta:

```bash
git diff --cached --check
git commit -m "Completa PDF, cuentas personales y pruebas del frontend"
git push origin cortez
git ls-remote --heads origin cortez main
git rev-parse HEAD
git status --short --branch
```

El primer comando revisa el cambio seleccionado. El commit conserva la versión
local; el push la envía a `cortez`. Las consultas posteriores comprueban que
GitHub coincide con el identificador local y que no quedaron cambios pendientes.
No se hace merge ni se publica en `main`; tampoco se despliega un servidor en internet.

## 24. Incorporar las pantallas a Docker

**Orden del trabajo:** primero revisar puertos y el servidor existente; después
preparar la imagen Node y su compilación; añadir el servicio frontend a Compose;
ajustar el destino interno de la API y el control de salud; por último comprobar
configuración, imagen y arranque. El procedimiento completo está en
[DOCKER_FRONTEND.md](DOCKER_FRONTEND.md).

Se añadieron `frontend/Dockerfile` y `.dockerignore`, el puerto configurable
`FRONTEND_PORT` y la escucha interna `0.0.0.0`. La publicación del puerto sigue
limitada a esta PC. El script inicial prepara CouchDB antes de encender la web.
También se ajustó la restauración aislada para incluir únicamente los servicios
con estado; el frontend no tiene un volumen que restaurar.

**Comprobado:** configuración de Compose, tipos y construcción TypeScript,
sintaxis de scripts Python y destinos admitidos del proxy. El primer intento de
construcción desde el ejecutor quedó bloqueado por permisos sobre la carpeta de
Docker Buildx. Rodrigo completó la construcción en su terminal mediante:

```bash
FRONTEND_PORT=4174 docker compose up -d --build
```

Después se verificaron los cuatro contenedores saludables y una solicitud real a
`http://127.0.0.1:4174/health` devolvió `{"couchdb":"ok","status":"ok"}`.
Se guardó `FRONTEND_PORT=4174` en `.env`, manteniendo credenciales y datos. En los
arranques siguientes basta `docker compose up -d --build`, desde la raíz.
La web Node anterior permanece en 4173; la web Docker se utiliza en **4174**.
La publicación de este corte en `cortez` se documenta en el paso 26.

## 25. Incorporar idiomas y comprobar formularios y PDF

### 25.1. Preparar textos y proteger los datos originales

Primero se prepararon las traducciones en `frontend/src/translations.ts` y su
aplicación en `frontend/src/i18n.ts`. Los textos variables incluyen registros,
cantidades y avisos de reintento. Se identificaron los datos que no deben
traducirse: descripciones, códigos y nombres de usuario. Los valores enviados
a la API conservan sus unidades, roles e importes originales.

### 25.2. Integrar preferencias y ajustar sus tamaños

El selector Español / English acompaña al tema en el acceso, panel y diálogos.
Actualiza textos sin recargar ni reconstruir formularios. Conserva cantidades,
contraseñas escritas, borradores, filtros, sesión y operaciones pendientes.
La elección se guarda en el navegador y se recupera al volver a abrir la web.

Se igualaron el ancho y la altura del selector de idioma y el botón de tema en
`frontend/src/themes.css`: ambos miden **112 × 40 píxeles en escritorio** y
**92 × 40 en móvil**. El acceso móvil reserva una fila superior para evitar
que los controles se superpongan con la marca.

### 25.3. Adaptar fechas y documentos PDF

Las fechas cambian su presentación según el idioma, conservando su instante.
Los PDF traducen etiquetas, unidades y condiciones manteniendo descripciones,
códigos, importes, vigencia y responsables guardados. Las fechas impresas
siguen usando la zona horaria de El Salvador.

### 25.4. Compilar y comprobar antes de reconstruir la imagen

Desde `frontend/` se ejecutaron las comprobaciones de tipos y la construcción.
Pasaron las **18 pruebas del cliente**. Playwright comprobó seis grupos de
pantallas en ambos idiomas, preferencias, errores, atributos accesibles,
borradores, valores del JSON enviado y adaptación móvil.

Las pruebas de idiomas usan una API simulada y no escriben en CouchDB; no
sustituyen las pruebas anteriores contra la API real. El ajuste de tamaños
se compiló y midió primero en el servidor Node del 4173 a 1366, 390 y 360
píxeles, en español e inglés, sin superposición ni desbordamiento.

### 25.5. Actualizar Docker y revisar lo que recibe el navegador

Para incorporar cambios posteriores de estilos a la imagen, desde la raíz:

```bash
docker compose up -d --build frontend
```

El intento del asistente quedó bloqueado por el acceso al socket de Docker.
En la revisión posterior se comprobó directamente que el CSS servido por
`http://127.0.0.1:4174/assets/themes.css` ya coincide con el archivo local
actualizado. Se midieron ambos controles en la web Docker a 1366, 390 y 360
píxeles y en los dos idiomas: dimensiones iguales en los seis casos.
Por tanto, **el ajuste de tamaños ya está aplicado y comprobado en Docker**.

El estado saludable de los contenedores y la conexión real con CouchDB se
comprobaron por separado en el paso 24. Los detalles de traducciones están
en [IDIOMAS.md](IDIOMAS.md).

## 26. Confirmar el acceso y guardar estos avances en GitHub

### 26.1. Confirmar el uso de la cuenta real

Rodrigo confirmó que ingresó con su cuenta en la aplicación Docker del 4174.
Esta confirmación del usuario complementa la comprobación técnica de salud y
las pruebas de idiomas con datos simulados. No se solicitó ni se registró su
contraseña. No se atribuyen a esta confirmación operaciones de catálogo que
el usuario no haya comunicado.

### 26.2. Revisar los cambios y los archivos privados

Antes del commit se revisan rama, diferencias y archivos seleccionados. El
corte incluye Docker del frontend, idiomas, PDF traducido, controles de igual
tamaño, scripts y documentación. `.env`, respaldos, informes, dependencias y
archivos compilados permanecen excluidos de Git.

```bash
git status --short --branch
git diff --check
git add .env.example README.md compose.yaml frontend docs scripts/iniciar_local.py scripts/verificar_backend_local.py
git diff --cached --stat
git diff --cached --check
```

La rama de trabajo es `cortez`. La comprobación del contenido seleccionado se
realiza después de añadir únicamente los archivos del avance.

### 26.3. Crear el commit y publicar en la rama de Rodrigo

```bash
git commit -m "Integra frontend Docker e idiomas y unifica controles visuales"
git push origin cortez
```

El commit guarda el avance local. El push lo publica en `cortez`; no se hace
merge ni se publica en `main`. Estos comandos no despliegan la web en internet.

### 26.4. Comprobar que GitHub coincide con el commit local

```bash
git rev-parse HEAD
git ls-remote --heads origin cortez main
git status --short --branch
```

El identificador de `cortez` en GitHub debe coincidir con `HEAD`, la rama `main`
debe conservar su identificador anterior y el directorio de trabajo debe quedar
limpio. La publicación solo se da por terminada tras comprobar estos resultados.

## 27. Revisar la identidad visual con grafito y acentos industriales

### 27.1. Definir los colores antes de modificar los estilos

Rodrigo pidió probar una apariencia más vinculada con una ferretería. Se conservó
el morado como identidad y se definieron grafito para la estructura, gris claro
para los fondos y amarillo industrial para detalles. El amarillo no se utiliza
como texto sobre blanco. El logo y la ilustración existentes se conservaron.

### 27.2. Ajustar superficies y legibilidad

Se reorganizó la paleta en `frontend/src/styles.css`, se revisó el acceso en
`login.css` y se adaptó el modo oscuro en `themes.css`. El fondo del navegador
también se actualizó en la inicialización del tema. Las etiquetas y ayudas
recibieron mayor contraste; los campos de acceso pasaron a 16 píxeles, sus
etiquetas a 14 y el botón principal a 15.

Los dos controles de preferencias siguen midiendo lo mismo entre sí: 112 × 40
píxeles en escritorio y 104 × 40 en móvil. El ancho móvil se amplió para mostrar
el nombre del idioma completo. La barra lateral es grafito y su selección usa
un pequeño acento amarillo; las acciones principales siguen siendo moradas.

### 27.3. Compilar y revisar la propuesta

Desde la raíz se ejecutó:

```bash
npm --prefix frontend run build
```

La compilación pasó. Playwright recorrió los seis grupos de pantallas con una
API simulada, preservando formularios y valores enviados. También se inspeccionaron
capturas del acceso y catálogo en claro/oscuro y del acceso a 390 píxeles, sin
desbordamiento. Las capturas y la paleta están en
[IDENTIDAD_VISUAL.md](IDENTIDAD_VISUAL.md).

### 27.4. Ver la propuesta y actualizar Docker

La propuesta nueva puede verse en **http://127.0.0.1:4173**, servida por Node.
Para trasladarla a la web Docker del **4174**, desde la raíz se ejecuta:

```bash
docker compose up -d --build frontend
```

La revisión del archivo CSS servido por Docker confirmó que aún conserva los
estilos anteriores; falta reconstruirlo para ver este diseño en 4174. El diseño
nuevo sí está compilado y disponible en Node (4173). Los archivos que se publican
en el paso siguiente permitirán a los compañeros construir la misma apariencia.

### 27.5. Aprobar el diseño y publicarlo con la documentación completa

Rodrigo aprobó la apariencia y pidió subirla. Antes de guardarla se revisó el
documento completo: introducción, puertos, identidad antes de compilar, pruebas,
publicación y pendientes. Se actualizaron las guías vinculadas y se conservaron
las capturas nuevas de claro, oscuro y móvil.

Desde la raíz, en `cortez`, se revisan y seleccionan únicamente el frontend, las
guías y las capturas de este avance; después se ejecuta:

```bash
git diff --cached --check
git commit -m "Refina identidad visual con grafito y acentos industriales"
git push origin cortez
git rev-parse HEAD
git ls-remote --heads origin cortez main
git status --short --branch
```

El commit incluye la documentación revisada. El push publica en `cortez`; la
verificación compara el identificador local y remoto y comprueba que `main`
conserva su versión. No se incluyen `.env`, credenciales, respaldos ni cachés.
El resultado de publicación se confirma después de ejecutar las verificaciones,
sin confundirlo con el despliegue Docker que aún requiere reconstrucción.

## Demostrar el flujo desde la aplicación

Abre la web con el diseño actualizado en 4173 (Node) o 4174 (Docker tras
reconstruir el frontend) e ingresa con tu cuenta administradora. El guion
explica cómo crear datos ficticios desde Productos, registrar entradas y ventas,
emitir una cotización y descargar su PDF. También incluye la revisión de
permisos y la consulta de lo guardado tras volver a iniciar sesión.
[Guion de la demostración](../presentacion/DEMO_EN_VIVO.md)

## 28. Pendientes después de este corte

1. **Actualizar y verificar el respaldo:** el respaldo anterior no incluye las
   cuentas, contraseñas y datos cambiados después. El script de restauración
   fue adaptado al nuevo frontend, pero aún no se repitió el ciclo completo
   de respaldo/restauración con esa modificación.
2. **Conservar una copia privada fuera de esta PC:** después de verificar el
   respaldo actualizado, copiarlo a USB, disco externo u otro destino privado.

No se añaden funcionalidades nuevas como requisitos para cerrar estas mejoras.

## Pendiente: copia externa del respaldo

El respaldo comprobado sigue en el mismo disco de la PC. Para protegerse de
una falla del disco hace falta conservar una copia privada en otro dispositivo,
como una memoria USB o un disco externo. Esta tarea todavía no se realizó.

El respaldo conserva el estado de la fecha en que fue creado. Las cuentas,
contraseñas y datos que cambiaron después no están en esa copia. Antes de hacer
la copia externa conviene generar y verificar un respaldo actualizado. Debe
mantenerse privado porque incluye credenciales y estado interno del sistema.
