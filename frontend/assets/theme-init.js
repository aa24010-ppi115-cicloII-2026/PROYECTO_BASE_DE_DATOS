// Se ejecuta antes del CSS para evitar un destello claro al recuperar el tema oscuro.
(() => {
  let theme = 'light';
  let language = 'es';
  try {
    if (localStorage.getItem('ferreteria.language') === 'en') language = 'en';
    if (localStorage.getItem('ferreteria.theme') === 'dark') theme = 'dark';
  } catch { /* El tema funciona aunque el navegador no permita guardar preferencias. */ }
  document.documentElement.lang = language;
  document.documentElement.dataset.theme = theme;
  document.documentElement.style.colorScheme = theme;
  document.querySelector('meta[name="theme-color"]')?.setAttribute('content', theme === 'dark' ? '#17191f' : '#f3f4f6');
})();
