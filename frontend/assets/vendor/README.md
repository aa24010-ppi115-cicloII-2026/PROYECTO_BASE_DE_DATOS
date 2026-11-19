# Recursos locales para exportar cotizaciones

Los archivos UMD se conservan en el proyecto para cargarlos solo al solicitar
un PDF, sin depender de un CDN durante el uso de la aplicación.

| Recurso | Versión y procedencia | Licencia |
|---|---|---|
| `pdf-lib-1.17.1.min.js` | `pdf-lib@1.17.1`, `dist/pdf-lib.min.js` del paquete oficial npm. | MIT, `pdf-lib-LICENSE.txt`. |
| `fontkit-1.1.1.min.js` | `@pdf-lib/fontkit@1.1.1`, `dist/fontkit.umd.min.js` del paquete oficial npm. Fork de Hopding, publicado por Andrew Dillon. | MIT; se conserva la licencia del proyecto original en `fontkit-LICENSE.txt`. |
| `../fonts/NotoSans-Regular.ttf`, `NotoSans-Bold.ttf` | Archivos distribuidos por `fonts-noto-core` en esta PC. | SIL Open Font License; atribuciones y texto en `../fonts/LICENSE.txt`. |

Se verificaron los SHA-512 de ambos paquetes descargados frente a `dist.integrity`
del registro npm antes de extraerlos. `integrity.json` registra SHA-256 de las
copias locales y sus licencias. Las fuentes se incluyen en el repositorio; no es
necesario instalarlas en el equipo para exportar desde el navegador.

Fuentes:

- [pdf-lib y documentación de fuentes personalizadas](https://pdf-lib.js.org/).
- [Paquete de pdf-lib](https://registry.npmjs.org/pdf-lib/1.17.1).
- [Paquete de fontkit para pdf-lib](https://registry.npmjs.org/@pdf-lib/fontkit/1.1.1).
- [Fork de fontkit](https://github.com/Hopding/fontkit).
- [Licencia del fontkit original](https://github.com/foliojs/fontkit/blob/master/LICENSE).

Para actualizar: descargar la nueva versión, verificar su integridad y licencia,
actualizar los nombres/rutas en `src/quote-pdf.ts`, regenerar el manifiesto y
ejecutar las pruebas PDF antes de publicar. No reemplazar estos archivos desde
una URL sin versión.
