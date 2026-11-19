#!/usr/bin/env python3
"""Verifica el backend real, su continuidad y un respaldo en un entorno aislado."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import secrets
import shutil
import subprocess
import sys
import time
from urllib.error import URLError
import uuid

from iniciar_local import ROOT, request, wait_ready, access_credentials


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


class Verification:
    def __init__(self, username=None, prompt_password=False):
        self.env = {}
        for line in (ROOT / '.env').read_text().splitlines():
            if line.strip() and not line.lstrip().startswith('#') and '=' in line:
                key, value = line.split('=', 1)
                self.env[key.strip()] = value.strip()
        for key, value in self.env.items():
            check(key not in os.environ or os.environ[key] == value,
                  f'La variable de entorno {key} difiere de .env.')
        self.login_user, self.login_password = access_credentials(self.env, username, prompt_password)
        self.admin = (self.env['COUCHDB_USER'], self.env['COUCHDB_PASSWORD'])
        self.api = 'http://127.0.0.1:' + self.env.get('API_PORT', '3000')
        self.local = 'http://127.0.0.1:' + self.env.get('COUCHDB_LOCAL_PORT', '5984')
        self.remote = 'http://127.0.0.1:' + self.env.get('COUCHDB_REMOTE_PORT', '5985')
        self.tag = datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%SZ') + '-' + secrets.token_hex(3)
        self.directory = ROOT / 'backups' / ('verificacion-' + self.tag)
        self.directory.mkdir(parents=True, mode=0o700)
        self.report = {'fecha_utc': self.tag, 'resultado': 'en curso', 'comprobaciones': []}
        self.token = None
        self.users = []
        self.original_paused = False
        self.remote_paused = False
        self.restore_started = False
        self.restore_project = 'ferreteria-restore-' + secrets.token_hex(6)
        self.restore_file = self.directory / 'restore-compose.json'
        self.restore_volumes = []

    def run(self, args, capture=False, **kwargs):
        return subprocess.run(args, cwd=ROOT, check=True, text=not kwargs.get('stdout'),
                              capture_output=capture, **kwargs)

    def compose(self, *args, capture=False):
        return self.run(['docker', 'compose', *args], capture=capture)

    def restore(self, *args, capture=False):
        return self.run(['docker', 'compose', '-p', self.restore_project,
                         '-f', str(self.restore_file), *args], capture=capture)

    def record(self, text):
        print('OK: ' + text, flush=True)
        self.report['comprobaciones'].append(text)
        self.save()

    def save(self):
        (self.directory / 'resultado.json').write_text(
            json.dumps(self.report, ensure_ascii=False, indent=2) + '\n')

    def login(self, base=None, user=None, password=None):
        return request(base or self.api, '/api/auth/login', method='POST', data={
            'usuario': self.login_user if user is None else user,
            'password': self.login_password if password is None else password,
        })['token']

    def api_request(self, path, method='GET', data=None, allowed=(200,), token=None, base=None):
        return request(base or self.api, path, method=method, data=data,
                       allowed=allowed, token=token or self.token)

    def database_docs(self, base):
        rows = request(base, '/ferreteria/_all_docs?include_docs=true', self.admin)['rows']
        return {row['id']: row['doc'] for row in rows}

    def wait_replica(self):
        expected = self.database_docs(self.local)
        deadline = time.monotonic() + 180
        while time.monotonic() < deadline:
            try:
                actual = self.database_docs(self.remote)
                state = request(self.local, '/_scheduler/docs/_replicator/ferreteria-local-a-remoto', self.admin)
                if (actual == expected and state.get('state') in ('running', 'completed')
                        and (state.get('info') or {}).get('changes_pending') == 0):
                    return expected
            except (RuntimeError, URLError, OSError):
                pass
            time.sleep(2)
        raise RuntimeError('La réplica no coincidió con la base local dentro de 180 segundos.')

    def rust_tests(self):
        print('\n1. Pruebas Rust, formato y Clippy dentro de Docker. La primera compilación puede tardar varios minutos; el detalle se guarda en rust-checks.log.', flush=True)
        command = ['docker', 'run', '--rm',
                   '--mount', f'type=bind,src={ROOT / "backend"},dst=/src,readonly',
                   '--mount', 'type=volume,src=ferreteria-validation-target,dst=/target',
                   '--mount', 'type=volume,src=ferreteria-validation-registry,dst=/usr/local/cargo/registry',
                   '-e', 'CARGO_TARGET_DIR=/target', '-w', '/src', 'rust:1.98.1-trixie',
                   'sh', '-ec', 'rustup component add rustfmt clippy && cargo test --locked && cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings']
        with (self.directory / 'rust-checks.log').open('wb') as log:
            subprocess.run(command, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, check=True)
        output = (self.directory / 'rust-checks.log').read_text()
        # Cargo ejecuta varias suites; exigimos los conteos documentados de ambas.
        check('15 passed; 0 failed' in output and '18 passed; 0 failed' in output,
              'Los conteos de pruebas difieren de las 15 unitarias y 18 de integración documentadas; revisar rust-checks.log.')
        self.record('33 pruebas Rust (15 + 18), formato y Clippy completados sin fallos.')

    def permissions(self):
        print('\n2. Permisos y operaciones con datos ficticios.', flush=True)
        wait_ready(self.api, '/health')
        self.token = self.login()
        suffix = secrets.token_hex(5)
        self.code = 'TEST-PC-' + suffix.upper()
        self.report['producto_prueba'] = self.code
        self.product = self.api_request('/api/productos', 'POST', {
            'codigo': self.code, 'descripcion': 'Prueba ficticia de permisos y recuperacion',
            'unidad': 'unidad', 'precio_centavos': 25, 'stock_minimo_milesimas': 2000,
        }, (201,))
        for role in ('vendedor', 'lectura'):
            username = 'test_' + role + '_' + suffix
            password = secrets.token_hex(24)
            self.api_request('/api/usuarios', 'POST', {
                'usuario': username, 'password': password, 'rol': role,
            }, (201,))
            self.users.append((username, role))
            token = self.login(user=username, password=password)
            setattr(self, role + '_token', token)
            self.api_request('/api/productos', token=token)
            self.api_request('/api/usuarios', allowed=(403,), token=token)
            self.api_request('/api/productos', 'POST', {
                'codigo': 'NO-' + suffix.upper(), 'descripcion': 'No debe crearse',
                'unidad': 'unidad', 'precio_centavos': 25, 'stock_minimo_milesimas': 0,
            }, (403,), token=token)
            self.api_request('/api/productos/' + self.code, 'PUT', {
                'revision': self.product['_rev'], 'descripcion': 'Cambio prohibido',
                'precio_centavos': 50, 'stock_minimo_milesimas': 2000, 'activo': True,
            }, (403,), token=token)
        self.movement('entrada', 10000, 'inventario_inicial')
        self.movement('entrada', 1000, 'reposicion', token=self.vendedor_token, allowed=(403,))
        self.movement('salida', 1000, 'venta', token=self.lectura_token, allowed=(403,))
        sale = self.movement('salida', 3000, 'venta', token=self.vendedor_token)
        self.sale = sale
        self.stock(7000)
        rejected = self.movement('salida', 8000, 'venta', token=self.vendedor_token, allowed=(409,))
        check(rejected.get('error', {}).get('codigo') == 'stock_insuficiente', 'No se rechazó por stock insuficiente.')
        payload = {'operacion_id': str(uuid.uuid4()), 'vigencia_dias': 7,
                   'lineas': [{'codigo_producto': self.code, 'cantidad_milesimas': 2000}]}
        self.api_request('/api/cotizaciones', 'POST', payload, (403,), token=self.lectura_token)
        self.quote = self.api_request('/api/cotizaciones', 'POST', payload, (201,), token=self.vendedor_token)
        check(self.quote['total_centavos'] == 50, 'Total incorrecto en cotización.')
        repeated = self.api_request('/api/cotizaciones', 'POST', payload, token=self.vendedor_token)
        check(repeated == self.quote, 'La cotización cambió al reintentar.')
        self.record('Administrador registra inventario; vendedor consulta, vende y cotiza; lectura solo consulta; accesos prohibidos devuelven 403.')
        self.record('Saldo de 7 unidades, salida excesiva rechazada y cotización de $0.50 sin duplicados al reintentar.')

    def movement(self, kind, quantity, reason, token=None, allowed=(201,)):
        payload = {'operacion_id': str(uuid.uuid4()), 'codigo_producto': self.code,
                   'clase': kind, 'unidad': 'unidad', 'cantidad_milesimas': quantity,
                   'motivo': reason, 'observacion': 'Prueba ficticia de validacion local'}
        result = self.api_request('/api/movimientos', 'POST', payload, allowed, token)
        if allowed == (201,):
            repeated = self.api_request('/api/movimientos', 'POST', payload, token=token)
            check(repeated == result, 'Un movimiento cambió al reintentar.')
        return result

    def stock(self, expected, base=None):
        stock = self.api_request('/api/productos/' + self.code + '/existencias', base=base)
        check(stock['saldo_milesimas'] == expected, 'El saldo de inventario no coincide con lo esperado.')
        return stock

    def disconnection(self):
        print('\n3. Réplica apagada: escritura local y conciliación al reconectar.', flush=True)
        self.wait_replica()
        self.remote_paused = True
        self.compose('stop', 'couchdb-remoto')
        wait_ready(self.api, '/health')
        self.offline = self.movement('entrada', 2000, 'reposicion')
        self.stock(9000)
        self.record('Con CouchDB remoto detenido, la API local siguió saludable y registró una entrada; saldo de 9 unidades.')
        self.compose('up', '-d', 'couchdb-remoto')
        wait_ready(self.remote, '/_up', self.admin)
        self.remote_paused = False
        self.wait_replica()
        self.record('Tras reconectar, todos los documentos locales y remotos coincidieron; cero cambios pendientes.')

    def restart(self):
        print('\n4. Reinicio y comprobación de datos y sesiones.', flush=True)
        old_token = self.token
        self.compose('restart', 'api', 'couchdb-local', 'couchdb-remoto')
        wait_ready(self.api, '/health')
        self.api_request('/api/auth/me', allowed=(401,), token=old_token)
        self.token = self.login()
        self.stock(9000)
        quote_id = self.quote['_id'].split(':', 1)[1]
        check(self.api_request('/api/cotizaciones/' + quote_id) == self.quote,
              'La cotización no se conservó después del reinicio.')
        history = self.api_request('/api/productos/' + self.code + '/movimientos')['movimientos']
        check(len(history) == 3, 'Los movimientos no se conservaron.')
        self.wait_replica()
        self.record('Tras reiniciar los tres servicios persistieron producto, tres movimientos, saldo de 9 unidades y cotización; la sesión anterior fue revocada.')

    def disable_users(self):
        if not self.users:
            return
        self.token = self.login()
        for username, role in list(self.users):
            self.api_request('/api/usuarios/' + username, 'PUT', {'rol': role, 'activo': False})
            self.users.remove((username, role))
        self.record('Cuentas ficticias de vendedor y lectura desactivadas al finalizar sus pruebas.')

    def backup_and_restore(self):
        print('\n5. Respaldo de volúmenes y restauración aislada.', flush=True)
        self.snapshot = self.wait_replica()
        config = json.loads(self.compose('config', '--format', 'json', capture=True).stdout)
        volume_map = {}
        image_map = {}
        for service, destination in (('api', '/var/lib/ferreteria-api'),
                                     ('couchdb-local', '/opt/couchdb/data'),
                                     ('couchdb-remoto', '/opt/couchdb/data')):
            cid = self.compose('ps', '-q', service, capture=True).stdout.strip()
            inspection = json.loads(self.run(['docker', 'inspect', cid], capture=True).stdout)[0]
            mounts = [m for m in inspection['Mounts'] if m['Destination'] == destination]
            check(len(mounts) == 1 and mounts[0]['Type'] == 'volume', 'El almacenamiento no es un volumen esperado.')
            volume_map[service] = mounts[0]['Name']
            image_map[service] = inspection['Config']['Image']
        self.original_paused = True
        self.compose('stop', 'api')
        self.compose('stop', 'couchdb-local', 'couchdb-remoto')
        for service, volume in volume_map.items():
            with (self.directory / (service + '.tar')).open('wb') as archive:
                self.run(['docker', 'run', '--rm', '--user', '0', '--network', 'none',
                          '--mount', f'type=volume,src={volume},dst=/data,readonly',
                          '--entrypoint', '/bin/sh', image_map['couchdb-local'],
                          '-ec', 'tar -C /data -cf - .'], stdout=archive)
        for filename in ('.env', 'compose.yaml'):
            shutil.copy2(ROOT / filename, self.directory / filename)
        (self.directory / 'infra' / 'couchdb').mkdir(parents=True)
        shutil.copy2(ROOT / 'infra/couchdb/single-node.ini', self.directory / 'infra/couchdb/single-node.ini')
        self.compose('up', '-d', 'couchdb-local', 'couchdb-remoto', 'api')
        wait_ready(self.api, '/health')
        self.original_paused = False
        self.token = self.login()
        self.stock(9000)
        hashes = {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in self.directory.glob('*.tar')}
        (self.directory / 'manifest.json').write_text(json.dumps({
            'volumenes_originales': volume_map, 'imagenes': image_map, 'sha256': hashes,
        }, indent=2) + '\n')
        self.record('Respaldo en frío de CouchDB local, remoto y estado API; configuración y hashes SHA-256 guardados. Servicios originales encendidos nuevamente.')
        # Usar nombres nuevos y una red propia: jamás montar volúmenes originales aquí.
        config['name'] = self.restore_project
        config.pop('networks', None)
        # La restauración verifica únicamente los tres servicios con estado.
        config['services'] = {name: item for name, item in config['services'].items()
                              if name in image_map}
        used_volumes = set()
        for service, item in config['services'].items():
            item.pop('build', None)
            item.pop('networks', None)
            item.pop('container_name', None)
            item['image'] = image_map[service]
            item['restart'] = 'no'
            item['ports'] = [{'target': 3000 if service == 'api' else 5984,
                              'published': '0', 'host_ip': '127.0.0.1', 'protocol': 'tcp'}]
            for mount in item.get('volumes', []):
                if mount['type'] == 'volume':
                    key = mount['source']
                    used_volumes.add(key)
                    restored_name = self.restore_project + '_' + key
                    check(restored_name not in volume_map.values(), 'Se intentó reutilizar un volumen original.')
                    self.restore_volumes.append(restored_name)
                    self.run(['docker', 'volume', 'create', restored_name], capture=True)
                    self.run(['docker', 'run', '--rm', '--user', '0', '--network', 'none',
                              '--mount', f'type=volume,src={restored_name},dst=/data',
                              '--mount', f'type=bind,src={self.directory},dst=/backup,readonly',
                              '--entrypoint', '/bin/sh', image_map['couchdb-local'],
                              '-ec', f'tar -C /data -xf /backup/{service}.tar'])
        config['volumes'] = {key: {'name': self.restore_project + '_' + key} for key in used_volumes}
        self.restore_file.write_text(json.dumps(config, indent=2) + '\n')
        self.restore_started = True
        self.restore('up', '-d', '--wait', '--wait-timeout', '180')
        urls = {}
        for service in config['services']:
            port = '3000' if service == 'api' else '5984'
            address = self.restore('port', service, port, capture=True).stdout.strip()
            check(address.startswith('127.0.0.1:'), 'El entorno restaurado no está limitado a loopback.')
            urls[service] = 'http://' + address
        wait_ready(urls['api'], '/health')
        restored_token = self.login(base=urls['api'])
        original_token = self.token
        try:
            self.token = restored_token
            self.stock(9000, base=urls['api'])
            quote_id = self.quote['_id'].split(':', 1)[1]
            check(self.api_request('/api/cotizaciones/' + quote_id, base=urls['api']) == self.quote,
                  'La cotización restaurada difiere.')
            for service in ('couchdb-local', 'couchdb-remoto'):
                check(self.database_docs(urls[service]) == self.snapshot,
                      'Los documentos restaurados no coinciden: ' + service)
            self.api_request('/api/auth/logout', 'POST', allowed=(204,), base=urls['api'])
        finally:
            self.token = original_token
        self.record('Restauración comprobada en contenedores, red y volúmenes nuevos: login, saldo de 9, cotización y todos los documentos de ambas bases idénticos al original.')

    def cleanup(self):
        errors = []
        if self.original_paused or self.remote_paused:
            try:
                self.compose('up', '-d', 'couchdb-local', 'couchdb-remoto', 'api')
                wait_ready(self.api, '/health')
                self.original_paused = self.remote_paused = False
            except Exception:
                errors.append('No se pudieron reencender los servicios originales; ejecuta docker compose up -d.')
        try:
            self.disable_users()
            if self.token:
                self.api_request('/api/auth/logout', 'POST', allowed=(204, 401))
        except Exception:
            errors.append('Revisar cierre de sesión o desactivación de cuentas de prueba.')
        if self.restore_started:
            try:
                # Únicamente el proyecto temporal cuyo nombre generó esta ejecución.
                check(self.restore_project.startswith('ferreteria-restore-'), 'Nombre de restauración inválido.')
                self.restore('down', '-v')
            except Exception:
                errors.append('No se pudo retirar el proyecto temporal ' + self.restore_project)
        elif self.restore_volumes:
            for volume in self.restore_volumes:
                try:
                    self.run(['docker', 'volume', 'rm', volume], capture=True)
                except Exception:
                    errors.append('No se pudo retirar el volumen temporal ' + volume)
        return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--usuario', help='Cuenta administradora para las comprobaciones.')
    parser.add_argument('--pedir-password', action='store_true', help='Pedir la contraseña actual sin mostrarla ni modificar .env.')
    args = parser.parse_args()
    os.umask(0o077)
    job = Verification(args.usuario, args.pedir_password)
    print('Informe y respaldo privados: ' + str(job.directory), flush=True)
    success = False
    try:
        job.rust_tests()
        job.permissions()
        job.disconnection()
        job.restart()
        job.disable_users()
        job.backup_and_restore()
        success = True
    except (Exception, KeyboardInterrupt) as error:
        job.report['error'] = str(error)
        print('VERIFICACIÓN DETENIDA: ' + str(error), file=sys.stderr)
    finally:
        cleanup_errors = job.cleanup()
        job.report['limpieza_pendiente'] = cleanup_errors
        job.report['resultado'] = 'correcto' if success and not cleanup_errors else 'incompleto'
        job.save()
        print('\nResultado: ' + job.report['resultado'], flush=True)
        print('Informe: ' + str(job.directory / 'resultado.json'), flush=True)
        print('Log Rust: ' + str(job.directory / 'rust-checks.log'), flush=True)
        print('El respaldo contiene credenciales: conserva esa carpeta privada.', flush=True)
        for error in cleanup_errors:
            print(error, file=sys.stderr)
    return 0 if job.report['resultado'] == 'correcto' else 1


if __name__ == '__main__':
    sys.exit(main())
