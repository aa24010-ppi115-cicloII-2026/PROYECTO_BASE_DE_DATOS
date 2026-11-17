# Instalación y comprobación de la ferretería en la PC de Rodrigo

Fecha del registro: 17 de noviembre de 2026.

**Resultado final de las comprobaciones del backend: correcto.** La ejecución
`verificacion-20261117T212830Z-0e63c5` completó pruebas, permisos, desconexión,
reinicios y respaldo con restauración aislada. El informe no registra limpieza pendiente.

Este documento sigue el orden en que se debe preparar y comprobar el proyecto.
Cada paso explica qué hacemos, para qué sirve, cómo se realiza y qué resultado
se verificó. Las correcciones se incluyen en el paso correspondiente.
Los pasos pendientes están identificados; describirlos no significa haberlos ejecutado.

## 1. Entender qué vamos a poner en funcionamiento

El objetivo inicial es ejecutar y comprobar el backend de Ferretería El Progreso.
El backend es el programa que aplica las reglas y guarda la información; todavía
no incluye las pantallas para el usuario.

| Parte | Para qué sirve |
|---|---|
| Git | Descarga el código y conserva el historial de cambios. |
| Python 3 | Ejecuta los scripts de preparación y comprobación. |
| Docker | Ejecuta los servicios en contenedores. |
| Docker Compose | Organiza contenedores, red, puertos y volúmenes del proyecto. |
| CouchDB local | Guarda productos, movimientos y cotizaciones como documentos JSON. |
| CouchDB remoto simulado | Recibe una copia de los datos; también está en esta PC. |
| API Rust | Recibe solicitudes, valida permisos y operaciones y trabaja con CouchDB. |
| Volúmenes Docker | Conservan la información cuando detenemos los contenedores. |

No se instaló un frontend durante esta preparación. Abrir la dirección de la API
muestra JSON, un formato de datos, en lugar de formularios o botones.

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
las instrucciones de ramas juntas. Su guardado en Git se explica al cierre de este documento;
no se ha realizado una publicación remota.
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
docker compose up -d
docker compose ps
```

`up -d` enciende los servicios en segundo plano; `ps` permite revisar su estado.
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
El frontend y el PDF todavía no están desarrollados.
La API equivalente con PostgreSQL y las mediciones siguen pendientes si se mantiene
ese alcance académico.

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
