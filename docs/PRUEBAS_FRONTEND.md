# Pruebas de paginación y conflictos de edición

Comprobación del 18 de noviembre de 2026 en `cortez`, posterior a PDF y cuentas.

## 1. Objetivo y límites

Comprobar la interfaz con suficientes productos para recorrer varias páginas y
con dos ediciones sobre el mismo producto. Se usa la API Rust y CouchDB reales,
sin sustituir sus respuestas por datos inventados. Solo se retrasa deliberadamente
una respuesta real para comprobar que no reemplace una búsqueda más reciente.

La prueba crea 61 productos ficticios con un prefijo exclusivo. No modifica
productos anteriores, contraseñas, roles ni configuraciones de la aplicación.
Al terminar deja sus productos inactivos y cierra la sesión de comprobación.
No los borra: aparecen al consultar los inactivos y conservan la marca de prueba.

## 2. Preparar los requisitos

Se añadió Playwright 1.62.1 como dependencia de desarrollo, junto con su archivo
de dependencias fijadas. La descarga se verificó contra los hashes oficiales de
npm y se instaló desde una caché local por las restricciones de esta sesión.

Para reproducir en otro equipo se requiere Node.js 24, npm, Google Chrome,
backend saludable y una cuenta administradora. Desde el repositorio:

```bash
cd frontend
npm ci
cd ..
```

`npm ci` instala las versiones fijadas. No instala Google Chrome: la prueba usa
el Chrome que ya está instalado en esta PC. También puede indicarse otro
ejecutable Chromium con `CHROMIUM_EXECUTABLE`.

El ejecutor reutiliza el frontend del 4173 si está encendido. Si no, intenta
iniciar uno temporal y lo detiene al terminar. No detiene el servidor existente
ni los servicios del backend. La prueba se limita a direcciones HTTP locales.

## 3. Introducir la cuenta actual de forma privada

Desde la carpeta principal:

```bash
python3 scripts/verificar_frontend.py --usuario admin --pedir-password
```

La contraseña se escribe de forma oculta: no aparecen letras ni asteriscos.
Presionar Enter para continuar. No se modifica `.env` ni se pasa la contraseña
como argumento; Python la entrega al ejecutor Node por su entrada estándar.
No se incluye en el informe ni en el historial de comandos.

El script primero compila el frontend. Después abre un navegador separado del
que se utiliza para trabajar y ejecuta la prueba. Hay que dejarlo terminar para
que pueda desactivar sus productos. Si se interrumpe forzosamente, pueden quedar
productos ficticios activos que deberán revisarse por su prefijo.

`npm run test:browser` también está disponible, pero por defecto intenta utilizar
las credenciales de bootstrap de `.env`. Si la contraseña inicial cambió, usar
el comando anterior con la cuenta vigente.

## 4. Recorrer las páginas y cambiar filtros

La prueba crea una serie de descripciones ordenadas y comprueba:

1. Primera página con 25 productos y botón Anterior desactivado.
2. Segunda página con otros 25.
3. Tercera página con los 11 restantes.
4. Límite final; en esta ejecución se llegó a una página vacía y Siguiente quedó
   desactivado. Luego se pudo regresar hasta la primera página.
5. Los 61 códigos coinciden con la serie esperada: sin duplicados ni omisiones.
6. Cambiar activo/inactivo o buscar otro prefijo reinicia los cursores de paginación.

La API no proporciona un total del catálogo; el cliente sigue utilizando sus
`bookmark`, sin inventar un número de páginas o un total global.

## 5. Provocar y resolver un conflicto real

Se abre un producto ficticio en el formulario y se conserva su revisión. Luego,
otra solicitud actualiza ese mismo producto con una revisión más reciente.
Al guardar el formulario antiguo, el backend debe rechazarlo con HTTP 409 y
`revision_desactualizada`.

La interfaz ahora conserva el borrador y muestra **Recargar datos actuales**,
indicando que esa acción reemplazará el borrador por lo guardado. No cambia la
revisión a escondidas ni reintenta sobrescribir el producto automáticamente.

La prueba comprueba que el precio más reciente sigue intacto, recarga mediante
el botón y realiza después una edición correcta con la revisión vigente.
No se modificó la protección de revisiones del backend.

## 6. Retrasar una respuesta anterior

Se mantiene en espera la respuesta de una búsqueda y se realiza otra distinta.
Después se libera la primera respuesta real. La tabla debe conservar los
resultados de la búsqueda vigente, sin volver a mostrar los de la anterior.

## 7. Resultado verificado

Rodrigo ejecutó la prueba con su cuenta y contraseña actuales desde la terminal.
El informe comprobado es:

```text
backups/frontend-2026-11-19T03-34-52-504Z-6r2m0/resultado.json
```

| Dato | Resultado |
|---|---|
| Resultado global | `correcto` |
| Prefijo | `PRUEBA PAGINACIÓN MWMZYEVD-4IJS2` |
| Páginas observadas | 25, 25, 11 y 0 registros |
| Productos ficticios creados | 61 |
| Productos ficticios inactivados | 61 |
| Conflicto y recarga | HTTP 409 correcto y edición posterior confirmada |
| Respuesta retrasada | No reemplazó la búsqueda vigente |
| Limpieza pendiente | Ninguna |

La sesión del asistente no pudo iniciar el ejecutor de navegador por sus
restricciones. Un intento con acceso inicial tampoco pasó el login, porque la
contraseña había cambiado. Esos intentos no crearon productos y no se cuentan
como pruebas exitosas. El resultado válido corresponde a la ejecución anterior
de Rodrigo con la contraseña actual, no a una simulación ni al simple arranque
del script.

Las 14 pruebas del cliente y PDF también pasaron, junto con la comprobación
TypeScript y la construcción. Los informes permanecen privados en `backups/`,
excluidos de Git; el código de la prueba sí se incluye en la rama.
