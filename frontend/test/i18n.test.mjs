import test from 'node:test';
import assert from 'node:assert/strict';
import { translate, normalizeLanguage } from '../dist/assets/i18n.js';
import { translations } from '../dist/assets/translations.js';

test('idiomas admitidos y traducción reversible de los mensajes con variables', () => {
  assert.equal(normalizeLanguage('en'), 'en');
  for (const value of ['es', 'fr', '', null, undefined]) assert.equal(normalizeLanguage(value), 'es');
  for (const [source, expected] of [
    ['25 registros en esta página', '25 records on this page'],
    ['1 registro en esta página', '1 record on this page'],
    ['3 cuentas inactivas', '3 inactive accounts'],
    ['Cantidad (metro)', 'Quantity (meter)'],
    ['Movimiento de entrada registrado.', 'Stock receipt recorded.'],
    ['Escribe un número con un máximo de 2 decimales.', 'Enter a number with at most 2 decimal places.'],
    ['  Guardar producto ', '  Save product '],
    ['No se pudo confirmar el alta. Busca el código PR-01 antes de volver a guardarlo.', 'Creation could not be confirmed. Look up code PR-01 before saving it again.'],
  ]) {
    assert.equal(translate(source, 'en'), expected);
    assert.equal(translate(source, 'es'), source);
  }
});

test('mensajes críticos conservan instrucciones de reintento, revisión y permisos en inglés', () => {
  assert.match(translate('No hay existencias suficientes para esta salida.', 'en'), /not enough stock/);
  assert.match(translate('El producto cambió; vuelve a consultarlo antes de editar.', 'en'), /reload it before editing/);
  assert.match(translate('Tu usuario no tiene permiso para esta operación.', 'en'), /permission/);
  assert.match(translate('El movimiento quedó pendiente de confirmación. Reintenta con el mismo operacion_id y contenido; no generes otra operación. El inventario se reconciliará antes de aceptar nuevas operaciones.', 'en'), /same operacion_id.*do not create another/);
  assert.ok(Object.keys(translations).length > 300);
  for (const [source, rendered] of Object.entries(translations)) assert.ok(source && rendered && !rendered.includes('undefined'));
});
