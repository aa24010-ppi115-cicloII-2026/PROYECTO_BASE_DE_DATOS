import { chromium } from 'playwright';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';
import browserRegression from '../test/browser-regression.mjs';

const frontend = fileURLToPath(new URL('../', import.meta.url));
const project = resolve(frontend, '..');
if (process.argv.includes('--help')) {
  console.log('Prueba local con 61 productos ficticios: paginación, filtros, HTTP 409 y respuestas retrasadas.\nRequiere backend, Chrome y cuenta administradora. Los productos quedan inactivos al terminar.\nPara una contraseña actual utiliza scripts/verificar_frontend.py --usuario NOMBRE --pedir-password.');
  process.exit(0);
}
const env = {};
for (const line of (await readFile(resolve(project, '.env'), 'utf8')).split('\n')) {
  if (line && !line.startsWith('#') && line.includes('=')) { const index = line.indexOf('='); env[line.slice(0, index).trim()] = line.slice(index + 1).trim(); }
}
let credentials;
if (process.argv.includes('--credentials-stdin')) {
  try {
    let input = '';
    for await (const chunk of process.stdin) input += chunk;
    credentials = JSON.parse(input);
  } catch { throw new Error('No se pudieron leer las credenciales de la prueba desde la entrada privada.'); }
}
const username = credentials?.username || env.API_BOOTSTRAP_USER;
const password = credentials?.password || env.API_BOOTSTRAP_PASSWORD;
if (!username || !password) throw new Error('Faltan las credenciales de la cuenta administradora para la prueba.');
const baseURL = process.env.FERRETERIA_TEST_URL || 'http://127.0.0.1:4173';
const address = new URL(baseURL);
if (!['localhost', '127.0.0.1'].includes(address.hostname) || address.protocol !== 'http:' || address.pathname !== '/' || address.username || address.password) throw new Error('FERRETERIA_TEST_URL debe ser una dirección HTTP local sin ruta ni credenciales.');
const directory = resolve(project, 'backups', 'frontend-' + new Date().toISOString().replace(/[:.]/g, '-') + '-' + Math.random().toString(36).slice(2, 7));
await mkdir(directory, { recursive: true, mode: 0o700 });
let browser, server;
let report = { resultado: 'incompleto', comprobaciones: [], limpieza_pendiente: [] };
try {
  let available = false;
  try {
    const response = await fetch(baseURL, { signal: AbortSignal.timeout(2000) });
    if (!response.ok || !(await response.text()).includes('El Progreso')) throw new Error('El puerto configurado está ocupado por otro sitio.');
    available = true;
  } catch (error) { if (error.message.includes('ocupado')) throw error; }
  if (!available) {
    server = spawn(process.execPath, ['server.mjs'], { cwd: frontend,
      env: { ...process.env, FRONTEND_PORT: address.port || '80', API_BASE_URL: `http://127.0.0.1:${env.API_PORT || '3000'}` }, stdio: ['ignore', 'pipe', 'pipe'] });
    server.on('error', () => {});
    let ready = false;
    for (let attempt = 0; attempt < 40; attempt++) {
      try { if ((await fetch(baseURL, { signal: AbortSignal.timeout(1000) })).ok) { ready = true; break; } } catch {}
      await new Promise(resolve => setTimeout(resolve, 250));
    }
    if (!ready) throw new Error('No se pudo encender el frontend temporal de prueba.');
  }
  browser = await chromium.launch({ headless: true,
    ...(process.env.CHROMIUM_EXECUTABLE ? { executablePath: process.env.CHROMIUM_EXECUTABLE } : { channel: 'chrome' }) });
  const page = await browser.newPage();
  console.log('Pruebas reales del frontend; se crearán 61 productos ficticios y quedarán inactivos al finalizar.');
  report = await browserRegression(page, { username, password, baseURL, onProgress: message => console.log('OK: ' + message) });
} catch (error) {
  report.error = String(error.message || error).replaceAll(password, '[oculta]');
} finally {
  await browser?.close();
  server?.kill('SIGTERM');
  await writeFile(resolve(directory, 'resultado.json'), JSON.stringify(report, null, 2) + '\n', { mode: 0o600 });
  console.log('Resultado: ' + report.resultado + '\nInforme: ' + resolve(directory, 'resultado.json'));
}
process.exitCode = report.resultado === 'correcto' ? 0 : 1;
