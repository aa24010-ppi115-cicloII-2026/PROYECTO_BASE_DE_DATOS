# Modelo de datos — Ferretería El Progreso

Los documentos de ejemplo y los índices ya están guardados en la base `ferreteria`
de CouchDB. Este documento explica el diseño para el equipo. La API Rust ya aplica
las validaciones de productos y movimientos, consulta existencias y protege los
reintentos y salidas concurrentes. También emite cotizaciones con precios
conservados, redondeo por línea y vigencia. Véase [API](API.md).

## Cómo se organiza

CouchDB guarda documentos JSON. Usamos una misma base con tres tipos de documento:
producto, movimiento y cotización. El campo `tipo` permite diferenciarlos.

Un producto puede tener muchos movimientos y aparecer en muchas cotizaciones.
Cada movimiento se refiere a un solo producto mediante `producto_id`.
Cada cotización guarda sus líneas dentro del mismo documento.

## Producto

| Campo | Significado |
|---|---|
| `_id` | Identificador, por ejemplo `producto:CEM-001` |
| `codigo` | Código único del producto, como `CEM-001` |
| `descripcion` | Nombre del material |
| `descripcion_busqueda` | Descripción normalizada para buscar sin diferencias de tildes o mayúsculas |
| `unidad` | Bolsa, unidad, metro, libra o galón |
| `precio_centavos` | Precio por una unidad de venta; 925 significa $9.25 |
| `moneda` | USD |
| `stock_minimo_milesimas` | Cantidad mínima para activar una alerta |
| `activo` | Permite retirar un producto del catálogo sin borrar su historial |
| `creado_en`, `actualizado_en` | Fechas de registro y actualización |

El código tiene de 1 a 32 caracteres: letras mayúsculas, números y guiones.
El ID se construye con el código. Código y unidad no cambian; otra presentación
requiere otro código. La descripción tiene de 1 a 160 caracteres.
El precio es un entero no negativo, hasta 100,000,000 centavos.

El producto no guarda un saldo editable. Las existencias se calculan con entradas
menos salidas. El inventario inicial también se registra como una entrada.
La alerta aparece cuando el saldo es menor o igual al mínimo.

## Movimiento

| Campo | Significado |
|---|---|
| `_id` | Identificador único y estable de la operación |
| `producto_id` | Producto al que pertenece |
| `clase` | Entrada o salida |
| `cantidad_milesimas` | Cantidad del movimiento |
| `unidad` | Debe coincidir con la del producto |
| `motivo` | Inventario inicial, reposición, venta, devolución o corrección |
| `observacion` | Explicación; obligatoria para correcciones |
| `actor_id` | Usuario que registra la operación |
| `creado_en` | Fecha de registro |

Los movimientos aceptados no se editan ni se borran: se corrigen con otro
movimiento autorizado y justificado. Las salidas no pueden superar las existencias.
La cantidad debe ser positiva, hasta 1,000,000,000 milésimas por movimiento.

Inventario inicial, reposición y devolución son entradas; venta es salida.
Una corrección puede ser entrada o salida. Un vendedor solo registra salidas por
venta. El administrador gestiona catálogo y puede registrar los demás movimientos.
Un producto inactivo admite entradas de devolución/corrección, pero no nuevas
salidas ni nuevas cotizaciones.

El ejemplo de cemento registra 100 bolsas de entrada y 5 de salida: quedan 95.
El ejemplo de cable registra una entrada de 100 metros.

## Cotización

| Campo | Significado |
|---|---|
| `_id` | Identificador único de la cotización |
| `lineas` | Productos, cantidades, unidades, precios y subtotales |
| `total_centavos` | Suma de los subtotales |
| `moneda` | USD |
| `creado_en`, `valida_hasta` | Fecha de emisión y vigencia |
| `actor_id` | Usuario que la genera |

Cada línea guarda producto, código, descripción, unidad, cantidad y precio original.
Una cotización tiene entre 1 y 100 líneas, sin repetir producto. La vigencia debe
ser posterior a emisión y de hasta 30 días; la predeterminada será de 7 días.
El total máximo es 1,000,000,000,000 centavos.

Cotizar no reserva ni descuenta inventario y no exige existencias suficientes.
Al entregar materiales se registra una salida independiente que comprueba el saldo.
Cambiar el precio del catálogo no cambia una cotización emitida ni su PDF.
Una modificación comercial genera otra cotización con otro ID.

La cotización de ejemplo incluye cinco bolsas de cemento, tres tubos, dos galones
de pintura y 1.250 metros de cable. Total: $95.31. Los productos, actores y fechas
son de demostración, no operaciones comerciales reales.

## Cantidades, dinero y fechas

- Dinero en centavos enteros: 925 = $9.25.
- Cantidades en milésimas de la unidad: 5000 = 5 bolsas; 1250 = 1.250 metros.
- Bolsas y unidades solo admiten múltiplos de 1000; las demás permiten fracciones.
- No se convierten automáticamente metros a unidades ni se mezclan presentaciones.
- Cada subtotal se redondea al centavo más cercano; medio centavo redondea hacia
  arriba. Después se suman los subtotales redondeados.
- Ejemplo: 1.250 metros a $1.25 por metro dan $1.56.
- No se añaden impuestos, descuentos o cargos en esta versión. No es factura fiscal.
- Fechas en UTC, como `2026-10-23T12:00:00.000Z`, generadas por el servidor.
- `schema_version: 1` identifica la versión del modelo.
- `_rev` es la revisión que agrega CouchDB. No representa una operación comercial.

## Reglas de la API Rust

El navegador hablará con Rust y Rust accederá a CouchDB. Los vendedores no tendrán
acceso administrativo a la base. El usuario responsable se obtiene de la sesión
autenticada, no de un valor confiado al navegador.

1. Comprobar campos, tipos, permisos y existencia de los productos referenciados.
2. Recalcular precios y totales en servidor usando enteros, sin confiar en los
   subtotales enviados por el navegador.
3. Usar un ID estable por movimiento y cotización. Repetir el mismo ID y contenido
   devuelve el resultado original; el mismo ID con otro contenido se rechaza.
4. Procesar las escrituras de cada producto en orden con un único proceso escritor.
   Si quedan 5 bolsas y llegan dos salidas de 4, aceptar solo una.
5. Calcular saldos con todos los movimientos y las páginas completas de resultados;
   no autorizar salidas con una caché desactualizada.
6. Si una escritura pierde su respuesta, resolver el resultado con el mismo ID antes
   de permitir nuevas salidas de ese producto. Un resultado incierto no equivale
   a una operación fallida. Al reiniciar, reconciliar operaciones en vuelo antes
   de reabrir escrituras e impedir que sobreviva otro proceso escritor.
7. Conservar movimientos y cotizaciones emitidas. El PDF usa los datos persistidos.
8. Detectar y tratar conflictos explícitamente; no aceptar como correcta una revisión
   solo porque CouchDB la muestra por defecto.

El movimiento es la única escritura que cambia inventario: no se modifica además
un saldo en otro documento. Una salida de varios productos requiere movimientos
independientes; no se promete que todos se guarden o fallen juntos. CouchDB no hace
atómicas las escrituras de varios documentos mediante `_bulk_docs`.

Estas reglas no están activadas automáticamente por haber insertado documentos.
La API actual restringe crear productos a la clave administradora y consultar a
ambas claves. Usa una cuenta de servicio propia de CouchDB, sin rol administrador.
Los reintentos, recuperación y concurrencia de inventario ya están implementados
con un escritor único y diario persistente; véanse sus límites en la guía de API.
Las cuentas se guardan localmente en el volumen de la API con contraseñas protegidas
con hash Argon2id y sesiones revocables en memoria. Los tres roles y el registro de
actor están implementados. La edición del catálogo
requiere `_rev` y conserva código y unidad; baja lógica mantiene el historial. Las
creaciones con código repetido no sobrescriben documentos existentes.

## Búsqueda y replicación

Se instalaron tres índices: catálogo por descripción, movimientos por producto y
cotizaciones por fecha. Buscar por código utiliza directamente el ID del producto.
La búsqueda de descripción inicial es por prefijo normalizado; no busca cualquier
palabra en cualquier posición. Los índices no imponen reglas de negocio ni claves
foráneas. Se verificaron las consultas y sus planes en CouchDB.

La aplicación tendrá una sola sede y escribirá en CouchDB local. La instancia
remota recibirá los cambios por replicación. Confirmación local no significa que
la réplica ya tenga el documento. Las ediciones remotas quedan para ensayos
controlados de conflictos; este diseño no habilita ventas multisede desconectadas.

## Qué se comprobó

Los ocho documentos cargados coinciden entre local y remoto, sin conflictos al
verificar la carga. Las consultas usan sus índices. El ejemplo deja 95 bolsas y
una cotización de $95.31. Antes de la carga se verificaron las estructuras y 16
casos inválidos con una herramienta de preparación que ya se retiró del proyecto.
Eso no sustituye las pruebas de la futura API.

Las pruebas del backend cubren doble salida simultánea, diez reintentos de una
misma operación, reinicio después de persistir, pérdida de respuesta y paginación
del historial. También cubren conservación de precios de cotizaciones, redondeo,
límites, reintentos y permisos. Queda pendiente recuperación después de un corte remoto.

Referencias técnicas: [operaciones en lote](https://docs.couchdb.org/en/stable/api/database/bulk-api.html#bulk-documents-transaction-semantics),
[consultas Mango](https://docs.couchdb.org/en/stable/api/database/find.html) y
[conflictos](https://docs.couchdb.org/en/stable/replication/conflicts.html).
