import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile, writeFile, mkdtemp, rm } from 'node:fs/promises';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { buildQuotePdf, quoteFilename } from '../dist/assets/quote-pdf.js';

// Los mismos paquetes UMD, fuentes y logo que utiliza el navegador, sin red.
async function loadUmd(filename) {
  const module = { exports: {} };
  const source = await readFile(new URL('../assets/vendor/' + filename, import.meta.url), 'utf8');
  new Function('module', 'exports', source)(module, module.exports);
  return module.exports;
}
const library = await loadUmd('pdf-lib-1.17.1.min.js');
const resources = {
  library, fontkit: await loadUmd('fontkit-1.1.1.min.js'),
  regular: new Uint8Array(await readFile(new URL('../assets/fonts/NotoSans-Regular.ttf', import.meta.url))),
  bold: new Uint8Array(await readFile(new URL('../assets/fonts/NotoSans-Bold.ttf', import.meta.url))),
  logo: new Uint8Array(await readFile(new URL('../assets/logo-el-progreso-v1.png', import.meta.url))),
};
const quote = {
  _id: 'cotizacion:12345678-1234-4234-8234-123456789abc',
  creado_en: '2026-11-17T20:00:00.000Z', valida_hasta: '2026-11-24T20:00:00.000Z',
  actor_id: 'usuario:prueba_pdf', total_centavos: 1850,
  lineas: [{ codigo: 'PRUEBA-001', descripcion: 'Pintura café para cañería y unión metálica', unidad: 'galon',
    cantidad_milesimas: 2000, precio_unitario_centavos: 925, subtotal_centavos: 1850 }],
};

async function inspect(bytes) {
  const directory = await mkdtemp(join(tmpdir(), 'ferreteria-pdf-'));
  const file = join(directory, 'cotizacion.pdf');
  try {
    await writeFile(file, bytes);
    // Poppler verifica el contenido que leería un visor, no solo cadenas internas.
    return (await promisify(execFile)('pdftotext', ['-layout', file, '-'], { encoding: 'utf8' })).stdout;
  } finally { await rm(directory, { recursive: true, force: true }); }
}

test('el PDF conserva importes, fechas y texto acentuado de la cotización guardada', async () => {
  const before = structuredClone(quote);
  const bytes = await buildQuotePdf(quote, resources);
  const doc = await library.PDFDocument.load(bytes, { updateMetadata: false });
  assert.equal(doc.getPageCount(), 1);
  assert.equal(doc.getCreationDate().toISOString(), quote.creado_en);
  assert.equal(doc.getModificationDate().toISOString(), quote.creado_en);
  assert.equal(doc.getPages()[0].getWidth(), 595.28);
  assert.equal(quoteFilename(quote), 'cotizacion-el-progreso-12345678-1234-4234-8234-123456789abc.pdf');
  const content = await inspect(bytes);
  for (const text of ['cañería', 'metálica', 'Pintura café', '$9.25', '$18.50', '2026', 'Página 1 de 1', 'No es una factura fiscal', 'prueba_pdf']) assert.ok(content.includes(text), 'Texto no encontrado: ' + text);
  assert.deepEqual(quote, before, 'El generador no debe modificar el documento persistido');
});

test('100 líneas con descripciones largas producen páginas completas y un único total', async () => {
  const large = structuredClone(quote);
  large.lineas = Array.from({ length: 100 }, (_, index) => ({ ...quote.lineas[0], codigo: `LARGA-${String(index + 1).padStart(3, '0')}`,
    descripcion: 'Descripción extensa de material para ferretería, tubería, instalaciones y acabados. '.repeat(2).slice(0, 160),
    cantidad_milesimas: 1250, precio_unitario_centavos: 125, subtotal_centavos: 156 }));
  large.total_centavos = 15600;
  const bytes = await buildQuotePdf(large, resources);
  const doc = await library.PDFDocument.load(bytes);
  assert.ok(doc.getPageCount() > 3);
  const content = await inspect(bytes);
  for (let index = 1; index <= 100; index++) assert.ok(content.includes(`LARGA-${String(index).padStart(3, '0')}`));
  assert.equal((content.match(/TOTAL USD/g) || []).length, 1);
  assert.ok(content.includes('$156.00'));
  assert.ok(content.includes(`Página ${doc.getPageCount()} de ${doc.getPageCount()}`));
});

test('se rechazan totales alterados, fechas inválidas e identificadores inseguros', async () => {
  await assert.rejects(buildQuotePdf({ ...quote, total_centavos: 1 }, resources), /total/);
  await assert.rejects(buildQuotePdf({ ...quote, valida_hasta: 'no-fecha' }, resources), /fechas/);
  assert.throws(() => quoteFilename({ ...quote, _id: '../../archivo' }), /identificador/);
});

test('un carácter no representable produce un error explícito en vez de perder texto', async () => {
  const altered = structuredClone(quote); altered.lineas[0].descripcion = 'Producto 🛠';
  await assert.rejects(buildQuotePdf(altered, resources), /carácter/);
});

test('PDF en inglés traduce etiquetas y unidades sin cambiar descripciones, importes ni fechas originales', async () => {
  const original = structuredClone(quote);
  original.lineas[0].descripcion = 'Producto'; // Coincide con una etiqueta: sigue siendo un dato.
  original.actor_id = 'usuario:Administrador';
  const before = structuredClone(original);
  const bytes = await buildQuotePdf(original, resources, 'en');
  const content = await inspect(bytes);
  for (const text of ['QUOTE', 'ISSUED', 'VALID UNTIL', 'PRODUCT', 'QUANTITY', 'TERMS', 'Page 1 of 1', 'gallon', '$18.50', 'Producto', 'Recorded by: Administrador']) assert.ok(content.includes(text), text);
  assert.ok(!content.includes('COTIZACIÓN'));
  const doc = await library.PDFDocument.load(bytes, { updateMetadata: false });
  assert.equal(doc.getCreationDate().toISOString(), quote.creado_en);
  assert.equal(doc.getModificationDate().toISOString(), quote.creado_en);
  assert.deepEqual(original, before);
});
