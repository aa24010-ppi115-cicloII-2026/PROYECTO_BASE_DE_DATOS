/** Prueba del navegador con API simulada: nunca escribe en CouchDB ni necesita contraseñas reales. */
export default async function checkLanguages(browser, baseURL = 'http://127.0.0.1:4173') {
  const context = await browser.newContext({ viewport: { width: 1366, height: 900 } });
  const page = await context.newPage();
  const checks = [];
  const product = { _id: 'producto:PR-01', _rev: '1-fixture', codigo: 'PR-01', descripcion: 'Producto', unidad: 'metro', precio_centavos: 125, stock_minimo_milesimas: 1000, activo: true };
  const quote = { _id: 'cotizacion:12345678-1234-4234-8234-123456789abc', creado_en: '2026-11-17T20:00:00Z', valida_hasta: '2026-11-24T20:00:00Z', total_centavos: 250, actor_id: 'usuario:administrador', lineas: [{ codigo: 'PR-01', descripcion: 'Producto', unidad: 'metro', cantidad_milesimas: 2000, precio_unitario_centavos: 125, subtotal_centavos: 250 }] };
  let saved = null;
  const assert = (condition, message) => { if (!condition) throw new Error(message); };
  const expectText = async (selector, text) => {
    await page.waitForFunction(({ selector, text }) => document.querySelector(selector)?.textContent?.includes(text), { selector, text });
  };
  async function language(value) {
    const control = page.locator('dialog[open] [data-language], .login-preferences [data-language], .topbar-actions [data-language]').last();
    await control.selectOption(value);
    await page.waitForFunction(value => document.documentElement.lang === value, value);
  }
  async function audit() {
    await language('es');
    const missing = await page.evaluate(async () => {
      const { translate } = await import('/assets/i18n.js');
      const walker = document.createTreeWalker(document.querySelector('#app'), NodeFilter.SHOW_TEXT);
      const missing = [];
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (node.parentElement?.closest('[translate="no"],script,style,textarea')) continue;
        const text = node.textContent.trim();
        if (/[a-záéíóúñ]/i.test(text) && !['EL PROGRESO', 'USD', 'Total USD', 'Subtotal', 'Total', 'i'].includes(text) && translate(text, 'en') === text) missing.push(text);
      }
      for (const element of document.querySelectorAll('#app [placeholder],#app [aria-label],#app [title]')) {
        if (element.closest('[translate="no"]')) continue;
        for (const key of ['placeholder', 'aria-label', 'title']) {
          const text = element.getAttribute(key);
          if (text && /[a-záéíóúñ]/i.test(text) && translate(text, 'en') === text) missing.push(key + ': ' + text);
        }
      }
      return [...new Set(missing)];
    });
    assert(!missing.length, 'Textos sin traducción: ' + missing.join(' | '));
    await language('en');
  }
  try {
    await context.route('**/health', route => route.fulfill({ json: { status: 'ok', couchdb: 'ok' } }));
    await context.route('**/api/**', async route => {
      const req = route.request(), url = new URL(req.url()), path = url.pathname;
      let data;
      if (path === '/api/auth/login' && req.postDataJSON().usuario === 'incorrecto') { await route.fulfill({ status: 401, json: { error: { codigo: 'no_autorizado', mensaje: 'Credenciales incorrectas o sesión no válida.' } } }); return; }
      if (path === '/api/auth/login') data = { token: 'fixture-session', usuario: { usuario: 'administrador', rol: 'administrador', activo: true } };
      else if (path === '/api/auth/logout') { await route.fulfill({ status: 204 }); return; }
      else if (path === '/api/usuarios') data = [{ usuario: 'administrador', rol: 'administrador', activo: true }];
      else if (path === '/api/productos' && req.method() === 'POST') { saved = req.postDataJSON(); data = product; }
      else if (path === '/api/productos') data = { productos: [product], bookmark: '' };
      else if (path.endsWith('/existencias')) data = { saldo_milesimas: 9000, entradas_milesimas: 10000, salidas_milesimas: 1000, cantidad_movimientos: 1, alerta_stock_minimo: false };
      else if (path.endsWith('/movimientos')) data = { movimientos: [{ _id: 'movimiento:1', clase: 'entrada', cantidad_milesimas: 9000, motivo: 'inventario_inicial', actor_id: 'usuario:administrador', creado_en: quote.creado_en }], bookmark: '' };
      else if (path.startsWith('/api/productos/')) data = product;
      else if (path === '/api/cotizaciones') data = { cotizaciones: [quote], bookmark: '' };
      else if (path.startsWith('/api/cotizaciones/')) data = quote;
      else { await route.fulfill({ status: 500, json: { error: { codigo: 'fixture', mensaje: 'Ruta sin simular: ' + path } } }); return; }
      await route.fulfill({ json: data });
    });
    await page.goto(baseURL);
    await page.locator('#login-form [name=usuario]').fill('administrador');
    await page.locator('#password').fill('contraseña ficticia de prueba');
    await language('en');
    await expectText('h2', "Let's start the day.");
    assert(await page.locator('#password').inputValue() === 'contraseña ficticia de prueba', 'Cambiar idioma borró la contraseña');
    assert(await page.locator('[data-action=password]').getAttribute('aria-label') === 'Show password', 'Falta aria-label en inglés');
    await page.locator('[data-action=theme]').click();
    await language('es');
    await expectText('[data-action=theme]', 'Oscuro');
    assert(await page.locator('#login-form [name=usuario]').inputValue() === 'administrador', 'Cambiar idioma borró el usuario');
    await language('en');
    await page.reload();
    await expectText('h2', "Let's start the day.");
    assert(await page.locator('html').getAttribute('data-theme') === 'dark', 'No persistió el tema');
    await page.setViewportSize({ width: 390, height: 844 });
    const card = await page.locator('.login-card').boundingBox();
    const footer = await page.locator('.login-footer').boundingBox();
    assert(card?.width >= 320 && footer?.y >= card.y + card.height, 'El pie comprime el formulario de acceso en móvil');
    await page.setViewportSize({ width: 1366, height: 900 });
    await audit(); checks.push('Acceso, atributos accesibles, formularios y persistencia de idioma/tema');
    await page.locator('#login-form [name=usuario]').fill('incorrecto');
    await page.locator('#password').fill('contraseña ficticia de prueba');
    await page.locator('#login-form [type=submit]').click();
    await expectText('#notice', 'Incorrect credentials or invalid session.');
    await language('es');
    await expectText('#notice', 'Credenciales incorrectas o sesión no válida.');
    await expectText('#login-form [type=submit]', 'Iniciar sesión');
    await language('en');
    await page.locator('#login-form [name=usuario]').fill('administrador');
    await page.locator('#login-form [type=submit]').click();
    await expectText('h1', 'Every product in its place');
    await expectText('#product-results', 'meter');
    assert(await page.locator('.product-cell strong').innerText() === 'Producto', 'Se tradujo una descripción de producto');
    assert(await page.locator('.user-row strong').innerText() === 'administrador', 'Se tradujo un nombre de usuario');
    await page.locator('[data-action=new-product]').click();
    await page.locator('#product-form [name=codigo]').fill('NEW-01');
    await page.locator('#product-form [name=descripcion]').fill('Descripción sin alterar');
    await page.locator('#product-form [name=precio]').fill('1.25');
    await page.locator('#product-form [name=unidad]').selectOption('galon');
    await language('es');
    await expectText('#dialog h2', 'Nuevo producto');
    await language('en');
    assert(await page.locator('#product-form [name=descripcion]').inputValue() === 'Descripción sin alterar', 'Se perdió el borrador');
    assert(await page.locator('#product-form [name=unidad]').inputValue() === 'galon', 'Cambió el valor API de unidad');
    await audit();
    await page.locator('#product-form [type=submit]').click();
    await page.waitForFunction(() => !document.querySelector('dialog[open]'));
    assert(saved?.unidad === 'galon' && saved?.descripcion === 'Descripción sin alterar' && saved?.precio_centavos === 125, 'El idioma alteró el JSON enviado');
    await audit(); checks.push('Catálogo, modal y borrador intactos; payload conserva unidad y centavos');
    await page.locator('[data-action=stock]').click();
    await expectText('h1', 'Inventory that counts');
    await expectText('#inventory-results', 'initial inventory'); // El motivo se prueba abajo por su etiqueta de dominio.
    await page.locator('[data-action=new-movement]').click();
    await page.locator('#movement-form [name=cantidad]').fill('2.5');
    await language('es');
    await language('en');
    assert(await page.locator('#movement-form [name=cantidad]').inputValue() === '2.5', 'Se perdió una cantidad al traducir');
    await expectText('#movement-form', 'Quantity (meter)');
    await audit();
    await page.locator('#dialog [data-action=close-dialog]').first().click();
    await audit(); checks.push('Inventario, motivos, fechas y formulario de movimiento');
    await page.locator('[data-page=cotizaciones]').click();
    await expectText('h1', 'Create clear quotes');
    await page.locator('[data-action=quote-detail]').click();
    await expectText('#dialog h2', 'Issued quote');
    await language('es');
    await expectText('#dialog h2', 'Cotización emitida');
    await language('en');
    await expectText('#dialog', 'Download PDF');
    await audit();
    assert(await page.locator('#dialog tbody tr td').first().innerText() === 'Producto\nPR-01', 'Se alteró el detalle guardado');
    await page.locator('#dialog [data-action=close-dialog]').first().click();
    await audit(); checks.push('Cotizaciones y detalle con datos originales en ambos idiomas');
    await page.locator('[data-page=usuarios]').click();
    await expectText('#users-results', 'Administrator');
    await page.locator('[data-action=new-user]').click();
    await language('es'); await language('en');
    await expectText('#user-form', 'New password');
    await audit();
    await page.locator('#dialog [data-action=close-dialog]').first().click();
    await page.locator('[data-page=cuenta]').click();
    await expectText('h1', 'My account');
    await page.locator('#account-password-form [name=nueva]').fill('frase de prueba conservada');
    await language('es'); await language('en');
    assert(await page.locator('#account-password-form [name=nueva]').inputValue() === 'frase de prueba conservada', 'Se perdió el cambio de contraseña en borrador');
    await audit(); checks.push('Usuarios, roles y cuenta personal; ningún cambio real de contraseña');
    await page.setViewportSize({ width: 390, height: 844 });
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'Desbordamiento horizontal en móvil');
    await audit(); checks.push('Controles visibles sin desbordamiento en móvil');
    return { resultado: 'correcto', tipo: 'API simulada; cero cambios en CouchDB', comprobaciones: checks };
  } finally { await context.close(); }
}
