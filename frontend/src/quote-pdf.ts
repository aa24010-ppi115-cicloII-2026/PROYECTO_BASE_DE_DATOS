import { currentLanguage, locale, translate } from './i18n.js';
import type { Language } from './i18n.js';
import type { Quote } from './domain.js';

type Color = unknown;
interface Font { widthOfTextAtSize(text: string, size: number): number; getCharacterSet(): number[] }
interface Image { width: number; height: number }
interface Page {
  drawText(text: string, options: { x: number; y: number; size: number; font: Font; color: Color }): void;
  drawRectangle(options: { x: number; y: number; width: number; height: number; color: Color }): void;
  drawLine(options: { start: { x: number; y: number }; end: { x: number; y: number }; thickness: number; color: Color }): void;
  drawImage(image: Image, options: { x: number; y: number; width: number; height: number }): void;
}
interface Document {
  registerFontkit(fontkit: unknown): void;
  embedFont(data: Uint8Array, options: { subset: boolean }): Promise<Font>;
  embedPng(data: Uint8Array): Promise<Image>;
  addPage(size: [number, number]): Page;
  getPages(): Page[];
  setTitle(title: string): void;
  setAuthor(author: string): void;
  setSubject(subject: string): void;
  setCreator(creator: string): void;
  setCreationDate(date: Date): void;
  setModificationDate(date: Date): void;
  save(): Promise<Uint8Array>;
}
export interface PdfResources {
  library: { PDFDocument: { create(): Promise<Document> }; rgb(r: number, g: number, b: number): Color };
  fontkit: unknown;
  regular: Uint8Array;
  bold: Uint8Array;
  logo: Uint8Array;
}

export function quoteFilename(quote: Quote): string {
  const id = quote._id.replace(/^cotizacion:/, '');
  if (!/^[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}$/i.test(id)) throw new Error('La cotización no tiene un identificador válido.');
  return `cotizacion-el-progreso-${id}.pdf`;
}

function validate(quote: Quote) {
  quoteFilename(quote);
  if (!Array.isArray(quote.lineas) || quote.lineas.length < 1 || quote.lineas.length > 100) throw new Error('La cotización no tiene un detalle válido.');
  const amounts = [quote.total_centavos, ...quote.lineas.flatMap(line => [line.cantidad_milesimas, line.precio_unitario_centavos, line.subtotal_centavos])];
  if (amounts.some(value => !Number.isSafeInteger(value) || value < 0) || quote.lineas.some(line => line.cantidad_milesimas === 0)) throw new Error('La cotización contiene importes o cantidades inválidas.');
  if (quote.lineas.reduce((sum, line) => sum + line.subtotal_centavos, 0) !== quote.total_centavos) throw new Error('El total no coincide con los subtotales guardados.');
  if (!Number.isFinite(Date.parse(quote.creado_en)) || !Number.isFinite(Date.parse(quote.valida_hasta)) || Date.parse(quote.valida_hasta) <= Date.parse(quote.creado_en)) throw new Error('Las fechas guardadas de la cotización no son válidas.');
}

function wrap(text: string, font: Font, size: number, width: number): string[] {
  const lines: string[] = []; let current = '';
  for (const word of text.split(/\s+/u)) {
    const candidate = current ? current + ' ' + word : word;
    if (font.widthOfTextAtSize(candidate, size) <= width) { current = candidate; continue; }
    if (current) { lines.push(current); current = ''; }
    for (const char of word) {
      if (current && font.widthOfTextAtSize(current + char, size) > width) { lines.push(current); current = ''; }
      current += char;
    }
  }
  if (current || !lines.length) lines.push(current);
  return lines;
}

/** Recibe únicamente una cotización persistida. Nunca consulta ni recalcula precios del catálogo. */
export async function buildQuotePdf(quote: Quote, resources: PdfResources, language: Language = currentLanguage()): Promise<Uint8Array> {
  validate(quote);
  const t = (source: string) => translate(source, language);
  const money = (cents: number) => new Intl.NumberFormat(locale(language), { style: 'currency', currency: 'USD' }).format(cents / 100);
  const quantity = (mills: number) => new Intl.NumberFormat(locale(language), { maximumFractionDigits: 3 }).format(mills / 1000);
  const { library, fontkit } = resources;
  const pdf = await library.PDFDocument.create();
  pdf.registerFontkit(fontkit);
  const [font, bold, logo] = await Promise.all([
    pdf.embedFont(resources.regular, { subset: true }),
    pdf.embedFont(resources.bold, { subset: true }),
    pdf.embedPng(resources.logo),
  ]);
  const supported = new Set(font.getCharacterSet());
  const content = [quote.actor_id, ...quote.lineas.flatMap(line => [line.codigo, line.descripcion, line.unidad])];
  if (content.some(text => typeof text !== 'string' || Array.from(text).some(char => !supported.has(char.codePointAt(0)!)))) {
    throw new Error('La fuente del PDF no puede representar algún carácter de esta cotización. No se descargó un documento con texto incompleto.');
  }
  const id = quote._id.replace(/^cotizacion:/, '');
  const reference = id.slice(-8).toUpperCase();
  const issued = new Date(quote.creado_en);
  pdf.setTitle(t(`Cotización ${id} · Ferretería El Progreso`));
  pdf.setAuthor('Ferretería El Progreso');
  pdf.setSubject(t('Cotización comercial · No es factura fiscal'));
  pdf.setCreator(t('Ferretería El Progreso · Aplicación local'));
  pdf.setCreationDate(issued); pdf.setModificationDate(issued);

  const W = 595.28, H = 841.89, left = 40, right = W - 40;
  const purple = library.rgb(.31, .18, .43), ink = library.rgb(.19, .16, .22);
  const muted = library.rgb(.43, .39, .48), lineColor = library.rgb(.88, .86, .91);
  const pale = library.rgb(.96, .95, .98);
  const formatDate = (date: string) => new Intl.DateTimeFormat(locale(language), { dateStyle: 'medium', timeStyle: 'short', timeZone: 'America/El_Salvador' }).format(new Date(date));
  let page!: Page;
  let y = 0;
  const text = (value: string, x: number, top: number, size = 9, strong = false, color = ink) => page.drawText(value, { x, y: top, size, font: strong ? bold : font, color });
  const rule = (top: number) => page.drawLine({ start: { x: left, y: top }, end: { x: right, y: top }, thickness: .6, color: lineColor });
  const aligned = (value: string, edge: number, top: number, width: number, size = 9, strong = false) => {
    value = t(value);
    const face = strong ? bold : font;
    while (size > 6 && face.widthOfTextAtSize(value, size) > width) size -= .25;
    text(value, edge - face.widthOfTextAtSize(value, size), top, size, strong);
  };
  function nextPage(continuation = false) {
    page = pdf.addPage([W, H]);
    page.drawRectangle({ x: left, y: H - 82, width: 44, height: 44, color: purple });
    page.drawImage(logo, { x: left + 3, y: H - 79, width: 38, height: 38 });
    text(t('EL PROGRESO'), left + 56, H - 54, 17, true, purple);
    text(t('FERRETERÍA'), left + 57, H - 71, 8, false, muted);
    aligned('COTIZACIÓN', right, H - 52, 160, 13, true);
    aligned(reference, right, H - 72, 160, 10);
    text(t('Referencia:') + ' ' + id, left, H - 103, 8, false, muted);
    if (!continuation) {
      rule(H - 119);
      text(t('EMISIÓN'), left, H - 139, 7, true, muted);
      text(formatDate(quote.creado_en), left, H - 156, 9);
      text(t('VÁLIDA HASTA'), 315, H - 139, 7, true, muted);
      text(formatDate(quote.valida_hasta), 315, H - 156, 9);
      text(t('Hora de El Salvador · Moneda USD'), left, H - 177, 8, false, muted);
      y = H - 200;
    } else {
      text(t('Detalle de productos · continuación'), left, H - 124, 8, false, muted);
      y = H - 145;
    }
    page.drawRectangle({ x: left, y: y - 25, width: right - left, height: 25, color: pale });
    text(t('PRODUCTO'), left + 10, y - 16, 7, true, purple);
    aligned('CANTIDAD', 350, y - 16, 60, 7, true);
    aligned('PRECIO USD', 443, y - 16, 75, 7, true);
    aligned('SUBTOTAL', right - 10, y - 16, 94, 7, true);
    y -= 25;
  }
  nextPage();
  for (const item of quote.lineas) {
    const description = wrap(item.descripcion, font, 9, 229);
    const codes = wrap(item.codigo, font, 7, 229);
    const rowHeight = Math.max(48, description.length * 13 + codes.length * 10 + 20);
    if (y - rowHeight < 83) nextPage(true);
    let rowY = y - 18;
    for (const part of description) { text(part, left + 10, rowY, 9); rowY -= 13; }
    for (const part of codes) { text(part, left + 10, rowY - 1, 7, false, muted); rowY -= 10; }
    aligned(quantity(item.cantidad_milesimas), 350, y - 18, 65, 9);
    aligned(item.unidad, 350, y - 33, 65, 7);
    aligned(money(item.precio_unitario_centavos), 443, y - 18, 78, 9);
    aligned(money(item.subtotal_centavos), right - 10, y - 18, 95, 9, true);
    y -= rowHeight; rule(y);
  }
  // El bloque de cierre nunca se separa ni se dibuja encima del pie de página.
  if (y < 240) nextPage(true);
  y -= 35;
  page.drawRectangle({ x: 315, y: y - 42, width: right - 315, height: 57, color: pale });
  text(t('TOTAL USD'), 329, y - 9, 8, true, purple);
  aligned(money(quote.total_centavos), right - 12, y - 30, 207, 18, true);
  y -= 79;
  text(t('CONDICIONES'), left, y, 8, true, purple); y -= 18;
  for (const sentence of [
    'Los precios y la vigencia corresponden a la cotización guardada.',
    'Cotizar no reserva ni descuenta inventario. No es una factura fiscal.',
    'Esta versión no añade impuestos, descuentos ni cargos.',
    t('Responsable:') + ' ' + quote.actor_id.replace(/^usuario:/, ''),
  ]) {
    for (const part of wrap(t(sentence), font, 8, right - left)) { text(part, left, y, 8, false, muted); y -= 13; }
  }
  const pages = pdf.getPages();
  pages.forEach((item, index) => {
    page = item; rule(53);
    text(t('Ferretería El Progreso · Cotización comercial'), left, 36, 7, false, muted);
    aligned(`Página ${index + 1} de ${pages.length}`, right, 36, 100, 7);
  });
  return pdf.save();
}

let resourcesPromise: Promise<PdfResources> | undefined;
function loadScript(src: string): Promise<void> {
  return new Promise((resolve, reject) => {
    const script = document.createElement('script'); script.src = src; script.async = true;
    script.onload = () => resolve();
    script.onerror = () => { script.remove(); reject(new Error('No se pudo cargar el generador PDF. Comprueba que el frontend esté encendido.')); };
    document.head.append(script);
  });
}
async function loadResources(): Promise<PdfResources> {
  const scope = window as unknown as { PDFLib?: PdfResources['library']; fontkit?: unknown };
  const bytes = async (path: string) => {
    const response = await fetch(path);
    if (!response.ok) throw new Error('Falta un recurso del PDF. Vuelve a compilar el frontend.');
    return new Uint8Array(await response.arrayBuffer());
  };
  await Promise.all([
    scope.PDFLib ? Promise.resolve() : loadScript('/assets/vendor/pdf-lib-1.17.1.min.js'),
    scope.fontkit ? Promise.resolve() : loadScript('/assets/vendor/fontkit-1.1.1.min.js'),
  ]);
  const [regular, bold, logo] = await Promise.all([
    bytes('/assets/fonts/NotoSans-Regular.ttf'), bytes('/assets/fonts/NotoSans-Bold.ttf'), bytes('/assets/logo-el-progreso-v1.png'),
  ]);
  if (!scope.PDFLib || !scope.fontkit) throw new Error('El generador PDF no está disponible.');
  return { library: scope.PDFLib, fontkit: scope.fontkit, regular, bold, logo };
}

export async function downloadQuotePdf(quote: Quote): Promise<void> {
  const language = currentLanguage();
  const filename = quoteFilename(quote);
  if (!resourcesPromise) resourcesPromise = loadResources().catch(error => { resourcesPromise = undefined; throw error; });
  const bytes = await buildQuotePdf(quote, await resourcesPromise, language);
  const url = URL.createObjectURL(new Blob([new Uint8Array(bytes).buffer], { type: 'application/pdf' }));
  const link = document.createElement('a'); link.href = url; link.download = filename;
  document.body.append(link); link.click(); link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60000);
}
