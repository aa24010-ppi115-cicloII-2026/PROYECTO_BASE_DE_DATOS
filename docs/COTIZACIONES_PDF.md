# Descarga PDF de cotizaciones

Implementación local del 18 de noviembre de 2026 en la rama `cortez`.

## 1. Revisar de dónde salen los datos

La API ya conserva cada cotización como un documento, con descripción, cantidad,
unidad, precio unitario, subtotal, total, emisión, vencimiento y usuario responsable.
La descarga utiliza ese documento; no vuelve a consultar precios de productos.
Por eso editar el catálogo después no cambia una cotización anterior.

Al pulsar **Descargar PDF**, la web hace `GET /api/cotizaciones/{operacion_id}`
con la sesión actual. Si falla esa lectura, muestra el error y no genera un
documento a partir de datos sin confirmar. La descarga no crea cotizaciones,
movimientos ni reservas de inventario.

## 2. Preparar el generador y las fuentes antes de compilar

Se incluyeron dentro de `frontend/assets/`:

- pdf-lib 1.17.1, para generar el archivo.
- fontkit 1.1.1, para incorporar las fuentes al documento.
- Noto Sans regular y negrita, para mostrar texto seleccionable con tildes y ñ.
- Las licencias, procedencia y un manifiesto de integridad de las copias.

Los paquetes se descargaron desde npm y se verificaron sus hashes SHA-512 contra
el registro oficial. Las fuentes provienen de `fonts-noto-core`, ya instalado
en esta PC. El proyecto conserva sus archivos y licencias, así que otro equipo
no tiene que instalarlas para descargar el PDF desde la web.

Estos recursos se cargan desde el servidor local solo al pedir el primer PDF.
Durante el uso no se consulta un CDN ni se envía la cotización a un servicio externo.
La API y el frontend locales sí deben estar encendidos.

La procedencia completa está en
[`frontend/assets/vendor/README.md`](../frontend/assets/vendor/README.md).

El PDF utiliza el idioma seleccionado al iniciar su descarga. Etiquetas, unidades,
condiciones y fechas están disponibles en español e inglés; las descripciones,
códigos, responsable e importes conservan los datos guardados. Véase
[IDIOMAS.md](IDIOMAS.md).

## 3. Construir el documento

`frontend/src/quote-pdf.ts` genera una hoja A4 con:

1. Logo y nombre de la ferretería.
2. Referencia completa de la cotización y un identificador abreviado visible.
3. Fechas originales, mostradas en la hora de El Salvador, y moneda USD.
4. Productos con sus códigos, cantidades, unidades, precios y subtotales guardados.
5. Total original y condiciones comerciales del alcance actual.
6. Numeración de páginas.

Las descripciones se ajustan al ancho de su columna. Si no caben más filas,
continúa en otra página repitiendo la cabecera y conservando todas las líneas.
El bloque del total y las condiciones se mantiene fuera del pie de página.

El PDF utiliza una presentación clara para imprimir independientemente del tema
claro u oscuro de la interfaz. Es una cotización: no una factura fiscal; no
añade impuestos, descuentos o cargos que no existan en la cotización guardada.

Antes de generar, se comprueban el identificador, las fechas y la igualdad del
total con los subtotales. Si un carácter no está incluido en la fuente disponible,
se muestra un error explícito en vez de exportar texto perdido o incompleto.
No se cambian las descripciones para forzar la descarga.

## 4. Compilar y arrancar

Desde la carpeta del frontend:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS/frontend"
npm run build
npm start
```

`build` comprueba TypeScript, compila el generador y copia bibliotecas, fuentes e
imágenes a `dist/assets/`. `start` enciende el servidor web. Para este cambio se
añadió el tipo `font/ttf` al servidor; fue reiniciado para aplicarlo.

Si ya hay un servidor en el 4173, no arrancar un segundo: utilizar el existente
o detenerlo desde su terminal antes de repetir `npm start`.

## 5. Descargar desde las pantallas

1. Abrir http://127.0.0.1:4173 e iniciar sesión.
2. Entrar en **Cotizaciones**.
3. Abrir **Ver detalle** en una cotización guardada.
4. Pulsar **Descargar PDF** y esperar a que el navegador reciba el archivo.

El nombre es `cotizacion-el-progreso-<UUID>.pdf`. El botón se desactiva mientras
trabaja para evitar clics simultáneos y vuelve a estar disponible al terminar.
Los errores aparecen también dentro del detalle, donde se puede reintentar.
Los roles con acceso a consultar la cotización pueden descargarla.

![Detalle con descarga PDF](images/frontend-cotizacion-pdf.png)

## 6. Comprobar los archivos generados

Las pruebas del PDF utilizan Poppler para leer el contenido como lo haría un
visor real. Antes de ejecutarlas, comprobar que esté disponible:

```bash
command -v pdftotext
```

En esta PC se verificó `/usr/bin/pdftotext`, ya instalado. No se instaló software
del sistema en esta etapa. En otro equipo, estas pruebas requieren `pdftotext`
(paquete `poppler-utils` en Linux Mint); descargar desde el navegador no lo requiere.

Con ese requisito preparado, ejecutar desde `frontend/`:

```bash
npm test
```

**Resultado: 11 pruebas correctas**, las 7 del cliente anterior y 4 nuevas:

- PDF válido con precios, fechas y texto acentuado, sin modificar la cotización.
- 100 líneas con descripciones largas: todas aparecen en el PDF, con paginación
  y un solo total de $156.00; la muestra produjo 15 páginas.
- Rechazo de totales alterados, fechas inválidas e identificadores inseguros.
- Error explícito cuando la fuente no puede representar un carácter.

**Prueba real en navegador:** se descargó la cotización
`26171deb-d5be-4543-ae0f-a459d45acf1f`, por $0.50. La auditoría de solicitudes
durante la descarga registró solo el GET de esa cotización, sin consultar
productos ni realizar POST. Se comprobó con `pdfinfo` y `pdftotext` que era A4,
de una página, con datos originales y fechas del 17 y 24 de noviembre, y se
renderizó a imagen para inspeccionar el diseño.

También se simuló HTTP 503 en la lectura de la cotización: el error apareció en
el detalle y el botón permitió reintentar. Al retirar la simulación se descargó
correctamente. El diálogo se revisó a 390 píxeles sin desbordamiento. Al terminar
se cerró la sesión de prueba.

Los archivos de esa comprobación están en `backups/pdf-verificacion-20261118/`,
excluidos de Git. No se crearon nuevas cotizaciones ni movimientos para esta prueba.
