# Español e inglés en las pantallas

## 1. Preparar las traducciones antes de utilizarlas

La interfaz conserva español como idioma inicial. `frontend/src/translations.ts`
reúne las traducciones al inglés de acceso, catálogo, inventario, cotizaciones,
usuarios, cuenta, controles accesibles, validaciones y mensajes del backend.
`i18n.ts` resuelve también textos variables como cantidades de registros,
movimientos, mínimos y avisos de reintento.

Los códigos, descripciones de productos y nombres de usuario son datos del
negocio: conservan su contenido original. Las unidades y roles se muestran
traducidos, pero sus valores enviados a la API siguen en español. El selector
unitario tiene valores explícitos para que elegir `gallon` siga enviando `galon`.
No se cambió el contrato ni la autenticación del backend.

## 2. Colocar el selector donde se necesita

El selector **Español / English** está arriba a la derecha junto al tema claro
u oscuro, tanto en acceso como en el panel. También aparece en los diálogos,
pues un diálogo abierto impide interactuar con la barra que queda detrás.
Los controles de idioma y tema comparten ancho y altura: 112 × 40 píxeles
en escritorio y 104 × 40 en móvil, tras el refinamiento visual en grafito. En pantallas pequeñas el acceso reserva
una fila superior para que ambos controles no se superpongan con la marca.

La elección se guarda en `localStorage` con la clave `ferreteria.language`.
El archivo `theme-init.js` recupera idioma y tema antes de cargar las pantallas.
Si el almacenamiento está bloqueado, se puede cambiar de idioma durante la visita.
El idioma no se guarda dentro de las cuentas ni contiene contraseñas.

## 3. Cambiar idioma sin perder lo escrito

Elegir English o Español actualiza textos, etiquetas accesibles, ayudas y
fechas. También cambia `lang` del documento, su título y descripción.
No recarga la página ni reconstruye formularios. Conserva contraseña escrita,
borradores, unidad seleccionada, cantidades, filtros, sesión y operación pendiente.

La traducción actualiza los nodos de texto y atributos de interfaz, conserva su
fuente española y observa los resultados que llegan después desde la API. Los
datos se excluyen mediante `translate="no"`; no se traduce con `innerHTML`.
Las fechas conservan su instante original y cambian solo su presentación.
Los precios siguen siendo USD y las cantidades se envían en milésimas.

## 4. Descargar una cotización en el idioma elegido

Elegir idioma antes de pulsar **Descargar PDF / Download PDF**. Se traducen
cabeceras, condiciones, unidades, paginación y fechas. El PDF mantiene códigos,
descripciones, responsable, importes, vigencia y fechas guardadas.
Las fechas impresas siguen usando la zona horaria de El Salvador.
El nombre del archivo conserva el identificador original de la cotización.

## 5. Comprobar el resultado

Con Node.js y las dependencias de desarrollo instalados:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm run check
npm test
```

Pasaron **18 pruebas**: las 14 anteriores y cuatro nuevas que cubren traducciones,
mensajes críticos, PDF inglés y destinos permitidos del proxy Docker.
Poppler comprueba el texto real extraído de los PDF, incluidos importes y datos
que coinciden con etiquetas como `Producto` o `Administrador` y deben conservarse.

Para repetir la comprobación del navegador, con la web encendida y Chrome instalado:

```bash
npm run test:languages
```

Si se usa el puerto alternativo de Docker:

```bash
FERRETERIA_TEST_URL=http://127.0.0.1:4174 npm run test:languages
```

La prueba utiliza una API simulada dentro de un contexto aislado del navegador.
No pide contraseña real ni escribe en CouchDB. Guarda su informe en `backups/idiomas-…`.
Seis grupos se comprobaron con Playwright en esta revisión:

1. Acceso, errores de credenciales, atributos accesibles y persistencia de idioma/tema.
2. Catálogo y formulario: borrador conservado y JSON con unidad y centavos correctos.
3. Inventario, motivos y formulario de movimientos con cantidad intacta.
4. Cotizaciones y detalle con datos originales en ambos idiomas.
5. Usuarios, roles y cuenta con contraseña en borrador conservada.
6. Móvil a 390 píxeles sin desbordamiento horizontal.

En cada pantalla se recorren los textos y atributos para detectar etiquetas sin
traducción. Estas comprobaciones validan la interfaz con datos controlados;
las pruebas anteriores contra la API real siguen documentadas aparte en
[PRUEBAS_FRONTEND.md](PRUEBAS_FRONTEND.md). La construcción y ejecución real del
nuevo contenedor frontend, ya saludable en 4174, tiene su registro en [DOCKER_FRONTEND.md](DOCKER_FRONTEND.md).

La ejecución comprobada utilizó la herramienta Playwright conectada, con resultado
`correcto`, guardado en `backups/idiomas-browser-verificado/resultado.json`. El
intento de lanzar Chrome desde `npm run test:languages` dentro del ejecutor
restringido quedó incompleto al cerrarse el proceso del navegador; su informe
se conserva aparte en `backups/idiomas-2026-11-19T04-01-08-243Z/resultado.json`.
No se contabiliza ese intento como una ejecución correcta del comando npm.
En la revisión visual también se corrigió el acceso móvil: el pie queda debajo
de la tarjeta y ya no comprime el formulario; la prueba comprueba ambas posiciones.

El ajuste de tamaños también se comprobó directamente en Docker (4174): CSS
servido idéntico al archivo local y controles con las mismas dimensiones a
1366, 390 y 360 píxeles, en español e inglés. Ya está aplicado en el contenedor.
