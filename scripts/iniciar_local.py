#!/usr/bin/env python3
"""Prepara CouchDB y arranca la API local, sin cargar datos comerciales."""
import base64
import argparse
import getpass
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import time
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, build_opener, ProxyHandler

ROOT = Path(__file__).resolve().parents[1]
HTTP = build_opener(ProxyHandler({}))


def request(base, path, credentials=None, method="GET", data=None, allowed=(200,), token=None):
    headers = {"Content-Type": "application/json"}
    if credentials:
        encoded = base64.b64encode(":".join(credentials).encode()).decode()
        headers["Authorization"] = "Basic " + encoded
    if token:
        headers["Authorization"] = "Bearer " + token
    body = None if data is None else json.dumps(data).encode()
    req = Request(base + path, data=body, headers=headers, method=method)
    try:
        response = HTTP.open(req, timeout=15)
    except HTTPError as error:
        if error.code not in allowed:
            raise RuntimeError(f"{method} {path}: HTTP {error.code}") from None
        response = error
    with response:
        if response.code not in allowed:
            raise RuntimeError(f"{method} {path}: HTTP {response.code}")
        raw = response.read()
        return json.loads(raw) if raw else {}


def wait_ready(base, path, credentials=None):
    for _ in range(60):
        try:
            result = request(base, path, credentials)
            if result.get("status") == "ok":
                return
        except (URLError, OSError, RuntimeError):
            pass
        time.sleep(2)
    raise RuntimeError(f"El servicio en {base} no está listo; revisa docker compose logs.")


def compose(*args):
    subprocess.run(["docker", "compose", *args], cwd=ROOT, check=True)


def access_credentials(env, username=None, prompt=False):
    """Bootstrap por defecto; la contraseña actual puede pedirse sin guardarla."""
    user = username or env.get("API_BOOTSTRAP_USER", "")
    if prompt:
        if not sys.stdin.isatty():
            raise RuntimeError("Usa --pedir-password desde una terminal interactiva; la contraseña no se pasa como argumento.")
        password = getpass.getpass("Contraseña actual de la aplicación: ")
    else:
        password = env.get("API_BOOTSTRAP_PASSWORD", "")
    if not user or not password:
        raise RuntimeError("Indica una cuenta de la aplicación con --usuario y --pedir-password.")
    return user, password


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--usuario", help="Cuenta de la aplicación para comprobar el acceso.")
    parser.add_argument("--pedir-password", action="store_true", help="Pedir la contraseña actual sin mostrarla ni modificar .env.")
    args = parser.parse_args()
    os.chdir(ROOT)
    env_path = ROOT / ".env"
    if not env_path.exists():
        template = (ROOT / ".env.example").read_text()
        for key in ("COUCHDB_PASSWORD", "COUCHDB_API_PASSWORD", "API_BOOTSTRAP_PASSWORD"):
            template = template.replace(key + "=\n", key + "=" + secrets.token_hex(24) + "\n")
        with env_path.open("x", opener=lambda path, flags: os.open(path, flags, 0o600)) as f:
            f.write(template)
    env = {}
    for line in env_path.read_text().splitlines():
        if line.strip() and not line.lstrip().startswith("#") and "=" in line:
            key, value = line.split("=", 1)
            env[key.strip()] = value.strip()
    required = ("COUCHDB_USER", "COUCHDB_PASSWORD", "COUCHDB_API_USER",
                "COUCHDB_API_PASSWORD", "API_BOOTSTRAP_USER", "API_BOOTSTRAP_PASSWORD")
    for key in required:
        if not env.get(key):
            raise RuntimeError(f"Completa {key} en .env.")
    # Los puertos leídos aquí deben ser los mismos que utiliza Compose.
    for key, value in env.items():
        if key in os.environ and os.environ[key] != value:
            raise RuntimeError(f"La variable {key} del entorno difiere de .env; desactívala antes.")
    admin = (env["COUCHDB_USER"], env["COUCHDB_PASSWORD"])
    service = (env["COUCHDB_API_USER"], env["COUCHDB_API_PASSWORD"])
    if admin[0] == service[0]:
        raise RuntimeError("La cuenta de servicio debe ser distinta del administrador CouchDB.")
    local = "http://127.0.0.1:" + env.get("COUCHDB_LOCAL_PORT", "5984")
    remote = "http://127.0.0.1:" + env.get("COUCHDB_REMOTE_PORT", "5985")
    compose("config", "--quiet")
    compose("up", "-d", "couchdb-local", "couchdb-remoto")
    for base in (local, remote):
        wait_ready(base, "/_up", admin)
        for db in ("_users", "_replicator", "_global_changes", "ferreteria"):
            request(base, "/" + db, admin, "PUT", allowed=(201, 202, 412))
        user_id = "org.couchdb.user:" + service[0]
        user_path = "/_users/" + quote(user_id, safe="")
        user = request(base, user_path, admin, allowed=(200, 404))
        if user.get("error") == "not_found":
            request(base, user_path, admin, "PUT", {
                "_id": user_id, "name": service[0], "password": service[1],
                "roles": [], "type": "user",
            }, allowed=(201, 202))
        elif user.get("roles"):
            raise RuntimeError("La cuenta de servicio existente tiene roles; revisa sus permisos.")
        session = request(base, "/_session", service)
        if session.get("userCtx", {}).get("name") != service[0]:
            raise RuntimeError("La contraseña de la cuenta de servicio no coincide con .env.")
        security = request(base, "/ferreteria/_security", admin)
        members = security.setdefault("members", {"names": [], "roles": []})
        names = members.setdefault("names", [])
        if service[0] not in names:
            names.append(service[0])
        security.setdefault("admins", {"names": [], "roles": ["_admin"]})
        request(base, "/ferreteria/_security", admin, "PUT", security)
        request(base, "/ferreteria", service)
    for name, fields in (
        ("productos-descripcion-v1", ["tipo", "activo", "descripcion_busqueda"]),
        ("movimientos-producto-v1", ["tipo", "producto_id", "creado_en"]),
        ("cotizaciones-fecha-v1", ["tipo", "creado_en"]),
    ):
        request(local, "/ferreteria/_index", admin, "POST", {
            "index": {"fields": fields}, "ddoc": name, "name": name, "type": "json",
        }, allowed=(200, 201))
    replication = {
        "source": {"url": "http://couchdb-local:5984/ferreteria",
                   "auth": {"basic": {"username": admin[0], "password": admin[1]}}},
        "target": {"url": "http://couchdb-remoto:5984/ferreteria",
                   "auth": {"basic": {"username": admin[0], "password": admin[1]}}},
        "continuous": True, "create_target": False,
    }
    rep_path = "/_replicator/ferreteria-local-a-remoto"
    existing = request(local, rep_path, admin, allowed=(200, 404))
    if existing.get("error") == "not_found":
        request(local, rep_path, admin, "PUT", replication, allowed=(201, 202))
    elif any(existing.get(k) != v for k, v in replication.items()):
        raise RuntimeError("La replicación existente difiere; no se sobrescribió su configuración.")
    print("CouchDB preparado: cuenta de servicio, permisos, índices y replicación configurados.", flush=True)
    compose("up", "-d", "--build", "api", "frontend")
    api = "http://127.0.0.1:" + env.get("API_PORT", "3000")
    wait_ready(api, "/health")
    login_user, login_password = access_credentials(env, args.usuario, args.pedir_password)
    session = request(api, "/api/auth/login", method="POST", data={
        "usuario": login_user, "password": login_password,
    })
    token = session["token"]
    try:
        request(api, "/api/auth/me", token=token)
        request(api, "/api/productos", token=token)
        request(api, "/api/cotizaciones", token=token)
    finally:
        request(api, "/api/auth/logout", method="POST", token=token, allowed=(200, 204))
    print(f"API verificada: {api}/health; login, perfil, catálogo, cotizaciones y logout correctos.")
    web = "http://127.0.0.1:" + env.get("FRONTEND_PORT", "4173")
    wait_ready(web, "/health")
    print(f"Frontend disponible: {web}; conexión con la API verificada.")
    print("No se cargaron productos ni movimientos. Credenciales en .env (no se imprimen).")
    print("La replicación está configurada; falta verificar su convergencia con datos de prueba.")


if __name__ == "__main__":
    try:
        main()
    except (RuntimeError, OSError, subprocess.CalledProcessError) as error:
        print(f"Preparación detenida: {error}", file=sys.stderr)
        sys.exit(1)
