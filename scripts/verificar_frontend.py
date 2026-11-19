#!/usr/bin/env python3
"""Comprueba paginación y revisiones del frontend contra la API local real."""
import argparse
import json
import subprocess

from iniciar_local import ROOT, access_credentials


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--usuario', help='Cuenta administradora para las pruebas.')
    parser.add_argument('--pedir-password', action='store_true', help='Pedir la contraseña actual sin mostrarla.')
    args = parser.parse_args()
    values = {}
    for line in (ROOT / '.env').read_text().splitlines():
        if line.strip() and not line.lstrip().startswith('#') and '=' in line:
            key, value = line.split('=', 1)
            values[key.strip()] = value.strip()
    user, password = access_credentials(values, args.usuario, args.pedir_password)
    frontend = ROOT / 'frontend'
    build = subprocess.run(['npm', 'run', 'build'], cwd=frontend)
    if build.returncode:
        return build.returncode
    return subprocess.run(['node', 'scripts/browser-regression.mjs', '--credentials-stdin'],
                          cwd=frontend, input=json.dumps({'username': user, 'password': password}),
                          text=True).returncode


if __name__ == '__main__':
    raise SystemExit(main())
