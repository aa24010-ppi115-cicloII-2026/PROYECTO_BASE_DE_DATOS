# Demostración en vivo de Ferretería El Progreso

Recorrido de 8 a 10 minutos para acompañar las diapositivas. Usa datos ficticios
con prefijo `DEMO-A01`. El mismo ejemplo conecta catálogo, inventario, cotizaciones,
PDF, cuentas y persistencia.

## Antes de empezar

Abre **http://localhost:4173** si vas a mostrar el diseño grafito que está
corriendo con Node en esta PC. Si usas el frontend Docker, abre
**http://127.0.0.1:4174** después de reconstruirlo con el diseño actualizado.
Ten a mano tu cuenta administradora y usa la misma pestaña durante la demo.
Haz todo desde las pantallas. Si ya usaste los códigos de este guion, cambia
`A01` por `A02` en los códigos, descripciones y nombres de prueba.

## 1. Acceso y preferencias · 45 s

- **Haz**. Muestra el acceso y entra como administrador. Cambia a English y
  vuelve a Español. Alterna el tema y deja el que mejor se vea en el proyector.
- **Di**. «La cuenta determina qué puede hacer cada persona. Idioma y tema son
  preferencias de la interfaz».
- **Muestra**. Están disponibles Productos, Inventario, Cotizaciones, Usuarios y
  Mi cuenta. Si ya habías iniciado sesión, vuelve al acceso al final del recorrido
  para mostrar esa pantalla sin proyectar la contraseña.

## 2. Catálogo · 2 min

1. En **Productos → Nuevo producto**, crea los dos productos.

   | Código | Descripción | Unidad | Precio | Mínimo |
   |---|---|---|---:|---:|
   | `DEMO-A01-CEM` | Demo A01 · Cemento gris | Bolsa | $8.75 | 5 |
   | `DEMO-A01-CAB` | Demo A01 · Cable eléctrico | Metro | $1.20 | 10 |

2. Busca `Demo A01` y abre **Inventario** en la fila del cemento. Muestra que
   empieza con saldo **0**.

**Di**. «El catálogo define el producto. Las existencias se registran como movimientos».

## 3. Inventario, validación y alerta · 2 min

1. Para el cemento, pulsa **Registrar movimiento → Entrada · Inventario inicial**.
   Registra **18 bolsas**. Muestra el saldo y la entrada en el historial.
2. Intenta **Salida · Venta** de **19**. Muestra el aviso de existencias
   insuficientes, cierra el formulario y enseña que el saldo sigue en **18**.
3. Registra **Salida · Venta** de **14**. Muestra el saldo **4**, el historial
   y el aviso de mínimo, configurado en **5**.
4. Si quieres mostrar existencias en el segundo producto, consulta
   `DEMO-A01-CAB` y registra una entrada inicial de **40 metros**.

**Di**. «La API comprueba el saldo y registra quién hizo cada movimiento».

## 4. Cotización, PDF y conservación del precio · 2 min

1. En **Cotizaciones** agrega **2** bolsas de `DEMO-A01-CEM` y **2.5** metros
   de `DEMO-A01-CAB`. Conserva **7 días** de vigencia. Antes de guardar se ve el
   estimado de **$20.50**. Pulsa **Emitir cotización**.
2. La emisión abre el detalle. Si lo cierras, vuelve a abrirlo con **Ver detalle**
   en la fila de **$20.50**. Identifica el folio y pulsa **Descargar PDF**. Muestra cantidades, precios, vigencia y total en el PDF.
3. Vuelve a **Productos**, busca `Demo A01` y edita el cemento de **$8.75** a
   **$9.50**. Regresa a la cotización de **$20.50**. Abre el detalle y señala que
   sigue a **$8.75** por bolsa.
4. Consulta otra vez el inventario del cemento. El saldo sigue en **4**.

**Di**. «Cotizar conserva el precio ofrecido y deja intactas las existencias.
Cuando se entrega mercadería, la venta se registra como salida».

## 5. Usuarios y Mi cuenta · 2 min

1. En **Usuarios**, crea `demo_a01_venta` con rol **Vendedor** y una contraseña
   temporal de al menos 12 caracteres. Haz lo mismo con `demo_a01_lectura` y rol
   **Lectura**. Para otro lote cambia también estos nombres.
2. Abre **Mi cuenta**. Señala el perfil y el formulario de cambio de contraseña.
   Si muestras un cambio real, hazlo solo en una cuenta ficticia. Al guardar
   tendrás que iniciar sesión con la nueva contraseña de esa cuenta.
3. En ventana privada entra como vendedor. Abre Inventario y consulta el cemento.
   Muestra que el formulario de movimiento solo ofrece **Salida · Venta**.
   Señala que puedes emitir una cotización y que no aparece Usuarios.
4. Cierra esa sesión y entra como lectura. Muestra que puedes abrir inventario
   y cotizaciones guardadas, sin los botones de registro o emisión.
5. Regresa a la sesión administradora y desactiva las cuentas ficticias desde
   **Usuarios → Editar acceso** cuando termines.

**Di**. «Las cuentas tienen permisos distintos. El vendedor puede vender y
cotizar. Lectura puede consultar. Las cuentas se administran desde la aplicación».

## 6. Confirmar persistencia y explicar la réplica · 1 min

- **Haz**. Cierra sesión, vuelve a ingresar y consulta el cemento y la cotización
  que emitiste. Muestra que siguen el saldo **4** y el total **$20.50**.
- **Di**. «El navegador llama a la API Rust y esta guarda productos, movimientos y
  cotizaciones en CouchDB local. La segunda instancia recibe la réplica, dentro
  de esta misma PC».
- **Opcional**. Con las sesiones de CouchDB preparadas antes de proyectar, abre
  Fauxton local en `http://127.0.0.1:5984/_utils/` y réplica en
  `http://127.0.0.1:5985/_utils/`. Busca en la base `ferreteria` el documento
  `producto:DEMO-A01-CEM` en ambos lados. Espera y refresca el remoto si la
  escritura es reciente. La coincidencia demuestra la copia de ese documento.
  El resultado de la prueba de desconexión y reconexión está en la guía principal.

## Si algo falla durante la exposición

| Qué ocurre | Cómo continuar |
|---|---|
| La web no abre | Confirma la dirección del servidor que elegiste al inicio. |
| El código ya existe | Crea los productos con otro identificador de lote y úsalo en el resto de la demo. |
| Queda poco tiempo | Muestra catálogo, historial, rechazo de una salida y emite y descarga la cotización de $20.50. Explica permisos con las dos sesiones abiertas. |
| La réplica tarda | Sigue con la web local y muestra la evidencia ya registrada de reconexión en la guía. |

Cierra con esta frase. «Mostramos el flujo desde el catálogo hasta la entrega de
materiales. El historial explica las existencias y la cotización conserva el
precio ofrecido».

Guía general y pruebas de la instalación. [INSTALACION_LOCAL.md](../docs/INSTALACION_LOCAL.md)
