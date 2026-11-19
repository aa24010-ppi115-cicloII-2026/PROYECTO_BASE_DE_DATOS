import { translations } from './translations.js';

export type Language = 'es' | 'en';
export const normalizeLanguage = (value: unknown): Language => value === 'en' ? 'en' : 'es';
export function currentLanguage(): Language {
  return typeof document === 'undefined' ? 'es' : normalizeLanguage(document.documentElement.lang);
}
export const locale = (language: Language = currentLanguage()) => language === 'en' ? 'en-US' : 'es-SV';

/** Traducir solo textos de interfaz; los datos se excluyen en el marcado. */
export function translate(source: string, language: Language = currentLanguage()): string {
  if (language === 'es') return source;
  const raw = source.trim();
  let result = translations[raw];
  if (result === undefined) {
    const rules: [RegExp, (...parts: string[]) => string][] = [
      [/^(\d+) registros? en esta página$/, n => `${n} ${n === '1' ? 'record' : 'records'} on this page`],
      [/^(\d+) movimientos en total$/, n => `${n} total movements`],
      [/^(\d+) productos?$/, n => `${n} ${n === '1' ? 'product' : 'products'}`],
      [/^(\d+) cuentas? (activas|inactivas)$/, (n, state) => `${n} ${state === 'activas' ? 'active' : 'inactive'} ${n === '1' ? 'account' : 'accounts'}`],
      [/^Mínimo: (.+)$/, n => `Minimum: ${n}`],
      [/^Cantidad \((.+)\)$/, unit => `Quantity (${translations[unit] || unit})`],
      [/^Movimiento de (entrada|salida) registrado\.$/, kind => `Stock ${kind === 'entrada' ? 'receipt' : 'issue'} recorded.`],
      [/^Escribe un número con un máximo de (\d+) decimales\.$/, n => `Enter a number with at most ${n} decimal places.`],
      [/^No se pudo confirmar el alta\. Busca el código (.+) antes de volver a guardarlo\.$/, code => `Creation could not be confirmed. Look up code ${code} before saving it again.`],
      [/^No se pudo confirmar el acceso de (.+)\. Actualiza la lista antes de repetir el alta o la edición; si cambiaste su contraseña, comprueba el acceso con la nueva\.$/, name => `Access for ${name} could not be confirmed. Refresh the list before creating or editing again; if you changed the password, check access with the new one.`],
      [/^Página (\d+) de (\d+)$/, (n, total) => `Page ${n} of ${total}`],
      [/^Cotización (.+) · Ferretería El Progreso$/, id => `Quote ${id} · El Progreso Hardware Store`],
    ];
    for (const [pattern, format] of rules) {
      const match = raw.match(pattern);
      if (match) { result = format(...match.slice(1)); break; }
    }
  }
  return result === undefined ? source : source.replace(raw, () => result!);
}

export function languageControl(): string {
  const language = currentLanguage();
  return `<label class="language-control"><span class="sr-only">Idioma</span><select data-language aria-label="Idioma"><option value="es" lang="es" translate="no" ${language === 'es' ? 'selected' : ''}>Español</option><option value="en" lang="en" translate="no" ${language === 'en' ? 'selected' : ''}>English</option></select></label>`;
}

/** Conserva nodos, foco y valores de formularios; no vuelve a renderizar las pantallas. */
export function installLanguages(root: HTMLElement): void {
  const texts = new WeakMap<Text, { source: string; rendered: string }>();
  const attributes = new WeakMap<Element, Map<string, { source: string; rendered: string }>>();
  const sources = new Map(Object.entries(translations).map(([source, rendered]) => [rendered, source]));
  const skip = '[translate="no"],script,style,textarea';
  const observer = new MutationObserver(update);
  function update() {
    observer.disconnect();
    const language = currentLanguage();
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const text = node as Text;
      if (text.parentElement?.closest(skip)) continue;
      const previous = texts.get(text);
      const source = previous && text.data === previous.rendered ? previous.source : sources.get(text.data.trim()) ? text.data.replace(text.data.trim(), () => sources.get(text.data.trim())!) : text.data;
      const rendered = translate(source, language);
      if (text.data !== rendered) text.data = rendered;
      texts.set(text, { source, rendered });
    }
    root.querySelectorAll<HTMLElement>('[placeholder],[aria-label],[title]').forEach(element => {
      if (element.closest(skip)) return;
      let saved = attributes.get(element);
      if (!saved) { saved = new Map(); attributes.set(element, saved); }
      for (const key of ['placeholder', 'aria-label', 'title']) {
        const value = element.getAttribute(key); if (value === null) continue;
        const old = saved.get(key);
        const source = old && value === old.rendered ? old.source : value;
        const rendered = translate(source, language);
        if (value !== rendered) element.setAttribute(key, rendered);
        saved.set(key, { source, rendered });
      }
    });
    root.querySelectorAll<HTMLTimeElement>('time[datetime]').forEach(element => {
      element.textContent = new Intl.DateTimeFormat(locale(language), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(element.dateTime));
    });
    root.querySelectorAll<HTMLSelectElement>('[data-language]').forEach(select => select.value = language);
    document.title = translate('El Progreso · Ferretería', language);
    document.querySelector('meta[name="description"]')?.setAttribute('content', translate('Catálogo, inventario y cotizaciones de Ferretería El Progreso.', language));
    observer.observe(root, { childList: true, subtree: true, characterData: true, attributes: true, attributeFilter: ['placeholder', 'aria-label', 'title'] });
  }
  root.addEventListener('change', event => {
    const select = event.target as HTMLSelectElement;
    if (!select.matches('[data-language]')) return;
    const language = normalizeLanguage(select.value);
    document.documentElement.lang = language;
    try { localStorage.setItem('ferreteria.language', language); }
    catch { /* La preferencia sigue funcionando durante esta visita. */ }
    update();
  });
  update();
}
