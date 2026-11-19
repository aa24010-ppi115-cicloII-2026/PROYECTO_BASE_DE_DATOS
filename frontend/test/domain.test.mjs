import test from 'node:test';
import assert from 'node:assert/strict';
import { decimal, units, subtotal, escape } from '../dist/assets/domain.js';
import { Api, ApiError } from '../dist/assets/api.js';

test('los precios decimales se convierten a centavos sin errores de punto flotante', () => {
  assert.equal(decimal('0.29', 2, 100_000_000), 29);
  assert.equal(decimal('9,25', 2, 100_000_000), 925);
  assert.equal(decimal('1000000.00', 2, 100_000_000), 100_000_000);
  for (const value of ['1.001', '-1', '1e3', '', 'NaN', '1000000.01']) {
    assert.throws(() => decimal(value, 2, 100_000_000));
  }
});
test('las cantidades admiten fracciones según la unidad y respetan los límites de la API', () => {
  assert.equal(units('1.250', 'metro'), 1250);
  assert.equal(units('5', 'bolsa'), 5000);
  assert.equal(units('0', 'unidad', false), 0);
  for (const unit of ['bolsa', 'unidad']) assert.throws(() => units('1.5', unit));
  for (const value of ['0', '1000000.001', '0.0001']) assert.throws(() => units(value, 'metro'));
});
test('el estimado redondea medios centavos hacia arriba y conserva precisión en el límite', () => {
  assert.equal(subtotal(1250, 125), 156);
  assert.equal(subtotal(1500, 1), 2);
  assert.equal(subtotal(999_999_999, 99_999_999), 99_999_998_900_000);
});
test('el contenido procedente de la API se escapa antes de incorporarlo al HTML', () => {
  assert.equal(escape('<script>"&\'</script>'), '&lt;script&gt;&quot;&amp;&#39;&lt;/script&gt;');
});
test('el cliente envía la sesión y el cuerpo al backend, y admite un logout sin cuerpo', async t => {
  const api = new Api(); api.token = 'sesion-de-prueba';
  t.mock.method(globalThis, 'fetch', async (path, options) => {
    assert.equal(path, '/api/movimientos');
    assert.equal(options.headers.Authorization, 'Bearer sesion-de-prueba');
    assert.deepEqual(JSON.parse(options.body), { operacion_id: 'id-estable' });
    return new Response(null, { status: 204 });
  });
  assert.equal(await api.request('/api/movimientos', 'POST', { operacion_id: 'id-estable' }), null);
});
test('un 401 revoca la sesión en memoria; un 403 conserva la sesión y el mensaje del backend', async t => {
  const api = new Api(); let expired = 0; api.onExpired = () => expired++;
  t.mock.method(globalThis, 'fetch', async () => Response.json({ error: { codigo: 'permiso_denegado', mensaje: 'Sin permiso' } }, { status: 403 }));
  api.token = 'sesion';
  await assert.rejects(api.request('/api/usuarios'), error => error instanceof ApiError && error.status === 403 && error.message === 'Sin permiso');
  assert.equal(api.token, 'sesion'); assert.equal(expired, 0);
  globalThis.fetch.mock.mockImplementation(async () => Response.json({ error: { codigo: 'no_autorizado', mensaje: 'Sesión terminada' } }, { status: 401 }));
  await assert.rejects(api.request('/api/auth/me'), error => error.status === 401);
  assert.equal(api.token, null); assert.equal(expired, 1);
});
test('un fallo de red o una respuesta ilegible se consideran resultados inciertos', async t => {
  const api = new Api();
  t.mock.method(globalThis, 'fetch', async () => { throw new TypeError('Conexión interrumpida'); });
  await assert.rejects(api.request('/api/movimientos', 'POST', {}), error => error.status === 0);
  globalThis.fetch.mock.mockImplementation(async () => new Response('incompleta'));
  await assert.rejects(api.request('/api/cotizaciones', 'POST', {}), error => error.status === 0);
});
