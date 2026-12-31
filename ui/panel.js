'use strict';
const B = document.body;
let cfg = { view: 'A' }, status = 'loading', st = { active: false }, lists = null, open = null, found = null;
let you = {}, youAt = 0, shown = false, full = false; // full : toutes les playlists, en grille
let screen = 'now', before = null, seeking = false, voling = false, searchN = 0, timer = 0;
const home = () => cfg.view === 'A' ? 'now' : 'library';
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
const clock = s => { s = Math.max(0, Math.round(s)); return Math.floor(s / 60) + ':' + String(s % 60).padStart(2, '0'); };
const fill = (r) => r.style.setProperty('--p', (r.max > 0 ? r.value / r.max * 100 : 0) + '%');
function go(s) { screen = s; closeMenu(); if (s === 'settings') $('settings').querySelector('.scroll').scrollTop = 0; route(); }
function route() {
  const s = !['settings', 'look'].includes(screen) && status !== 'ready' ? 'gate' : screen;
  B.dataset.screen = s; B.dataset.view = cfg.view;
  $('nowBack').hidden = cfg.view !== 'B'; $('nowFind').hidden = cfg.view === 'B';
  $('libBack').hidden = cfg.view === 'B' && !full; if (s === 'library' && shown) askMe();
  document.querySelectorAll('section').forEach(e => { e.inert = e.id !== s; });
}

let toastT = 0;
function toast(t) { $('toast').textContent = t; $('toast').classList.add('on'); clearTimeout(toastT); toastT = setTimeout(() => $('toast').classList.remove('on'), 3500); }

// ---- Titre en cours ----
let bgUrl = '';
function background(url) {
  if (url === bgUrl) return; bgUrl = url;
  const old = [...$('bg').children];
  const drop = () => old.forEach(o => { o.classList.remove('on'); setTimeout(() => o.remove(), 1300); });
  if (!url.startsWith('https://')) { drop(); return; }
  const im = new Image(); im.alt = '';
  im.onload = () => { if (bgUrl !== url) { im.remove(); return; } im.classList.add('on'); drop(); };
  im.onerror = () => im.remove(); im.src = url; $('bg').append(im);
}
function draw() {
  const on = st.active;
  B.classList.toggle('play', on); B.classList.toggle('paused', !st.playing);
  if (on && lyr && words.id !== st.id) askWords();
  $('name').textContent = on ? st.name : tr('Nothing playing'); $('name').disabled = !on; $('name').title = on ? tr('Go to album') : ''; $('artist').textContent = on ? st.artist : tr('Pick a playlist'); $('artist').disabled = !on || !st.artist; $('artist').title = on && st.artist ? tr('Go to artist') : '';
  $('share').hidden = !on || !st.link;
  const fav = st.fav === true, say = fav ? tr('Remove from favorites') : tr('Add to favorites');
  $('more').hidden = !on;
  $('fav').hidden = !on || typeof st.fav !== 'boolean'; icon($('fav'), fav ? 'starred' : 'star'); $('fav').setAttribute('aria-pressed', fav); $('fav').title = say; $('fav').setAttribute('aria-label', say);
  $('miniName').textContent = st.name || ''; $('miniArtist').textContent = st.artist || '';
  $('from').textContent = on && st.context ? st.context.name : ''; $('from').disabled = !on || !st.context?.name || st.context.id.startsWith('ra.');
  cover($('big'), on ? st.img : '', false, on ? st.thumb : ''); cover($('miniArt'), on ? st.thumb : ''); background(on ? st.thumb : '');
  for (const b of document.querySelectorAll('.toggle')) { icon(b, st.loading ? 'wait' : st.playing ? 'pause' : 'play'); b.setAttribute('aria-label', st.playing ? tr('Pause') : tr('Play')); }
  $('shuffle').setAttribute('aria-pressed', !!st.shuffle);
  $('repeat').setAttribute('aria-pressed', !!st.repeat); $('repeat').toggleAttribute('data-one', st.repeat === 1);
  $('repeat').setAttribute('aria-label', [tr('Repeat'), tr('Repeat song'), tr('Repeat playlist')][st.repeat || 0]);
  $('seek').disabled = !on;
  if (!seeking) { $('seek').max = st.dur || 1; $('seek').value = here(); times(); }
  if (!voling && st.volume !== undefined) { $('vol').value = Math.round(st.volume * 100); fill($('vol')); }
  marks();
}
// Entre deux nouvelles du moteur, la position avance avec l'horloge.
const here = () => Math.min(st.dur || 1e9, (st.pos || 0) + (st.playing && !st.loading && st.at ? Math.max(0, Date.now() - st.at) / 1000 : 0));
setInterval(() => {
  if (!st.active || !st.playing || B.classList.contains('off') || B.dataset.screen !== 'now') return;
  if (!seeking) { const v = $('seek').value; $('seek').value = here(); if ($('seek').value !== v) times(); }
  if (lyr) follow();
}, 200);

// ---- Paroles ----
let lyr = false, words = { id: '', lines: [] }, line = -1, freeUntil = 0;
function askWords() {
  $('quote').hidden = true; words = { id: st.id, lines: [] }; line = -1; freeUntil = 0; $('lines').className = 'still'; $('lyrics').scrollTop = 0;
  $('lines').replaceChildren(el('p', 'none', tr('Loading lyrics…')));
  // Tant que le titre n'est pas parti, le moteur ne sait pas encore lequel c'est.
  words.asked = !st.loading; if (words.asked) post({ t: 'lyrics' });
}
const secs = t => /^[\d:.]+s?$/.test(t || '') ? t.replace('s', '').split(':').reduce((a, b) => a * 60 + +b, 0) : NaN;
function parseWords(ttml) {
  const doc = new DOMParser().parseFromString(ttml, 'text/xml');
  if (doc.querySelector('parsererror')) return [];
  let lead = null;
  return [...doc.getElementsByTagNameNS('*', 'p')].map(p => {
    const who = p.getAttribute('ttm:agent'); lead ??= who;
    return { at: secs(p.getAttribute('begin')), text: p.textContent.replace(/\s+/g, ' ').trim(), right: !!who && who !== lead };
  }).filter(l => l.text);
}
function drawWords(m) {
  if (m.id !== words.id) return;
  words.lines = m.ttml ? parseWords(m.ttml) : [];
  const timed = words.lines.length > 0 && words.lines.every(l => l.at >= 0);
  $('quote').hidden = !words.lines.length; words.timed = timed; line = -1; $('lines').className = timed ? '' : 'still';
  $('lines').replaceChildren(...(!words.lines.length ? [el('p', 'none', m.ttml === null ? tr('Couldn’t load the lyrics.') : tr('No lyrics for this song.'))]
    : words.lines.map((l, i) => {
      const e = el(timed ? 'button' : 'p', l.right ? 'right' : '', l.text);
      if (timed) e.onclick = () => { freeUntil = 0; st.pos = l.at; st.at = Date.now(); post({ t: 'seek', s: l.at }); follow(); };
      e.oncontextmenu = ev => { ev.preventDefault(); pickLines(i); };
      return e;
    })));
  follow();
}
function follow() {
  if (!words.timed) return;
  const t = here() + 0.15; let i = words.lines.findLastIndex(l => l.at <= t);
  if (i === line) return;
  const all = $('lines').children; all[line]?.classList.remove('on'); line = i; all[i]?.classList.add('on');
  // Si tu fais défiler toi-même, on te laisse tranquille quelques secondes.
  if (Date.now() > freeUntil && i >= 0) $('lyrics').scrollTo({ top: all[i].offsetTop - $('lyrics').offsetTop - $('lyrics').clientHeight * .3, behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth' });
}
$('lyrics').addEventListener('wheel', () => { freeUntil = Date.now() + 4000; }, { passive: true });
$('words').onclick = () => {
  lyr = !lyr; B.classList.toggle('lyr', lyr); $('words').setAttribute('aria-pressed', lyr);
  if (lyr && st.active) { if (words.id !== st.id) askWords(); else { line = -1; follow(); } }
  if (lyr && !st.active) { $('lines').className = 'still'; $('lines').replaceChildren(el('p', 'none', tr('Play a song to see its lyrics.'))); }
};
// ---- Paroles en image : on choisit quelques lignes, CoverDock dessine la carte ----
const MAX = 150; // un extrait, pas la chanson
let quote = null; // le titre et ses paroles au moment du choix, la musique peut changer entre-temps
const count = () => quote.lines.slice(quote.a, quote.b + 1).join('\n').length;
function pickLines(at) {
  if (!words.lines.length || words.id !== st.id) return;
  quote = { name: st.name, artist: st.artist, link: st.link, img: st.img, lines: words.lines.map(l => l.text), a: at, b: at, art: null, blob: null };
  $('choices').replaceChildren(...quote.lines.map((t, i) => { const b = el('button', '', t); b.onclick = () => choice(i); return b; }));
  post({ t: 'cardArt', url: st.img }); go('pick'); marked();
  $('choices').children[at]?.scrollIntoView({ block: 'center' });
}
// Les lignes se suivent : toucher la voisine agrandit, toucher un bout le retire, ailleurs on recommence.
function choice(i) {
  const { a, b } = quote;
  if (i === a - 1) quote.a = i; else if (i === b + 1) quote.b = i;
  else if (i === a && a < b) quote.a++; else if (i === b && a < b) quote.b--;
  else quote.a = quote.b = i;
  if (count() > MAX && quote.b > quote.a) { quote.a = a; quote.b = b; toast(tr('That’s the most you can pick.')); }
  marked();
}
function marked() {
  [...$('choices').children].forEach((e, i) => e.setAttribute('aria-pressed', i >= quote.a && i <= quote.b));
  const n = quote.b - quote.a + 1; $('picked').textContent = (n > 1 ? tr('{n} lines') : tr('1 line')).replace('{n}', n) + ` · ${Math.min(count(), MAX)}/${MAX}`;
}
const picture = src => new Promise(ok => { const im = new Image(); im.onload = () => ok(im); im.onerror = () => ok(null); im.src = src; });
async function drawCard(q) {
  const W = 1080, P = 84, FONT = '"Segoe UI Variable Display","Segoe UI",system-ui,sans-serif', c = document.createElement('canvas'), g = c.getContext('2d');
  const [art, logo] = await Promise.all([q.art ? picture(q.art) : null, picture(cfg.nightLogo === false ? 'logo-day.svg' : 'logo-night.svg')]);
  const font = (w, s) => { g.font = `${w} ${s}px ${FONT}`; };
  let text = q.lines.slice(q.a, q.b + 1).join('\n'); if (text.length > MAX) text = text.slice(0, MAX - 1).replace(/\s+\S*$/, '') + '…';
  // Un mot trop long pour la ligne est coupé, sinon on passe à la ligne entre les mots.
  const wrap = s => { const out = ['']; for (let w of s.split(' ')) { while (g.measureText(w).width > W - 2 * P) { let n = w.length; while (g.measureText(w.slice(0, n)).width > W - 2 * P) n--; if (out.at(-1)) out.push(''); out[out.length - 1] = w.slice(0, n); out.push(''); w = w.slice(n); } const l = out.at(-1), t = l ? l + ' ' + w : w; if (g.measureText(t).width > W - 2 * P) out.push(w); else out[out.length - 1] = t; } return out.filter(Boolean); };
  const SIZE = 72, LH = 86, GAP = 26, FOOT = 268; font(700, SIZE);
  const rows = text.split('\n').map(wrap), tall = rows.reduce((h, r) => h + r.length * LH, 0) + (rows.length - 1) * GAP, top = Math.max(tall + 2 * P, 340);
  c.width = W; c.height = top + FOOT;
  g.fillStyle = '#2a2542'; g.fillRect(0, 0, W, c.height);
  if (art) { const s = Math.max(W, c.height) * 1.5; g.filter = 'blur(90px) saturate(1.25)'; g.drawImage(art, (W - s) / 2, (c.height - s) / 2, s, s); g.filter = 'none'; }
  g.fillStyle = 'rgba(12,10,16,.46)'; g.fillRect(0, 0, W, c.height); g.fillStyle = 'rgba(0,0,0,.24)'; g.fillRect(0, top, W, FOOT);
  g.fillStyle = '#fff'; g.textBaseline = 'middle'; font(700, SIZE);
  let y = (top - tall) / 2; for (const r of rows) { for (const l of r) { g.fillText(l, P, y + LH / 2); y += LH; } y += GAP; }
  const A = 164, ay = top + (FOOT - A) / 2, x = P + A + 38;
  const box = (x, y, s, r, im) => { g.save(); g.beginPath(); g.roundRect(x, y, s, s, r); g.clip(); if (im) g.drawImage(im, x, y, s, s); else { g.fillStyle = '#ffffff30'; g.fillRect(x, y, s, s); } g.restore(); };
  box(P, ay, A, 16, art);
  const line = (s, y, w, z, o) => { font(w, z); g.globalAlpha = o; const max = W - P - x; if (g.measureText(s).width > max) { while (s && g.measureText(s + '…').width > max) s = s.slice(0, -1); s += '…'; } g.fillText(s, x, y); g.globalAlpha = 1; };
  line(q.name, ay + 30, 700, 48, 1); line(q.artist, ay + 86, 500, 42, .85);
  if (logo) g.drawImage(logo, x, ay + 126, 38, 38); g.save(); font(600, 28); g.globalAlpha = .7; g.fillText('CoverDock', x + 50, ay + 146); g.restore();
  return new Promise(ok => c.toBlob(ok, 'image/png'));
}
let drawn = 0;
async function redraw() {
  const q = quote, n = ++drawn, blob = await drawCard(q);
  if (n !== drawn || q !== quote) return;
  q.blob = blob; if ($('shot').src) URL.revokeObjectURL($('shot').src); $('shot').src = URL.createObjectURL(blob);
}
const copyCard = async () => { await navigator.clipboard.write([new ClipboardItem({ 'image/png': quote.blob })]); };
$('pkNext').onclick = async () => { await redraw(); go('card'); };
$('pkBack').onclick = () => go('now'); $('cdBack').onclick = () => go('pick');
$('quote').onclick = () => pickLines(Math.max(0, line));
$('cdCopy').onclick = async () => { try { await copyCard(); toast(tr('Image copied.')); } catch { toast(tr('Couldn’t copy. Try again.')); } };
$('cdPost').onclick = async () => { try { await copyCard(); } catch { toast(tr('Couldn’t copy. Save the image instead.')); return; } post({ t: 'postCard', name: quote.name, artist: quote.artist, link: quote.link || '' }); };
$('cdSave').onclick = () => { const r = new FileReader(), q = quote; r.onload = () => post({ t: 'saveCard', data: r.result, name: `${q.name} ${q.artist}` }); r.readAsDataURL(q.blob); };
function times() { const p = +$('seek').value; fill($('seek')); $('pos').textContent = clock(p); $('rest').textContent = '-' + clock((st.dur || 0) - p); $('seek').setAttribute('aria-valuetext', clock(p)); }
$('seek').oninput = () => { seeking = true; times(); };
$('seek').onchange = () => { st.pos = +$('seek').value; st.at = Date.now(); post({ t: 'seek', s: st.pos }); seeking = false; };
$('vol').oninput = () => { voling = true; fill($('vol')); post({ t: 'volume', v: $('vol').value / 100 }); };
$('vol').onchange = () => { voling = false; };
for (const t of ['toggle', 'next', 'prev']) document.querySelectorAll('.' + t).forEach(b => { b.onclick = () => post({ t }); });
$('shuffle').onclick = () => post({ t: 'shuffle', on: !st.shuffle });
$('repeat').onclick = () => post({ t: 'repeat', mode: { 0: 2, 2: 1, 1: 0 }[st.repeat || 0] });

// ---- Playlists et recherche ----
const plain = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
function drawLists() {
  const q = $('q').value.trim(), hit = (lists || []).filter(p => plain(p.name).includes(plain(q)));
  $('libName').textContent = q ? tr('Results') : full ? tr('Playlists') : tr('Home'); $('libBack').hidden = cfg.view === 'B' && !full;
  drawHome(!q && !full); $('lists').replaceChildren(...(q || full ? hit : []).map(p => card(p)));
  const got = q && found && found.n === searchN ? found : {}, songs = got.items ?? null;
  $('listsTitle').hidden = !q || !hit.length;
  $('artistsTitle').hidden = !got.artists?.length; $('artists').replaceChildren(...(got.artists || []).map(a => card(a, 'round')));
  $('albumsTitle').hidden = !got.albums?.length; $('albums').replaceChildren(...(got.albums || []).map(a => card(a)));
  $('songsTitle').hidden = !songs?.length;
  $('songs').replaceChildren(...(songs || []).map(s => songRow(s, true, () => post({ t: 'playSong', id: s.id, name: s.name }))));
  const wait = q && !(found && found.n === searchN);
  $('libMsg').textContent = !q ? (lists ? (lists.length ? '' : tr('You don’t have any playlists yet.')) : lists === null ? tr('Loading…') : tr('Couldn’t load your playlists.'))
    : wait ? tr('Searching…') : songs === null ? tr('Search didn’t work. Try again.') : !songs.length && !hit.length && !got.artists?.length && !got.albums?.length ? tr('No results.') : '';
  if (!q && lists === false) { const b = el('button', 'cta', tr('Try again')); b.onclick = () => { lists = null; drawLists(); post({ t: 'playlists' }); }; $('libMsg').append(el('br'), b); }
  marks();
}
function card(p, cls = '', now) {
  const b = el('button', 'card ' + cls), a = el('span', 'art'); b.dataset.id = p.id; cover(a, p.img, false, now ? '' : undefined);
  b.append(a, el('span', '', p.name || tr('Untitled'))); if (p.artist) b.append(el('span', 'by', p.artist));
  b.title = p.name;
  if (p.id.startsWith('ra.')) { b.classList.add('radio'); b.onclick = () => post({ t: 'play', id: p.id, name: p.name }); } else b.onclick = () => openList(p);
  return b;
}
// ---- Clic droit sur un son ----
function closeMenu() { $('menu').hidden = true; $('menu').replaceChildren(); }
const row = (name, text, run) => { const b = el('button'), i = el('i'); b.setAttribute('role', 'menuitem'); icon(i, name); b.append(i.firstChild, el('span', '', text)); b.onclick = run; return b; };
function popup(x, y, rows) {
    const box = $('menu'); box.replaceChildren(...rows); box.hidden = false; box.scrollTop = 0;
    box.style.left = Math.max(8, Math.min(x, innerWidth - box.offsetWidth - 8)) + 'px'; box.style.top = Math.max(8, Math.min(y, innerHeight - box.offsetHeight - 8)) + 'px';
    box.querySelector('button')?.focus({ preventScroll: true });
}
const choose = (rows, x, y) => popup(x, y, rows.map(r => row(...r)));
function menu(s, x, y) {
  const show = (...rows) => popup(x, y, rows);
  const mine = (lists || []).filter(p => p.edit), act = m => () => { closeMenu(); post(m); };
  show(...[s.id !== st.id && row('next1', tr('Play next'), act({ t: 'playNext', id: s.id })),
    row('plus', tr('Add to a playlist'), () => show(...(mine.length ? mine.map(p => row('list', p.name || tr('Untitled'), act({ t: 'addTo', id: s.id, to: p.id, name: p.name }))) : [el('p', '', tr('You don’t have a playlist you can edit.'))]))),
    row('disc', tr('Go to album'), () => { closeMenu(); toPage('album', s.id, x, y); }),
    row('person', tr('Go to artist'), () => { closeMenu(); toPage('artist', s.id, x, y); }),
    s.link && row('link', tr('Copy link'), () => { closeMenu(); copy(s.link, tr('Link copied.')); })].filter(Boolean));
}
// Page de l'album ou de l'artiste. Plusieurs artistes sur le titre : on demande lequel.
let wanted = null;
function toPage(t, id, x, y) { wanted = { t, id, x, y, screen }; post(t === 'album' ? { t: 'album', id } : { t: 'artist', id }); }
function drawPage(m) {
  const w = wanted; if (!w || w.t !== m.t || w.id !== m.id || w.screen !== screen) return;
  wanted = null;
  if (m.items.length === 1) openList(m.items[0]); else choose(m.items.map(a => ['person', a.name, () => { closeMenu(); openList(a); }]), w.x, w.y);
}
for (const [e, t] of [['artist', 'artist'], ['name', 'album']]) $(e).onclick = () => { const r = $(e).getBoundingClientRect(); toPage(t, st.id, r.left, r.bottom + 6); };
// Selon les PC, Windows annonce le clic droit par l'un ou l'autre de ces deux signaux.
function rightClick(e, song) {
  const open = ev => { ev.preventDefault(); const s = song(), r = e.getBoundingClientRect(); if (s) menu(s, ev.clientX || r.left + 40, ev.clientY || r.top + 30); };
  e.addEventListener('contextmenu', open); e.addEventListener('auxclick', ev => { if (ev.button === 2) open(ev); });
}
addEventListener('pointerdown', e => { if (!$('menu').hidden && !$('menu').contains(e.target)) closeMenu(); }, true);
addEventListener('scroll', e => { if (e.target !== $('menu')) closeMenu(); }, true);
const current = () => st.active && { id: st.id, link: st.link };
for (const id of ['cover', 'song']) rightClick($(id), current);
$('more').onclick = () => { const r = $('more').getBoundingClientRect(); menu(current(), r.right - 216, r.bottom + 4); };

// ---- File d'attente ----
const askQueue = () => { if (screen === 'queue') post({ t: 'queue' }); };
let ahead = '';
function drawQueue(m) {
  ahead = st.id; $('ahead').replaceChildren(...m.items.map(s => songRow(s, true, () => post({ t: 'jump', n: s.n, id: s.id }))));
  $('quMsg').textContent = m.items.length ? '' : tr('Nothing after this song.');
}
$('next').onclick = () => { $('quMsg').textContent = ''; go('queue'); askQueue(); };
$('quBack').onclick = () => go('now');

let from = 'library'; // écran d'où l'on a ouvert la liste
let trail = []; // artiste ouvert avant un album, pour y revenir
function songRow(s, pic, click) {
  const b = el('button', 'song'), t = el('span', 'txt'); b.dataset.song = s.id; b.dataset.link = s.link || ''; b.disabled = !s.ok;
  if (pic) { const a = el('span', 'art'); cover(a, s.img); b.append(a); }
  t.append(el('span', 't1', s.name), el('span', '', s.artist)); b.append(t, el('span', 'len', clock(s.ms / 1000)));
  b.onclick = click; if (!s.ok) return b;
  // Trois points au survol, ou clic droit n'importe où sur la ligne : le même menu.
  const d = el('span', 'dots'); d.title = tr('More'); icon(d, 'dots'); d.onclick = e => { e.stopPropagation(); const r = d.getBoundingClientRect(); menu(s, r.right - 216, r.bottom + 4); }; b.append(d);
  rightClick(b, () => s); return b;
}
function marks() {
  document.querySelectorAll('.song').forEach(b => b.classList.toggle('on', st.active && (b.dataset.song === st.id || !!st.link && b.dataset.link === st.link)));
  document.querySelectorAll('.card,.tile').forEach(b => b.classList.toggle('on', st.active && b.dataset.id === st.context?.id));
}
$('q').oninput = () => {
  const q = $('q').value.trim(), n = ++searchN; clearTimeout(timer); found = null;
  if (q) timer = setTimeout(() => post({ t: 'search', n, q }), 350);
  drawLists();
};
function openList(p, back) {
  if (!back) { trail = screen === 'playlist' && open ? [...trail, open] : []; if (screen !== 'playlist') from = ['now', 'queue', 'me'].includes(screen) ? screen : 'library'; }
  find = false; open = p; $('discs').replaceChildren(); if (p.id.startsWith('artist.')) post({ t: 'albums', id: p.id }); $('plName').textContent = p.name || tr('Untitled'); $('tracks').replaceChildren(); $('plMsg').textContent = tr('Loading…');
  $('playlist').querySelector('.scroll').scrollTop = 0; post({ t: 'tracks', id: p.id }); go('playlist');
}
// Le nom en haut du lecteur ramène à la playlist ou à l'album en cours, au niveau du titre joué.
let find = false;
$('from').onclick = () => { openList({ id: st.context.id, name: st.context.name }); find = true; };
$('playlist').addEventListener('wheel', () => { find = false; }, { passive: true });
function drawTracks(m) {
  if (!open || m.id !== open.id) return;
  if (m.items === null) { $('plMsg').textContent = tr('Couldn’t load the songs.'); return; }
  const box = $('tracks'), add = document.createDocumentFragment();
  while (box.childElementCount > m.from) box.lastChild.remove();
  m.items.forEach(s => add.append(songRow(s, true, () => post({ t: 'play', id: open.id, name: open.name, track: s.id }))));
  box.append(add);
  $('plMsg').textContent = m.more ? tr('Loading…') : box.childElementCount ? '' : tr('This playlist is empty.');
  marks();
  const now = find && box.querySelector('.song.on'); if (now) { find = false; now.scrollIntoView({ block: 'center' }); }
}
$('plPlay').onclick = () => post({ t: 'play', id: open.id, name: open.name, shuffle: false });
$('plShuffle').onclick = () => post({ t: 'play', id: open.id, name: open.name, shuffle: true });

// ---- Page « Toi » ----
// L'accueil se remplit quand on le regarde, puis se rafraîchit au plus toutes les dix minutes.
let soon = 0;
// Dès l'ouverture du panneau, pour que l'accueil soit prêt quand on y va. Jamais pendant le lancement d'un son.
function askSoon() { clearTimeout(soon); soon = setTimeout(() => { if (!shown) return; if (st.loading) askSoon(); else askMe(); }, 1200); }
function askMe() { if (status !== 'ready' || Date.now() - youAt < 600000) return; youAt = Date.now(); you = { ...you, done: false }; post({ t: 'me' }); }
function drawMe(m) {
  you = { ...you, ...m };
  const p = you.profile, face = p?.img || '', none = tr('Loading…');
  $('who').hidden = !p; for (const e of [$('whoArt'), $('youArt')]) { cover(e, face, true, ''); const im = e.querySelector('img'); if (!im?.complete || !im.naturalWidth) icon(e, 'person'); }
  $('whoName').textContent = p?.name || ''; $('whoHandle').textContent = p?.handle ? '@' + p.handle.replace(/^@/, '') : ''; $('whoLink').hidden = !p?.link;
  // Seulement quand la page est ouverte : inutile de charger deux fois les mêmes images.
  if (screen === 'me') { const box = keep('me', () => el('div', 'grid tri')); place(box, (you.replay || []).map(p => keep(['me', p.id, p.name, p.img].join('|'), () => card(p, '', true)))); $('shelves').replaceChildren(...(you.replay?.length ? [el('h3', '', 'Replay'), box] : [])); }
  $('meMsg').textContent = !you.done ? none : p || you.replay?.length ? '' : tr('Apple Music didn’t send anything. Try again later.');
  drawLists();
}
// ---- Accueil : l'essentiel d'abord, chaque rayon n'apparaît que s'il a quelque chose ----
// Rien n'est redessiné sans raison : une pochette recréée se recharge depuis zéro.
const kept = new Map(); // rayon + élément → son bouton, déjà fait
function keep(key, make) { let e = kept.get(key); if (!e) { if (kept.size > 600) kept.clear(); kept.set(key, e = make()); } return e; }
function place(box, nodes) {
  nodes.forEach((n, i) => { if (box.children[i] !== n) box.insertBefore(n, box.children[i] || null); });
  while (box.childElementCount > nodes.length) box.lastChild.remove();
}
function shelf(title, items, cls, more, make = shelfCard) {
  if (!items?.length) return [];
  const box = keep('box|' + title, () => el('div', cls)), h = keep('title|' + title, () => {
    const h = el('h3'); if (!more) { h.textContent = title; return h; }
    const b = el('button', 'more', title); b.append(el('i', '', '›')); b.onclick = more; h.append(b); return h;
  });
  place(box, items.map((p, i) => keep([title, p.id, p.name, p.artist, p.img].join('|'), () => make(p, i)))); return [h, box];
}
// Les premières pochettes de chaque rangée se chargent tout de suite, les autres quand on y arrive.
const shelfCard = (p, i) => card(p, p.id.startsWith('artist.') ? 'round' : '', i < 4);
function tile(p) { const b = el('button', 'tile'), a = el('span', 'art'); b.dataset.id = p.id; cover(a, p.img, false, ''); b.append(a, el('span', '', p.name || tr('Untitled'))); b.title = p.name; b.onclick = () => openList(p); return b; }
// Les playlists qui comptent : celles écoutées récemment, puis les autres dans l'ordre d'Apple.
function tiles() {
  const rank = p => { const i = (you.recent || []).findIndex(r => r.id === p.id || r.name === p.name && /^pl?\./.test(r.id)); return i < 0 ? 99 : i; };
  const top = (lists || []).map((p, i) => [rank(p), i, p]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).slice(0, 6).map(x => x[2]);
  if (!top.length) return [];
  return shelf(tr('Your playlists'), top, 'tops', () => { full = true; drawLists(); $('library').querySelector('.scroll').scrollTop = 0; }, tile);
}
function drawHome(on) {
  $('home').hidden = !on; if (!on) return;
  const recent = new Set((you.recent || []).map(r => r.id)), fresh = r => r.items.filter(i => recent.has(i.id)).length <= r.items.length / 2;
  place($('home'), [...tiles(), ...shelf(tr('Recently played'), you.recent, 'strip'), ...shelf('Replay', you.replay, 'strip', () => $('you').click()),
    ...rows(fresh), ...shelf(tr('Recently added'), you.added, 'strip')]);
}
// Deux rayons d'Apple au même nom : un seul est gardé.
const rows = ok => { const seen = new Set([tr('Your playlists'), tr('Recently played'), tr('Recently added'), 'Replay']); return (you.rows || []).filter(r => ok(r) && !seen.has(r.title) && seen.add(r.title)).slice(0, 5).flatMap(r => shelf(r.title, r.items, 'strip')); };

$('you').onclick = () => { askMe(); go('me'); drawMe({}); };
$('meBack').onclick = () => go('library');
$('whoLink').onclick = () => copy(you.profile.link, tr('Link copied.'));

// À la souris, une rangée se fait glisser ; le clic qui termine le geste ne compte pas.
let drag = null, dragged = 0;
addEventListener('pointerdown', e => { const s = e.pointerType === 'mouse' && e.button === 0 && e.target.closest('.strip'); drag = s ? { s, x: e.clientX, from: s.scrollLeft, on: false } : null; });
addEventListener('pointermove', e => { if (!drag) return; if (!(e.buttons & 1)) { drag = null; return; } const d = e.clientX - drag.x; if (Math.abs(d) > 5) drag.on = true; if (drag.on) drag.s.scrollLeft = drag.from - d; });
addEventListener('pointerup', () => { if (drag?.on) dragged = Date.now(); drag = null; });
addEventListener('click', e => { if (Date.now() - dragged < 80 && e.target.closest('.strip')) { e.preventDefault(); e.stopPropagation(); } }, true);
addEventListener('dragstart', e => e.preventDefault());

// ---- Navigation ----
$('lib').onclick = $('nowBack').onclick = () => go('library');
$('plBack').onclick = () => { const p = trail.pop(); if (p) openList(p, true); else { go(from); askQueue(); } };
$('nowFind').onclick = () => { go('library'); $('q').focus(); $('q').select(); };
const small = () => { full = false; drawLists(); };
$('libBack').onclick = () => full ? small() : go('now'); $('miniOpen').onclick = () => go('now');
document.querySelectorAll('.set').forEach(b => { b.onclick = () => { before = screen; go('settings'); }; });
$('setBack').onclick = () => go(before || home());
addEventListener('keydown', e => {
  if (e.ctrlKey && e.key === 'c' && st.link && !/^INPUT$/.test(document.activeElement?.tagName)) { e.preventDefault(); $('share').click(); return; }
  if (e.key === 'Escape' && !$('sure').hidden) { $('byeNo').click(); return; }
  if (e.key === 'Escape' && !$('menu').hidden) { closeMenu(); return; }
  if (/^Arrow(Up|Down)$/.test(e.key) && !$('menu').hidden) { e.preventDefault(); const a = [...$('menu').querySelectorAll('button')], i = a.indexOf(document.activeElement); a.at((i + (e.key === 'ArrowDown' ? 1 : -1) + a.length) % a.length)?.focus(); return; }
  if (e.key === 'Escape') {
    if (screen === 'library' && $('q').value) { $('q').value = ''; $('q').oninput(); }
    else if (screen === 'library' && full) small();
    else if (screen === 'look') go('settings');
    else if (status !== 'ready' && screen !== 'settings' || screen === home()) post({ t: 'closePanel' });
    else if (screen === 'settings') $('setBack').click(); else if (screen === 'playlist') $('plBack').click(); else if (screen === 'me') go('library'); else if (screen === 'queue' || screen === 'pick') go('now'); else if (screen === 'card') go('pick'); else go(home());
  } else if (e.key === ' ' && !/^(BUTTON|INPUT)$/.test(document.activeElement?.tagName)) { e.preventDefault(); post({ t: 'toggle' }); }
});

// Par-dessus un jeu, le panneau n'a pas le clavier : il le demande seulement pour écrire.
$('gameX').onclick = () => post({ t: 'closePanel' });
const typing = () => { if (B.classList.contains('game')) post({ t: 'typing' }); };
addEventListener('pointerdown', e => { if (e.target.matches?.('input:not([type=checkbox],[type=radio],[type=range])') || e.target.closest?.('#nowFind')) typing(); }, true);

// ---- Réglages ----
document.querySelectorAll('[name=view]').forEach(r => { r.onchange = () => { before = null; post({ t: 'setView', v: r.value }); }; });
document.querySelectorAll('[name=theme]').forEach(r => { r.onchange = () => post({ t: 'setTheme', v: r.value }); });
document.querySelectorAll('[name=lang]').forEach(r => { r.onchange = () => post({ t: 'setLang', v: r.value }); });
$('auto').onchange = e => post({ t: 'setAutostart', on: e.target.checked });
$('keys').onchange = e => post({ t: 'setMediaKeys', on: e.target.checked });
document.querySelectorAll('[name=logo]').forEach(r => { r.onchange = () => post({ t: 'setLogo', night: r.value === 'night' }); });
$('hot').onchange = e => post({ t: 'setShortcuts', on: e.target.checked });
$('upd').onchange = e => post({ t: 'setUpdates', on: e.target.checked });
$('getNew').onclick = () => post({ t: 'getUpdate' });
$('float').onchange = e => post({ t: 'setFloat', on: e.target.checked });
$('solo').onchange = e => post({ t: 'setSolo', on: e.target.checked });
$('diag').onclick = () => post({ t: 'copyLog' });
$('fav').onclick = () => post({ t: 'favorite', id: st.id, on: st.fav !== true });
$('share').onclick = () => copy(st.link, tr('Link copied.'));
async function copy(text, done = tr('Diagnostics copied.')) { try { await navigator.clipboard.writeText(text); toast(done); } catch { toast(tr('Couldn’t copy. Try again.')); } }
$('bye').onclick = () => { $('sure').hidden = false; $('byeNo').focus(); };
$('byeNo').onclick = () => { $('sure').hidden = true; $('bye').focus(); };
$('byeYes').onclick = () => { $('byeYes').disabled = true; post({ t: 'uninstall' }); };
$('out').onclick = () => post({ t: 'signOut' });
$('quit').onclick = () => post({ t: 'quit' });

// ---- Personnalisation : la barre change en direct, elle sert d'aperçu ----
let look = {};
const BASE = { panel: null, accent: '#e8203f', back: 'none', color: '#26262b', opacity: 80, text: null, radius: 6, width: 170, title: true, artist: true, progress: false, round: false, controls: 'hover' };
const STYLES = [[tr('Subtle'), {}, '#0000'], [tr('Cover'), { back: 'cover', opacity: 90, radius: 10, progress: true }, 'linear-gradient(120deg,#8a2f55,#d98a5a)'],
  [tr('Night'), { back: 'color', color: '#15152b', opacity: 90, radius: 12, accent: '#7c6cf0', panel: '#1f1d47' }, '#1f1d47'], [tr('Mint'), { back: 'color', color: '#bfe8d4', opacity: 95, radius: 20, round: true, accent: '#1c8f68', panel: '#17604a' }, '#bfe8d4']];
const SWATCH = ['#e8203f', '#e8702a', '#e0a81c', '#2f9e5b', '#1a93a8', '#3478f0', '#7c5cf0', '#d04a9b', '#26262b', '#f2f2f4'];
const setLook = c => { look = { ...look, ...c }; showLook(); post({ t: 'setLook', v: look }); };
STYLES.forEach(([name, c, paint]) => { const b = el('button'), i = el('i'); i.style.background = paint; b.append(i, name); b.onclick = () => setLook({ ...BASE, ...c }); $('tiles').append(b); });
document.querySelectorAll('.pick').forEach(box => {
  const k = box.dataset.pick;
  if (box.dataset.auto) { const b = el('button', 'auto', box.dataset.auto); b.dataset.c = ''; b.onclick = () => setLook({ [k]: null }); box.append(b); }
  for (const c of SWATCH) { const b = el('button'); b.dataset.c = c; b.style.background = c; b.setAttribute('aria-label', c); b.onclick = () => setLook({ [k]: c }); box.append(b); }
  const t = el('input'); t.placeholder = '#rrggbb'; t.maxLength = 7; t.pattern = '#[0-9a-fA-F]{6}'; t.spellcheck = false; t.setAttribute('aria-label', tr('Custom color, as hex'));
  t.oninput = () => { if (t.value && t.checkValidity()) setLook({ [k]: t.value.toLowerCase() }); }; box.append(t);
});
document.querySelectorAll('[name=back],[name=controls]').forEach(r => { r.onchange = () => setLook({ [r.name]: r.value }); });
document.querySelectorAll('[data-num]').forEach(r => { r.oninput = () => setLook({ [r.dataset.num]: +r.value }); });
document.querySelectorAll('[data-flag]').forEach(r => { r.onchange = () => setLook({ [r.dataset.flag]: r.checked }); });
$('lookReset').onclick = () => setLook(BASE);
$('toLook').onclick = () => go('look'); $('lookBack').onclick = () => go('settings');
function showLook() {
  B.style.setProperty('--red', look.accent || BASE.accent);
  $('bg').classList.toggle('plain', !!look.panel); B.style.setProperty('--panel', look.panel || '#000');
  B.classList.toggle('light', look.panel ? bright(look.panel) : !cfg.dark);
  document.querySelectorAll('.pick').forEach(box => {
    const v = look[box.dataset.pick] || '', t = box.querySelector('input');
    box.querySelectorAll('button').forEach(b => b.setAttribute('aria-pressed', b.dataset.c === v));
    if (document.activeElement !== t) t.value = v;
  });
  document.querySelectorAll('[name=back],[name=controls]').forEach(r => { r.checked = look[r.name] === r.value; });
  document.querySelectorAll('[data-num]').forEach(r => { r.value = look[r.dataset.num]; r.style.setProperty('--p', (r.value - r.min) / (r.max - r.min) * 100 + '%'); });
  document.querySelectorAll('[data-flag]').forEach(r => { r.checked = !!look[r.dataset.flag]; });
  $('backMore').hidden = look.back === 'none'; $('backMore').firstElementChild.hidden = look.back !== 'color';
}

// ---- Discord ----
const discord = () => { if ($('dc').checked) $('note').hidden = true; post({ t: 'setDiscord', on: $('dc').checked, id: $('dcId').value }); };
$('dc').onchange = () => { if ($('dc').checked && cfg.discordAsk && !/^\d{15,24}$/.test($('dcId').value)) { $('dc').checked = false; $('dcId').focus(); toast(tr('Enter the Application ID first (numbers only).')); return; } discord(); };
$('dcId').oninput = () => { $('dcId').value = $('dcId').value.replace(/\D/g, ''); };
$('dcId').onchange = () => { if ($('dc').checked) discord(); };

// Une question à la fois : le lancement avec Windows d'abord, Discord ensuite.
let booted = false;
function askBoot() { if (!booted && cfg.askStartup && status === 'ready' && shown) $('boot').hidden = false; }
function answerBoot(on) { booted = true; $('boot').hidden = true; post({ t: 'setAutostart', on }); tellDiscord(); }
$('bootYes').onclick = () => answerBoot(true); $('bootNo').onclick = () => answerBoot(false);

// Le statut est actif d'office : on le dit une fois, et rien n'est partagé avant que ce soit affiché.
let told = false;
function tellDiscord() {
  if (!$('boot').hidden || told || !cfg.discord || cfg.discordTold || cfg.discordAsk || status !== 'ready' || !shown) return;
  told = true; $('note').hidden = false; post({ t: 'discordTold' });
}
$('noteOk').onclick = () => { $('note').hidden = true; };
$('noteOff').onclick = () => { $('note').hidden = true; $('dc').checked = false; discord(); };

const GATE = {
  loading: [tr('Connecting to Apple Music…'), tr('Just a few seconds while everything loads.'), ''],
  signedOut: [tr('Your music, on the taskbar'), tr('Sign in once with your Apple Account. An Apple Music subscription is required.'), tr('Sign in'), 'signIn'],
  offline: [tr('No connection'), tr('CoverDock will keep trying on its own.'), tr('Try again'), 'reload'],
  broken: [tr('Apple Music isn’t responding'), tr('Apple’s site may have changed. Try again in a moment.'), tr('Try again'), 'reload'],
};
function gate() {
  const [title, text, btn, t] = GATE[status] || GATE.loading;
  $('gateTitle').textContent = title; $('gateText').textContent = text; $('gateBtn').hidden = !btn; $('gateBtn').textContent = btn;
  $('gateBtn').onclick = () => post({ t });
}
window.__on = m => {
  switch (m.t) {
    case 'config':
      if (m.view !== cfg.view && !['settings', 'look'].includes(screen)) screen = m.view === 'A' ? 'now' : 'library';
      cfg = m; if (m.look && screen !== 'look') look = m.look; showLook();
      $('dc').checked = !!m.discord; $('dcAsk').hidden = !m.discordAsk; if (document.activeElement !== $('dcId')) $('dcId').value = m.discordId || '';
      $('dcSays').textContent = { on: tr('Connected to Discord'), closed: tr('Discord isn’t open on this PC'), refused: tr('Discord rejected this Application ID') }[m.discordSays] || '';
      document.querySelectorAll('[name=view]').forEach(r => { r.checked = r.value === m.view; });
      document.querySelectorAll('[name=theme]').forEach(r => { r.checked = r.value === m.theme; });
      document.querySelectorAll('[name=lang]').forEach(r => { r.checked = r.value === m.lang; });
      $('auto').checked = m.autostart; if (!m.askStartup) $('boot').hidden = true; $('keys').checked = m.mediaKeys; $('solo').checked = m.solo; $('float').checked = !!m.float; $('hot').checked = !!m.shortcuts; $('hotList').hidden = !m.shortcuts; $('upd').checked = !!m.updates;
      $('keysTaken').hidden = !(m.shortcuts && m.keysTaken); $('keysTaken').textContent = tr('Used by another app: {name}').replace('{name}', m.keysTaken || '');
      $('newer').hidden = !m.newer; $('newer').querySelector('b').textContent = tr('CoverDock {name} is out').replace('{name}', m.newer || ''); B.classList.toggle('fresh', !!m.newer); $('getNew').textContent = tr(m.updating ? 'Updating…' : m.direct ? 'Update' : 'Download'); $('getNew').disabled = !!m.updating; $('newHow').textContent = m.direct ? tr('CoverDock will restart.') : ''; document.querySelectorAll('[name=logo]').forEach(r => { r.checked = (r.value === 'night') === !!m.nightLogo; }); document.querySelector('.logo').src = m.nightLogo ? 'logo-night.svg' : 'logo-day.svg'; $('by').textContent = tr('Made by ') + m.author; $('ver').textContent = 'Version ' + m.version;
      $('links').replaceChildren(...(m.links || []).map((name, n) => { const b = el('button', '', tr(name)); b.onclick = () => post({ t: 'openLink', n }); return b; })); $('keysNote').hidden = !m.keysLater; route(); break;
    case 'open': shown = true; $('sure').hidden = true; B.classList.toggle('game', !!m.game); askSoon(); askBoot(); tellDiscord(); B.classList.remove('off'); if (m.settings) { if (!['settings', 'look'].includes(screen)) before = screen; screen = 'settings'; $('settings').querySelector('.scroll').scrollTop = 0; } else if (['settings', 'look'].includes(screen)) screen = home(); route(); break;
    case 'queue': if (screen === 'queue') drawQueue(m); break;
    case 'cardArt': if (quote && m.url === quote.img) { quote.art = m.data; if (screen === 'card') redraw(); } break;
    case 'artist': case 'album': drawPage(m); break;
    case 'me': drawMe(m); break;
    case 'done': toast(tr(m.msg).replace('{name}', m.name || '')); break;
    case 'favorited': toast(m.on ? tr('Added to favorites.') : tr('Removed from favorites.')); break;
    case 'hidden': shown = false; closeMenu(); B.classList.add('off'); break;
    case 'status': status = m.s; if (status === 'signedOut') { lists = null; open = null; you = {}; youAt = 0; kept.clear(); full = false; drawMe({}); st = { active: false }; if (['playlist', 'me'].includes(screen)) screen = home(); draw(); drawLists(); } gate(); route(); askBoot(); tellDiscord(); break;
    case 'state': { const old = st; st = m; draw(); if (!m.loading && (ahead !== m.id || old.shuffle !== m.shuffle)) { ahead = m.id; askQueue(); } } if (lyr && !m.loading && words.id === m.id && !words.asked) { words.asked = true; post({ t: 'lyrics' }); } break;
    case 'lyrics': drawWords(m); break;
    case 'log': copy(m.text); break;
    case 'playlists': lists = m.items || false; drawLists(); break;
    case 'tracks': drawTracks(m); break;
    case 'albums': if (open?.id === m.id) { $('discs').replaceChildren(...m.items.map(a => card({ ...a, artist: '' }))); marks(); } break;
    case 'found': found = m; drawLists(); break;
    case 'error': toast(tr(m.msg).replace('{name}', m.name || '')); break;
  }
};
gate(); draw(); drawLists(); route(); post({ t: 'ready' });
