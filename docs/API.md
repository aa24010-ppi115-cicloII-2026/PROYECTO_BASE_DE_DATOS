# API Rust — productos, inventario y cotizaciones

La API en Rust permite gestionar productos, inventario, cotizaciones y cuentas
individuales. Se construyó con Axum y se comunica con CouchDB mediante Reqwest.
La primera interfaz TypeScript está en `frontend/`; consultar [su guía](FRONTEND.md).
El PDF se genera en el cliente a partir de la cotización guardada; véase
[COTIZACIONES_PDF.md](COTIZACIONES_PDF.md). No se añadió una ruta PDF al backend.
En la PC de Rodrigo la API utiliza el puerto 3010; los
ejemplos siguientes conservan el puerto predeterminado 3000, configurable con `API_PORT`.

## Encender

Desde la carpeta del proyecto:

```bash
docker compose up
```

La primera vez se construye la imagen de Rust; esto requiere descargar dependencias.
Después reutiliza la imagen. Cuando cambies código, ejecuta:

```bash
docker compose up --build
```

La API escucha en `http://localhost:3000`. El puerto puede cambiarse con `API_PORT`
en `.env`. Solo se publica en esta computadora. CouchDB sigue en 5984 y 5985.
La API depende de CouchDB local, no de que la réplica remota esté disponible.

## Cuentas y sesiones

La primera ejecución requiere `API_BOOTSTRAP_USER` y `API_BOOTSTRAP_PASSWORD` en
`.env` y crea esa cuenta como administrador. Después, la API usa las cuentas
persistidas en `INVENTORY_STATE_DIR/usuarios.json`. Guarda hashes Argon2id, nunca
contraseñas en texto. El archivo queda en el volumen local; respáldalo junto con
los datos y limita el acceso al `.env`.

```bash
curl -i http://localhost:3000/api/auth/login \
  -H 'Content-Type: application/json' \
  --data '{"usuario":"admin","password":"TU_CONTRASEÑA"}'
```

La respuesta devuelve un token y su duración de 8 horas. Envía el token en
`Authorization: Bearer TU_SESION` en las demás rutas. La sesión está en memoria y
se revoca al cerrar sesión, cambiar contraseña, desactivar o cambiar el rol de la
cuenta, o reiniciar la API. El login limita intentos fallidos. La API escucha solo
en loopback; esta entrega no configura HTTPS para publicarla en una red.

| Rol | Permisos |
|---|---|
| `administrador` | Catálogo, inventario, cotizaciones y cuentas |
| `vendedor` | Consultas, cotizaciones y salidas por motivo `venta` |
| `lectura` | Consultas y su perfil |

`GET /api/auth/me` devuelve el perfil. `POST /api/auth/logout` cierra sesión.
`POST /api/auth/password` requiere `password_actual` y `password_nuevo`; cierra
las sesiones activas de esa cuenta.

Solo el administrador gestiona cuentas. `GET /api/usuarios` lista usuario, rol y
estado, sin hashes. `POST /api/usuarios` crea una cuenta:

```json
{"usuario":"vendedor1","password":"UNA_CONTRASEÑA_DE_12_CARACTERES","rol":"vendedor"}
```

El nombre admite 3–32 caracteres ASCII en minúsculas, números, `-` o `_`; se
normaliza a minúsculas. La contraseña requiere al menos 12 caracteres y hasta 128 bytes, sin controles.
`PUT /api/usuarios/{usuario}` actualiza rol y estado, por ejemplo
`{"rol":"lectura","activo":true}`; se puede incluir `password` para cambiarla.
No se permite desactivar al último administrador. Las cuentas desactivadas conservan
su historial y no pueden iniciar sesión. La sesión inicial es `admin`; cambia la
contraseña de `API_BOOTSTRAP_PASSWORD` al entrar por primera vez.

Las operaciones nuevas guardan el usuario autenticado como actor en movimientos,
cotizaciones y cambios del catálogo. El actor no se acepta desde el cliente. Los
siguientes ejemplos usan `TU_SESION` como marcador del token obtenido al iniciar
sesión.

La interfaz permite gestionar estas cuentas desde **Usuarios** y cambiar la
contraseña propia desde **Mi cuenta**. Reutiliza las rutas de esta guía; no se
cambió el backend. Véase [USUARIOS.md](USUARIOS.md).

## Rutas

| Método y ruta | Función | Acceso |
|---|---|---|
| `GET /` | Identificación y rutas principales | Público |
| `GET /health` | Verificar que la API puede acceder a la base | Público |
| `POST /api/auth/login` | Iniciar sesión | Público |
| `GET /api/auth/me` | Consultar el perfil | Sesión activa |
| `POST /api/auth/logout` | Cerrar sesión | Sesión activa |
| `POST /api/auth/password` | Cambiar contraseña y revocar sesiones | Sesión activa |
| `GET /api/usuarios` | Listar cuentas | Administrador |
| `POST /api/usuarios` | Crear una cuenta | Administrador |
| `PUT /api/usuarios/{usuario}` | Cambiar rol, estado o contraseña | Administrador |
| `POST /api/productos` | Registrar un producto | Administrador |
| `GET /api/productos/{codigo}` | Consultar por código | Todos los roles autenticados |
| `GET /api/productos` | Listar/buscar, con paginación | Todos los roles autenticados |
| `POST /api/movimientos` | Registrar entrada o salida | Administrador; vendedor solo venta |
| `GET /api/movimientos/{operacion_id}` | Consultar una operación por UUID | Todos los roles autenticados |
| `GET /api/productos/{codigo}/existencias` | Saldo y alerta de stock mínimo | Todos los roles autenticados |
| `GET /api/productos/{codigo}/movimientos` | Historial paginado | Todos los roles autenticados |
| `POST /api/cotizaciones` | Emitir una cotización | Administrador o vendedor |
| `GET /api/cotizaciones/{operacion_id}` | Consultar una cotización por UUID | Todos los roles autenticados |
| `GET /api/cotizaciones` | Listar cotizaciones por fecha, con paginación | Todos los roles autenticados |

### Comprobar funcionamiento

Puedes abrir http://localhost:3000/health en el navegador. Respuesta saludable:

```json
{"status":"ok","couchdb":"ok"}
```

La salud confirma acceso a la base local; no certifica la replicación remota.
Abrir directamente una ruta de productos en el navegador devuelve 401 si no envías
la cabecera de acceso. Eso no significa que la API esté apagada.

### Crear un producto

```bash
curl -i http://localhost:3000/api/productos \
  -H 'Authorization: Bearer TU_SESION' \
  -H 'Content-Type: application/json' \
  --data '{"codigo":"TOR-001","descripcion":"Tornillo de un cuarto","unidad":"unidad","precio_centavos":25,"stock_minimo_milesimas":50000}'
```

La respuesta es `201 Created`, con el producto persistido y la cabecera `Location`
para consultarlo. Rust genera ID, revisión recibida de CouchDB, moneda USD, versión
del esquema, estado activo, descripción normalizada y fechas UTC.

Reglas aplicadas:

- Código de 1 a 32 caracteres ASCII: letras, números y guiones; empieza con letra
  o número. Se recortan espacios externos y se convierte a mayúsculas.
- Descripción de 1 a 160 caracteres, sin quedar vacía ni contener controles.
- Unidades admitidas: `unidad`, `bolsa`, `metro`, `libra`, `galon`.
- Precio entero de 0 a 100,000,000 centavos.
- Stock mínimo entero de 0 a 1,000,000,000 milésimas; bolsas y unidades deben usar
  múltiplos de 1000. Es un umbral de alerta, no existencias iniciales.
- Se rechazan campos adicionales, valores decimales, códigos repetidos y cuerpos
  mayores de 16 KiB. La creación guarda un solo documento con ID derivado del código.

Crear un producto no crea un movimiento ni le asigna existencias. Dos creaciones
simultáneas con el mismo código no sobrescriben el documento: una puede ganar y la
otra recibe 409. Si pierdes la respuesta, consulta el mismo código antes de reintentar.
No uses otro código para repetir la operación incierta.

### Consultar un producto

```bash
curl http://localhost:3000/api/productos/CEM-001 \
  -H 'Authorization: Bearer TU_SESION'
```

El producto se busca por su ID; no hace falta recorrer el catálogo. Si CouchDB
reporta revisiones en conflicto, la API devuelve 409 para revisión del documento.

### Buscar y paginar

```bash
curl 'http://localhost:3000/api/productos?buscar=cem&limite=25' \
  -H 'Authorization: Bearer TU_SESION'
```

`buscar` es opcional y busca por el comienzo de la descripción, normalizando tildes,
mayúsculas y espacios. No es una búsqueda por subcadena en cualquier posición.
Sin `buscar` se lista el catálogo. `activo` vale `true` por defecto; `activo=false`
consulta productos inactivos. `limite` admite de 1 a 100 y vale 25 por defecto.

La respuesta contiene `productos` y `bookmark`. Para la siguiente página envía
ese `bookmark` codificado en la URL y conserva los mismos filtros. Continúa hasta
obtener una página vacía; no hay un total de páginas. Si cambias filtros, comienza
sin bookmark. La paginación no representa una instantánea inmutable si otro usuario
modifica el catálogo mientras navegas.

Las consultas requieren `productos-descripcion-v1`, instalado en CouchDB. El índice
se actualiza antes de responder; no se permite sustituirlo silenciosamente por un
recorrido completo de documentos. Se usa `$beginsWith`, disponible en CouchDB 3.5.

## Editar y desactivar productos

`PUT /api/productos/{codigo}` requiere administrador y la `_rev` de la consulta más
reciente. Código y unidad quedan fijos; descripción, precio, stock mínimo y estado
se actualizan juntos. Una revisión vieja responde 409 `revision_desactualizada`.
Desactivar conserva producto e historial; las búsquedas omiten inactivos por defecto
y `activo=false` los permite consultar. No se permiten salidas ni nuevas cotizaciones
de productos inactivos. Las cotizaciones emitidas conservan precios y descripciones.

```bash
curl -X PUT http://localhost:3000/api/productos/CEM-001 \
  -H 'Authorization: Bearer TU_SESION' -H 'Content-Type: application/json' \
  --data '{"revision":"1-REVISION_ACTUAL","descripcion":"Cemento gris","precio_centavos":950,"stock_minimo_milesimas":10000,"activo":true}'
```

## Movimientos e inventario

```bash
curl -i http://localhost:3000/api/movimientos \
  -H 'Authorization: Bearer TU_SESION' \
  -H 'Content-Type: application/json' \
  --data '{"operacion_id":"7cd19ba3-b38b-4df0-93b1-51fce9951327","codigo_producto":"CEM-001","clase":"entrada","unidad":"bolsa","cantidad_milesimas":10000,"motivo":"reposicion","observacion":"Compra de diez bolsas"}'
```

Genera un UUID nuevo para cada operación real. Conserva el mismo UUID **y contenido**
al reintentar: la primera creación responde 201 y una repetición confirmada 200,
con el documento original y su fecha. Usar ese UUID con otro contenido responde 409.
El servidor asigna `actor_id` desde la sesión.

- `clase`: `entrada` o `salida`. La cantidad siempre es positiva, hasta 1,000,000,000
  milésimas. 1000 equivale a una unidad; bolsas y unidades requieren múltiplos de 1000.
- La unidad debe coincidir con el producto. Metros, libras y galones admiten fracciones.
- `inventario_inicial`, `reposicion` y `devolucion` requieren entrada; `venta` requiere
  salida; `correccion` admite ambas clases y exige observación.
- La observación admite hasta 500 caracteres sin controles. Inventario inicial solo
  puede ser el primer movimiento. Un producto inactivo solo admite entradas por
  devolución o corrección. Una salida mayor al saldo responde 409 `stock_insuficiente`.
- Los movimientos se conservan; no hay rutas para editarlos o eliminarlos.

```bash
curl http://localhost:3000/api/productos/CEM-001/existencias \
  -H 'Authorization: Bearer TU_SESION'
curl 'http://localhost:3000/api/productos/CEM-001/movimientos?limite=25' \
  -H 'Authorization: Bearer TU_SESION'
```

Existencias devuelve `entradas_milesimas`, `salidas_milesimas`, `saldo_milesimas`,
`stock_minimo_milesimas`, `alerta_stock_minimo` y `cantidad_movimientos`, además de
producto, código y unidad. La alerta se activa cuando el saldo es menor o igual al
mínimo. El cemento de ejemplo tiene 95000 milésimas: 95 bolsas.

El historial devuelve `movimientos` y `bookmark`, ordenado por fecha ascendente.
`limite` admite 1–100 (25 por defecto); pasa el bookmark codificado en la URL hasta
recibir una página vacía. El saldo recorre todas las páginas, no solo la visible.
Se requiere el índice existente `movimientos-producto-v1`.

### Recuperación y límite de concurrencia

La API serializa las operaciones de inventario mediante un único escritor. Antes
de enviar un movimiento a CouchDB guarda un diario en `INVENTORY_STATE_DIR`.
Docker configura ese directorio en el volumen persistente `api-inventory-state`.
El bloqueo exclusivo impide dos procesos que compartan el mismo directorio.
**No ejecutes otros escritores con volúmenes separados ni modifiques movimientos
directamente en CouchDB o en la réplica:** eso queda fuera de esta garantía.

Una respuesta 503 `movimiento_pendiente` puede significar que la escritura se guardó.
Consulta o reintenta con el mismo UUID y contenido. El servidor resuelve el diario
antes de nuevas operaciones, incluso tras reiniciar; `/health` también comprueba
esa recuperación. Un diario inválido, un conflicto o almacenamiento averiado bloquean
las operaciones afectadas para revisión. No borres el diario para desbloquearlas.
Respalda el volumen del diario junto con la base; no cambies su destino de CouchDB.

## Cotizaciones

```bash
curl -i http://localhost:3000/api/cotizaciones \
  -H 'Authorization: Bearer TU_SESION' \
  -H 'Content-Type: application/json' \
  --data '{"operacion_id":"9ea99ce8-8cab-433f-9a98-511c417395a2","vigencia_dias":7,"lineas":[{"codigo_producto":"CEM-001","cantidad_milesimas":5000},{"codigo_producto":"CAB-001","cantidad_milesimas":1250}]}'
```

Genera un UUID nuevo para cada cotización y conserva ese ID al reintentar. La primera
emisión responde 201 y `Location`; repetir la misma solicitud responde 200 con el
documento original. Reutilizar el ID con otras cantidades, productos, orden de líneas
o vigencia responde 409 `operacion_reutilizada`. Omitir vigencia equivale a 7 días.

El servidor toma descripción, unidad y precio de los productos activos, calcula
cada subtotal con enteros y conserva esos valores en `lineas`. La respuesta incluye
`total_centavos`, `moneda: USD`, `creado_en`, `valida_hasta` y el actor autenticado
de la sesión. No acepta precios, subtotales, actor ni fechas del
cliente. Medio centavo redondea hacia arriba en cada línea; después suma subtotales.
Por ejemplo, 1.250 metros a 125 centavos da 156 centavos.

Reglas:

- De 1 a 100 líneas, sin repetir códigos incluso tras normalizarlos.
- Cantidad positiva hasta 1,000,000,000 milésimas; bolsas y unidades requieren
  múltiplos de 1000. La unidad se obtiene del catálogo.
- Vigencia de 1 a 30 días enteros, 7 por defecto, desde la emisión en UTC.
- Total máximo de 1,000,000,000,000 centavos. No añade impuestos ni descuentos.
- Cotizar no requiere stock, no reserva existencias y no crea movimientos.
- La cotización emitida se conserva aunque cambien precios o se desactiven productos.
  Un reintento devuelve esa misma emisión y no renueva la vigencia. Una modificación
  comercial requiere otra cotización con otro UUID; no hay edición ni eliminación.

```bash
curl 'http://localhost:3000/api/cotizaciones?limite=25' \
  -H 'Authorization: Bearer TU_SESION'
curl http://localhost:3000/api/cotizaciones/00000000-0000-4000-8000-000000000001 \
  -H 'Authorization: Bearer TU_SESION'
```

La lista devuelve `cotizaciones` y `bookmark`, ordenada por fecha ascendente. El
límite admite 1–100 (25 por defecto). Continúa con el bookmark codificado en la URL
hasta obtener una página vacía. Usa el índice existente `cotizaciones-fecha-v1`.
Las cotizaciones vencidas siguen disponibles; la vigencia se consulta en `valida_hasta`.

Cada emisión se guarda como un único documento con ID estable, sin sobrescribir
uno existente. Ante una respuesta incierta (503), consulta o repite el mismo ID y
contenido. Dos solicitudes concurrentes con ese ID conservan el documento que se
persistió primero. Las lecturas comprueban conflictos, campos y totales almacenados.
Los precios de diferentes productos se leen por separado: no se promete una
instantánea atómica de todo el catálogo frente a ediciones externas simultáneas.
La interfaz descarga el PDF usando este documento persistido, sin volver a
consultar precios del catálogo. Véase [su guía](COTIZACIONES_PDF.md).

## Errores

Los errores de las operaciones implementadas tienen esta forma:

```json
{"error":{"codigo":"codigo_existente","mensaje":"Ya existe un producto con ese código. Consulta el producto antes de reintentar."}}
```

| HTTP | Significado |
|---|---|
| 400 | JSON mal formado |
| 401 | Sesión ausente, vencida o incorrecta |
| 403 | El rol de la cuenta no permite la operación |
| 404 | Producto o ruta inexistentes |
| 409 | Código existente, operación reutilizada, stock insuficiente o conflicto de replicación |
| 413 | Cuerpo demasiado grande |
| 415 | Falta Content-Type application/json |
| 422 | Campos, cantidades o parámetros inválidos |
| 503 | Base no disponible o resultado de escritura incierto |

Los errores no incluyen contraseñas, documentos de autenticación ni respuestas
internas de CouchDB. La API tiene tiempos máximos de conexión y de petición.

## Archivos y pruebas

| Archivo | Responsabilidad |
|---|---|
| `backend/src/main.rs` | Leer configuración, iniciar servidor y apagarlo ordenadamente |
| `backend/src/lib.rs` | Rutas, acceso y respuestas HTTP |
| `backend/src/productos.rs` | Documento y validaciones del catálogo |
| `backend/src/auth.rs` | Cuentas, hash de contraseñas, roles y sesiones |
| `backend/src/cotizaciones.rs` | Validaciones, cálculo, precios conservados y reintentos de cotizaciones |
| `backend/src/movimientos.rs` | Documentos, cantidades y reglas de movimientos |
| `backend/src/inventario.rs` | Escritor único, diario persistente y recuperación |
| `backend/tests/inventario.rs` | Pruebas de inventario y cotizaciones, concurrencia, recuperación y HTTP con servidor temporal |
| `backend/src/couchdb.rs` | Consultas y persistencia en CouchDB |
| `backend/Cargo.toml` | Dependencias Rust |
| `backend/Cargo.lock` | Versiones exactas de las dependencias |
| `backend/Dockerfile` | Construir y ejecutar la API en Docker |

Las 33 pruebas están junto al código y en `backend/tests/inventario.rs`; se reutilizan al
cambiar la aplicación. No son scripts de carga ni necesitan tus bases reales.

```bash
cd backend
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

Referencias: [Axum](https://docs.rs/axum/0.8.9/axum/),
[Reqwest](https://docs.rs/reqwest/0.13.5/reqwest/) y
[consultas Mango](https://docs.couchdb.org/en/stable/ddocs/mango.html).
