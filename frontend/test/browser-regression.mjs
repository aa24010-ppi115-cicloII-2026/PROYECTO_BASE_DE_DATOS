/** Prueba contra la API real. Solo modifica productos ficticios de esta ejecución. */
export default async function browserRegression(page, options) {
  const base = options.baseURL || 'http://127.0.0.1:4173';
  const url = new URL(base);
  if (!['127.0.0.1', 'localhost'].includes(url.hostname) || url.protocol !== 'http:') throw new Error('La prueba requiere una aplicación HTTP local.');
  const batch = Date.now().toString(36).toUpperCase() + '-' + Math.random().toString(36).slice(2, 7).toUpperCase();
  const prefix = `PRUEBA PAGINACIÓN ${batch}`;
  const skuPrefix = `QP-${batch}-`;
  const report = { resultado: 'en curso', prefijo: prefix, productos: [], comprobaciones: [], paginas: [], inactivados: 0, limpieza_pendiente: [] };
  let token;
  let release;
  let routeInstalled = false;
  const record = message => { report.comprobaciones.push(message); options.onProgress?.(message); };
  const check = (condition, message) => { if (!condition) throw new Error(message); };
  const code = number => skuPrefix + String(number).padStart(3, '0');
  const api = async (path, method = 'GET', data, allowed = [200]) => {
    const response = await page.request.fetch(base + path, {
      method, headers: token ? { Authorization: `Bearer ${token}` } : {},
      ...(data === undefined ? {} : { data }),
    });
    if (!allowed.includes(response.status())) throw new Error(`${method} ${path}: HTTP ${response.status()}`);
    return response.status() === 204 ? null : response.json();
  };
  const editBody = product => ({ revision: product._rev, descripcion: product.descripcion,
    precio_centavos: product.precio_centavos, stock_minimo_milesimas: product.stock_minimo_milesimas, activo: product.activo });
  const search = async value => {
    await page.locator('#search').fill(value);
    await page.locator('#search-form button[type="submit"]').click();
  };
  const visibleCodes = async (first, count) => {
    await page.getByText(first, { exact: true }).waitFor();
    const codes = await page.locator('.product-cell small').allTextContents();
    check(codes.length === count && codes[0] === first, 'Página inesperada: ' + JSON.stringify(codes));
    return codes;
  };
  try {
    await page.goto(base);
    await page.setViewportSize({ width: 1440, height: 1000 });
    await page.getByLabel('Usuario', { exact: true }).fill(options.username);
    await page.getByLabel('Contraseña', { exact: true }).fill(options.password);
    const loginResponse = page.waitForResponse(r => r.url().endsWith('/api/auth/login') && r.request().method() === 'POST');
    await page.getByRole('button', { name: 'Iniciar sesión', exact: true }).click();
    const response = await loginResponse;
    check(response.status() === 200, `No se pudo iniciar sesión con la cuenta de prueba: HTTP ${response.status()}.`);
    const session = await response.json(); token = session.token;
    check(session.usuario.rol === 'administrador', 'Esta prueba requiere una cuenta administradora.');
    await page.getByRole('heading', { name: 'Cada producto, en su lugar.' }).waitFor();
    for (let index = 1; index <= 61; index++) {
      const candidate = { codigo: code(index), descripcion: `${prefix} material ${String(index).padStart(3, '0')}`,
        unidad: 'unidad', precio_centavos: 100 + index, stock_minimo_milesimas: 2000 };
      report.productos.push(candidate.codigo);
      await api('/api/productos', 'POST', candidate, [201]);
    }
    record('61 productos ficticios creados mediante la API real, con prefijo exclusivo.');
    await search(prefix);
    const all = [...await visibleCodes(code(1), 25)]; report.paginas.push(25);
    check(!await page.getByRole('button', { name: 'Anterior', exact: true }).isEnabled(), 'Anterior no está desactivado en la primera página.');
    await page.getByRole('button', { name: /^Siguiente/ }).click();
    all.push(...await visibleCodes(code(26), 25)); report.paginas.push(25);
    await page.getByRole('button', { name: /^Siguiente/ }).click();
    all.push(...await visibleCodes(code(51), 11)); report.paginas.push(11);
    check(new Set(all).size === 61 && all.every((value, index) => value === code(index + 1)), 'La paginación duplicó, omitió o desordenó productos.');
    if (await page.getByRole('button', { name: /^Siguiente/ }).isEnabled()) {
      await page.getByRole('button', { name: /^Siguiente/ }).click();
      await page.getByRole('heading', { name: 'No hay productos en esta página', exact: true }).waitFor();
      report.paginas.push(0);
      check(!await page.getByRole('button', { name: /^Siguiente/ }).isEnabled(), 'Se puede seguir avanzando después de la página vacía.');
      await page.getByRole('button', { name: 'Anterior', exact: true }).click();
      await visibleCodes(code(51), 11);
    }
    await page.getByRole('button', { name: 'Anterior', exact: true }).click(); await visibleCodes(code(26), 25);
    await page.getByRole('button', { name: 'Anterior', exact: true }).click(); await visibleCodes(code(1), 25);
    record('Páginas de 25, 25 y 11 productos recorridas sin duplicados ni omisiones; límite final y regreso comprobados.');
    await page.getByRole('button', { name: /^Siguiente/ }).click(); await visibleCodes(code(26), 25);
    await page.locator('#active-filter').selectOption('false');
    await page.getByRole('heading', { name: 'No hay productos en esta página', exact: true }).waitFor();
    check(!await page.getByRole('button', { name: 'Anterior', exact: true }).isEnabled(), 'El filtro conservó un cursor de la búsqueda anterior.');
    await page.locator('#active-filter').selectOption('true'); await visibleCodes(code(1), 25);
    await search(prefix + ' material 061'); await visibleCodes(code(61), 1);
    check(!await page.getByRole('button', { name: 'Anterior', exact: true }).isEnabled(), 'La búsqueda no reinició la paginación.');
    record('Búsqueda y filtro activo/inactivo reinician sus cursores; estado vacío comprobado.');

    await page.getByRole('row').filter({ hasText: code(61) }).getByRole('button', { name: 'Editar', exact: true }).click();
    await page.locator('#product-form').waitFor();
    const path = '/api/productos/' + encodeURIComponent(code(61));
    const original = await api(path);
    const remoteDescription = original.descripcion + ' actualizado en otra sesión';
    const remote = await api(path, 'PUT', { ...editBody(original), descripcion: remoteDescription, precio_centavos: 777 });
    await page.locator('#product-form [name="descripcion"]').fill(original.descripcion + ' borrador antiguo');
    await page.locator('#product-form [name="precio"]').fill('9.99');
    const staleResponse = page.waitForResponse(r => new URL(r.url()).pathname === path && r.request().method() === 'PUT');
    await page.getByRole('button', { name: 'Guardar producto', exact: true }).click();
    const rejected = await staleResponse;
    check(rejected.status() === 409 && (await rejected.json()).error.codigo === 'revision_desactualizada', 'La revisión antigua no fue rechazada.');
    await page.getByRole('button', { name: 'Recargar datos actuales', exact: true }).waitFor();
    check(await page.locator('#product-form [name="precio"]').inputValue() === '9.99', 'Se perdió el borrador sin pedir confirmación.');
    const unchanged = await api(path);
    check(unchanged._rev === remote._rev && unchanged.precio_centavos === 777 && unchanged.descripcion === remoteDescription,
      'El formulario antiguo sobrescribió la versión más reciente.');
    await page.getByRole('button', { name: 'Recargar datos actuales', exact: true }).click();
    await page.waitForFunction(() => document.querySelector('#product-form [name="precio"]')?.value === '7.77');
    check(await page.locator('#product-form [name="descripcion"]').inputValue() === remoteDescription, 'No se recargó la descripción guardada.');
    await page.locator('#product-form [name="precio"]').fill('8.88');
    await page.getByRole('button', { name: 'Guardar producto', exact: true }).click();
    await page.locator('#product-form').waitFor({ state: 'hidden' });
    check((await api(path)).precio_centavos === 888, 'No se pudo guardar con la revisión actual.');
    record('Conflicto real HTTP 409: versión reciente intacta, borrador conservado y recarga explícita seguida de edición correcta.');

    const oldSearch = prefix + ' material 001', newSearch = prefix + ' material 002';
    const gate = new Promise(resolve => { release = resolve; });
    await page.route('**/api/productos?*', async route => {
      if (new URL(route.request().url()).searchParams.get('buscar') === oldSearch) {
        await gate;
        const actual = await route.fetch(); await route.fulfill({ response: actual });
      } else await route.continue();
    });
    routeInstalled = true;
    const oldRequest = page.waitForRequest(r => new URL(r.url()).searchParams.get('buscar') === oldSearch);
    await search(oldSearch); await oldRequest;
    await search(newSearch); await visibleCodes(code(2), 1);
    const oldResponse = page.waitForResponse(r => new URL(r.url()).searchParams.get('buscar') === oldSearch);
    release(); await (await oldResponse).finished();
    await page.waitForLoadState('networkidle');
    await visibleCodes(code(2), 1);
    await page.unroute('**/api/productos?*'); routeInstalled = false;
    record('Una respuesta real retrasada de una búsqueda anterior no reemplaza los resultados de la búsqueda vigente.');
    report.resultado = 'correcto';
  } catch (error) {
    report.resultado = 'incompleto';
    report.error = String(error instanceof Error ? error.message : error).replaceAll(options.password || '##sin-password##', '[oculta]');
  } finally {
    release?.();
    if (routeInstalled) await page.unroute('**/api/productos?*').catch(() => {});
    if (token) {
      for (const sku of report.productos) {
        try {
          check(sku.startsWith(skuPrefix), 'Código ajeno a la prueba.');
          const current = await api('/api/productos/' + encodeURIComponent(sku), 'GET', undefined, [200, 404]);
          if (current.error === 'not_found' || current.error?.codigo === 'no_encontrado') continue;
          check(current.codigo === sku && current.descripcion.startsWith(prefix), 'El producto no conserva la marca de esta prueba.');
          await api('/api/productos/' + encodeURIComponent(sku), 'PUT', { ...editBody(current), activo: false });
          report.inactivados++;
        } catch {
          report.limpieza_pendiente.push(sku);
        }
      }
      await api('/api/auth/logout', 'POST', undefined, [204, 401]).catch(() => report.limpieza_pendiente.push('cierre de sesión'));
    }
    if (report.limpieza_pendiente.length) report.resultado = 'incompleto';
    await page.goto(base).catch(() => {});
  }
  return report;
}
