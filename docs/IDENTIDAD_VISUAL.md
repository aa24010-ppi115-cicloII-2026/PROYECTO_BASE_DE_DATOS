# Identidad visual de Ferretería El Progreso

## 1. Definir el símbolo

Se diseñó un emblema propio para la ferretería. La primera propuesta utilizó verde
y dorado; Rodrigo pidió después una paleta morada. El diseño aprobado utiliza gris y grafito en las superficies, morado en acciones
y pequeños acentos amarillos. La última sección detalla la paleta y sus capturas.
La tuerca hexagonal representa los materiales; el martillo,
el trabajo y las herramientas; los escalones, la idea de progreso.

El nombre se mantiene como texto HTML junto al emblema para conservar legibilidad.
La imagen contiene solamente el símbolo y tiene fondo transparente.

## 2. Generar y refinar el archivo

Se utilizó la herramienta integrada de generación de imágenes, con la skill
`imagegen`, en modo integrado; no se utilizó una clave de API ni el modo CLI.
La primera propuesta se refinó para limpiar el fondo y mejorar los márgenes.
El resultado final se copió al repositorio, conservando los originales de generación.

Archivo final: [`frontend/assets/logo-el-progreso-v1.png`](../frontend/assets/logo-el-progreso-v1.png).
Es un PNG RGBA de 1254 × 1254 píxeles, con transparencia; no es un archivo vectorial.
El PNG conserva el dorado original. La interfaz lo presenta morado en el acceso y blanco sobre grafito en la barra
lateral, mediante CSS y sin modificar ni perder el archivo original.

### Paleta y composición de la primera revisión morada

| Tono | Uso |
|---|---|
| Ciruela profundo `#24103F` | Fondo protagonista y navegación. |
| Violeta `#7043A2` | Botones, acentos y profundidad. |
| Lavanda `#CFB2FF` | Titular, reflejos y contraste con fondos oscuros. |

En aquella revisión el formulario se colocó en una tarjeta clara sobre lila suave. Los
colores también se aplican al catálogo, inventario y cotizaciones, para mantener
una identidad común después del acceso.

Los tres cuadrados decorativos se sustituyeron por una ilustración tridimensional
de taladro, martillo, llave ajustable, cinta métrica y tuercas. Se generó con la
herramienta integrada de imágenes y se guardó en
[`frontend/assets/herramientas-morado-v1.png`](../frontend/assets/herramientas-morado-v1.png).
La composición se muestra sin recortar las herramientas en escritorio y se reduce
como acompañamiento visual en móvil, conservando la legibilidad del formulario.

Prompt utilizado para la composición:

```text
Create a premium 3D editorial illustration for the login page of a modern hardware store, Ferretería El Progreso. Landscape 3:2 composition, no text, no logos, no letters. A beautifully art-directed compact sculptural arrangement of recognizable real hardware tools: cordless electric drill as hero, steel claw hammer, adjustable wrench, yellow-lilac measuring tape and several hexagonal nuts. Objects arranged dynamically over two refined geometric display plinths, slight isometric perspective, crisp realistic materials, brushed metal, matte polymer. Main palette deep aubergine purple #24103F, rich violet #7950D6, soft lavender #C4ACF3, with subtle ivory and silver highlights. The tools must be identifiable and elegant, not cartoon toys, no excessive clutter. Studio lighting with a lilac rim light and subtle natural contact shadows. Deep purple seamless background #24103F at all edges that blends into a purple website; keep the composition mostly in central 75% of the image with ample dark breathing room, tools fully in frame. High-end brand campaign visual, confident and polished, beautiful depth and strong silhouettes, not a stock hardware photo. No UI, no typography, no watermark.
```

### Refinamiento intermedio: gris continuo y menos adornos

Se eliminó la división de fondos y se eligió un único gris `#F4F4F6`, texto
oscuro y acentos morados discretos. El acceso usa una tarjeta blanca, bordes
finos y una sombra suave. El logo se presenta morado en el acceso y blanco en
la navegación oscura del panel.

Se quitó el fondo de la ilustración con la herramienta integrada de imágenes,
conservando las herramientas. El recorte se guardó en
[`frontend/assets/herramientas-recorte-v1.png`](../frontend/assets/herramientas-recorte-v1.png).
Así los objetos se integran en el gris sin un bloque morado detrás.

Prompt de edición:

```text
Background extraction edit. Preserve the exact hardware tool arrangement, object proportions, materials and purple/silver/yellow colors of this image: the drill, hammer, wrench, tape measure, nuts and the two plinths must stay unchanged. Remove ONLY the dark purple studio background, making every area outside the objects fully transparent, including all gaps between tools. Clean professional product cutout with precise smooth edges, no fringe, no purple backdrop, no new text or elements. Keep all tools fully visible within the original landscape composition. This transparent cutout will be displayed on a very light neutral gray website background.
```

### Temas claro y oscuro — 18 de noviembre de 2026

Se incorporó un botón en la esquina superior derecha del acceso y en la cabecera
del panel. El tema claro conserva el fondo gris continuo y la tarjeta blanca.
El oscuro utiliza fondo carbón `#17151B`, superficies `#221F28` y acentos lilas.
También adapta formularios, tablas, avisos y diálogos de las pantallas interiores.

Antes de cargar los estilos, `frontend/assets/theme-init.js` recupera la
preferencia para evitar un destello claro cuando se eligió oscuro. La primera
visita utiliza claro. El botón guarda únicamente `light` o `dark` en
`localStorage`, bajo `ferreteria.theme`; no contiene credenciales ni modifica
el almacenamiento de operaciones pendientes. Si el navegador bloquea este
almacenamiento, se puede cambiar el tema durante la visita, aunque no persistirá.

`frontend/src/theme.ts` aplica el cambio sin volver a dibujar los formularios.
El botón tiene etiqueta accesible, estado `aria-pressed` y foco visible. En móvil
se muestra el icono para ocupar menos espacio, conservando su nombre accesible.
Los ajustes de ambos temas están organizados en `frontend/src/themes.css`.

Se comprobó el cambio, la persistencia al recargar, la conservación de campos
escritos, el acceso y catálogo con la API real, inventario, diálogo de movimientos,
cotizaciones y cierre de sesión. Se revisaron acceso y panel a 390 píxeles sin
desbordamiento. La construcción y las 7 pruebas existentes del cliente pasaron.

![Acceso en tema oscuro](images/frontend-login-oscuro.png)

El selector Español / English ya está integrado junto al control de tema y
en los diálogos. Incluye traducciones de pantallas, avisos, validaciones y PDF,
conservando los datos originales y los formularios. Los detalles y pruebas
están en [IDIOMAS.md](IDIOMAS.md).

Los estilos del acceso se reorganizaron en `frontend/src/login.css`, eliminando
las reglas anteriores de esa pantalla del CSS general. La construcción copia
ambos archivos CSS. Se comprobó la compilación y las vistas de escritorio y
390 píxeles, sin desbordamiento del documento. El servidor sigue encendido.

### Prompt inicial

```text
Use case: logo-brand. Create one refined professional emblem logo for the Salvadoran hardware store Ferretería El Progreso, for use as the icon beside an existing HTML wordmark in a dark forest-green website. Deliver a single square standalone graphic with genuinely transparent background, no text at all, no typography, no watermark, no mockup or presentation board. Design an original compact geometric mark combining a sturdy hexagonal nut outline with a clever simple upright hammer in negative space and a subtle upward step suggesting progress. Balanced, memorable, approachable, premium hardware-store identity, bold readable silhouette at 40px, crisp flat vector-like edges, generous clean space. Solid warm golden yellow #EDC86B as primary fill, dark forest green #173B34 only if useful; the graphic must read clearly when placed on forest green. No gradients, no shadows, no metallic textures, no 3D, no thin tiny details, no extra tools or visual clutter. Emblem fills about 85 percent of square canvas, centered.
```

### Prompt final de refinamiento

```text
Refine this exact logo into a perfectly clean, flat, professional brand asset. Preserve the hexagonal hardware nut, upright hammer, and ascending three-step geometry. Change only rendering quality, spacing, and color: use a single perfectly uniform opaque flat golden yellow #EDC86B, with absolutely no gradients, texture, shadows, distressed grain, colored fringe, or ghost pixels. The large internal spaces between hammer and hexagon must be COMPLETELY TRANSPARENT with smooth crisp edges, not pale gold or semitransparent. Background outside emblem must be fully transparent. Center the symbol with a generous 10% transparent margin on all four sides so nothing touches the edge. Strong thick simple silhouette recognizable at 40px. No text, no watermark, no mockup. This is the final clean web logo file, not a presentation.
```

## 3. Integrar antes de compilar

`scripts/build.mjs` copia `frontend/assets/` a `dist/assets/` durante la construcción.
El servidor web reconoce PNG y entrega la imagen con el tipo `image/png`.

Se sustituyó el signo `+` provisional por el emblema en el componente compartido
de marca. Así aparece tanto en el acceso como en la barra lateral. El mismo PNG
se utiliza como icono de la pestaña, declarado en `frontend/index.html`.
La imagen es decorativa junto al nombre y utiliza `alt=""`; el nombre accesible
permanece en el texto del enlace. CSS controla su tamaño sin modificar el original.

## 4. Construir y comprobar

Desde `frontend/` se ejecutó `npm run build`. La construcción pasó. Se reinició
el servidor web para aplicar el soporte PNG y se comprobó:

- HTTP 200 y tipo `image/png` para `/assets/logo-el-progreso-v1.png`.
- Carga de la imagen y referencia del icono de pestaña en el navegador.
- Inspección visual del emblema sobre el fondo verde de la pantalla de acceso.

Después del cambio de paleta se repitió la construcción y se comprobó el acceso
y catálogo contra la API real. Se inspeccionaron las vistas de escritorio y de
390 píxeles, sin desbordamiento del documento. Las capturas actuales muestran la
versión actual, incluido `docs/images/frontend-acceso-movil.png`.

La captura actualizada de acceso está en
[`docs/images/frontend-login.png`](images/frontend-login.png).

Para ver el cambio en una pestaña ya abierta, recargar la página. Si el navegador
conserva el icono anterior de pestaña, realizar una recarga completa con `Ctrl+F5`.

## Refinamiento visual: grafito, morado y amarillo industrial

Esta propuesta conserva el logo y la ilustración de herramientas existentes.
Primero se definieron las funciones de cada color; después se ajustaron las
superficies claras y oscuras, la tipografía y los tamaños; finalmente se compiló
y revisó el resultado en navegador. Rodrigo aprobó esta apariencia y solicitó
su commit y push en `cortez`, incluyendo las capturas y la documentación revisada.
El procedimiento de publicación está en el paso 27 de
[INSTALACION_LOCAL.md](INSTALACION_LOCAL.md).

| Color | Uso |
|---|---|
| Grafito `#252831` | Barra lateral y estructura del panel. |
| Gris claro `#f3f4f6` | Fondo del acceso y del espacio de trabajo. |
| Morado `#62388a` | Acciones principales e identidad de marca. |
| Amarillo industrial `#e9b73e` | Línea de la tarjeta, marca de navegación y detalles decorativos. |
| Grafito oscuro `#17191f` | Fondo del modo oscuro, con superficies y textos de mayor contraste. |

El amarillo se usa en detalles, evitando texto amarillo sobre blanco. Los
indicadores de conexión conservan su significado: verde disponible y rojo sin
conexión. Los textos de apoyo se oscurecieron en el modo claro y se aclararon
en el oscuro. Los campos de acceso utilizan 16 píxeles, sus etiquetas 14 y el
botón principal 15. También se aumentó la lectura de tablas, filtros y ayudas.

Idioma y tema siguen teniendo dimensiones iguales: 112 × 40 píxeles en escritorio
y 104 × 40 en móvil. El ancho móvil se amplió para que el nombre del idioma
quede visible. No se cambiaron las traducciones, los datos ni las operaciones.

Se comprobó la construcción y se recorrieron de nuevo los seis grupos de
pantallas con Playwright y una API simulada, sin escribir en CouchDB. Se revisaron
acceso claro/oscuro, panel y móvil. La propuesta está disponible en el servidor
Node del **4173**. Para llevarla al contenedor del 4174 hay que reconstruirlo:

```bash
docker compose up -d --build frontend
```

La imagen Docker de esta propuesta todavía no se reconstruyó desde el ejecutor.
Las capturas corresponden a los archivos nuevos servidos por Node.

![Acceso claro con gris, morado y amarillo](images/frontend-grafito-claro.png)

![Acceso oscuro con superficies grafito](images/frontend-grafito-oscuro.png)

![Acceso móvil con textos más legibles](images/frontend-grafito-movil.png)
