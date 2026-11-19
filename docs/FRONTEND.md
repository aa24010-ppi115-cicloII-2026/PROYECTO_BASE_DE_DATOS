# Frontend de Ferretería El Progreso

Primera versión local: 17 de noviembre de 2026. Rama de trabajo: `cortez`.

Esta guía continúa la [instalación del backend](INSTALACION_LOCAL.md), después
de haber comprobado sus pruebas, permisos, reinicios, réplica y restauración.
Los pasos se presentan en orden de preparación y uso.

## 1. Entender qué añadimos

La API ya funcionaba en el puerto 3010, pero devolvía datos JSON. El frontend
añade las pantallas con formularios, tablas y botones para usar esa API.

| Parte | Función |
|---|---|
| TypeScript | Código de las pantallas y sus tipos. |
| Compilador TypeScript 6.0.3 | Convierte el código a JavaScript que entiende el navegador. |
| HTML y CSS | Estructura, diseño y adaptación a pantallas pequeñas. |
| Node.js | Ejecuta el servidor web local y las herramientas de construcción. |
| npm | Instala la dependencia y ejecuta los comandos definidos en `package.json`. |
| `server.mjs` | Entrega la web y reenvía las solicitudes de la API al backend. |

La interfaz está dentro de `frontend/`, sin añadir dependencias Rust ni cambiar
el funcionamiento de CouchDB o los contenedores del backend.

La marca utiliza un emblema de tuerca, martillo y escalones, presentado en morado sobre gris claro en el acceso y en blanco en la navegación oscura del panel. El acceso incorpora una ilustración
tridimensional de herramientas con fondo transparente en lugar de los cuadrados iniciales. La pantalla de acceso tiene un fondo gris continuo, sin división central; sus estilos están en `frontend/src/login.css`.
El diseño aprobado combina estructura grafito, acciones moradas y
acentos amarillos, con textos más legibles. Se puede revisar en el 4173; su
actualización en Docker requiere reconstruir la imagen. El procedimiento y
las capturas están en [IDENTIDAD_VISUAL.md](IDENTIDAD_VISUAL.md).
El logo se encuentra en `frontend/assets/logo-el-progreso-v1.png` y aparece
en el acceso, la barra lateral y el icono de pestaña. El
[registro de identidad visual](IDENTIDAD_VISUAL.md) explica su diseño, generación
e integración antes de compilar.

## 2. Revisar los contratos antes de crear formularios

Se consultaron [API.md](API.md), los tipos de productos, movimientos y cotizaciones
y el control de permisos del backend. Las pantallas respetan esas reglas:

- Dinero en centavos y cantidades en milésimas; los formularios muestran dólares
  y cantidades habituales y realizan la conversión sin usar decimales flotantes.
- Unidades y bolsas requieren cantidades enteras.
- Crear un producto no crea existencias: el inventario inicial es una entrada.
- Editar un producto envía su revisión actual y conserva código y unidad.
- La búsqueda de productos utiliza el inicio de la descripción. También se puede
  consultar un producto por su código exacto desde Inventario.
- La paginación utiliza `bookmark`. La API no entrega un total de productos:
  la tabla indica registros de la página y permite avanzar hasta una página vacía.
- Cotizar no descuenta ni reserva inventario. La API confirma los precios y totales;
  los importes del formulario son estimados hasta recibir la emisión guardada.

Aunque una pantalla oculte un botón según el rol, la API sigue validando el permiso.

**Modo de arranque actual:** la web ya está incluida en `compose.yaml`.
Para preparar una computadora nueva y migrar desde el servidor Node anterior,
seguir primero [DOCKER_FRONTEND.md](DOCKER_FRONTEND.md). Después basta ejecutar
`docker compose up -d --build` desde la raíz. Rodrigo construyó la imagen y se verificaron los cuatro contenedores saludables.
En esta PC Docker utiliza **http://127.0.0.1:4174**, guardado en `.env`.
Las secciones siguientes de herramientas describen la alternativa para desarrollar
con Node directamente; no hace falta instalar Node en la PC para el modo Docker.

## 3. Comprobar herramientas y puertos

Desde la terminal:

```bash
node --version
npm --version
```

Estos comandos muestran las versiones. En esta PC se verificaron Node.js
`24.21.0` y npm `11.19.0`. Se recomienda Node.js 24 para reproducir esta preparación.

| Dirección | Servicio |
|---|---|
| `http://127.0.0.1:4173` | Frontend: dirección que se abre para utilizar las pantallas. |
| `http://127.0.0.1:3010` | API del backend que ya configuramos. |
| `http://127.0.0.1:5984` | CouchDB local. |
| `http://127.0.0.1:5985` | CouchDB remoto simulado. |

El navegador se comunica con el servidor web del 4173. Este reenvía `/api/…`
y `/health` a la API del 3010. Así las pantallas y sus solicitudes utilizan el
mismo origen, sin añadir CORS al backend. El navegador no recibe credenciales de CouchDB.

Ambos servidores se mantienen accesibles solo desde esta PC. Esta preparación
no publica la aplicación en internet.

## 4. Instalar las dependencias para desarrollar con Node

Desde la carpeta del frontend:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm ci
```

`cd` entra en la carpeta. `npm ci` instala exactamente la versión fijada en
`package-lock.json`, sin cambiar el archivo de dependencias. La versión inicial instaló TypeScript 6.0.3; ahora también se incluye Playwright
1.62.1 para las comprobaciones del navegador.

**Preparación efectuada en esta sesión:** por las restricciones de red del
ejecutor se descargó el paquete oficial con `curl` y se instaló desde una caché
temporal. Se comprobó que su integridad coincide con la publicada por npm.
La instalación ya está hecha en esta PC; no es necesario repetirla para abrir
la versión preparada. En una instalación normal, se usa `npm ci` como arriba.

La carpeta `node_modules/` contiene lo instalado y está excluida de Git.

## 5. Compilar el código

Desde la misma carpeta:

```bash
npm run build
```

El comando ejecuta `scripts/build.mjs`: limpia `dist/`, comprueba y compila
TypeScript y copia el HTML y CSS. Si hay errores de tipos, detiene la construcción.
`dist/` contiene los archivos que se entregan al navegador y está excluida de Git
porque puede regenerarse.

También se puede comprobar únicamente TypeScript, sin generar archivos:

```bash
npm run check
```

**Resultado:** la comprobación de tipos y la construcción se ejecutaron correctamente.

## 6. Encender la web

Con las bases ya preparadas y el puerto 4173 disponible, desde la raíz:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS"
docker compose up -d --build
```

En esta PC abrir **http://127.0.0.1:4174** (puerto guardado en `.env`). La web espera a que la API esté saludable.
`docker compose ps` permite consultar su estado; `docker compose stop` apaga
los servicios conservando sus datos. Véase la guía de Docker para el primer
cambio desde el proceso Node que ya estaba abierto.

Como alternativa de desarrollo, conservar el backend encendido y ejecutar solo
un servidor frontend, desde su carpeta:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm run dev
```

Este proceso ocupa el 4173 y se apaga con `Ctrl+C` en su terminal. No ejecutar
simultáneamente el frontend Docker en ese mismo puerto.
El incidente anterior de `ERR_CONNECTION_REFUSED` ocurrió cuando la API seguía
saludable pero ese proceso Node se había detenido; en aquel momento aún no
existía el servicio frontend en Compose.

El servidor de esta versión no recompila al guardar un archivo fuente. Después
de un cambio en TypeScript o CSS, ejecutar `npm run build` desde otra terminal
y recargar el navegador. También se puede detener y repetir `npm run dev`.

Para arrancar una construcción existente sin repetir la compilación:

```bash
npm start
```

Si otro programa ocupa el 4173, elegir otro puerto, por ejemplo:

```bash
FRONTEND_PORT=4174 npm start
```

Si se cambia el puerto del backend, indicar su dirección, por ejemplo:

```bash
API_BASE_URL=http://127.0.0.1:3011 npm start
```

Estas variables se usan en la terminal; el servidor web no carga el `.env` con
credenciales del backend ni lo entrega como archivo público.

## 7. Iniciar sesión y cerrar sesión

En la esquina superior derecha se puede alternar entre **Claro** y **Oscuro**.
La elección se conserva al recargar y se mantiene en las pantallas de productos,
inventario y cotizaciones. Cambiar el tema no borra los campos de los formularios.
En móvil el control de tema muestra únicamente su icono. Junto a él se encuentra
el selector **Español / English**, también disponible en los diálogos. Cambiar
el idioma conserva campos, sesión y borradores. Las traducciones cubren las
pantallas, avisos, validaciones y PDF; consultar [IDIOMAS.md](IDIOMAS.md).

Usar una cuenta existente de la aplicación. Para la cuenta inicial, consultar
`API_BOOTSTRAP_USER` y `API_BOOTSTRAP_PASSWORD` en el `.env` privado del proyecto.
Si la contraseña ya se cambió mediante la API, usar la nueva.

La web guarda el token únicamente en memoria y lo envía como `Authorization: Bearer`.
Al recargar se debe iniciar sesión otra vez. Una respuesta HTTP 401 vuelve a la
pantalla de acceso; no se guardan contraseñas ni tokens en `localStorage` o
`sessionStorage`. El botón de cierre de sesión está disponible en escritorio y móvil.

![Pantalla de acceso](images/frontend-login.png)

**Mi cuenta** permite cambiar la contraseña propia y **Usuarios** permite al
administrador crear cuentas personales y gestionar accesos. La guía
[USUARIOS.md](USUARIOS.md) explica los pasos y las comprobaciones. La contraseña
inicial se conserva hasta que su propietario la cambie; después utiliza la
nueva desde la pantalla, sin editar `.env`.

## 8. Usar productos, inventario y cotizaciones

| Pantalla | Funciones de esta versión |
|---|---|
| Productos | Buscar por descripción inicial, filtrar activos/inactivos y recorrer páginas. El administrador crea y edita productos, incluida su baja lógica. |
| Inventario | Consultar por código, ver saldo y alerta de mínimo e historial paginado. Registrar movimientos según el rol. |
| Cotizaciones | Agregar productos por código y cantidad, quitar líneas, elegir vigencia, emitir y consultar el detalle de documentos guardados. |

| Rol | Controles disponibles |
|---|---|
| Administrador | Crear y editar productos, consultar inventario, registrar movimientos y emitir cotizaciones. |
| Vendedor | Consultar catálogo e inventario, registrar salidas por venta y emitir cotizaciones. |
| Lectura | Consultar productos, inventario, historial y cotizaciones. |

Los errores de validación y negocio se muestran sin ocultar los mensajes de la API.
Los datos procedentes de productos y documentos se escapan antes de mostrarlos en HTML.

![Catálogo de productos](images/frontend-catalogo.png)

## 9. Resolver una respuesta incierta sin duplicar operaciones

Antes de enviar un movimiento o una cotización, la web genera un UUID y conserva
el contenido de la solicitud en `sessionStorage`, asociado al usuario. Ese
almacenamiento es por pestaña y contiene datos de la operación, no credenciales.
Debe estar habilitado para registrar operaciones.

Si la respuesta se pierde o es incierta, aparece **Confirmar operación**. Ese
botón reenvía el mismo UUID y contenido. No se debe intentar registrar esa
operación con otro identificador. La interfaz bloquea crear nuevos movimientos
o cotizaciones mientras haya uno pendiente de confirmar.

Si se recarga la página, iniciar sesión como el mismo usuario en la misma pestaña
permite recuperar el pendiente. Al confirmar se elimina el registro temporal.
No cerrar la pestaña ni borrar su almacenamiento mientras haya una operación
pendiente: se perdería el identificador conservado por esta interfaz.

## 10. Comprobar la versión

Para ejecutar las pruebas del cliente y volver a compilar:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm test
```

**Resultado actual:** 18 pruebas pasaron: 7 del cliente inicial, 5 del PDF, 3 de
cuentas, 2 de traducciones y 1 del proxy. También se comprobaron seis grupos
de pantallas en ambos idiomas con una API simulada, sin escribir en CouchDB.
Las pruebas del cliente cubren cantidades, centavos, límites, redondeo
preciso, escape de contenido y manejo HTTP de sesión, permisos y respuestas inciertas.
Son pruebas del cliente; no sustituyen los flujos del navegador contra la API real.

**Comprobaciones realizadas en navegador con el backend real:**

| Flujo | Resultado observado |
|---|---|
| Login y catálogo | Sesión administradora iniciada y productos reales consultados. |
| Crear producto | Se creó `UI-PC-20261117`, identificado como prueba, a $0.25 y mínimo 2 unidades. |
| Entrada inicial | Se registraron 10 unidades desde el formulario. |
| Venta con respuesta perdida | La API guardó una salida de 3; se interrumpió deliberadamente la respuesta al navegador. El reintento confirmó la misma operación sin duplicarla: dos movimientos aceptados y saldo de 7. |
| Cotización | Se emitieron 2 unidades por $0.50 y se abrió el detalle guardado. |
| Cotización incierta y recarga | Una segunda cotización de 1 unidad por $0.25 se guardó antes de perder su respuesta. Tras recargar e iniciar sesión, se confirmó con el mismo identificador y se limpió el pendiente. |
| Vendedor | Sin controles de alta o edición del catálogo; únicamente venta en el formulario de movimientos y cotizaciones disponibles. |
| Lectura | Consultas disponibles, sin formularios de movimientos o emisión de cotizaciones. |
| Cierre de sesión | Regreso a la pantalla de acceso. Las dos cuentas ficticias creadas para probar los roles se desactivaron. |
| Adaptación móvil | Acceso y catálogo comprobados a 390 píxeles, sin desbordamiento del documento; tablas con desplazamiento dentro de su contenedor y cierre de sesión accesible. |
| Archivos privados | `GET /.env` desde el servidor web respondió HTTP 404. |

Las pérdidas de respuesta fueron simuladas en el navegador, después de que la
API real persistiera las operaciones. Los productos, movimientos y cotizaciones
de prueba permanecen en la base. Las capturas corresponden a esta revisión.

## 11. PDF y siguientes etapas

La descarga PDF ya está implementada: **Cotizaciones → Ver detalle → Descargar PDF**.
Consultar [COTIZACIONES_PDF.md](COTIZACIONES_PDF.md) para los requisitos de sus
pruebas, formato y resultados verificados.

Las pantallas de cuentas y contraseñas ya están implementadas; consultar
[USUARIOS.md](USUARIOS.md) para sus flujos y límites.
- La paginación con 61 productos, los conflictos de revisión y las respuestas
  retrasadas ya se comprobaron contra la API real. El procedimiento y la limpieza
  se explican en [PRUEBAS_FRONTEND.md](PRUEBAS_FRONTEND.md).
- Docker e idiomas ya están incorporados y comprobados. El frontend Docker está
  saludable en 4174 y su `/health` alcanza la API y CouchDB. Consultar
  [DOCKER_FRONTEND.md](DOCKER_FRONTEND.md) e [IDIOMAS.md](IDIOMAS.md).

El frontend no funciona sin la API local. La prueba de continuidad del backend
no convierte estas pantallas en una aplicación independiente de CouchDB local.
