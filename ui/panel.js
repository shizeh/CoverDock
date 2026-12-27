'use strict';
const B = document.body;
let cfg = { view: 'A' }, status = 'loading', st = { active: false }, lists = null, open = null, found = null;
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
  $('libBack').hidden = cfg.view === 'B';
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
  $('name').textContent = on ? st.name : tr('Nothing playing'); $('artist').textContent = on ? st.artist : tr('Pick a playlist'); $('artist').disabled = !on || !st.artist; $('artist').title = on && st.artist ? tr('Go to artist') : '';
  $('share').hidden = !on || !st.link;
  const fav = st.fav === true, say = fav ? tr('Remove from favorites') : tr('Add to favorites');
  $('more').hidden = !on;
  $('fav').hidden = !on || typeof st.fav !== 'boolean'; icon($('fav'), fav ? 'starred' : 'star'); $('fav').setAttribute('aria-pressed', fav); $('fav').title = say; $('fav').setAttribute('aria-label', say);
  $('miniName').textContent = st.name || ''; $('miniArtist').textContent = st.artist || '';
  $('from').textContent = on && st.context ? st.context.name : '';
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
  words = { id: st.id, lines: [] }; line = -1; freeUntil = 0; $('lines').className = 'still'; $('lyrics').scrollTop = 0;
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
  words.timed = timed; line = -1; $('lines').className = timed ? '' : 'still';
  $('lines').replaceChildren(...(!words.lines.length ? [el('p', 'none', m.ttml === null ? tr('Couldn’t load the lyrics.') : tr('No lyrics for this song.'))]
    : words.lines.map(l => {
      const e = el(timed ? 'button' : 'p', l.right ? 'right' : '', l.text);
      if (timed) e.onclick = () => { freeUntil = 0; st.pos = l.at; st.at = Date.now(); post({ t: 'seek', s: l.at }); follow(); };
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
  $('libName').textContent = q ? tr('Results') : tr('Playlists');
  $('lists').replaceChildren(...hit.map(p => card(p)));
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
function card(p, cls = '') {
  const b = el('button', 'card ' + cls), a = el('span', 'art'); b.dataset.id = p.id; cover(a, p.img);
  b.append(a, el('span', '', p.name || tr('Untitled'))); if (p.artist) b.append(el('span', 'by', p.artist));
  b.title = p.name; b.onclick = () => openList(p); return b;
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
    row('person', tr('Go to artist'), () => { closeMenu(); toArtist(s.id, x, y); }),
    s.link && row('link', tr('Copy link'), () => { closeMenu(); copy(s.link, tr('Link copied.')); })].filter(Boolean));
}
// Page de l'artiste. Plusieurs artistes sur le titre : on demande lequel.
let wanted = null;
function toArtist(id, x, y) { wanted = { id, x, y, screen }; post({ t: 'artist', id }); }
function drawArtist(m) {
  const w = wanted; if (!w || w.id !== m.id || w.screen !== screen) return;
  wanted = null;
  if (m.items.length === 1) openList(m.items[0]); else choose(m.items.map(a => ['person', a.name, () => { closeMenu(); openList(a); }]), w.x, w.y);
}
$('artist').onclick = () => { const r = $('artist').getBoundingClientRect(); toArtist(st.id, r.left, r.bottom + 6); };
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
  const b = el('button', 'song'), t = el('span', 'txt'); b.dataset.song = s.id; b.disabled = !s.ok;
  if (pic) { const a = el('span', 'art'); cover(a, s.img); b.append(a); }
  t.append(el('span', 't1', s.name), el('span', '', s.artist)); b.append(t, el('span', 'len', clock(s.ms / 1000)));
  b.onclick = click; if (!s.ok) return b;
  // Trois points au survol, ou clic droit n'importe où sur la ligne : le même menu.
  const d = el('span', 'dots'); d.title = tr('More'); icon(d, 'dots'); d.onclick = e => { e.stopPropagation(); const r = d.getBoundingClientRect(); menu(s, r.right - 216, r.bottom + 4); }; b.append(d);
  rightClick(b, () => s); return b;
}
function marks() {
  document.querySelectorAll('.song').forEach(b => b.classList.toggle('on', st.active && b.dataset.song === st.id));
  document.querySelectorAll('.card').forEach(b => b.classList.toggle('on', st.active && b.dataset.id === st.context?.id));
}
$('q').oninput = () => {
  const q = $('q').value.trim(), n = ++searchN; clearTimeout(timer); found = null;
  if (q) timer = setTimeout(() => post({ t: 'search', n, q }), 350);
  drawLists();
};
function openList(p, back) {
  if (!back) { trail = screen === 'playlist' && open ? [...trail, open] : []; if (screen !== 'playlist') from = screen === 'now' || screen === 'queue' ? screen : 'library'; }
  open = p; $('discs').replaceChildren(); if (p.id.startsWith('artist.')) post({ t: 'albums', id: p.id }); $('plName').textContent = p.name || tr('Untitled'); $('tracks').replaceChildren(); $('plMsg').textContent = tr('Loading…');
  $('playlist').querySelector('.scroll').scrollTop = 0; post({ t: 'tracks', id: p.id }); go('playlist');
}
function drawTracks(m) {
  if (!open || m.id !== open.id) return;
  if (m.items === null) { $('plMsg').textContent = tr('Couldn’t load the songs.'); return; }
  const box = $('tracks'), add = document.createDocumentFragment();
  while (box.childElementCount > m.from) box.lastChild.remove();
  m.items.forEach(s => add.append(songRow(s, true, () => post({ t: 'play', id: open.id, name: open.name, track: s.id }))));
  box.append(add);
  $('plMsg').textContent = m.more ? tr('Loading…') : box.childElementCount ? '' : tr('This playlist is empty.');
  marks();
}
$('plPlay').onclick = () => post({ t: 'play', id: open.id, name: open.name, shuffle: false });
$('plShuffle').onclick = () => post({ t: 'play', id: open.id, name: open.name, shuffle: true });

// ---- Navigation ----
$('lib').onclick = $('nowBack').onclick = () => go('library');
$('plBack').onclick = () => { const p = trail.pop(); if (p) openList(p, true); else { go(from); askQueue(); } };
$('nowFind').onclick = () => { go('library'); $('q').focus(); $('q').select(); };
$('libBack').onclick = $('miniOpen').onclick = () => go('now');
document.querySelectorAll('.set').forEach(b => { b.onclick = () => { before = screen; go('settings'); }; });
$('setBack').onclick = () => go(before || home());
addEventListener('keydown', e => {
  if (e.ctrlKey && e.key === 'c' && st.link && !/^INPUT$/.test(document.activeElement?.tagName)) { e.preventDefault(); $('share').click(); return; }
  if (e.key === 'Escape' && !$('menu').hidden) { closeMenu(); return; }
  if (/^Arrow(Up|Down)$/.test(e.key) && !$('menu').hidden) { e.preventDefault(); const a = [...$('menu').querySelectorAll('button')], i = a.indexOf(document.activeElement); a.at((i + (e.key === 'ArrowDown' ? 1 : -1) + a.length) % a.length)?.focus(); return; }
  if (e.key === 'Escape') {
    if (screen === 'library' && $('q').value) { $('q').value = ''; $('q').oninput(); }
    else if (screen === 'look') go('settings');
    else if (status !== 'ready' && screen !== 'settings' || screen === home()) post({ t: 'closePanel' });
    else if (screen === 'settings') $('setBack').click(); else if (screen === 'playlist') $('plBack').click(); else if (screen === 'queue') go('now'); else go(home());
  } else if (e.key === ' ' && !/^(BUTTON|INPUT)$/.test(document.activeElement?.tagName)) { e.preventDefault(); post({ t: 'toggle' }); }
});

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

// Le statut est actif d'office : on le dit une fois, et rien n'est partagé avant que ce soit affiché.
let told = false;
function tellDiscord() {
  if (told || !cfg.discord || cfg.discordTold || cfg.discordAsk || status !== 'ready' || !shown) return;
  told = true; $('note').hidden = false; post({ t: 'discordTold' });
}
$('noteOk').onclick = () => { $('note').hidden = true; };
$('noteOff').onclick = () => { $('note').hidden = true; $('dc').checked = false; discord(); };
let shown = false;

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
      $('auto').checked = m.autostart; $('keys').checked = m.mediaKeys; $('solo').checked = m.solo; $('float').checked = !!m.float; $('hot').checked = !!m.shortcuts; $('hotList').hidden = !m.shortcuts; $('upd').checked = !!m.updates;
      $('keysTaken').hidden = !(m.shortcuts && m.keysTaken); $('keysTaken').textContent = tr('Used by another app: {name}').replace('{name}', m.keysTaken || '');
      $('newer').hidden = !m.newer; $('newer').firstElementChild.textContent = tr('CoverDock {name} is out').replace('{name}', m.newer || ''); B.classList.toggle('fresh', !!m.newer); document.querySelectorAll('[name=logo]').forEach(r => { r.checked = (r.value === 'night') === !!m.nightLogo; }); document.querySelector('.logo').src = m.nightLogo ? 'logo-night.svg' : 'logo-day.svg'; $('by').textContent = tr('Made by ') + m.author; $('ver').textContent = 'Version ' + m.version;
      $('links').replaceChildren(...(m.links || []).map((name, n) => { const b = el('button', '', tr(name)); b.onclick = () => post({ t: 'openLink', n }); return b; })); $('keysNote').hidden = !m.keysLater; route(); break;
    case 'open': shown = true; tellDiscord(); B.classList.remove('off'); if (m.settings) { if (!['settings', 'look'].includes(screen)) before = screen; screen = 'settings'; $('settings').querySelector('.scroll').scrollTop = 0; } else if (['settings', 'look'].includes(screen)) screen = home(); route(); break;
    case 'queue': if (screen === 'queue') drawQueue(m); break;
    case 'artist': drawArtist(m); break;
    case 'done': toast(tr(m.msg).replace('{name}', m.name || '')); break;
    case 'favorited': toast(m.on ? tr('Added to favorites.') : tr('Removed from favorites.')); break;
    case 'hidden': shown = false; closeMenu(); B.classList.add('off'); break;
    case 'status': status = m.s; if (status === 'signedOut') { lists = null; open = null; st = { active: false }; if (screen === 'playlist') screen = home(); draw(); drawLists(); } gate(); route(); tellDiscord(); break;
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
