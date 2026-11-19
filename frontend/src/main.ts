import { installLanguages, languageControl } from './i18n.js';
import { Accounts } from './accounts.js';
import { downloadQuotePdf } from './quote-pdf.js';
import { currentTheme, toggleTheme } from './theme.js';
import { Api, ApiError } from './api.js';
import { escape as e, money, quantity, date, decimal, units, subtotal } from './domain.js';
import type { User, Session, Product, Stock, Movement, Quote } from './domain.js';

const root = document.querySelector<HTMLDivElement>('#app')!;
const api = new Api();
type Page = 'productos' | 'inventario' | 'cotizaciones' | 'usuarios' | 'cuenta';
type Pending = { owner: string; path: '/api/movimientos' | '/api/cotizaciones'; body: Record<string, unknown> };
let user: User | null = null;
let page: Page = 'productos';
let product: Product | null = null;
let stock: Stock | null = null;
let pending: Pending | null = null;
let catalog: Product[] = [];
let quoteList: Quote[] = [];
let displayedQuote: Quote | null = null;
let history: Movement[] = [];
let search = '';
let active = true;
let cursor = '';
let cursors: string[] = [];
let nextCursor = '';
let historyCursor = '';
let historyCursors: string[] = [];
let historyNext = '';
let generation = 0;
let cart: { product: Product; quantity: number }[] = [];
let noticeText = '';
let noticeError = false;
let online = false;

const accounts = new Accounts(api, { user: () => user, notice, endSession, dialog: openDialog });

const icons: Record<string, string> = {
  users: '<circle cx="8" cy="8" r="3"/><path d="M2 21v-3a6 6 0 0 1 12 0v3M16 5a3 3 0 0 1 0 6m1 4a5 5 0 0 1 5 5"/>',
  user: '<circle cx="12" cy="8" r="4"/><path d="M4 22v-2a8 8 0 0 1 16 0v2"/>',
  grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
  box: '<path d="m12 3 9 5v8l-9 5-9-5V8l9-5Z"/><path d="m3 8 9 5 9-5M12 13v8M7.5 5.5l9 5"/>',
  file: '<path d="M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9l-6-6Z"/><path d="M14 3v6h6M8 13h8M8 17h5"/>',
  arrow: '<path d="M5 12h14m-6-6 6 6-6 6"/>',
  search: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5"/>',
  moon: '<path d="M20.5 13.3A8.6 8.6 0 0 1 10.7 3.5 8.7 8.7 0 1 0 20.5 13.3Z"/>',
  logout: '<path d="M9 4H4v16h5M9 12h12m-5-5 5 5-5 5"/>',
};
const icon = (name: string) => `<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">${icons[name] || icons.box}</svg>`;
const brand = () => '<img class="brand-logo" src="/assets/logo-el-progreso-v1.png" width="48" height="48" alt="" aria-hidden="true"><span>EL PROGRESO<small>FERRETERÍA</small></span>';
const admin = () => user?.rol === 'administrador';
const writer = () => user?.rol !== 'lectura';
const getField = (form: HTMLFormElement, name: string) => String(new FormData(form).get(name) ?? '').trim();
const codePath = (code: string) => encodeURIComponent(code.trim().toUpperCase());

function notice(text: string, error = false) {
  noticeText = text; noticeError = error;
  const node = root.querySelector<HTMLDivElement>('#notice');
  if (node) { node.textContent = text; node.className = `notice ${error ? 'error' : 'success'}`; node.hidden = !text; }
}

function themeButton() {
  const dark = currentTheme() === 'dark';
  return `<button type="button" class="theme-toggle" data-action="theme" aria-label="Modo oscuro" aria-pressed="${dark}" title="${dark ? 'Activar modo claro' : 'Activar modo oscuro'}">${icon(dark ? 'moon' : 'sun')}<span class="theme-name">${dark ? 'Oscuro' : 'Claro'}</span></button>`;
}
function updateThemeButtons() {
  const dark = currentTheme() === 'dark';
  root.querySelectorAll<HTMLButtonElement>('[data-action="theme"]').forEach(button => {
    button.setAttribute('aria-pressed', String(dark));
    button.title = dark ? 'Activar modo claro' : 'Activar modo oscuro';
    button.innerHTML = `${icon(dark ? 'moon' : 'sun')}<span class="theme-name">${dark ? 'Oscuro' : 'Claro'}</span>`;
  });
}

function pendingMarkup() {
  return pending ? `<div class="pending" role="status"><div><strong>Hay una operación por confirmar</strong><p>Conservamos su identificador. Reinténtala aquí para evitar duplicados.</p></div><button data-action="retry" class="button">Confirmar operación</button></div>` : '';
}

function render() {
  generation++;
  if (!user) {
    root.innerHTML = `<main class="login-layout"><div class="login-preferences">${languageControl()}${themeButton()}</div><section class="login-story" aria-label="Ferretería El Progreso"><a class="brand" href="/">${brand()}</a><div class="story-body"><span class="eyebrow light">GESTIÓN PARA TU FERRETERÍA</span><h1>Grandes proyectos.<br><em>Empiezan aquí.</em></h1><p>Productos, inventario y cotizaciones.<br>Todo lo que necesitas, en un solo lugar.</p><figure class="hardware-scene"><img src="/assets/herramientas-recorte-v1.png" width="1536" height="1024" alt="Composición de herramientas de ferretería: taladro, martillo, llave y cinta métrica"><figcaption><span>PRECISIÓN EN CADA DETALLE</span><span>EL PROGRESO</span></figcaption></figure></div><div class="story-foot"><span>Hecho para quienes construyen.</span><span>CATÁLOGO / INVENTARIO / COTIZACIONES</span></div></section><section class="login-side"><div class="login-card"><span class="eyebrow">BIENVENIDO DE NUEVO</span><h2>Empecemos el día.</h2><p class="muted">Inicia sesión con tu cuenta de la ferretería.</p><div id="notice" role="alert" hidden></div><form id="login-form"><label>Usuario<input name="usuario" autocomplete="username" required maxlength="32" placeholder="Tu usuario" autofocus></label><div class="password-group"><label for="password">Contraseña</label><div class="password-field"><input id="password" name="password" type="password" autocomplete="current-password" required maxlength="128" placeholder="Tu contraseña"><button type="button" data-action="password" aria-label="Mostrar contraseña" aria-pressed="false">Ver</button></div></div><button class="button primary wide" type="submit">Iniciar sesión ${icon('arrow')}</button></form><div class="login-note"><span class="status-dot ${online ? '' : 'offline'}"></span>${online ? 'API local disponible' : 'Comprobando conexión con la API…'}</div></div><p class="login-footer">Ferretería El Progreso · Gestión de operaciones</p></section></main>`;
  } else {
    const nav = (id: Page, title: string, glyph: string) => `<button class="nav-link ${page === id ? 'selected' : ''}" data-page="${id}" ${page === id ? 'aria-current="page"' : ''}>${icon(glyph)}${title}${page === id ? '<span class="nav-dot"></span>' : ''}</button>`;
    root.innerHTML = `<a class="skip-link" href="#content">Ir al contenido</a><div class="app-layout"><aside class="sidebar"><a class="brand" href="/">${brand()}</a><span class="nav-label">ESPACIO DE TRABAJO</span><nav aria-label="Principal">${nav('productos', 'Productos', 'grid')}${nav('inventario', 'Inventario', 'box')}${nav('cotizaciones', 'Cotizaciones', 'file')}${admin() ? nav('usuarios', 'Usuarios', 'users') : ''}${nav('cuenta', 'Mi cuenta', 'user')}</nav><div class="sidebar-bottom"><div class="connection"><span class="status-dot ${online ? '' : 'offline'}"></span>Operación local</div><p>Un buen trabajo empieza<br>con todo en su lugar.</p><span class="sidebar-rule"></span><div class="user-row"><span class="avatar"><span translate="no">${e(user.usuario.slice(0, 2).toUpperCase())}</span></span><div><strong><span translate="no">${e(user.usuario)}</span></strong><small>${e(user.rol)}</small></div><button class="icon-button" data-action="logout" aria-label="Cerrar sesión" title="Cerrar sesión">${icon('logout')}</button></div></div></aside><div class="workspace"><header class="topbar"><span>FERRETERÍA EL PROGRESO <span class="slash">/</span> <strong>Operaciones</strong></span><div class="topbar-actions">${languageControl()}${themeButton()}<span class="top-tag">${e(user.rol)}</span><button class="icon-button mobile-logout" data-action="logout" aria-label="Cerrar sesión">${icon('logout')}</button></div></header><main id="content" tabindex="-1"><div id="notice" role="alert" hidden></div><div id="pending-area">${pendingMarkup()}</div><div id="page-content"></div><footer class="workspace-footer"><span>El Progreso · Tu trabajo, en orden.</span><span>Precios en USD</span></footer></main></div></div><dialog id="dialog"></dialog>`;
    if (page === 'productos') renderProducts();
    if (page === 'inventario') renderInventory();
    if (page === 'cotizaciones') renderQuotes();
    if (page === 'usuarios') accounts.renderUsers();
    if (page === 'cuenta') accounts.renderAccount();
  }
  if (noticeText) notice(noticeText, noticeError);
}

function heading(kicker: string, title: string, subtitle: string, action = '') {
  return `<div class="page-heading"><div><span class="eyebrow">${kicker}</span><h1>${title}<span class="title-dot">.</span></h1><p class="muted">${subtitle}</p></div>${action}</div>`;
}
function pagination(count: number, previous: boolean, next: boolean, kind = '') {
  return `<div class="pagination"><span>${count} ${count === 1 ? 'registro en esta página' : 'registros en esta página'}</span><div><button class="button small" data-action="${kind}prev" ${previous ? '' : 'disabled'}>Anterior</button><button class="button small" data-action="${kind}next" ${next ? '' : 'disabled'}>Siguiente ${icon('arrow')}</button></div></div>`;
}
function loading() { return '<div class="empty" role="status"><span class="loader"></span>Consultando información…</div>'; }
function empty(title: string, detail: string) { return `<div class="empty">${icon('box')}<h3>${title}</h3><p>${detail}</p></div>`; }

function renderProducts() {
  root.querySelector('#page-content')!.innerHTML = heading('CATÁLOGO DE LA FERRETERÍA', 'Cada producto, en su lugar', 'Consulta el catálogo y encuentra lo que necesitas para trabajar.', admin() ? `<button class="button primary" data-action="new-product">${icon('plus')} Nuevo producto</button>` : '') + `<section class="panel"><div class="panel-toolbar"><form id="search-form" class="search-form"><label class="sr-only" for="search">Buscar por inicio de descripción</label><div class="search-box">${icon('search')}<input id="search" name="search" value="${e(search)}" placeholder="Buscar por inicio de descripción…" maxlength="160"></div><button class="button" type="submit">Buscar</button></form><label class="filter-label">Mostrar<select id="active-filter"><option value="true" ${active ? 'selected' : ''}>Activos</option><option value="false" ${active ? '' : 'selected'}>Inactivos</option></select></label></div><div class="section-label"><span>PRODUCTOS ${active ? 'ACTIVOS' : 'INACTIVOS'}</span><span>25 por página</span></div><div id="product-results">${loading()}</div></section><div class="info-strip"><span class="info-icon">i</span><div><strong>El catálogo es el punto de partida.</strong><p>Consulta un producto para ver sus existencias y registrar sus movimientos.</p></div></div>`;
  void loadProducts();
}
async function loadProducts() {
  const version = generation;
  const params = new URLSearchParams({ buscar: search, activo: String(active), limite: '25' });
  if (cursor) params.set('bookmark', cursor);
  try {
    const data = await api.request<{ productos: Product[]; bookmark: string }>('/api/productos?' + params);
    if (version !== generation) return;
    catalog = data.productos; nextCursor = data.bookmark;
    root.querySelector('#product-results')!.innerHTML = (catalog.length ? `<div class="table-scroll"><table><thead><tr><th>Producto</th><th>Unidad</th><th>Precio</th><th>Mínimo</th><th>Estado</th><th><span class="sr-only">Acciones</span></th></tr></thead><tbody>${catalog.map(p => `<tr><td><div class="product-cell"><span class="product-symbol">${icon('box')}</span><div><strong><span translate="no">${e(p.descripcion)}</span></strong><small><span translate="no">${e(p.codigo)}</span></small></div></div></td><td>${e(p.unidad)}</td><td class="price">${money(p.precio_centavos)}</td><td>${quantity(p.stock_minimo_milesimas)}</td><td><span class="badge ${p.activo ? 'green' : ''}">${p.activo ? 'Activo' : 'Inactivo'}</span></td><td><div class="row-actions"><button class="text-button" data-action="stock" data-code="${e(p.codigo)}">Inventario ${icon('arrow')}</button>${admin() ? `<button class="text-button secondary-text" data-action="edit-product" data-code="${e(p.codigo)}">Editar</button>` : ''}</div></td></tr>`).join('')}</tbody></table></div>` : empty('No hay productos en esta página', search ? 'Prueba otro inicio de descripción o vuelve a la página anterior.' : 'Los productos registrados aparecerán aquí.')) + pagination(catalog.length, cursors.length > 0, catalog.length > 0 && !!nextCursor && nextCursor !== cursor);
  } catch (error) {
    if (version !== generation) return;
    root.querySelector('#product-results')!.innerHTML = empty('No pudimos cargar el catálogo', 'Comprueba la conexión y vuelve a buscar.');
    failure(error);
  }
}

function renderInventory() {
  root.querySelector('#page-content')!.innerHTML = heading('CONTROL DE EXISTENCIAS', 'Un inventario que cuenta', 'Consulta saldos y conserva el historial de cada entrada y salida.') + `<section class="panel lookup-panel"><form id="lookup-form" class="lookup-form"><label for="lookup-code">Código del producto</label><div><input id="lookup-code" name="codigo" placeholder="Ej. TOR-001" maxlength="32" required value="${e(product?.codigo || '')}"><button class="button primary" type="submit">Consultar ${icon('arrow')}</button></div></form></section><div id="inventory-results">${product ? loading() : empty('Selecciona un producto', 'Escribe su código o ábrelo desde el catálogo para consultar su inventario.')}</div>`;
  if (product) void loadInventory(product.codigo);
}
async function loadInventory(code: string) {
  const version = generation;
  const path = '/api/productos/' + codePath(code);
  try {
    const params = new URLSearchParams({ limite: '25' });
    if (historyCursor) params.set('bookmark', historyCursor);
    const [item, balance, movements] = await Promise.all([
      api.request<Product>(path), api.request<Stock>(path + '/existencias'),
      api.request<{ movimientos: Movement[]; bookmark: string }>(path + '/movimientos?' + params),
    ]);
    if (version !== generation) return;
    product = item; stock = balance; history = movements.movimientos; historyNext = movements.bookmark;
    root.querySelector('#inventory-results')!.innerHTML = `<div class="inventory-title"><div><span class="eyebrow"><span translate="no">${e(item.codigo)}</span> · <span>${e(item.unidad)}</span></span><h2><span translate="no">${e(item.descripcion)}</span></h2></div><span class="badge ${item.activo ? 'green' : ''}">${item.activo ? 'Producto activo' : 'Producto inactivo'}</span></div><div class="stats-grid"><article class="stat emphasis"><span>Existencias actuales</span><strong>${quantity(balance.saldo_milesimas)} <small><span>${e(item.unidad)}</span></small></strong><span class="stock-note">${balance.alerta_stock_minimo ? 'En el mínimo o por debajo' : 'Por encima del mínimo'}</span></article><article class="stat"><span>Total de entradas</span><strong>${quantity(balance.entradas_milesimas)}</strong><span>Movimientos acumulados</span></article><article class="stat"><span>Total de salidas</span><strong>${quantity(balance.salidas_milesimas)}</strong><span>Mínimo: ${quantity(item.stock_minimo_milesimas)}</span></article></div><section class="panel"><div class="panel-title"><div><h3>Historial de movimientos</h3><p>${balance.cantidad_movimientos} movimientos en total</p></div>${writer() ? `<button class="button primary" data-action="new-movement" ${pending ? 'disabled' : ''}>${icon('plus')} Registrar movimiento</button>` : ''}</div>${history.length ? `<div class="table-scroll"><table><thead><tr><th>Fecha</th><th>Movimiento</th><th>Cantidad</th><th>Motivo</th><th>Responsable</th></tr></thead><tbody>${history.map(m => `<tr><td><time translate="no" datetime="${e(m.creado_en)}">${e(date(m.creado_en))}</time></td><td><span class="badge ${m.clase === 'entrada' ? 'green' : ''}">${e(m.clase)}</span></td><td class="price">${m.clase === 'entrada' ? '+' : '−'}${quantity(m.cantidad_milesimas)}</td><td>${e(m.motivo.replaceAll('_', ' '))}</td><td><span translate="no">${e(m.actor_id.replace('usuario:', ''))}</span></td></tr>`).join('')}</tbody></table></div>` : empty('Todavía no hay movimientos', 'El inventario inicial se registra como una entrada.')} ${pagination(history.length, historyCursors.length > 0, history.length > 0 && !!historyNext && historyNext !== historyCursor, 'history-')}</section>`;
  } catch (error) {
    if (version !== generation) return;
    root.querySelector('#inventory-results')!.innerHTML = empty('No pudimos consultar el inventario', 'Verifica el código y vuelve a consultar.');
    failure(error);
  }
}

function renderQuotes() {
  root.querySelector('#page-content')!.innerHTML = heading('PROPUESTAS PARA TUS CLIENTES', 'Cotiza con claridad', 'Los precios y la vigencia quedan conservados en cada cotización.') + (writer() ? `<section class="panel quote-builder"><div class="panel-title"><div><h3>Nueva cotización</h3><p>Cotizar no reserva ni descuenta existencias.</p></div><span class="badge">USD</span></div><form id="quote-line-form" class="quote-line-form"><label>Código del producto<input name="codigo" placeholder="Ej. TOR-001" maxlength="32" required></label><label>Cantidad<input name="cantidad" placeholder="Ej. 2" inputmode="decimal" required></label><button class="button" type="submit">${icon('plus')} Agregar</button></form><div id="cart"></div></section>` : '') + `<section class="panel quotes-panel"><div class="panel-title"><div><h3>Cotizaciones emitidas</h3><p>Consulta el detalle y los precios originales.</p></div><button class="button small" data-action="refresh-quotes">Actualizar</button></div><div id="quote-results">${loading()}</div></section>`;
  renderCart(); void loadQuotes();
}
function renderCart() {
  const node = root.querySelector('#cart'); if (!node) return;
  node.innerHTML = cart.length ? `<div class="table-scroll"><table><thead><tr><th>Producto</th><th>Cantidad</th><th>Precio</th><th>Estimado</th><th><span class="sr-only">Quitar</span></th></tr></thead><tbody>${cart.map((line, index) => `<tr><td><strong><span translate="no">${e(line.product.descripcion)}</span></strong><small class="block muted"><span translate="no">${e(line.product.codigo)}</span></small></td><td>${quantity(line.quantity)} <span>${e(line.product.unidad)}</span></td><td>${money(line.product.precio_centavos)}</td><td class="price">${money(subtotal(line.quantity, line.product.precio_centavos))}</td><td><button class="text-button" data-action="remove-line" data-index="${index}">Quitar</button></td></tr>`).join('')}</tbody></table></div><form id="quote-form" class="quote-bottom"><label>Vigencia en días<input name="vigencia" type="number" min="1" max="30" value="7" required></label><div><span class="muted">Estimado: <strong>${money(cart.reduce((sum, l) => sum + subtotal(l.quantity, l.product.precio_centavos), 0))}</strong></span><small>La API confirma el precio al emitir.</small></div><button class="button primary" type="submit" ${pending ? 'disabled' : ''}>Emitir cotización ${icon('arrow')}</button></form>` : '<p class="cart-empty">Agrega un producto para preparar tu cotización.</p>';
}
async function loadQuotes() {
  const version = generation;
  const params = new URLSearchParams({ limite: '25' }); if (cursor) params.set('bookmark', cursor);
  try {
    const data = await api.request<{ cotizaciones: Quote[]; bookmark: string }>('/api/cotizaciones?' + params);
    if (version !== generation) return;
    quoteList = data.cotizaciones; nextCursor = data.bookmark;
    root.querySelector('#quote-results')!.innerHTML = (quoteList.length ? `<div class="table-scroll"><table><thead><tr><th>Cotización</th><th>Emisión</th><th>Válida hasta</th><th>Total</th><th><span class="sr-only">Acciones</span></th></tr></thead><tbody>${quoteList.map((q, index) => `<tr><td><strong><span translate="no">${e(q._id.slice(-8).toUpperCase())}</span></strong><small class="block muted">${q.lineas.length} ${q.lineas.length === 1 ? 'producto' : 'productos'}</small></td><td><time translate="no" datetime="${e(q.creado_en)}">${e(date(q.creado_en))}</time></td><td><time translate="no" datetime="${e(q.valida_hasta)}">${e(date(q.valida_hasta))}</time></td><td class="price">${money(q.total_centavos)}</td><td><button class="text-button" data-action="quote-detail" data-index="${index}">Ver detalle ${icon('arrow')}</button></td></tr>`).join('')}</tbody></table></div>` : empty('No hay cotizaciones en esta página', 'Las cotizaciones emitidas se conservarán aquí.')) + pagination(quoteList.length, cursors.length > 0, quoteList.length > 0 && !!nextCursor && nextCursor !== cursor);
  } catch (error) {
    if (version !== generation) return;
    root.querySelector('#quote-results')!.innerHTML = empty('No pudimos cargar las cotizaciones', 'Comprueba la conexión y pulsa Actualizar.'); failure(error);
  }
}

function openDialog(title: string, content: string) {
  const dialog = root.querySelector<HTMLDialogElement>('#dialog')!;
  dialog.innerHTML = `<div class="dialog-heading"><h2>${title}</h2>${languageControl()}<button class="icon-button" data-action="close-dialog" aria-label="Cerrar">×</button></div>${content}`;
  dialog.showModal();
}
function productDialog(edit: boolean) {
  const p = edit ? product : null;
  openDialog(edit ? 'Editar producto' : 'Nuevo producto', `<form id="product-form" class="dialog-form" data-edit="${edit}"><label>Código<input name="codigo" required maxlength="32" pattern="[A-Za-z0-9]([A-Za-z0-9]|-){0,31}" value="${e(p?.codigo || '')}" ${edit ? 'readonly' : ''}></label><label>Descripción<input name="descripcion" required maxlength="160" value="${e(p?.descripcion || '')}"></label><div class="form-grid"><label>Unidad<select name="unidad" ${edit ? 'disabled' : ''}>${['unidad', 'bolsa', 'metro', 'libra', 'galon'].map(u => `<option value="${u}" ${p?.unidad === u ? 'selected' : ''}>${u}</option>`).join('')}</select></label><label>Precio (USD)<input name="precio" inputmode="decimal" required value="${p ? (p.precio_centavos / 100).toFixed(2) : ''}" placeholder="0.00"></label></div><label>Mínimo de existencias<input name="minimo" inputmode="decimal" required value="${p ? p.stock_minimo_milesimas / 1000 : 0}"></label>${edit ? `<label class="checkbox-label"><input name="activo" type="checkbox" ${p?.activo ? 'checked' : ''}> Producto activo</label>` : '<p class="muted">El inventario inicial se registra después, como una entrada.</p>'}<div class="product-conflict" role="status" hidden><p>Hay una versión más reciente. Tu borrador se conserva; si recargas, se reemplazará por los datos guardados.</p><button type="button" class="button small" data-action="reload-product">Recargar datos actuales</button></div><div class="dialog-actions"><button type="button" class="button" data-action="close-dialog">Cancelar</button><button class="button primary" type="submit">Guardar producto</button></div><p class="form-error" role="alert" hidden></p></form>`);
}
function movementDialog() {
  if (!product || !stock) throw new Error('Consulta primero un producto.');
  if (pending) throw new Error('Confirma primero la operación pendiente.');
  const reasons = admin() ? [['inventario_inicial', 'Entrada · Inventario inicial'], ['reposicion', 'Entrada · Reposición'], ['venta', 'Salida · Venta'], ['devolucion', 'Entrada · Devolución'], ['correccion_entrada', 'Entrada · Corrección'], ['correccion_salida', 'Salida · Corrección']] : [['venta', 'Salida · Venta']];
  openDialog('Registrar movimiento', `<p class="muted"><span translate="no">${e(product.descripcion)} · ${e(product.codigo)}</span></p><form id="movement-form" class="dialog-form"><label>Operación<select name="motivo">${reasons.filter(([r]) => r !== 'inventario_inicial' || stock!.cantidad_movimientos === 0).map(([value, label]) => `<option value="${value}">${label}</option>`).join('')}</select></label><label>Cantidad (${e(product.unidad)})<input name="cantidad" inputmode="decimal" required placeholder="Ej. 5"></label><label>Observación<textarea name="observacion" maxlength="500" rows="3" placeholder="Explica el motivo del movimiento"></textarea></label><p class="muted">El movimiento se conserva en el historial. Las correcciones requieren una observación.</p><div class="dialog-actions"><button type="button" class="button" data-action="close-dialog">Cancelar</button><button class="button primary" type="submit">Registrar movimiento</button></div><p class="form-error" role="alert" hidden></p></form>`);
}
function showQuote(q: Quote) {
  displayedQuote = q;
  openDialog('Cotización emitida', `<span class="eyebrow"><span translate="no">${e(q._id.slice(-8).toUpperCase())}</span></span><div class="quote-dates"><p><span>Emitida</span><time translate="no" datetime="${e(q.creado_en)}">${e(date(q.creado_en))}</time></p><p><span>Válida hasta</span><time translate="no" datetime="${e(q.valida_hasta)}">${e(date(q.valida_hasta))}</time></p></div><div class="table-scroll"><table><thead><tr><th>Producto</th><th>Cantidad</th><th>Precio</th><th>Subtotal</th></tr></thead><tbody>${q.lineas.map(l => `<tr><td><span translate="no">${e(l.descripcion)}</span><small class="block muted"><span translate="no">${e(l.codigo)}</span></small></td><td>${quantity(l.cantidad_milesimas)} <span>${e(l.unidad)}</span></td><td>${money(l.precio_unitario_centavos)}</td><td>${money(l.subtotal_centavos)}</td></tr>`).join('')}</tbody></table></div><div class="quote-total"><span>Total USD</span><strong>${money(q.total_centavos)}</strong></div><p class="muted">Precios originales conservados. Esta cotización no es una factura ni reserva inventario.</p><div class="dialog-actions"><button class="button" data-action="close-dialog">Cerrar detalle</button><button class="button primary" data-action="download-quote">Descargar PDF</button></div><p class="pdf-error form-error" role="alert" hidden></p>`);
}

function failure(error: unknown, form?: HTMLFormElement) {
  const message = error instanceof Error ? error.message : 'No se pudo completar la operación.';
  const inline = form?.querySelector<HTMLElement>('.form-error');
  if (inline) { inline.textContent = message; inline.hidden = false; }
  notice(message, true);
}
async function busy(button: HTMLButtonElement | null, action: () => Promise<void>, form?: HTMLFormElement) {
  if (button?.disabled) return;
  const text = button?.innerHTML;
  if (button) { button.disabled = true; button.setAttribute('aria-busy', 'true'); button.textContent = 'Un momento…'; }
  try { await action(); } catch (error) { failure(error, form); }
  finally { if (button?.isConnected) { button.disabled = false; button.removeAttribute('aria-busy'); button.innerHTML = text || ''; } }
}
function pendingKey() { return 'ferreteria.operacion.' + user!.usuario; }
function refreshPending() {
  const area = root.querySelector('#pending-area'); if (area) area.innerHTML = pendingMarkup();
}
async function sendOperation<T>(operation: Pending): Promise<T> {
  // Persistir el mismo ID y contenido ANTES de enviar: un timeout no autoriza otro ID.
  sessionStorage.setItem(pendingKey(), JSON.stringify(operation));
  pending = operation; refreshPending();
  try {
    const result = await api.request<T>(operation.path, 'POST', operation.body);
    sessionStorage.removeItem('ferreteria.operacion.' + operation.owner); pending = null; refreshPending();
    return result;
  } catch (error) {
    if (error instanceof ApiError && error.status >= 400 && error.status < 500) {
      sessionStorage.removeItem('ferreteria.operacion.' + operation.owner); pending = null; refreshPending();
    }
    throw error;
  }
}

function endSession(message: string, error = false) {
  api.token = null;
  user = null; product = null; stock = null; cart = []; pending = null;
  catalog = []; quoteList = []; history = []; displayedQuote = null;
  accounts.reset();
  noticeText = message; noticeError = error; render();
}
api.onExpired = () => endSession('Tu sesión terminó. Inicia sesión para continuar.', true);

root.addEventListener('submit', event => {
  event.preventDefault();
  const form = event.target as HTMLFormElement;
  const button = form.querySelector<HTMLButtonElement>('[type="submit"]');
  void busy(button, async () => {
    if (form.id === 'login-form') {
      const session = await api.request<Session>('/api/auth/login', 'POST', { usuario: getField(form, 'usuario'), password: String(new FormData(form).get('password') || '') });
      api.token = session.token; user = session.usuario; cart = []; product = null; stock = null;
      let raw: string | null;
      try { raw = sessionStorage.getItem(pendingKey()); }
      catch { throw new Error('Habilita el almacenamiento de esta pestaña para conservar identificadores de operaciones.'); }
      pending = raw ? JSON.parse(raw) as Pending : null;
      if (pending && (pending.owner !== user.usuario || !['/api/movimientos', '/api/cotizaciones'].includes(pending.path) || typeof pending.body?.operacion_id !== 'string')) throw new Error('Revisa el registro de la operación pendiente antes de continuar.');
      form.reset(); page = 'productos'; cursor = ''; cursors = []; search = ''; active = true; noticeText = ''; render();
    } else if (form.id === 'account-password-form' || form.id === 'user-form') {
      await accounts.submit(form);
    } else if (form.id === 'search-form') {
      search = getField(form, 'search'); cursor = ''; cursors = []; render();
    } else if (form.id === 'lookup-form') {
      historyCursor = ''; historyCursors = []; generation++; await loadInventory(getField(form, 'codigo'));
    } else if (form.id === 'product-form') {
      const edit = form.dataset.edit === 'true';
      const unit = edit ? product!.unidad : getField(form, 'unidad') as Product['unidad'];
      const body = { descripcion: getField(form, 'descripcion'), precio_centavos: decimal(getField(form, 'precio'), 2, 100_000_000), stock_minimo_milesimas: units(getField(form, 'minimo'), unit, false) };
      if (edit) {
        try {
          await api.request('/api/productos/' + codePath(product!.codigo), 'PUT', { ...body, revision: product!._rev, activo: !!new FormData(form).get('activo') });
        } catch (error) {
          if (error instanceof ApiError && error.status === 409 && error.code === 'revision_desactualizada') {
            const conflict = form.querySelector<HTMLElement>('.product-conflict');
            if (conflict) conflict.hidden = false;
          }
          throw error;
        }
      } else {
        const code = getField(form, 'codigo');
        try { await api.request('/api/productos', 'POST', { ...body, codigo: code, unidad: unit }); }
        catch (error) {
          if (error instanceof ApiError && (error.status === 0 || error.status >= 500)) throw new Error(`No se pudo confirmar el alta. Busca el código ${code.toUpperCase()} antes de volver a guardarlo.`);
          throw error;
        }
      }
      root.querySelector<HTMLDialogElement>('#dialog')?.close(); noticeText = 'Producto guardado correctamente.'; noticeError = false; render();
    } else if (form.id === 'movement-form') {
      if (!product || pending) throw new Error('Confirma cualquier operación pendiente antes de registrar otra.');
      const reason = getField(form, 'motivo');
      const observation = getField(form, 'observacion');
      if (reason.startsWith('correccion') && !observation) throw new Error('Escribe una observación para justificar la corrección.');
      const result = await sendOperation<Movement>({ owner: user!.usuario, path: '/api/movimientos', body: {
        operacion_id: crypto.randomUUID(), codigo_producto: product.codigo,
        clase: reason === 'venta' || reason === 'correccion_salida' ? 'salida' : 'entrada',
        motivo: reason.startsWith('correccion') ? 'correccion' : reason,
        cantidad_milesimas: units(getField(form, 'cantidad'), product.unidad), unidad: product.unidad, observacion: observation,
      } });
      root.querySelector<HTMLDialogElement>('#dialog')?.close(); notice(`Movimiento de ${result.clase} registrado.`); historyCursor = ''; historyCursors = []; render();
    } else if (form.id === 'quote-line-form') {
      if (pending) throw new Error('Confirma primero la operación pendiente.');
      if (cart.length >= 100) throw new Error('Se admiten hasta 100 productos.');
      const item = await api.request<Product>('/api/productos/' + codePath(getField(form, 'codigo')));
      if (!item.activo) throw new Error('El producto está inactivo.');
      if (cart.some(l => l.product.codigo === item.codigo)) throw new Error('Ese producto ya está agregado. Quítalo para cambiar su cantidad.');
      const amount = units(getField(form, 'cantidad'), item.unidad);
      const estimated = cart.reduce((sum, line) => sum + subtotal(line.quantity, line.product.precio_centavos), 0) + subtotal(amount, item.precio_centavos);
      if (estimated > 1_000_000_000_000) throw new Error('La cotización supera el total máximo permitido de $10,000,000,000.00.');
      cart.push({ product: item, quantity: amount }); form.reset(); renderCart();
    } else if (form.id === 'quote-form') {
      if (pending || !cart.length) throw new Error('Confirma la operación pendiente o agrega productos.');
      const days = Number(getField(form, 'vigencia'));
      if (!Number.isInteger(days) || days < 1 || days > 30) throw new Error('La vigencia debe ser de 1 a 30 días.');
      const result = await sendOperation<Quote>({ owner: user!.usuario, path: '/api/cotizaciones', body: { operacion_id: crypto.randomUUID(), vigencia_dias: days, lineas: cart.map(l => ({ codigo_producto: l.product.codigo, cantidad_milesimas: l.quantity })) } });
      cart = []; notice('Cotización emitida correctamente.'); renderCart(); await loadQuotes(); showQuote(result);
    }
  }, form);
});

root.addEventListener('change', event => {
  const target = event.target as HTMLSelectElement;
  if (target.id === 'users-filter') { accounts.filter(target.value); return; }
  if (target.id === 'active-filter') { active = target.value === 'true'; cursor = ''; cursors = []; render(); }
});
root.addEventListener('click', event => {
  const target = (event.target as Element).closest<HTMLButtonElement>('button'); if (!target) return;
  if (target.dataset.page) {
    page = target.dataset.page as Page; cursor = ''; cursors = []; historyCursor = ''; historyCursors = []; noticeText = ''; render();
    root.querySelector<HTMLElement>('#content')?.focus(); return;
  }
  const action = target.dataset.action;
  if (!action) return;
  if (action === 'theme') { toggleTheme(); updateThemeButtons(); return; }
  if (action === 'password') {
    const input = root.querySelector<HTMLInputElement>('#password')!;
    const visible = input.type === 'password'; input.type = visible ? 'text' : 'password'; target.textContent = visible ? 'Ocultar' : 'Ver'; target.setAttribute('aria-pressed', String(visible)); target.setAttribute('aria-label', visible ? 'Ocultar contraseña' : 'Mostrar contraseña'); return;
  }
  if (action === 'close-dialog') { root.querySelector<HTMLDialogElement>('#dialog')?.close(); return; }
  void busy(target, async () => {
    if (action === 'logout') {
      try { await api.request('/api/auth/logout', 'POST'); }
      catch (error) { if (!(error instanceof ApiError && error.status === 401)) throw new Error('No se confirmó el cierre de sesión. Revisa la conexión e inténtalo de nuevo.'); }
      endSession('');
    } else if (action === 'new-user') { accounts.userDialog(); }
    else if (action === 'edit-user') { accounts.userDialog(target.dataset.user); }
    else if (action === 'refresh-users') { await accounts.loadUsers(); }
    else if (action === 'download-quote') {
      if (!displayedQuote) throw new Error('Abre primero una cotización guardada.');
      const errorNode = root.querySelector<HTMLElement>('.pdf-error');
      if (errorNode) errorNode.hidden = true;
      try {
        const id = displayedQuote._id.replace(/^cotizacion:/, '');
        const saved = await api.request<Quote>('/api/cotizaciones/' + encodeURIComponent(id));
        await downloadQuotePdf(saved);
        notice('PDF generado con los datos originales de la cotización.');
      } catch (error) {
        if (errorNode) { errorNode.textContent = error instanceof Error ? error.message : 'No se pudo generar el PDF.'; errorNode.hidden = false; }
        throw error;
      }
    } else if (action === 'reload-product') {
      if (!product) throw new Error('Abre primero el producto que quieres editar.');
      product = await api.request<Product>('/api/productos/' + codePath(product.codigo));
      productDialog(true);
      root.querySelector<HTMLInputElement>('#product-form [name="descripcion"]')?.focus();
    } else if (action === 'new-product') { productDialog(false); }
    else if (action === 'edit-product') {
      product = await api.request<Product>('/api/productos/' + codePath(target.dataset.code!)); productDialog(true);
    } else if (action === 'stock') {
      product = catalog.find(p => p.codigo === target.dataset.code) || null; historyCursor = ''; historyCursors = []; page = 'inventario'; render();
    } else if (action === 'new-movement') { movementDialog(); }
    else if (action === 'next' || action === 'prev') {
      if (action === 'next') { cursors.push(cursor); cursor = nextCursor; }
      else cursor = cursors.pop() || '';
      render();
    } else if (action === 'history-next' || action === 'history-prev') {
      if (action === 'history-next') { historyCursors.push(historyCursor); historyCursor = historyNext; }
      else historyCursor = historyCursors.pop() || '';
      generation++; await loadInventory(product!.codigo);
    } else if (action === 'remove-line') { cart.splice(Number(target.dataset.index), 1); renderCart(); }
    else if (action === 'quote-detail') { showQuote(quoteList[Number(target.dataset.index)]); }
    else if (action === 'refresh-quotes') { cursor = ''; cursors = []; generation++; await loadQuotes(); }
    else if (action === 'retry') {
      const operation = pending; if (!operation) return;
      const result = await sendOperation<Quote | Movement>(operation);
      noticeText = 'Operación confirmada sin duplicados.'; noticeError = false;
      if (operation.path === '/api/cotizaciones') { cart = []; page = 'cotizaciones'; cursor = ''; cursors = []; render(); showQuote(result as Quote); }
      else { page = 'inventario'; historyCursor = ''; historyCursors = []; render(); }
    }
  });
});

render();
installLanguages(root);
void api.request<{ status: string; couchdb: string }>('/health').then(data => {
  online = data.status === 'ok' && data.couchdb === 'ok';
  if (!user) {
    const status = root.querySelector('.login-note'); if (status) status.innerHTML = `<span class="status-dot ${online ? '' : 'offline'}"></span>${online ? 'API local disponible' : 'API local no disponible'}`;
  }
}).catch(() => {
  const status = root.querySelector('.login-note'); if (status) status.innerHTML = '<span class="status-dot offline"></span>API local no disponible. Revisa Docker.';
});
