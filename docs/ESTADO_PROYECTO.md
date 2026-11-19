# Estado del proyecto y guía de contexto para el equipo

**Proyecto:** Ferretería El Progreso
**Corte de este resumen:** 26 de octubre de 2026

**Actualización posterior:** este documento conserva el corte académico de octubre.
El 17 de noviembre se completaron las comprobaciones del backend en la PC de
Rodrigo y se añadió una primera interfaz TypeScript. Consultar
[el registro local](INSTALACION_LOCAL.md) y [la guía del frontend](FRONTEND.md)
para los resultados actuales de implementación. La descarga PDF se añadió el
18 de noviembre; consultar [su guía](COTIZACIONES_PDF.md). El experimento
comparativo sigue pendiente.
**Propósito:** poner al equipo en contexto sobre la propuesta académica, el backend actual, la infraestructura y el trabajo pendiente.

## 1. Resumen ejecutivo

El proyecto propone un sistema de inventario y cotizaciones para una ferretería
hipotética, pensado para seguir operando en la red local cuando se interrumpe la
conexión externa. La arquitectura propuesta usa un cliente TypeScript, una API
Rust en la sede y CouchDB local con replicación a una instancia remota.

Ya existe un prototipo de API Rust conectado a CouchDB. Implementa catálogo,
inventario, cotizaciones y autenticación por roles. La infraestructura de desarrollo
se levanta con Docker Compose. Hay pruebas funcionales del backend, pero todavía no
se ha ejecutado el experimento de comparación descrito en la fase 3.

En resumen: **el backend principal está implementado como prototipo; falta el
frontend, la alternativa relacional equivalente y el banco experimental con sus
mediciones.** Tener un servicio PostgreSQL en Docker no constituye una comparación.

## 2. Qué propone la investigación

La pregunta de trabajo compara una arquitectura local con Rust y CouchDB frente a
una arquitectura centralizada relacional, bajo conectividad intermitente. Los
indicadores principales propuestos son escrituras persistidas por segundo y tasa
de operaciones de escritura no conciliadas. También se consideran latencia,
recursos, conflictos y tiempo de recuperación.

El escenario de fase 3 es un experimento de laboratorio con datos sintéticos, no
una medición observada en un comercio real. El protocolo escrito propone:

- Arquitectura A: API Rust y CouchDB locales, más una instancia remota replicada.
- Arquitectura B: API Rust y PostgreSQL centralizados detrás del enlace simulado.
- Perfiles R0, R1 y R2; R2 incluye un corte remoto total de 60 segundos.
- Concurrencia de 1, 5 y 20 usuarios virtuales, con 10 repeticiones iniciales por
  combinación: 180 ejecuciones propuestas.
- Carga de 300 segundos y ventana de drenaje y conciliación descrita en el
  protocolo. La condición confirmatoria propuesta es R2 con cinco usuarios.
- Registro de métricas y análisis estadístico pareado, con umbral propuesto
  α = 0.05.

Son decisiones del protocolo escrito, no pruebas ya ejecutadas ni resultados.
La propia documentación deja pendiente confirmar con el docente la arquitectura
de referencia relacional.

## 3. Avance según las fases académicas

| Fase | Avance documentado | Pendiente principal |
|---|---|---|
| **1. Definición y delimitación** | Problema contextualizado, pregunta, variables, objetivos, alcance y justificación FINER. El sistema y el escenario se delimitan como hipotéticos. | Confirmar la arquitectura de comparación con el docente y mantener claros los límites del escenario. |
| **2. Estado del arte** | Matriz de antecedentes y fuentes técnicas, fichas y síntesis con una brecha provisional. | Completar las búsquedas previstas en bases académicas, verificar lecturas pendientes y ajustar la brecha a la evidencia revisada. |
| **3. Diseño metodológico** | Hipótesis, métricas, perfiles, concurrencia, controles, repeticiones, criterios de validez y plan de análisis. | Acordar el diseño final, construir el entorno experimental y ejecutar, registrar y analizar las corridas. |

No se localizó una rúbrica independiente con puntajes en los archivos revisados;
este estado usa como referencia la guía de la tarea, el documento de fases y la
matriz bibliográfica.

## 4. Backend implementado

El backend está escrito en Rust y utiliza Axum para HTTP, Reqwest para CouchDB,
Serde para JSON y Tokio para ejecución asíncrona. El código se separa por dominios:

| Archivo | Responsabilidad general |
|---|---|
| `backend/src/main.rs` | Arranque del servidor y configuración de ejecución. |
| `backend/src/lib.rs` | Rutas, estado compartido y coordinación de la API. |
| `backend/src/couchdb.rs` | Comunicación con CouchDB y operaciones de persistencia. |
| `backend/src/productos.rs` | Catálogo, búsqueda, validaciones y cambios de productos. |
| `backend/src/movimientos.rs` | Registro y consulta de entradas y salidas. |
| `backend/src/inventario.rs` | Existencias, validaciones, idempotencia y protección de escrituras. |
| `backend/src/cotizaciones.rs` | Creación y consulta de cotizaciones y cálculo de importes. |
| `backend/src/auth.rs` | Cuentas, contraseñas, sesiones y autorización por rol. |
| `backend/tests/inventario.rs` | Pruebas funcionales del dominio de inventario y escenarios asociados. |

### Funciones que ya ofrece la API

- Alta, consulta, listado, búsqueda y cambios controlados de productos.
- Entradas y salidas de inventario, historial y consulta de existencias con alerta
  de mínimo.
- Reglas para impedir salidas por encima del saldo calculado a partir del historial.
- Cotizaciones con precios conservados, cálculo de totales y vigencia. Cotizar no
  reserva ni descuenta inventario; la salida se registra por separado.
- Cuentas individuales con roles de administrador, vendedor y lectura. Las
  contraseñas se guardan con hash Argon2id y las rutas requieren permisos.
- Identificadores idempotentes para reconocer reintentos de operaciones y evitar
  duplicar movimientos ante una respuesta incierta.

### Límites técnicos que deben conservarse al describirlo

- La API depende de CouchDB local; el servicio remoto no es requisito para que la
  API responda. `/health` confirma acceso a la base local, no el estado de la réplica.
- La instancia llamada remota está simulada en Docker en la misma computadora;
  no está desplegada en internet ni equivale a una red real degradada.
- La protección de inventario está diseñada para un único proceso escritor local,
  con su volumen persistente. No promete ventas concurrentes seguras desde dos
  sedes desconectadas.
- Las sesiones viven en memoria y se invalidan cuando se reinicia la API.
- El backend no entrega una interfaz web, PDF, facturación fiscal, pagos ni
  contabilidad en el alcance implementado descrito aquí.

Las rutas y formatos están en [`API.md`](API.md); las entidades y reglas de negocio
están en [`MODELO_DATOS.md`](MODELO_DATOS.md).

## 5. Infraestructura y archivos

`compose.yaml` levanta la API y dos instancias CouchDB: local y remota simulada.
PostgreSQL puede iniciarse bajo el perfil opcional `comparacion`. Ese contenedor
solo proporciona una base vacía/auxiliar; todavía no existe una API PostgreSQL
equivalente integrada al proyecto.

Los datos de CouchDB y el estado local persistente de la API se guardan en volúmenes
Docker. El archivo `infra/couchdb/single-node.ini` configura las dos instancias.
Las credenciales locales van en `.env`, que debe permanecer fuera de Git; `.env.example`
es la plantilla sin secretos. `Cargo.lock` se conserva para fijar dependencias.
`backend/target` son artefactos regenerables de compilación y está excluida por
`.gitignore`; se limpió para reducir el tamaño local del proyecto.

La instancia remota local no prueba continuidad ante pérdida de internet. Para
eso hace falta separar o emular el enlace en el experimento y verificar operaciones
pendientes, conflictos, recuperación y consistencia según el protocolo.

## 6. Pruebas y comprobaciones existentes

En esta revisión se ejecutó `cargo test --locked`: pasaron **33 pruebas** (15
unitarias y 18 de integración), sin fallos. También pasaron `cargo fmt --all --
--check` y `cargo clippy --locked --all-targets -- -D warnings`. La consulta HTTP
`GET /health` respondió `{"couchdb":"ok","status":"ok"}`. Al consultar Docker,
la API y ambas instancias CouchDB figuraban saludables. La comprobación HTTP fue
solo de salud; no se repitieron en esta revisión flujos autenticados completos.

En comprobaciones previas se verificaron login, permisos y rutas HTTP, además de
documentos de ejemplo y replicación CouchDB entre las instancias locales.

Estas comprobaciones no son la prueba experimental de fase 3: no comparan A y B
bajo perfiles R0–R2, no constituyen las 180 ejecuciones propuestas y no demuestran
una ventaja estadística de throughput, continuidad o recursos.

El conteo antes discrepante en el README se corrigió: el resultado actual es 33
(15 unitarias y 18 de integración). Estas pruebas validan lógica del backend; no
son la comparación experimental de la fase 3.

## 7. Trabajo que falta

### Para completar la aplicación

1. Definir e implementar el cliente TypeScript para consumir la API y cubrir los
   flujos acordados de catálogo, inventario y cotización.
2. Implementar la generación de cotización PDF si se mantiene en el alcance final.
3. Acordar qué comportamiento de usuario se demostrará y qué queda fuera del
   alcance (facturación, pagos, contabilidad, etc.).

### Para realizar el experimento de fase 3

1. Confirmar con el docente la arquitectura B y que la comparación elegida es válida.
2. Implementar en PostgreSQL la API y las reglas equivalentes a A; igualar cliente,
   validaciones, datos, recursos y mezcla de operaciones.
3. Crear el cliente/generador de carga y los manifiestos reproducibles de operaciones.
4. Automatizar los perfiles de red y cortes planificados; registrar throughput,
   latencias, recursos, operaciones pendientes/no conciliadas, conflictos y tiempos.
5. Guardar resultados crudos por ejecución, verificar integridad con manifiestos y
   analizar todas las corridas según el plan antes de afirmar si H1 se sostiene.
6. Ejecutar un piloto, revisar presupuesto de recursos y precisión, congelar el
   protocolo y después realizar las corridas definitivas.

### Para cerrar la documentación académica

- Completar y registrar la búsqueda bibliográfica solicitada y revisar las fuentes
  que aún estén marcadas como pendientes.
- Mantener separadas las afirmaciones de literatura, lo que está implementado y
  los resultados que solo podrán afirmarse después del experimento.
- Actualizar README y documentos cuando se verifiquen conteos, decisiones docentes
  y resultados reales.

## 8. Orden sugerido para el trabajo del equipo

1. Acordar con el docente la alternativa PostgreSQL y congelar alcance y pregunta.
2. Terminar la revisión bibliográfica de la fase 2 y cerrar el protocolo de fase 3.
3. Definir contratos de API y flujos del frontend; implementar TypeScript y PDF si
   siguen requeridos.
4. Implementar la alternativa PostgreSQL equivalente y validar paridad funcional.
5. Construir la instrumentación y ejecutar primero un piloto, luego el experimento.
6. Analizar y documentar los resultados observados sin confundirlos con expectativas.

## 9. Nota sobre nombres de etapas

En conversaciones anteriores, “paso 3” se usó para hablar del cierre de una etapa
del backend antes de comenzar el frontend. Ese número interno de desarrollo **no
es lo mismo que la Fase 3 académica**. La Fase 3 académica es el diseño y ejecución
del protocolo experimental; su diseño está redactado, pero el experimento sigue
pendiente.

## 10. Documentos de referencia

- Guía inicial de la tarea: `BASE_DE_DATOS2/Tarea Investigacion.docx`.
- Desarrollo de fases 1–3: `BASE_DE_DATOS2/Fases_1_a_3_Ferreteria_UES.docx`.
- División y acuerdos por fase: `BASE_DE_DATOS2/Division_fases_1_2_3_ferreteria.docx`.
- Antecedentes y fichas: `BASE_DE_DATOS2/Matriz_Antecedentes_Ferreteria_UES.xlsx`.
- Documentación del código: [`README.md`](../README.md), [`API.md`](API.md) y
  [`MODELO_DATOS.md`](MODELO_DATOS.md).
