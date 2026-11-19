import test from 'node:test';
import assert from 'node:assert/strict';
import { accountName, personalPassword } from '../dist/assets/accounts-policy.js';
import { Api } from '../dist/assets/api.js';

test('los usuarios se normalizan y respetan las restricciones del backend', () => {
  assert.equal(accountName(' Rodrigo '), 'rodrigo');
  assert.equal(accountName('venta-01'), 'venta-01');
  for (const invalid of ['ab', 'nombre con espacios', 'josé', '<admin>', 'a'.repeat(33)]) assert.throws(() => accountName(invalid));
});
test('una contraseña personal acepta frases, pero rechaza confirmaciones distintas y límites inválidos', () => {
  const phrase = 'Una frase ficticia para pruebas';
  assert.equal(personalPassword(phrase, phrase), phrase);
  assert.throws(() => personalPassword(phrase, phrase + 'otra'), /no coinciden/);
  assert.throws(() => personalPassword('12345678901', '12345678901'), /12 caracteres/);
  assert.throws(() => personalPassword('a'.repeat(129), 'a'.repeat(129)), /128 bytes/);
  assert.throws(() => personalPassword('ñ'.repeat(65), 'ñ'.repeat(65)), /128 bytes/);
  assert.throws(() => personalPassword('frase\ncon salto larga', 'frase\ncon salto larga'), /control/);
});
test('un 401 de cambio de contraseña permite comprobar la sesión antes de cerrarla', async t => {
  const api = new Api(); api.token = 'sesion'; let expired = 0; api.onExpired = () => expired++;
  t.mock.method(globalThis, 'fetch', async () => Response.json({ error: { codigo: 'no_autorizado', mensaje: 'Credenciales incorrectas' } }, { status: 401 }));
  await assert.rejects(api.request('/api/auth/password', 'POST', {}, { expireSessionOn401: false }), error => error.status === 401);
  assert.equal(api.token, 'sesion'); assert.equal(expired, 0);
  await assert.rejects(api.request('/api/auth/me'), error => error.status === 401);
  assert.equal(api.token, null); assert.equal(expired, 1);
});
