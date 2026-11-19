import test from 'node:test';
import assert from 'node:assert/strict';
import { makeServer } from '../server.mjs';

test('el proxy admite la API de Compose y rechaza destinos arbitrarios, credenciales y rutas', () => {
  for (const target of ['http://api:3000', 'http://127.0.0.1:3010', 'http://localhost:3010']) assert.doesNotThrow(() => makeServer(target));
  for (const target of ['https://api:3000', 'http://example.com', 'http://api:3000/private', 'http://user:pass@api:3000', 'http://api:3000/?x=1', 'http://api:3000/#x']) assert.throws(() => makeServer(target));
});
