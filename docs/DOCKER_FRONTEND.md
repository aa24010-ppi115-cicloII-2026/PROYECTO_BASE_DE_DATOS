# Encender toda la ferretería con Docker

## 1. Distinguir la preparación inicial del uso diario

En una computadora nueva primero se ejecuta, desde la raíz del repositorio:

```bash
python3 scripts/iniciar_local.py
```

Este script prepara `.env`, bases, cuenta de servicio, índices y replicación.
Ahora también construye y enciende el frontend junto con la API. Node.js y npm
se ejecutan dentro de la imagen; no hace falta instalarlos en la PC para este modo.
El primer arranque descarga imágenes y dependencias y puede tardar varios minutos.

En esta PC la preparación de CouchDB ya se realizó. Si se repite el script con
la contraseña personal cambiada, usar:

```bash
python3 scripts/iniciar_local.py --usuario admin --pedir-password
```

La contraseña se introduce de forma oculta. No se cambia `.env` ni la contraseña
existente. `docker compose up` por sí solo no prepara una base nueva.

## 2. Revisar puertos antes de pasar del servidor Node a Docker

El puerto predeterminado del frontend es `127.0.0.1:4173`. En esta PC se
conservó el servidor Node anterior en 4173 y se comprobó Docker en **4174**.
Se guardó `FRONTEND_PORT=4174` en el `.env` privado para mantener esa elección.
La API de Rodrigo sigue en `127.0.0.1:3010`.
Son puertos del equipo; dentro de Docker la web escucha en 4173 y la API en 3000.

```bash
ss -ltnp 'sport = :4173'
```

Este comando consulta quién usa el puerto. Si sigue abierta la web con
`npm run dev` o `npm start`, ambos servidores no pueden ocupar el 4173 a la vez.
Primero construir la imagen, conservando la web anterior disponible:

```bash
docker compose build frontend
```

Una vez construida, detener únicamente el servidor Node de esta ferretería
con `Ctrl+C` en la terminal que lo ejecuta. Si fue iniciado por el asistente,
identificar y detener ese proceso concreto después de confirmar la construcción.
No detener procesos de otros proyectos.

También se puede conservar la web anterior y probar Docker en otro puerto:

```bash
FRONTEND_PORT=4174 docker compose up -d --build
```

En ese caso se abre `http://127.0.0.1:4174`. Para conservar ese puerto en los
arranques siguientes, poner `FRONTEND_PORT=4174` en el `.env` privado; el valor
predeterminado es 4173. No cambiar `API_PORT` para resolver un conflicto de la web.

## 3. Arrancar todo con un comando

Después de la preparación inicial y con el puerto elegido disponible:

```bash
cd "/home/rodrigo/Documentos/Bases de datos/PROYECTO_BASE_DE_DATOS"
docker compose up -d --build
```

`up` crea o enciende los servicios; `-d` los deja en segundo plano; `--build`
reconstruye las imágenes cuando cambió su código. Se reutilizan las capas que
no cambiaron. Este comando incluye frontend, API, CouchDB local y remoto.
PostgreSQL conserva su perfil opcional y no se arranca.

Para un arranque posterior sin cambios de código basta `docker compose up -d`.

## 4. Comprobar que las pantallas llegan hasta CouchDB

```bash
docker compose ps
curl -fsS http://127.0.0.1:4174/health
```

Usar el puerto elegido si se cambió. La respuesta esperada de `/health` es:

```json
{"couchdb":"ok","status":"ok"}
```

Esta solicitud atraviesa frontend → API → CouchDB. El frontend espera a que la
API esté saludable antes de arrancar y comprueba esa misma cadena en su control
de salud. En la PC de Rodrigo abrir `http://127.0.0.1:4174`, iniciar sesión con la contraseña
actual y consultar el catálogo. No usar la contraseña anterior del bootstrap.

Para consultar errores o apagar conservando los datos:

```bash
docker compose logs --tail=80 frontend api
docker compose stop
```

## 5. Entender qué se incorporó

`frontend/Dockerfile` construye TypeScript con Node 24.21.0 y copia únicamente
los archivos terminados y el servidor al contenedor final. No instala navegadores
ni lleva `node_modules`, pruebas o credenciales al contenedor de ejecución.
Se ejecuta como usuario `node`, con archivos de solo lectura y sin capacidades extra.

`compose.yaml` publica la web solo en la dirección local de esta PC. El servidor
reenvía `/api/…` y `/health` a `http://api:3000` por la red interna de Compose.
El navegador no necesita resolver el nombre `api` ni conocer claves de CouchDB.
El modo Node directo conserva su destino `http://127.0.0.1:3010`.

El respaldo del backend sigue incluyendo los tres volúmenes con estado. La
restauración aislada filtra los servicios por las imágenes respaldadas, para no
intentar restaurar el frontend ni PostgreSQL. La web se reconstruye desde Git;
no tiene un volumen de datos de negocio.

## 6. Estado de la comprobación

La configuración pasó `docker compose config --quiet`. Pasaron las pruebas del
proxy, la construcción TypeScript y las 18 pruebas del cliente. Los dos scripts
Python modificados pasaron la comprobación de sintaxis.

El primer intento desde el ejecutor del asistente quedó bloqueado al escribir
en la carpeta de actividad de Docker Buildx, fuera de sus rutas permitidas.
Después Rodrigo ejecutó `FRONTEND_PORT=4174 docker compose up -d --build` en su
terminal: la construcción terminó correctamente y se inició el frontend.

La revisión posterior con `docker ps` confirmó **healthy** en frontend, API y
ambas instancias CouchDB. La solicitud real a `http://127.0.0.1:4174/health`
devolvió `{"couchdb":"ok","status":"ok"}`. Playwright repitió los seis grupos
de comprobaciones de idiomas contra los archivos servidos por Docker en 4174,
con API simulada y sin cambios en CouchDB. Después Rodrigo confirmó que ingresó
con su cuenta real en la web Docker. Es una confirmación del usuario; no se
automatizó una nueva prueba de acceso con su contraseña.

Se guardó `FRONTEND_PORT=4174` en `.env`, sin cambiar las credenciales. Por eso,
desde ahora, `docker compose up -d --build` mantiene la web en **4174** sin tener
que anteponer la variable. La web Node anterior continúa disponible en 4173.
