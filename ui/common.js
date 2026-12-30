// Partagé par la barre et le panneau : messages et icônes (dessinées pour CoverDock).
'use strict';
const post = m => window.ipc.postMessage(JSON.stringify(m));
const $ = id => document.getElementById(id);
const F = 'fill="currentColor"', S = 'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"';
const ICONS = {
  play: `<path ${F} d="M7 5.2c0-1 1.1-1.6 2-1.1l10.6 6.6c.8.5.8 1.700 0 2.200L9 19.900c-.9.5-2-.1-2-1.100z"/>`,
  pause: `<rect ${F} x="6" y="4.500" width="4.200" height="15" rx="1.500"/><rect ${F} x="13.800" y="4.500" width="4.200" height="15" rx="1.500"/>`,
  next: `<path ${F} d="M4 6.600c0-.9 1-1.400 1.700-.9l8.300 5.500c.6.4.6 1.200 0 1.600l-8.300 5.500c-.7.5-1.700 0-1.700-.9z"/><rect ${F} x="16.500" y="5.500" width="3" height="13" rx="1.200"/>`,
  prev: `<g transform="matrix(-1 0 0 1 24 0)"><path ${F} d="M4 6.600c0-.9 1-1.400 1.700-.9l8.300 5.500c.6.4.6 1.200 0 1.600l-8.300 5.500c-.7.5-1.700 0-1.700-.9z"/><rect ${F} x="16.500" y="5.500" width="3" height="13" rx="1.200"/></g>`,
  shuffle: `<path ${S} d="M3 7h3.500c5 0 5.500 10 10.500 10h3M3 17h3.500c1.700 0 2.900-1.100 3.900-2.600M13.600 9.600c1-1.500 2-2.600 3.400-2.600h3M18 4.500 20.500 7 18 9.500M18 14.500l2.500 2.500-2.500 2.500"/>`,
  repeat: `<path ${S} d="M4 11V9.500A2.500 2.500 0 0 1 6.500 7H19M16.500 4.500 19 7l-2.500 2.500M20 13v1.500a2.500 2.500 0 0 1-2.500 2.500H5M7.500 14.500 5 17l2.500 2.500"/>`,
  list: `<path ${S} d="M9 6.500h11M9 12h11M9 17.500h11"/><circle ${F} cx="4.700" cy="6.500" r="1.400"/><circle ${F} cx="4.700" cy="12" r="1.400"/><circle ${F} cx="4.700" cy="17.500" r="1.400"/>`,
  queue: `<path ${F} d="M3.500 4.700c0-.6.7-1 1.200-.6l4 2.700c.5.3.5 1 0 1.300l-4 2.700c-.5.4-1.200 0-1.200-.6z"/><path ${S} d="M12.500 7.500H20M4.500 14H20M4.500 19H20"/>`,
  next1: `<path ${S} d="M4 6h16M4 11h9M4 16h6M17 11v9M12.500 15.500h9"/>`,
  home: `<path ${S} d="M4 11.500 12 4.500l8 7M6 10v9.500h12V10M10 19.500v-5h4v5"/>`,
  disc: `<circle ${S} cx="12" cy="12" r="8.500"/><circle ${S} cx="12" cy="12" r="2"/>`,
  person: `<circle ${S} cx="12" cy="8" r="4"/><path ${S} d="M4.500 20c.8-3.800 3.700-5.800 7.500-5.800s6.700 2 7.500 5.800"/>`,
  quote: `<path ${S} d="M12 15V4M8 7.500 12 3.500l4 4M6 11.500H5v8.500h14v-8.500h-1"/>`,
  dots: `<circle ${F} cx="5.500" cy="12" r="1.900"/><circle ${F} cx="12" cy="12" r="1.900"/><circle ${F} cx="18.500" cy="12" r="1.900"/>`,
  plus: `<path ${S} d="M12 5v14M5 12h14"/>`,
  back: `<path ${S} d="M14.500 5.500 8 12l6.500 6.500"/>`,
  down: `<path ${S} d="M5.500 9.500 12 16l6.500-6.500"/>`,
  gear: `<path ${S} d="M4 7.500h8M17.500 7.500H20M4 16.500h2.500M12 16.500h8"/><circle ${S} cx="14.800" cy="7.500" r="2.500"/><circle ${S} cx="9.200" cy="16.500" r="2.500"/>`,
  find: `<circle ${S} cx="10.500" cy="10.500" r="6"/><path ${S} d="m15 15 5 5"/>`,
  low: `<path ${F} d="M5 9.500h3L12.500 6v12L8 14.500H5z"/>`,
  loud: `<path ${F} d="M3 9.500h3L10.500 6v12L6 14.500H3z"/><path ${S} d="M14 9.300a4 4 0 0 1 0 5.400M17 6.500a8 8 0 0 1 0 11"/>`,
  wait: `<circle ${S} cx="12" cy="12" r="8" stroke-dasharray="34 17" class="spin"/>`,
  words: `<path ${S} d="M5 5h14a1.500 1.500 0 0 1 1.500 1.500v8.500a1.500 1.500 0 0 1-1.500 1.500h-7l-4 3.500V16.500H5A1.500 1.500 0 0 1 3.500 15V6.500A1.500 1.500 0 0 1 5 5zM8 9.200h8M8 12.500h5"/>`,
  link: `<path ${S} d="M10 14a4 4 0 0 0 5.700 0l3.100-3.100a4 4 0 0 0-5.700-5.700L12 6.300M14 10a4 4 0 0 0-5.700 0l-3.100 3.100a4 4 0 0 0 5.700 5.700l1.100-1.100"/>`,
  star: `<path ${S} d="m12 3.800 2.500 5.100 5.600.8-4 3.900.9 5.600-5-2.600-5 2.600.9-5.600-4-3.900 5.600-.8z"/>`,
  starred: `<path ${F} stroke="currentColor" stroke-width="2" stroke-linejoin="round" d="m12 3.800 2.500 5.100 5.600.8-4 3.900.9 5.600-5-2.600-5 2.600.9-5.600-4-3.900 5.600-.8z"/>`,
  note: `<path ${S} d="M9.500 17V6.500l9-2V15"/><circle ${F} cx="7" cy="17" r="2.700"/><circle ${F} cx="16" cy="15" r="2.700"/>`,
};
// Les seules chaînes passées à innerHTML sont celles ci-dessus, jamais du texte reçu.
function icon(el, name) {
  if (el.dataset.now === name) return;
  el.dataset.now = name;
  el.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true">${ICONS[name]}</svg>`;
}
// Un clic de souris ne laisse pas de cadre de sélection derrière lui.
addEventListener('pointerup', () => setTimeout(() => { const a = document.activeElement; if (a?.tagName === 'BUTTON') a.blur(); }));
document.querySelectorAll('[data-icon]').forEach(e => icon(e, e.dataset.icon));
// Une image, ou une note de musique quand il n'y en a pas.
// Clair ou sombre, d'après la luminance.
const bright = c => { const n = parseInt(c.slice(1), 16); return (n >> 16) * .299 + (n >> 8 & 255) * .587 + (n & 255) * .114 > 150; };
// `low` : la même en petit, déjà chargée, montrée en attendant la grande. Un échec est réessayé trois fois.
function cover(el, url, bare, low) {
  if (el.dataset.url === url) return;
  el.dataset.url = url; delete el.dataset.now;
  const web = u => !!u && u.startsWith('https://'), mine = () => el.dataset.url === url;
  const picture = u => { const im = new Image(); im.alt = ''; im.draggable = false; im.decoding = 'async'; im.src = u; return im; };
  if (!web(url)) { el.replaceChildren(); if (!bare) icon(el, 'note'); return; }
  el.replaceChildren(...(web(low) && low !== url ? [picture(low)] : []));
  const load = n => {
    const im = new Image(); im.alt = ''; im.draggable = false; im.decoding = 'async'; if (low === undefined) im.loading = 'lazy';
    im.onload = () => { if (mine()) { delete el.dataset.now; el.replaceChildren(im); } };
    im.onerror = () => {
      im.remove(); if (!mine()) return;
      if (!el.firstChild && !bare) icon(el, 'note');
      if (n < 3) setTimeout(() => { if (mine()) load(n + 1); }, [600, 2500, 8000][n]);
    };
    im.src = url; el.append(im);
  };
  load(0);
}
