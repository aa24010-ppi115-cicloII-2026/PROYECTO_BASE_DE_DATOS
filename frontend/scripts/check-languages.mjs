import { chromium } from 'playwright';
import { mkdir, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import checkLanguages from '../test/browser-languages.mjs';

const baseURL = process.env.FERRETERIA_TEST_URL || 'http://127.0.0.1:4173';
const address = new URL(baseURL);
if (address.protocol !== 'http:' || !['localhost', '127.0.0.1'].includes(address.hostname) || address.username || address.password || address.pathname !== '/' || address.search || address.hash) throw new Error('FERRETERIA_TEST_URL debe ser una URL HTTP local sin ruta, parámetros ni credenciales.');
const directory = fileURLToPath(new URL('../../backups/idiomas-' + new Date().toISOString().replace(/[:.]/g, '-') + '/', import.meta.url));
await mkdir(directory, { recursive: true, mode: 0o700 });
let browser;
let report = { resultado: 'incompleto', tipo: 'API simulada; cero cambios en CouchDB' };
try {
  browser = await chromium.launch({ headless: true, ...(process.env.CHROMIUM_EXECUTABLE ? { executablePath: process.env.CHROMIUM_EXECUTABLE } : { channel: 'chrome' }) });
  report = await checkLanguages(browser, baseURL);
  for (const check of report.comprobaciones) console.log('OK: ' + check);
} catch (error) {
  report.error = String(error.message || error);
} finally {
  await browser?.close();
  await writeFile(directory + 'resultado.json', JSON.stringify(report, null, 2) + '\n', { mode: 0o600 });
  console.log('Resultado: ' + report.resultado + '\nInforme: ' + directory + 'resultado.json');
}
process.exitCode = report.resultado === 'correcto' ? 0 : 1;
