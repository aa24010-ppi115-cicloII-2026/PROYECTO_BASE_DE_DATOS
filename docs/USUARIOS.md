# Cuentas personales y contraseñas

Implementación del 18 de noviembre de 2026 en la rama `cortez`.

## 1. Entender qué cambia y qué se conserva

La entrada sigue siendo usuario y contraseña. Las nuevas pantallas permiten
administrar las cuentas sin editar `.env` para el uso diario.

La contraseña larga inicial es aleatoria, no un UUID. Se utilizó para preparar
la primera cuenta `admin`; no es obligatoria como contraseña definitiva.
Durante esta implementación no se reemplazó la contraseña real de Rodrigo:
él debe elegir la nueva desde la pantalla.

Se reutilizan las rutas y reglas existentes de Rust. No se modificó el código
del backend, CouchDB ni Compose ni se agregó otro sistema de autenticación.
Las cuentas siguen guardadas con hash Argon2id en el volumen persistente de la
API, como antes. El listado recibe únicamente usuario, rol y estado.

## 2. Distinguir las pantallas y sus permisos

| Pantalla | Acceso | Función |
|---|---|---|
| Mi cuenta | Cada usuario autenticado | Ver su perfil y cambiar su propia contraseña. |
| Usuarios | Administradores | Crear cuentas, asignar roles, restablecer contraseñas y activar o desactivar accesos. |

Si Rodrigo es el único administrador, solo él podrá administrar usuarios. Si
asigna ese rol a otra persona, esa persona tendrá los mismos permisos. Vendedor
y lectura no ven la opción y la API bloquea sus solicitudes con HTTP 403.
No hay registro público: las cuentas las crea un administrador.

## 3. Crear una cuenta personal

1. Abrir http://127.0.0.1:4173 e iniciar sesión como administrador.
2. Entrar en **Usuarios** y pulsar **Crear usuario**.
3. Elegir el nombre de acceso, por ejemplo `rodrigo`. Admite de 3 a 32 letras
   sin tildes, números, guiones y guiones bajos; se normaliza a minúsculas.
4. Elegir el rol. Para una cuenta propia con administración, seleccionar
   **Administrador**; para personal de ventas, **Vendedor**.
5. Elegir una contraseña y repetirla: mínimo 12 caracteres, máximo 128 bytes,
   sin saltos de línea ni caracteres de control. Puede ser una frase de varias
   palabras que solo esa persona conozca.
6. Pulsar **Crear cuenta**. La persona ya puede entrar con esos datos.

Las contraseñas no aparecen en el listado, no se guardan en el almacenamiento
del navegador ni en mensajes de error. Se limpian del formulario al terminar
una solicitud. Si no coinciden, se informa antes de guardar.

![Administración de usuarios](images/frontend-usuarios.png)

## 4. Cambiar la contraseña propia

1. Iniciar sesión con la contraseña actual.
2. Entrar en **Mi cuenta**.
3. Escribir la contraseña actual, elegir una nueva y confirmarla.
4. Pulsar **Guardar contraseña**.
5. Volver a iniciar sesión con la contraseña nueva.

El backend revoca todas las sesiones de esa cuenta al cambiar su contraseña.
Si se escribió mal la actual, la web comprueba que la sesión siga válida y
muestra el error sin expulsar innecesariamente. Si la sesión terminó realmente,
vuelve al acceso como en las otras pantallas.

Si se pierde la respuesta, no se reenvía el cambio automáticamente: se indica
intentar entrar con la nueva contraseña y, si no funciona, con la anterior.

![Perfil y cambio de contraseña](images/frontend-mi-cuenta.png)

## 5. Editar o desactivar una cuenta

En **Usuarios**, abrir **Editar acceso**. El nombre permanece fijo; se puede
cambiar el rol y marcar o desmarcar **Cuenta activa**. Los campos de contraseña
son opcionales al editar: vacíos conservan la actual; para restablecerla hay
que escribir la nueva dos veces.

Una actualización revoca las sesiones de esa cuenta. Si el administrador edita
la propia, tendrá que iniciar sesión nuevamente. Desactivar impide nuevos
ingresos y conserva el historial de operaciones. El backend mantiene la protección
que impide desactivar o quitar el rol al último administrador activo.

El filtro **Mostrar** permite consultar activos e inactivos. Las cuentas de
prueba desactivadas no aparecen por defecto. **Actualizar** vuelve a consultar.

## 6. Separar el acceso diario de la configuración técnica

`API_BOOTSTRAP_USER` y `API_BOOTSTRAP_PASSWORD` crean la primera cuenta; no cambian
automáticamente cuando se elige una contraseña nueva desde la página. Después
del cambio se utiliza la nueva para entrar, sin copiarla a `.env`.

Las credenciales de CouchDB siguen siendo configuración técnica del servidor;
no se utilizan para el acceso de personas ni cambian con estas pantallas.

Las herramientas de preparación y verificación también admiten una cuenta y
contraseña actuales sin modificarlas en `.env`. Desde la carpeta del repositorio:

```bash
python3 scripts/iniciar_local.py --usuario rodrigo --pedir-password
python3 scripts/verificar_backend_local.py --usuario rodrigo --pedir-password
```

Son comandos de administración, no de ingreso diario. El verificador completo
requiere rol administrador y mantiene sus pausas de servicios y respaldo.
La contraseña se pide oculta en una terminal interactiva, nunca como argumento.
Sin estas opciones se conserva el comportamiento original con bootstrap.

## 7. Comprobaciones realizadas

La construcción TypeScript y **14 pruebas del cliente** pasaron: las 11 anteriores
y 3 nuevas sobre reglas de cuentas, contraseñas y manejo de HTTP 401.

Se recorrieron estos flujos en navegador con la API real y una cuenta ficticia:

| Comprobación | Resultado |
|---|---|
| Confirmaciones diferentes | Error antes del alta. |
| Crear desde Usuarios | Cuenta creada y acceso correcto. |
| Contraseña actual incorrecta | Error dentro de Mi cuenta sin perder una sesión válida. |
| Cambio personal | Nueva contraseña aceptada y sesión anterior rechazada con HTTP 401. |
| Edición de cuenta propia | Rol cambiado y regreso al acceso. |
| Lectura y vendedor | Administración no disponible; GET de usuarios rechazado con HTTP 403. |
| Restablecimiento por administrador | Acceso correcto con la contraseña restablecida. |
| Desactivación | Sesiones revocadas y nuevo login rechazado con HTTP 401. |
| Filtro de inactivos | Cuenta ficticia visible como inactiva. |
| Móvil | Usuarios y Mi cuenta revisados a 390 píxeles sin desbordamiento. |

La cuenta ficticia quedó inactiva y se cerraron las sesiones de comprobación.
Se confirmó que el acceso original del administrador seguía funcionando; su
contraseña no se alteró. Las opciones de los scripts se comprobaron con ayuda
CLI, sintaxis y credenciales ficticias, sin repetir toda la verificación Docker.

Los cambios de PDF y cuentas se guardan y publican en `cortez` según el paso 23
del [registro de instalación](INSTALACION_LOCAL.md).
