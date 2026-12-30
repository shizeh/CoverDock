'use strict';
let status = 'loading', st = { active: false }, info = null, look = {};
function draw() {
  const on = status === 'ready', idle = { loading: tr('Loading…'), signedOut: tr('Sign in'), offline: tr('Offline'), broken: tr('Apple Music unavailable') }[status];
  $('name').textContent = st.active && on ? st.name : on && info ? info : 'CoverDock';
  if (!flash) $('artist').textContent = !on ? idle : st.active ? st.artist : info ? tr('Last playlist') : tr('Pick a playlist');
  cover($('art'), on && st.active ? st.thumb : '');
  icon($('toggle'), st.loading ? 'wait' : st.playing ? 'pause' : 'play');
  $('open').title = on && st.active ? `${st.name} · ${st.artist}` : `CoverDock · ${on ? tr('Pick a playlist') : idle}`;
  $('toggle').setAttribute('aria-label', st.playing ? tr('Pause') : tr('Play'));
  for (const id of ['prev', 'next']) $(id).hidden = !(on && st.active);
  $('toggle').hidden = !on;
  solo();
  $('name').hidden = look.title === false; $('artist').hidden = look.artist === false;
  $('line').hidden = !look.progress || !(on && st.active);
  if (look.back === 'cover') cover($('back'), on && st.active ? st.thumb : '', true); else { $('back').replaceChildren(); delete $('back').dataset.url; }
  line();
}
// Rust choisit la largeur ; trop étroit pour du texte, il ne reste que la pochette.
const solo = () => $('bar').classList.toggle('solo', innerWidth < 90);
addEventListener('resize', solo);
// Un favori ajouté au clavier, panneau fermé : la barre le confirme deux secondes.
let flash = 0;
window.__on = m => {
  if (m.t === 'favorited') { clearTimeout(flash); $('artist').textContent = (m.on ? '★ ' : '☆ ') + (m.on ? tr('Added to favorites.') : tr('Removed from favorites.')); flash = setTimeout(() => { flash = 0; draw(); }, 2000); return; }
  if (m.t === 'paste') { clearTimeout(flash); $('artist').textContent = tr('Press Ctrl+V in your post'); flash = setTimeout(() => { flash = 0; draw(); }, 9000); return; }
  if (!['status', 'state', 'config'].includes(m.t)) return;
  if (m.t === 'status') status = m.s;
  if (m.t === 'state') { st = m; info = m.context?.name || null; }
  if (m.t === 'config') {
    look = m.look || {};
    const b = $('bar').classList, css = document.body.style;
    // Sur un fond choisi, le texte automatique suit la clarté de ce fond et non celle de la barre.
    const light = look.back === 'cover' ? false : look.back === 'color' && look.opacity >= 50 ? bright(look.color) : m.taskbarLight && !m.floating;
    document.body.classList.toggle('light', light);
    look.text ? css.setProperty('--fg', look.text) : css.removeProperty('--fg');
    css.setProperty('--b', look.back === 'color' ? look.color : 'none'); css.setProperty('--o', look.back === 'none' ? 1 : look.opacity / 100); css.setProperty('--r', look.radius + 'px');
    b.toggle('float', !!m.floating && look.back === 'none'); b.toggle('always', look.controls === 'always'); b.toggle('never', look.controls === 'never'); b.toggle('round', !!look.round);
  }
  draw();
};
const pos = () => Math.min(st.dur || 1e9, (st.pos || 0) + (st.playing && !st.loading && st.at ? Math.max(0, Date.now() - st.at) / 1000 : 0));
function line() { $('line').firstElementChild.style.width = (st.dur ? pos() / st.dur * 100 : 0) + '%'; }
setInterval(() => { if (look.progress && st.playing) line(); }, 1000);
// La molette règle le volume.
addEventListener('wheel', e => {
  if (!st.active || !e.deltaY) return;
  st.volume = Math.min(1, Math.max(0, Math.round((st.volume ?? .6) * 20 - Math.sign(e.deltaY)) / 20)); post({ t: 'volume', v: st.volume });
}, { passive: true });
for (const t of ['prev', 'toggle', 'next']) $(t).onclick = () => post({ t });
// Un clic ouvre, un glisser de plus de 5 px déplace. Rust suit la vraie position de la souris.
let down = null, moved = false;
$('open').onpointerdown = e => { if (e.button === 0) { down = [e.screenX, e.screenY]; moved = false; $('open').setPointerCapture(e.pointerId); post({ t: 'dragStart' }); } };
$('open').onpointermove = e => {
  if (!down) return;
  if (!moved && Math.abs(e.screenX - down[0]) < 5) return;
  moved = true; document.body.classList.add('drag'); post({ t: 'drag' });
};
$('open').onpointerup = $('open').onpointercancel = () => { if (down && moved) post({ t: 'dragEnd' }); down = null; document.body.classList.remove('drag'); };
$('open').onclick = () => { if (!moved) post({ t: 'togglePanel' }); moved = false; };
addEventListener('contextmenu', e => { e.preventDefault(); post({ t: 'openSettings' }); });
draw(); post({ t: 'ready' });
