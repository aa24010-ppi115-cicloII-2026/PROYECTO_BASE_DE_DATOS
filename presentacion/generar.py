"""Genera la exposición sin acceder a credenciales ni a los servicios del proyecto.
Dependencias: python-pptx==1.0.2, python-docx==1.2.0, Pillow.
Ejecutar desde cualquier carpeta: python generar.py
"""
from pathlib import Path
import base64
import html
import json
from pptx import Presentation
from pptx.util import Inches, Pt
from pptx.dml.color import RGBColor
from pptx.enum.shapes import MSO_SHAPE
from docx import Document
from docx.shared import Inches as DInches, Pt as DPt, RGBColor as DColor
from PIL import Image

OUT = Path(__file__).resolve().parent
ROOT = OUT.parent
S = []
def slide(section, title, subtitle, kind, content, speech, cue, seconds=50, source=''):
    S.append(dict(section=section,title=title,subtitle=subtitle,kind=kind,content=content,speech=speech,cue=cue,seconds=seconds,source=source))

slide('EL PROYECTO', 'El Progreso', 'Inventario y cotizaciones que comienzan en la sede.', 'cover',
      ['FERRETERÍA · SISTEMA DE INFORMACIÓN', 'Proyecto académico · Bases de datos · UES', 'TypeScript / Rust / CouchDB'],
      'Buenos días. Presentamos Ferretería El Progreso, un proyecto académico de inventario y cotizaciones para una ferretería hipotética. La idea central es que las operaciones se confirmen en la sede y que una segunda instancia reciba los cambios mediante replicación. En esta exposición veremos el problema, la arquitectura, el modelo documental, las reglas que protegen el inventario y la evidencia de las comprobaciones registradas. Al final mostraremos el recorrido de uso y los límites del prototipo.',
      'Presentar al equipo de viva voz. No se incluyen nombres que no figuran en el repositorio.',40,'README.md')
slide('01 / CONTEXTO', 'El trabajo no debería detenerse', 'Escenario de diseño: una ferretería con conectividad externa intermitente.', 'cards',
      [('Existencias', 'Saber qué materiales hay y cuándo reponer.'), ('Trazabilidad', 'Conocer quién registró cada entrada y salida.'), ('Cotizaciones', 'Conservar lo ofrecido aunque cambien los precios.')],
      'El escenario que abordamos es hipotético. Una ferretería necesita consultar materiales, registrar entradas y salidas y preparar cotizaciones. Cuando estos procesos dependen de una conexión externa, una interrupción puede afectar la atención. También necesitamos evitar que una salida supere el saldo disponible y que un reintento duplique una operación. Por eso el diseño une operación local, historial y reglas de validación. Este trabajo no es un estudio realizado dentro de un comercio real: es un prototipo académico con datos de demostración.',
      'Explicar el problema sin afirmar que se entrevistó a una ferretería real.',45,'docs/ESTADO_PROYECTO.md')
slide('02 / PROPUESTA', 'Una operación local, un historial claro', 'Objetivo: gestionar catálogo, movimientos y cotizaciones con persistencia local.', 'cards',
      [('Registrar', 'Catálogo y movimientos asociados a cada producto.'), ('Proteger', 'Permisos, saldo suficiente y reintentos sin duplicación.'), ('Compartir', 'Cotizaciones en PDF y cambios replicados a otra instancia.')],
      'La propuesta es gestionar el catálogo, calcular existencias a partir de movimientos y emitir cotizaciones con precios conservados. La API concentra las validaciones y utiliza CouchDB local como base principal. El alcance implementado incluye cuentas individuales, tres roles, consulta del historial, alertas de mínimo y descarga de cotizaciones en PDF. La interfaz permite español e inglés y temas claro y oscuro. La comparación experimental con PostgreSQL forma parte de la investigación planteada, pero no se ha ejecutado; la retomaremos en los pendientes.',
      'Conectar los objetivos con los módulos que se mostrarán.',45,'README.md; docs/FRONTEND.md')
slide('03 / ARQUITECTURA', 'La sede confirma. La réplica recibe.', 'El navegador utiliza la API; CouchDB permanece detrás del servidor.', 'architecture',
      [('Interfaz', 'TypeScript\nHTML + CSS'), ('API local', 'Rust · Axum\nReglas y permisos'), ('Base local', 'CouchDB\nDocumentos JSON'), ('Réplica', 'CouchDB\nRemoto simulado')],
      'El recorrido comienza en una interfaz TypeScript. Un servidor Node entrega los archivos y reenvía las solicitudes a la API Rust, construida con Axum. La API aplica los permisos y las reglas del negocio y escribe en CouchDB local. Desde allí se configura replicación continua hacia otra instancia CouchDB. Todo se organiza con Docker Compose. La confirmación de una escritura local no significa que la copia remota ya la tenga. Además, las dos instancias de esta demostración están en la misma computadora; la instancia llamada remota todavía es simulada y no está alojada en internet.',
      'Recorrer el diagrama de izquierda a derecha. La última flecha es asíncrona.',65,'compose.yaml; backend/Cargo.toml; docs/FRONTEND.md')
slide('04 / BASE DE DATOS', 'Tres documentos. Un flujo de negocio.', 'Base «ferreteria» · JSON · schema_version: 1', 'model',
      [('PRODUCTO', '_id · código · descripción\nunidad · precio_centavos\nstock_minimo_milesimas · activo'), ('MOVIMIENTO', 'producto_id · clase\ncantidad_milesimas · motivo\nactor_id · creado_en'), ('COTIZACIÓN', 'lineas[] con producto y precio\ntotal_centavos · actor_id\ncreado_en · valida_hasta')],
      'El modelo principal utiliza una base llamada ferreteria y tres tipos de documentos. El producto describe el material, su unidad, precio y mínimo. El movimiento referencia al producto e indica entrada o salida, cantidad, motivo, actor y fecha. Una cotización contiene sus líneas dentro del mismo documento y conserva los datos comerciales de cada producto. Un producto puede tener muchos movimientos y aparecer en muchas líneas de cotización. Son referencias entre documentos, no claves foráneas impuestas por CouchDB; la API comprueba que las referencias y las reglas sean válidas. El saldo no se guarda como un campo editable del producto.',
      'Señalar las referencias y las líneas embebidas. Evitar llamar tablas a los documentos.',65,'docs/MODELO_DATOS.md')
slide('05 / DECISIÓN TÉCNICA', '¿Por qué CouchDB en este prototipo?', 'El modelo documental acompaña las cotizaciones y la replicación propuesta.', 'cards',
      [('Documentos JSON', 'Productos y movimientos separados; líneas de cotización embebidas.'), ('Consultas Mango', 'Índices por descripción, producto y fecha; acceso por ID para códigos.'), ('Revisiones + réplica', '_rev controla ediciones; la API trata conflictos y valida referencias.')],
      'CouchDB encaja en la propuesta porque el sistema trabaja con documentos JSON y utiliza replicación entre instancias. Una cotización puede conservar sus líneas en un mismo documento. Las consultas usan índices Mango para catálogo, movimientos por producto y cotizaciones por fecha. Buscar por código utiliza el identificador del producto; buscar por descripción usa un prefijo normalizado. Las revisiones ayudan a detectar ediciones desactualizadas. Esta elección trae responsabilidades: CouchDB no impone nuestras reglas de negocio ni vuelve atómicas las escrituras de varios documentos. Por ello no afirmamos que sea superior a PostgreSQL: esa comparación requeriría un experimento equivalente.',
      'Explicar una ventaja y su responsabilidad técnica, sin inventar resultados comparativos.',55,'docs/MODELO_DATOS.md; docs/ESTADO_PROYECTO.md')
slide('06 / INVENTARIO', 'El saldo se explica con movimientos', 'Cada operación aceptada deja historial; una corrección es otro movimiento.', 'inventory',
      [('100', 'bolsas de entrada'), ('− 5', 'bolsas de salida'), ('= 95', 'bolsas disponibles')],
      'Tomemos el ejemplo documentado del cemento. Una entrada de cien bolsas y una salida de cinco dejan noventa y cinco. Para reconstruir ese saldo se consultan todos los movimientos, incluyendo todas las páginas. Los movimientos aceptados no se editan ni se eliminan: una corrección autorizada genera otro movimiento con su explicación. Así se conserva la trazabilidad. El sistema rechaza una salida que supera el saldo y muestra alerta cuando la existencia es menor o igual al mínimo. Este ejemplo es un dato de demostración del modelo, no una consulta nueva a la base en este momento.',
      'Hacer la cuenta con el público. Recalcar que crear un producto no crea existencias.',55,'docs/MODELO_DATOS.md')
slide('07 / INTEGRIDAD', 'Reintentar no debe descontar dos veces', 'ID estable por operación + escritor local único + diario persistente.', 'cards',
      [('Mismo ID y contenido', 'El reintento recupera la operación original.'), ('Dos salidas en disputa', 'Con saldo de 5, dos salidas de 4 no pueden aceptarse ambas.'), ('Respuesta incierta', 'Se reconcilia la operación antes de continuar con ese producto.')],
      'Una petición puede persistirse aunque su respuesta se pierda. Si el usuario reintenta, no queremos registrar otra salida. Para resolverlo, cada operación conserva un identificador estable: con el mismo ID y contenido se devuelve el resultado original, mientras que reutilizarlo con datos distintos se rechaza. El inventario se coordina mediante un único proceso escritor local y un diario persistente. Si quedan cinco unidades y llegan dos salidas de cuatro, solo una debe aceptarse. Si una escritura queda incierta, primero se reconcilia. Esta garantía exige conservar el volumen del diario y no cubre ventas simultáneas desde dos sedes desconectadas.',
      'Usar el ejemplo de 5 y dos salidas de 4 para explicar concurrencia.',65,'docs/API.md; backend/tests/inventario.rs')
slide('08 / COTIZACIONES', 'Lo ofrecido conserva su precio', 'La cotización emitida y su PDF utilizan los datos persistidos.', 'quote',
      [('DINERO', '925 centavos = $9.25'), ('CANTIDAD', '1250 milésimas = 1.250 m'), ('REDONDEO', '1.250 m × $1.25 = $1.56')],
      'La API calcula importes usando dinero en centavos y cantidades en milésimas de la unidad. Por ejemplo, mil doscientas cincuenta milésimas representan uno punto doscientos cincuenta metros. A un precio de un dólar con veinticinco por metro, el subtotal redondeado es un dólar con cincuenta y seis. Primero se redondea cada línea y después se suman los subtotales. La cotización conserva descripción, unidad, cantidad y precio original; por eso una actualización posterior del catálogo no altera el documento emitido ni su PDF. Cotizar no reserva ni descuenta inventario. La salida se registra aparte y este PDF no es una factura fiscal.',
      'Aclarar la diferencia entre emitir una cotización y registrar una salida.',60,'docs/MODELO_DATOS.md; docs/COTIZACIONES_PDF.md')
slide('09 / SEGURIDAD', 'Cada cuenta tiene una responsabilidad', 'La autorización se comprueba en la API, además de reflejarse en la interfaz.', 'cards',
      [('Administrador', 'Gestiona catálogo, cuentas y movimientos autorizados.'), ('Vendedor', 'Consulta, emite cotizaciones y registra salidas por venta.'), ('Lectura', 'Consulta la información sin registrar operaciones comerciales.')],
      'El sistema distingue administrador, vendedor y lectura. El administrador gestiona catálogo y cuentas y puede registrar los movimientos autorizados. El vendedor consulta, emite cotizaciones y registra salidas por venta. El rol de lectura permite consultar información. La seguridad no depende de ocultar botones: el backend valida cada permiso. Las contraseñas se guardan como hash Argon2id y las sesiones vencen y pueden revocarse. El actor de una operación se obtiene de la sesión autenticada. Las sesiones actuales están en memoria y se invalidan al reiniciar la API, aunque las cuentas se conservan en el volumen persistente.',
      'No mostrar ni leer contraseñas, tokens o el archivo .env.',50,'docs/USUARIOS.md; docs/API.md')
slide('10 / EXPERIENCIA', 'Del catálogo a la operación', 'Búsqueda, paginación y acceso al inventario desde la interfaz.', 'screenshot',
      ['docs/images/frontend-catalogo.png', 'Captura existente del repositorio · incluye productos ficticios de prueba.'],
      'Esta es una captura de la interfaz incluida en el repositorio. El catálogo muestra código, descripción, unidad, precio, mínimo y estado. Desde cada fila se accede al inventario y, según el permiso, a la edición. La búsqueda utiliza el inicio de la descripción y la paginación sigue los cursores de la API. Si otra persona actualiza un producto antes de guardar nuestro formulario, la revisión antigua se rechaza y la interfaz permite recargar los datos actuales. Los productos de esta imagen son ficticios y fueron usados para comprobar el sistema; la imagen no representa una conexión en vivo.',
      'Señalar búsqueda, navegación e inventario. Captura de una etapa anterior de la identidad visual.',45,'docs/PRUEBAS_FRONTEND.md; docs/images/frontend-catalogo.png')
slide('11 / IDENTIDAD VISUAL', 'Una interfaz que también se adapta', 'Grafito, morado y amarillo industrial · Español / English · Claro / Oscuro.', 'screenshot',
      ['docs/images/frontend-grafito-oscuro.png', 'Diseño aprobado · captura de acceso disponible en el repositorio.'],
      'La identidad visual usa grafito para estructura, morado para acciones y amarillo como acento. La interfaz permite cambiar entre español e inglés y entre tema claro y oscuro, conservando los campos del formulario. También hay adaptación a pantallas móviles y el PDF se genera en el idioma elegido. Esta imagen muestra el diseño aprobado en el repositorio. La documentación señala que la versión servida por un contenedor depende de haber reconstruido su imagen, por lo que no debemos asumir que una publicación de código cambia automáticamente la pantalla de una instalación existente.',
      'Describir la captura sin prometer que el contenedor en vivo tenga esta misma versión.',40,'docs/IDENTIDAD_VISUAL.md; docs/IDIOMAS.md')
slide('12 / CONTINUIDAD', 'Si la réplica cae, la sede puede continuar', 'Mientras la API y CouchDB local permanezcan disponibles.', 'cards',
      [('1 · Confirmar local', 'La API escribe contra CouchDB de la sede.'), ('2 · Recuperar la réplica', 'Al volver la instancia remota, se verifica la convergencia.'), ('3 · Proteger la copia', 'Un respaldo debe restaurarse y conservarse fuera del equipo.')],
      'La comprobación registrada detuvo únicamente CouchDB remoto, guardó una entrada local, volvió a encender la instancia y verificó que los documentos coincidieran. Eso respalda la continuidad local ante indisponibilidad de ese servicio. No demuestra funcionamiento con la base local apagada, ni simula por sí solo una red real con latencia o pérdida de paquetes. También se documentó una restauración en un entorno aislado. Sin embargo, esa copia es anterior a algunos cambios recientes: queda generar y verificar un respaldo actualizado y conservarlo en otro dispositivo. Replicar documentos no reemplaza esa tarea de respaldo.',
      'Distinguir caída de la réplica, caída de la base local y pérdida del disco.',55,'docs/INSTALACION_LOCAL.md, pasos 10, 11 y 28')
slide('13 / EVIDENCIA', 'Qué está comprobado en el registro', 'Resultados documentados del 17–18 de noviembre; no son una nueva ejecución.', 'evidence',
      [('33', 'pruebas Rust', '15 unitarias + 18 de integración'), ('18', 'pruebas del cliente', 'Incluyen PDF y cuentas'), ('61', 'productos ficticios', 'Paginación y conflicto HTTP 409')],
      'La documentación registra treinta y tres pruebas Rust, divididas en quince unitarias y dieciocho de integración, además de formato y Clippy. Registra dieciocho pruebas del cliente, incluyendo PDF y cuentas. Para paginación se utilizaron sesenta y un productos ficticios: se verificaron páginas de veinticinco, veinticinco y once registros, conflicto de revisión y una respuesta de búsqueda retrasada. Esos productos se dejaron inactivos. También hay comprobaciones de permisos, reinicios y réplica. Debemos distinguir evidencias: parte de la revisión visual e idiomas utiliza API simulada; los flujos reales y sus resultados están identificados por separado. No estamos presentando estas cifras como una ejecución realizada hoy.',
      'No sumar los grupos de idiomas a las pruebas como si fueran la misma suite.',60,'README.md; docs/INSTALACION_LOCAL.md; docs/PRUEBAS_FRONTEND.md')
slide('14 / DEMOSTRACIÓN', 'Una historia en cinco pasos', 'Puede recorrerse en vivo o explicarse con las capturas y el ejemplo documental.', 'demo',
      [('01', 'Acceder', 'Cuenta y rol'), ('02', 'Consultar', 'Producto y saldo'), ('03', 'Registrar', 'Entrada o salida'), ('04', 'Cotizar', 'Emitir y descargar PDF'), ('05', 'Verificar', 'Historial y existencias')],
      'Para demostrar el sistema seguiremos un recorrido corto. Primero entraremos con una cuenta preparada y revisaremos el rol. Después buscaremos un producto y consultaremos sus existencias e historial. Si tenemos un entorno de demostración autorizado, registraremos un movimiento identificado como prueba y verificaremos su efecto. Luego emitiremos una cotización y descargaremos su PDF. Por último regresaremos al inventario para explicar que la cotización no descuenta saldo. Si no hay un entorno preparado, podemos recorrer la captura del catálogo y el ejemplo de cien menos cinco igual a noventa y cinco sin escribir en la base compartida.',
      'Reservar 90 s. No improvisar escrituras en la base habitual; usar datos de demostración preparados.',90,'docs/FRONTEND.md; docs/MODELO_DATOS.md')
slide('15 / ALCANCE', 'Un prototipo funcional con límites definidos', 'El siguiente avance debe cerrar recuperación y medición experimental.', 'cards',
      [('Implementado', 'Catálogo, inventario, roles, cotizaciones, PDF y réplica local → remota.'), ('Límites actuales', 'Una sede y un escritor. Remoto simulado. No hay atomicidad entre varios productos.'), ('Pendiente', 'Respaldo actualizado y externo; comparación equivalente con PostgreSQL y mediciones.')],
      'El resultado es un prototipo funcional de inventario y cotizaciones con una interfaz utilizable y reglas para proteger las operaciones locales. Sus límites forman parte del diseño: una sede, un escritor local y una réplica simulada. No se promete que una salida de varios productos se guarde completa o falle completa, porque se procesa mediante movimientos independientes. Tampoco contamos con mediciones que permitan afirmar superioridad frente a PostgreSQL. Los siguientes pasos son actualizar y verificar el respaldo, guardar una copia externa y construir la alternativa relacional y el entorno experimental acordado con el docente.',
      'Presentar los pendientes como trabajo concreto, no como funcionalidades ya terminadas.',55,'docs/ESTADO_PROYECTO.md; docs/INSTALACION_LOCAL.md')
slide('CIERRE', 'Cada movimiento cuenta.', 'Una base local para operar. Un historial para explicar. Evidencia para mejorar.', 'closing',
      ['Inventario trazable', 'Cotizaciones conservadas', 'Continuidad local'],
      'Para cerrar, el aporte del proyecto consiste en unir operación local, historial de inventario y cotizaciones que conservan sus condiciones. La API reúne las reglas y permisos, CouchDB almacena los documentos y la interfaz facilita su uso. Las comprobaciones registradas respaldan comportamientos específicos del prototipo; el experimento comparativo continúa pendiente. Muchas gracias. Podemos responder preguntas sobre el modelo de datos, las decisiones técnicas o el recorrido de uso.',
      'Pausar y abrir preguntas. Consultar las respuestas preparadas al final del guion.',30,'README.md; docs/MODELO_DATOS.md')

BG='17191F'; PANEL='242730'; WHITE='F5F4F8'; MUTED='BBC0CF'; LILAC='C4A2EF'; GOLD='E9B73E'; PURPLE='62388A'
prs=Presentation(); prs.slide_width=Inches(13.333); prs.slide_height=Inches(7.5)
prs.core_properties.title='Ferretería El Progreso — Presentación del proyecto'
prs.core_properties.subject='Inventario y cotizaciones · Bases de datos · UES'
def rect(sl,x,y,w,h,color,radius=False):
    sh=sl.shapes.add_shape(MSO_SHAPE.ROUNDED_RECTANGLE if radius else MSO_SHAPE.RECTANGLE, Inches(x), Inches(y), Inches(w), Inches(h)); sh.fill.solid(); sh.fill.fore_color.rgb=RGBColor.from_string(color); sh.line.fill.background(); return sh
def txt(sl,text,x,y,w,h,size=20,color=WHITE,bold=False,font='Noto Sans'):
    tb=sl.shapes.add_textbox(Inches(x), Inches(y), Inches(w), Inches(h)); tf=tb.text_frame; tf.word_wrap=True
    tf.margin_left=0; tf.margin_right=0; tf.margin_top=0; tf.margin_bottom=0
    for j,line in enumerate(text.split('\n')):
        p=tf.paragraphs[0] if j==0 else tf.add_paragraph(); p.text=line; p.font.name=font; p.font.size=Pt(size); p.font.bold=bold; p.font.color.rgb=RGBColor.from_string(color)
    return tb
def pic(sl,path,x,y,w,h):
    iw,ih=Image.open(path).size; ratio=min(w/iw,h/ih); ww,hh=iw*ratio,ih*ratio
    sl.shapes.add_picture(str(path), Inches(x+(w-ww)/2), Inches(y+(h-hh)/2),width=Inches(ww),height=Inches(hh))
def card(sl,x,y,w,h,label,body,num=None):
    rect(sl,x,y,w,h,PANEL,True); rect(sl,x,y,.045,h,GOLD)
    if num: txt(sl,num,x+.23,y+.25,w-.45,.7,36,LILAC,True)
    yy=y+1.1 if num else y+.32
    txt(sl,label,x+.25,yy,w-.5,.8,23,LILAC,True)
    txt(sl,body,x+.25,yy+.85,w-.5,h-1.3 if not num else 1.2,19,WHITE)

for i,d in enumerate(S):
    sl=prs.slides.add_slide(prs.slide_layouts[6]); sl.background.fill.solid(); sl.background.fill.fore_color.rgb=RGBColor.from_string(BG)
    rect(sl,.58,.42,.35,.06,GOLD); txt(sl,'EL PROGRESO / '+d['section'],1.05,.32,11,.3,11,MUTED,True)
    txt(sl,d['title'],.65,.97,12,1.0,36,WHITE,True); txt(sl,d['subtitle'],.68,2.02,12,.65,17,MUTED)
    c=d['content']; k=d['kind']
    if k=='cover':
        rect(sl,8.3,2.7,4.4,3.7,PANEL,True); pic(sl,ROOT/'frontend/assets/herramientas-recorte-v1.png',7.8,2.6,5.4,3.8)
        txt(sl,c[0],.7,3.0,7,.5,15,LILAC,True); txt(sl,c[1],.7,3.8,7,1,23); txt(sl,c[2],.7,5.3,7,.7,20,GOLD)
    elif k=='screenshot':
        pic(sl,ROOT/c[0],.8,2.78,11.7,3.75); txt(sl,c[1],.8,6.57,11.7,.35,11,MUTED)
    elif k in ('cards','model','quote','inventory','evidence'):
        for j,item in enumerate(c):
            x=.68+j*4.06
            if k=='evidence': card(sl,x,3.0,3.85,3.25,item[1],item[2],item[0])
            elif k=='inventory':
                rect(sl,x,3.05,3.85,2.8,PANEL,True); txt(sl,item[0],x+.25,3.3,3.35,1.2,58,GOLD if j==2 else LILAC,True); txt(sl,item[1],x+.25,4.85,3.35,.65,20)
            else: card(sl,x,2.95,3.85,3.45,item[0],item[1])
        if k=='model': txt(sl,'PRODUCTO 1 → N MOVIMIENTOS   /   COTIZACIÓN contiene líneas que referencian PRODUCTOS',.8,6.62,12,.3,11,GOLD)
        if k=='quote': txt(sl,'Cotizar no descuenta inventario. La salida se registra por separado.',.8,6.62,12,.3,13,GOLD)
    elif k=='architecture':
        for j,item in enumerate(c):
            x=.68+j*3.14; card(sl,x,3.15,2.65,2.6,item[0],item[1])
            if j<3: txt(sl,'→',x+2.75,4.0,.4,.6,25,GOLD)
        txt(sl,'Servidor Node entrega la interfaz y reenvía /api  ·  Docker Compose organiza los servicios',.8,6.15,12,.4,14,MUTED)
        txt(sl,'La última flecha representa replicación asíncrona; ambas instancias están en la misma PC.',.8,6.62,12,.35,12,GOLD)
    elif k=='demo':
        for j,item in enumerate(c):
            x=.68+j*2.48; card(sl,x,3.0,2.3,3.3,item[1],item[2],item[0])
    elif k=='closing':
        for j,line in enumerate(c): txt(sl,'0'+str(j+1)+'   '+line,.8,3.05+j*.8,10,.6,25,LILAC)
        txt(sl,'GRACIAS / PREGUNTAS',.8,6.1,11,.5,17,GOLD,True)
    rect(sl,.68,7.02,11.95,.012,'414652'); txt(sl,'UES · BASES DE DATOS · PROYECTO ACADÉMICO',.7,7.14,10,.2,9,MUTED); txt(sl,f'{i+1:02} / {len(S):02}',11.75,7.12,1,.25,10,GOLD)
    sl.notes_slide.notes_text_frame.text=f"{d['seconds']} segundos\n\n{d['speech']}\n\nIndicación: {d['cue']}\n\nFuentes del repositorio: {d['source']}"
prs.save(OUT/'El_Progreso.pptx')

def uri(path):
    return 'data:image/png;base64,'+base64.b64encode((ROOT/path).read_bytes()).decode()
def esc(s): return html.escape(s).replace('\n','<br>')
def cards(c,kind):
    result=[]
    for a in c:
        if kind=='evidence': inner=f'<strong class="metric">{esc(a[0])}</strong><h2>{esc(a[1])}</h2><p>{esc(a[2])}</p>'
        elif kind=='inventory': inner=f'<strong class="metric">{esc(a[0])}</strong><p>{esc(a[1])}</p>'
        elif kind=='demo': inner=f'<strong class="step">{a[0]}</strong><h2>{esc(a[1])}</h2><p>{esc(a[2])}</p>'
        else: inner=f'<h2>{esc(a[0])}</h2><p>{esc(a[1])}</p>'
        result.append('<article class="card">'+inner+'</article>')
    return '<div class="cards '+kind+'">'+''.join(result)+'</div>'
sections=[]
for i,d in enumerate(S):
    c=d['content']; k=d['kind']; extra=''
    if k=='cover': body=f'<div class="hero"><div><p class="eyebrow">{esc(c[0])}</p><h2>{esc(c[1])}</h2><p class="stack">{esc(c[2])}</p></div><img alt="Herramientas de la identidad visual de El Progreso" src="{uri("frontend/assets/herramientas-recorte-v1.png")}"></div>'
    elif k=='screenshot': body=f'<figure><img alt="{esc(c[1])}" src="{uri(c[0])}"><figcaption>{esc(c[1])}</figcaption></figure>'
    elif k=='closing': body='<div class="closing">'+''.join(f'<p><span>0{j+1}</span> {esc(t)}</p>' for j,t in enumerate(c))+'</div><p class="eyebrow">GRACIAS / PREGUNTAS</p>'
    else:
        body=cards(c,k)
        if k=='architecture': extra='Node entrega la interfaz y reenvía /api · Docker Compose organiza los servicios.<br>Última flecha: replicación asíncrona. Ambas instancias están en la misma PC.'
        if k=='model': extra='PRODUCTO 1 → N MOVIMIENTOS / COTIZACIÓN contiene líneas que referencian PRODUCTOS.'
        if k=='quote': extra='Cotizar no descuenta inventario. La salida se registra por separado.'
    sections.append(f'<section class="slide" id="s{i+1}" aria-label="Diapositiva {i+1}: {esc(d["title"])}"><header><span class="bar"></span> EL PROGRESO / {esc(d["section"])}</header><h1>{esc(d["title"])}</h1><p class="subtitle">{esc(d["subtitle"])}</p><div class="body">{body}</div><p class="extra">{extra}</p><footer><span>UES · BASES DE DATOS · PROYECTO ACADÉMICO</span><span>{i+1:02} / {len(S):02}</span></footer></section>')
css='''
*{box-sizing:border-box}html,body{margin:0;background:#101116;color:#f5f4f8;font-family:Arial,sans-serif}body{overflow:hidden}button{font:inherit}#stage{position:absolute;inset:0;display:grid;place-items:center;padding-bottom:54px}.slide{display:none;position:relative;width:1280px;height:720px;padding:38px 64px 48px;background:#17191f;transform-origin:center;box-shadow:0 15px 80px #0006}.slide.active{display:block}header{font-size:12px;font-weight:700;color:#bbc0cf;letter-spacing:2px;display:flex;gap:16px;align-items:center}.bar{background:#e9b73e;width:32px;height:4px}h1{font-size:49px;line-height:1.12;letter-spacing:-1.8px;margin:36px 0 15px;font-weight:750}.subtitle{font-size:20px;color:#bbc0cf;line-height:1.5;margin:0;max-width:1120px}.body{margin-top:35px;height:340px}.cards{display:grid;grid-template-columns:repeat(3,1fr);gap:22px;height:100%;align-items:stretch}.card{padding:30px 27px;background:#242730;border-left:3px solid #e9b73e;border-radius:12px}h2{font-size:25px;font-weight:700;line-height:1.24;color:#c4a2ef;margin:0 0 26px}p{font-size:22px;line-height:1.6}.card p{margin:0}.metric{display:block;font-size:68px;color:#c4a2ef;margin-bottom:17px;letter-spacing:-3px}.inventory .card:last-child .metric{color:#e9b73e}.evidence h2{margin:0 0 16px;font-size:22px}.evidence p{font-size:19px}.architecture{grid-template-columns:repeat(4,1fr);gap:32px;height:285px;padding-top:20px}.architecture .card{position:relative;padding:28px 20px}.architecture .card:not(:last-child):after{content:'→';position:absolute;right:-28px;top:112px;color:#e9b73e;font-size:26px}.architecture h2{font-size:24px}.architecture p{font-size:21px}.model p{font-size:20px;line-height:1.8}.quote p{font-size:23px}.demo{grid-template-columns:repeat(5,1fr);gap:16px}.demo .card{padding:25px 18px}.demo h2{font-size:22px;margin-top:26px}.demo p{font-size:19px}.step{font-size:40px;color:#c4a2ef}.extra{font-size:14px;color:#e9b73e;line-height:1.6;margin:8px 0}.hero{display:grid;grid-template-columns:1.3fr 1fr;align-items:center}.hero img{width:100%;max-height:360px;object-fit:contain}.hero h2{font-size:29px;color:#f5f4f8;max-width:550px}.eyebrow{font-size:16px;color:#c4a2ef;letter-spacing:2px;font-weight:700}.stack{color:#e9b73e;font-size:22px;margin-top:45px}figure{margin:0;height:100%;display:flex;flex-direction:column;align-items:center;gap:10px}figure img{max-width:100%;height:325px;object-fit:contain;border-radius:7px}figcaption{font-size:13px;color:#bbc0cf}.closing p{font-size:31px;margin:0 0 24px}.closing span{color:#e9b73e;font-size:18px;margin-right:24px}footer{position:absolute;bottom:22px;left:64px;right:64px;border-top:1px solid #414652;padding-top:14px;display:flex;justify-content:space-between;font-size:10px;letter-spacing:1px;color:#bbc0cf}footer span:last-child{color:#e9b73e}nav{position:fixed;bottom:0;left:0;right:0;min-height:48px;display:flex;align-items:center;justify-content:center;gap:12px;background:#101116;padding:7px 12px;color:#bbc0cf;font-size:12px;z-index:10}nav button{background:#242730;border:1px solid #414652;border-radius:7px;color:#f5f4f8;padding:7px 12px;cursor:pointer}button:focus-visible{outline:3px solid #e9b73e;outline-offset:2px}button:disabled{opacity:.4;cursor:default}progress{position:fixed;top:0;left:0;width:100%;height:3px;z-index:5;border:0}progress::-webkit-progress-bar{background:#17191f}progress::-webkit-progress-value{background:#e9b73e}#notes{position:fixed;inset:10% 12%;z-index:20;background:#242730;padding:32px;border:1px solid #c4a2ef;border-radius:14px;overflow:auto;box-shadow:0 0 0 100vmax #000b}#notes p{font-size:20px}#notes h2{margin-right:100px}#closeNotes{float:right;padding:10px;background:#62388a;border:0;color:white;cursor:pointer}.print-only{display:none}@media print{@page{size:landscape;margin:0}html,body{background:white;overflow:visible}.slide{display:block!important;width:297mm;height:167mm;transform:none!important;zoom:.877;break-after:page;box-shadow:none;print-color-adjust:exact;-webkit-print-color-adjust:exact}#stage{display:block;position:static;padding:0}nav,progress,#notes{display:none!important}}
'''
js='''
const slides=[...document.querySelectorAll('.slide')],notes=NOTES;let current=0;
const box=document.getElementById('notes'), label=document.getElementById('counter');
function fit(){const scale=Math.min(innerWidth/1280,(innerHeight-58)/720);slides.forEach(s=>s.style.transform=`scale(${scale})`)}
function render(){slides.forEach((s,i)=>{s.classList.toggle('active',i===current);s.setAttribute('aria-hidden',i!==current)});label.textContent=`${current+1} / ${slides.length}`;document.getElementById('progress').value=current+1;document.getElementById('prev').disabled=current===0;document.getElementById('next').disabled=current===slides.length-1;document.getElementById('noteTitle').textContent=notes[current].title;document.getElementById('noteText').textContent=notes[current].speech;document.getElementById('noteCue').textContent='Indicación: '+notes[current].cue;document.getElementById('noteSource').textContent='Fuente: '+notes[current].source;history.replaceState(null,'','#'+(current+1));fit()}
function go(n){current=Math.max(0,Math.min(slides.length-1,n));render()}
function toggleNotes(){box.hidden=!box.hidden;document.getElementById(box.hidden?'noteButton':'closeNotes').focus()}
document.getElementById('prev').onclick=()=>go(current-1);document.getElementById('next').onclick=()=>go(current+1);document.getElementById('noteButton').onclick=toggleNotes;document.getElementById('closeNotes').onclick=toggleNotes;
document.getElementById('fullscreen').onclick=()=>{if(document.fullscreenElement){document.exitFullscreen?.()}else{document.documentElement.requestFullscreen?.().catch(()=>{})}};
document.getElementById('print').onclick=()=>window.print();
document.addEventListener('keydown',e=>{if(!box.hidden){if(e.key==='Escape'||e.key.toLowerCase()==='n'){e.preventDefault();toggleNotes()}return}if(e.target.closest('input,textarea,select'))return;if(e.key===' '&&e.target.closest('button'))return;if(['ArrowRight','PageDown',' '].includes(e.key)){e.preventDefault();go(current+1)}if(['ArrowLeft','PageUp'].includes(e.key)){e.preventDefault();go(current-1)}if(e.key==='Home')go(0);if(e.key==='End')go(slides.length-1);if(e.key.toLowerCase()==='n')toggleNotes();if(e.key.toLowerCase()==='f')document.getElementById('fullscreen').click()});
window.addEventListener('resize',fit);const initial=parseInt(location.hash.slice(1),10);if(Number.isFinite(initial))current=Math.max(0,Math.min(slides.length-1,initial-1));render();
'''.replace('NOTES',json.dumps(S,ensure_ascii=False))
page='<!doctype html><html lang="es"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>El Progreso · Presentación del proyecto</title><style>'+css+'</style></head><body><progress id="progress" max="'+str(len(S))+'" value="1" aria-label="Avance de la presentación"></progress><main id="stage">'+''.join(sections)+'</main><nav aria-label="Controles de presentación"><button id="prev" aria-label="Diapositiva anterior">←</button><span id="counter" aria-live="polite"></span><button id="next" aria-label="Diapositiva siguiente">→</button><button id="fullscreen">Pantalla completa · F</button><button id="noteButton">Guion · N</button><button id="print">Imprimir / PDF</button></nav><aside id="notes" role="dialog" aria-modal="true" aria-labelledby="noteTitle" hidden><button id="closeNotes">Cerrar · Esc</button><h2 id="noteTitle"></h2><p id="noteText"></p><p id="noteCue"></p><small id="noteSource"></small></aside><script>'+js+'</script></body></html>'
(OUT/'El_Progreso.html').write_text(page,encoding='utf-8')

doc=Document(); sec=doc.sections[0];sec.top_margin=DInches(.75);sec.bottom_margin=DInches(.7)
normal=doc.styles['Normal'];normal.font.name='Noto Sans';normal.font.size=DPt(11);normal.paragraph_format.space_after=DPt(9)
for name in ['Title','Heading 1','Heading 2']:
    doc.styles[name].font.name='Noto Sans';doc.styles[name].font.color.rgb=DColor.from_string(PURPLE)
doc.add_heading('El Progreso',0);doc.add_paragraph('Guion de exposición del proyecto',style='Subtitle')
total=sum(s['seconds'] for s in S)
doc.add_paragraph(f'Bases de datos · UES\n17 diapositivas · Duración orientativa: {total//60} min {total%60:02} s, incluyendo 90 segundos de demostración.\nPreparado el 20 de noviembre de 2026 a partir del repositorio.')
doc.add_heading('Cómo usar este guion',1)
doc.add_paragraph('El texto está listo para ensayar en voz alta. Los tiempos incluyen pausas y señales visuales. Las capturas y los resultados son los que ya constan en la documentación; no se ejecutaron de nuevo los flujos del negocio para crear esta presentación. Añadir los nombres del equipo de viva voz o editar la portada en PowerPoint.')
doc.add_paragraph('Reparto opcional para tres integrantes: diapositivas 1–5 (contexto y arquitectura), 6–10 (datos y reglas), 11–17 (interfaz, evidencia y cierre). Si expone una sola persona, seguir el orden completo.')
doc.add_heading('Antes de exponer',1)
for t in ['Abrir el PowerPoint o el HTML y comprobar el proyector; no necesitan conexión a internet.', 'Ensayar la demostración en un entorno preparado. Tener una cuenta y productos ficticios disponibles sin mostrar contraseñas.', 'Si no hay un entorno preparado, usar las capturas y el ejemplo documental. No es necesario modificar la base compartida para presentar.', 'Conocer los límites: remoto simulado, un escritor, comparación PostgreSQL pendiente y respaldo por actualizar.']:
    doc.add_paragraph(t,style='List Bullet')
doc.add_page_break()
elapsed=0
for i,d in enumerate(S):
    doc.add_heading(f'{i+1:02}. {d["title"]}',1)
    doc.add_paragraph(f'Tiempo: {d["seconds"]} s · Inicio aproximado: {elapsed//60:02}:{elapsed%60:02}',style='Subtitle'); elapsed+=d['seconds']
    doc.add_paragraph(d['speech'])
    p=doc.add_paragraph();p.add_run('Acción / apoyo visual: ').bold=True;p.add_run(d['cue'])
    p=doc.add_paragraph();p.add_run('Sustento: ').bold=True;p.add_run(d['source'])
    if i<len(S)-1:
        doc.add_paragraph('Transición: '+['Pasemos al problema que orienta la propuesta.','Veamos cómo convertimos esa necesidad en objetivos.','Ahora sigamos el recorrido técnico de una operación.','Con la arquitectura clara, revisemos los documentos.','Veamos por qué se eligió esta base de datos.','Apliquemos ese modelo al saldo de inventario.','Ahora consideremos los reintentos y la concurrencia.','Pasemos a los importes y las cotizaciones.','Revisemos quién puede realizar estas acciones.','Veamos cómo aparecen estas funciones en la interfaz.','La experiencia también incluye apariencia e idioma.','Ahora revisemos qué ocurre si falla la réplica.','Veamos la evidencia documentada de estas comprobaciones.','Recorramos una demostración breve del flujo.','Cerremos el recorrido con los límites y los pendientes.','Con esto podemos presentar el aporte principal.'][i])
    if i%2==1: doc.add_page_break()
doc.add_heading('Preguntas que podrían hacer',1)
qa=[('¿Por qué no PostgreSQL?', 'Se eligió CouchDB para explorar documentos y replicación. No hay una comparación experimental concluida; PostgreSQL sigue como alternativa de referencia pendiente.'),('¿Funciona sin internet?', 'La API y CouchDB local pueden operar si cae la conexión o instancia externa, siempre que los servicios locales y el acceso a ellos sigan disponibles. No es una aplicación de navegador con sincronización autónoma sin servidor.'),('¿La réplica está en la nube?', 'No. En este prototipo ambas instancias CouchDB están en Docker en la misma computadora.'),('¿Cómo evitan vender más del saldo?', 'Se calcula el historial completo y se serializan escrituras con un escritor local y un diario persistente. Las salidas insuficientes se rechazan.'),('¿Qué pasa si se envía la operación dos veces?', 'El mismo ID y contenido recupera la operación original. Otro contenido con el mismo ID se rechaza.'),('¿Se pueden vender varios productos de forma atómica?', 'No se promete una transacción de todo o nada entre varios movimientos. Cada producto requiere un movimiento independiente.'),('¿La cotización descuenta inventario?', 'No. Conserva las condiciones comerciales; entregar materiales requiere una salida independiente.'),('¿Cómo se controla una edición simultánea?', 'El catálogo exige _rev. Una revisión antigua recibe HTTP 409; el usuario puede recargar y revisar los datos actuales.'),('¿Dónde se guardan usuarios y sesiones?', 'Las cuentas se conservan en el volumen persistente de la API, con hash Argon2id. Las sesiones viven en memoria y se invalidan al reiniciar.'),('¿La réplica sirve como respaldo?', 'No reemplaza una copia independiente que pueda restaurarse. Se documentó una restauración aislada; actualizar ese respaldo y guardar copia externa sigue pendiente.'),('¿Las pruebas de las diapositivas se ejecutaron hoy?', 'No. Son resultados registrados en la documentación del proyecto del 17–18 de noviembre. Las comprobaciones visuales con API simulada se distinguen de los flujos con API real.'),('¿Qué falta para la investigación?', 'Confirmar la arquitectura relacional de referencia, implementarla y ejecutar el protocolo de conectividad, carga y análisis antes de concluir que una arquitectura supera a la otra.')]
for q,a in qa: doc.add_heading(q,2);doc.add_paragraph(a)
doc.add_heading('Fuentes internas utilizadas',1)
for f in ['README.md','compose.yaml','backend/Cargo.toml','backend/tests/inventario.rs','docs/MODELO_DATOS.md','docs/API.md','docs/FRONTEND.md','docs/ESTADO_PROYECTO.md','docs/INSTALACION_LOCAL.md','docs/PRUEBAS_FRONTEND.md','docs/USUARIOS.md','docs/IDIOMAS.md','docs/COTIZACIONES_PDF.md','docs/IDENTIDAD_VISUAL.md']:
    doc.add_paragraph(f,style='List Bullet')
sec.footer.paragraphs[0].text='FERRETERÍA EL PROGRESO · GUION DE EXPOSICIÓN · UES'
doc.save(OUT/'Guion_El_Progreso.docx')
(OUT/'LEEME.txt').write_text('FERRETERÍA EL PROGRESO — PRESENTACIÓN DEL PROYECTO\n\nEl_Progreso.pptx: 17 diapositivas editables, formato 16:9 y guion en notas.\nEl_Progreso.html: archivo autónomo; abrir con doble clic en Chrome o Firefox.\nGuion_El_Progreso.docx: guion aparte, tiempos, indicaciones y preguntas preparadas.\nLas versiones PDF permiten compartir o imprimir.\n\nHTML: flechas o espacio para avanzar; F para pantalla completa; N para guion; Esc para cerrar el guion. También dispone de botones. Imprimir / PDF abre el diálogo del navegador: elegir orientación horizontal, gráficos de fondo y sin encabezados ni pies.\n\nDuración orientativa: '+str(total//60)+' minutos. No requiere internet. Las imágenes están incrustadas. Las notas del HTML se ven en la misma pantalla: cerrarlas antes de proyectar. En PowerPoint usar Vista del moderador para ver las notas en la pantalla personal.\n\nEVIDENCIA\nContenido basado en el código y documentos del repositorio, revisados el 20/11/2026. Las cifras de pruebas corresponden a comprobaciones documentadas, no a una ejecución nueva. El remoto es simulado. La comparación PostgreSQL sigue pendiente. No se accedió a credenciales ni se modificó la base de datos para elaborar estos materiales.\n\nREGENERAR\nPython 3 con python-pptx==1.0.2, python-docx==1.2.0 y Pillow. Ejecutar python generar.py. Los PDF se exportan por separado con LibreOffice.\n',encoding='utf-8')
print(f'Generadas {len(S)} diapositivas y guion. Duración: {total//60}:{total%60:02}.')
