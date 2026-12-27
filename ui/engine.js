// Tourne sur music.apple.com, dans la fenêtre cachée. Traduit les commandes de CoverDock en appels
// au lecteur d'Apple (MusicKit) et renvoie ce qui se passe. Ne lit ni jeton ni mot de passe.
(() => {
  'use strict';
  if (window.top !== window || location.hostname !== 'music.apple.com' || window.__coverdock) return;
  const START = window.__coverdockStart || {}; // { volume, last }
  const send = m => window.ipc.postMessage(JSON.stringify(m));
  const sleep = ms => new Promise(r => setTimeout(r, ms));
  const PAGE = 100, MAX = 5000;
  const EVENTS = ['playbackStateDidChange', 'nowPlayingItemDidChange', 'playbackDurationDidChange',
    'shuffleModeDidChange', 'repeatModeDidChange', 'playbackVolumeDidChange', 'authorizationStatusDidChange'];
  let mk = null, status = '', context = START.last || null, volume = START.volume ?? 0.6, playing = 0;
  let pending = null;      // titre demandé, affiché tout de suite en attendant le son
  let want = false;        // la musique est censée jouer
  const log = m => send({ t: 'log', m: `${new Date().toLocaleTimeString('en-GB')} ${m}` });

  const find = () => { try { return window.MusicKit?.getInstance() || null; } catch { return null; } };
  const fail = (msg, name) => send({ t: 'error', msg, name });
  function setStatus(s) { if (s !== status) { status = s; send({ t: 'status', s }); } }

  function art(a, size) {
    if (!a?.url) return '';
    return a.url.replace('{w}', size).replace('{h}', size).replace('{c}', 'bb').replace('{f}', 'jpg');
  }
  const song = it => {
    const a = it.attributes || {};
    return { id: it.id, name: a.name || '', artist: a.artistName || '', ms: a.durationInMillis || 0, img: art(a.artwork, 96), ok: !!a.playParams };
  };

  // La position d'Apple est arrondie ; celle de l'élément audio est précise, il la faut pour les paroles.
  function position() {
    const t = mk.currentPlaybackTime || 0;
    const el = [...document.querySelectorAll('audio')].find(e => !e.paused && Math.abs(e.currentTime - t) < 1.6);
    return el ? el.currentTime : t;
  }
  // Le numéro du catalogue sert au lien à partager et aux paroles. Un fichier perso n'en a pas.
  const catalog = it => it?.attributes?.playParams?.catalogId || (/^\d+$/.test(it?.id || '') ? it.id : '');
  const link = it => catalog(it) ? `https://music.apple.com/${land()}/song/${catalog(it)}` : '';
  // Page de l'artiste, demandée une fois par titre. En attendant ou en cas d'échec : une recherche.
  const pages = new Map();
  function artistLink(it) {
    const id = catalog(it), name = it?.attributes?.artistName;
    if (!name) return '';
    if (id && !pages.has(id)) {
      if (pages.size > 200) pages.clear();
      pages.set(id, '');
      api(`/v1/catalog/${land()}/songs/${id}/artists`).then(r => {
        const url = r.data?.[0]?.attributes?.url;
        if (typeof url === 'string' && url.startsWith('https://music.apple.com/')) { pages.set(id, url); state(); }
      }).catch(() => {});
    }
    return pages.get(id) || `https://music.apple.com/${land()}/search?term=${encodeURIComponent(name)}`;
  }
  let last = '', lastAt = 0;
  function state() {
    if (!mk) return;
    if (pending && (mk.nowPlayingItem?.id === pending.id && mk.playbackState === 2 || Date.now() > pending.until)) pending = null;
    const it = pending ? pending.item : mk.nowPlayingItem, a = it?.attributes || {}, ps = mk.playbackState;
    // 1 charge, 2 joue, 6 se déplace, 8 attend, 9 bloqué : dans tous ces cas, le bouton montre « pause ».
    const m = { t: 'state', active: !!it, playing: !!it && (!!pending || [1, 2, 6, 8, 9].includes(ps)), loading: !!pending || !!it && [1, 8, 9].includes(ps),
      name: a.name || '', artist: a.artistName || '', id: it?.id || '', link: link(it), artistLink: artistLink(it), img: art(a.artwork, 600), thumb: art(a.artwork, 96),
      dur: Math.round(!pending && mk.currentPlaybackDuration || (a.durationInMillis || 0) / 1000),
      shuffle: pending?.shuffle ?? mk.shuffleMode === 1, repeat: mk.repeatMode || 0, volume: mk.volume ?? volume, context };
    const s = JSON.stringify(m), now = Date.now();
    // La position seule ne repart qu'une fois par seconde : le panneau avance tout seul entre deux.
    if (s === last && now - lastAt < 950) return;
    last = s; lastAt = now;
    send({ ...m, pos: pending ? 0 : Math.round(position() * 100) / 100, at: now });
  }

  // MusicKit ne lève pas d'erreur sur un refus : il faut regarder le statut.
  async function api(path, query) {
    for (let n = 0; ; n++) {
      let r, status;
      try { r = await mk.api.music(path, query); status = r.status ?? r.response?.status ?? (r.data?.errors ? 500 : 200); }
      catch (e) { status = e?.status || 0; }
      if (status >= 200 && status < 400) return r.data || {};
      if (n >= 2 || !(status === 0 || status === 429 || status >= 500)) { if (status !== 404) log(`request refused (${status})`); throw { status }; }
      await sleep(400 * 3 ** n);
    }
  }
  const PARALLEL = 4;
  // Première page, puis les suivantes à plusieurs. `onPage(début, éléments)` dans l'ordre.
  async function all(path, onPage) {
    let first;
    try { first = await api(path, { limit: PAGE, offset: 0 }); }
    // Apple répond « introuvable » pour une playlist vide.
    catch (e) { if (e.status === 404) { onPage(0, []); return; } throw e; }
    const items = first.data || [], total = Math.min(MAX, first.meta?.total ?? MAX);
    onPage(0, items);
    if (!first.next || !items.length) return;
    let at = items.length, more = true;
    while (more && at < total) {
      const starts = [];
      for (let i = 0, o = at; i < PARALLEL && o < total; i++, o += items.length) starts.push(o);
      const pages = await Promise.all(starts.map(offset => api(path, { limit: PAGE, offset }).catch(e => { if (e.status === 404) return {}; throw e; })));
      for (const page of pages) {
        if (!page.data?.length) { more = false; break; }
        onPage(at, page.data); at += page.data.length;
        if (!page.next) { more = false; break; }
      }
    }
  }
  async function playlists() {
    const out = [], row = p => ({ id: p.id, name: p.attributes?.name || '', img: art(p.attributes?.artwork, 300) });
    try {
      await all('/v1/me/library/playlists', (_, page) => out.push(...page.map(row)));
      send({ t: 'playlists', items: out });
      if (context) load(context.id).first.catch(() => {});
    } catch { send({ t: 'playlists', items: null }); }
  }
  const safe = id => typeof id === 'string' && /^[\w.-]+$/.test(id);

  // Titres déjà chargés, gardés 5 minutes : c'est ce qui rend le lancement immédiat.
  const loaded = new Map(), FRESH = 300000;
  // « artist.123 » et « album.123 » se chargent et se lisent comme une playlist.
  const source = id => id.startsWith('artist.') ? `/v1/catalog/${land()}/artists/${id.slice(7)}/view/top-songs`
    : id.startsWith('album.') ? `/v1/catalog/${land()}/albums/${id.slice(6)}/tracks` : `/v1/me/library/playlists/${id}/tracks`;
  const album = al => ({ id: 'album.' + al.id, name: al.attributes?.name || '', artist: al.attributes?.artistName || '', img: art(al.attributes?.artwork, 300) });
  let shown = null; // playlist ouverte dans le panneau
  function load(id) {
    const old = loaded.get(id);
    if (old && !old.failed && Date.now() - old.at < FRESH) return old;
    let gotFirst, noFirst;
    const l = { raw: [], done: false, failed: false, at: Date.now(), first: new Promise((y, n) => { gotFirst = y; noFirst = n; }) };
    l.first.catch(() => {});
    l.all = all(source(id), (from, page) => {
      l.raw.push(...page); gotFirst();
      if (shown === id) send({ t: 'tracks', id, from, items: page.map(song), more: true });
    }).then(() => { l.done = true; }, e => { l.failed = true; noFirst(e); throw e; });
    l.all.catch(() => {});
    if (loaded.size > 8) loaded.delete(loaded.keys().next().value);
    loaded.delete(id); loaded.set(id, l);
    return l;
  }
  async function tracks(id) {
    if (!safe(id)) return;
    shown = id;
    const l = load(id);
    if (l.raw.length) send({ t: 'tracks', id, from: 0, items: l.raw.map(song), more: true });
    try { await l.all; if (shown === id) send({ t: 'tracks', id, from: l.raw.length, items: [], more: false }); }
    catch { if (shown === id) send({ t: 'tracks', id, items: null }); }
  }
  async function search(n, q) {
    try {
      const r = await api(`/v1/catalog/${land()}/search`, { term: q, types: 'songs,artists,albums', limit: 20 });
      const get = k => r.results?.[k]?.data || [];
      results = get('songs');
      send({ t: 'found', n, items: results.map(song), albums: get('albums').slice(0, 10).map(album),
        artists: get('artists').slice(0, 6).map(a => ({ id: 'artist.' + a.id, name: a.attributes?.name || '', img: art(a.attributes?.artwork, 200) })) });
    } catch { send({ t: 'found', n, items: null }); }
  }
  async function albums(id) {
    if (!safe(id) || !id.startsWith('artist.')) return;
    const at = `/v1/catalog/${land()}/artists/${id.slice(7)}/view/`;
    const [a, b] = await Promise.all(['full-albums', 'singles'].map(v => api(at + v, { limit: 50 }).catch(() => ({}))));
    send({ t: 'albums', id, items: [...(a.data || []), ...(b.data || [])].map(album) });
  }
  let results = []; // titres de la dernière recherche
  const land = () => mk.storefrontId || mk.storefrontCountryCode || 'fr';

  async function lyrics() {
    const it = mk.nowPlayingItem, id = it?.id;
    if (!id) return;
    const cat = catalog(it);
    if (!cat) { send({ t: 'lyrics', id, ttml: '' }); return; }
    let err = false;
    for (const kind of ['lyrics', 'syllable-lyrics']) {
      try {
        const a = (await api(`/v1/catalog/${land()}/songs/${cat}/${kind}`)).data?.[0]?.attributes;
        const ttml = [a?.ttml, a?.ttmlLocalizations].find(x => typeof x === 'string' && x);
        if (ttml) { send({ t: 'lyrics', id, ttml }); return; }
      } catch (e) { err = err || e.status !== 404; }
    }
    send({ t: 'lyrics', id, ttml: err ? null : '' });
  }

  const playable = s => !!s.attributes?.playParams;
  // Lance `items` à partir de `at`. L'aléatoire est mis après le départ : le titre demandé reste le premier.
  async function start(items, at, from, shuffle, name) {
    const mine = ++playing, first = items[at];
    context = from; pending = { id: first.id, item: first, shuffle, until: Date.now() + 20000 }; want = true; state();
    const t0 = Date.now();
    try {
      if (mk.shuffleMode === 1) mk.shuffleMode = 0;
      await mk.setQueue({ items, startWith: at });
      if (mine !== playing) return false;
      await mk.play();
      if (mine !== playing) return false;
      if (shuffle) mk.shuffleMode = 1;
      log(`started in ${Date.now() - t0} ms, ${items.length} songs`);
      if (from) send({ t: 'last', playlist: from });
      return true;
    } catch (e) {
      if (mine === playing) { want = false; pending = null; log('start failed: ' + (e?.errorCode || e?.name || '?')); fail('Couldn’t play {name}.', name || items[at]?.attributes?.name); }
      return false;
    } finally { if (mine === playing && pending) pending.until = Math.min(pending.until, Date.now() + 4000); state(); }
  }
  async function play(m) {
    if (!safe(m.id)) return;
    const shuffle = typeof m.shuffle === 'boolean' ? m.shuffle : mk.shuffleMode === 1, asked = ++playing;
    const l = load(m.id), here = () => l.raw.filter(playable);
    try {
      await l.first;
      // L'aléatoire doit piocher dans toute la playlist, mais sans faire attendre plus de 2,5 s.
      if (!m.track && shuffle && !l.done) await Promise.race([l.all.catch(() => {}), sleep(2500)]);
    } catch { if (asked === playing) fail('Couldn’t load {name}.', m.name || 'playlist'); return; }
    if (asked !== playing) return;
    const items = here();
    if (!items.length) { fail('Nothing to play in this playlist.'); return; }
    const at = m.track ? items.findIndex(s => s.id === m.track) : shuffle ? Math.floor(Math.random() * items.length) : 0;
    if (at < 0) { fail('This song is no longer available.'); return; }
    if (!await start(items, at, { id: m.id, name: m.name || '' }, shuffle, m.name) || l.done) return;
    // Le reste d'une longue playlist rejoint la file une fois chargé.
    const mine = playing;
    await l.all.catch(() => {});
    const rest = here().slice(items.length);
    if (mine !== playing || !rest.length) return;
    if (shuffle) for (let i = rest.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [rest[i], rest[j]] = [rest[j], rest[i]]; }
    await mk.playLater({ items: rest });
  }

  // Son bloqué alors qu'il devrait jouer : on le relance, de plus en plus fort, puis on abandonne.
  let seenAt = 0, seenTime = -1, tries = 0;
  async function guard() {
    const ps = mk.playbackState, t = position(), now = Date.now();
    if (!want || pending || !mk.nowPlayingItem || ps === 3 || ps === 10) { seenAt = now; seenTime = t; if (ps === 3) tries = 0; return; }
    if (Math.abs(t - seenTime) > 0.2) { if (tries) log('playback recovered'); seenAt = now; seenTime = t; tries = 0; return; }
    if (now - seenAt < 6000) return;
    seenAt = now; tries++;
    log(`playback stuck (state ${ps}, at ${Math.floor(t)} s), try ${tries}`);
    try {
      if (tries === 1) { await mk.seekToTime(Math.max(0, t)); await mk.play(); }
      else if (tries === 2) { const i = mk.nowPlayingItemIndex; if (i >= 0) { await mk.changeToMediaAtIndex(i); await mk.seekToTime(t); } }
      else { want = false; tries = 0; fail('Playback stopped. Check your connection, then press play.'); }
    } catch (e) { log('recovery failed: ' + (e?.errorCode || e?.name || '?')); }
  }
  let lastPs = -1, asking = 0; // asking : moment de notre dernière commande
  function onState() {
    const ps = mk.playbackState;
    if (ps !== lastPs) {
      if (ps === 3 && lastPs === 2 && want && Date.now() - asking > 1500) { want = false; log('paused from elsewhere (keyboard, headset or Apple)'); }
      if (ps === 2) want = true;
      if ([8, 9].includes(ps)) log(`waiting for network (state ${ps})`);
      lastPs = ps;
    }
    state();
  }
  function onError(e) {
    const code = e?.errorCode || e?.name || e?.data?.errorCode || '?';
    log('playback error: ' + code);
    if (/DEVICE_LIMIT/.test(code)) { want = false; fail('Your account is already playing music on another device.'); }
  }

  async function cmd(m) {
    if (!mk) return;
    const it = mk.nowPlayingItem;
    if (['toggle', 'next', 'prev', 'seek', 'play', 'playSong'].includes(m.t)) asking = Date.now();
    try {
      switch (m.t) {
        case 'toggle':
          if (it) { want = ![1, 2, 6, 8, 9].includes(mk.playbackState); await (want ? mk.play() : mk.pause()); }
          else if (context) await play({ id: context.id, name: context.name });
          else fail('Pick a playlist to start.');
          break;
        case 'next': if (it) await mk.skipToNextItem(); break;
        case 'prev': if (it) await (mk.currentPlaybackTime > 3 ? mk.seekToTime(0) : mk.skipToPreviousItem()); break;
        case 'seek': if (it && Number.isFinite(m.s)) await mk.seekToTime(Math.max(0, m.s)); break;
        case 'volume': if (Number.isFinite(m.v)) mk.volume = volume = Math.min(1, Math.max(0, m.v)); break;
        case 'shuffle': mk.shuffleMode = m.on ? 1 : 0; break;
        case 'repeat': mk.repeatMode = [0, 1, 2].includes(m.mode) ? m.mode : 0; break;
        case 'playlists': await playlists(); break;
        case 'tracks': await tracks(m.id); break;
        case 'search': if (typeof m.q === 'string' && m.q.trim()) await search(m.n, m.q.trim()); break;
        case 'play': await play(m); break;
        case 'playSong': {
          // Les autres résultats suivent, pour ne pas finir sur un silence.
          const items = results.filter(playable), at = items.findIndex(s => s.id === m.id);
          if (at >= 0) await start(items, at, null, false, m.name);
          break;
        }
        case 'albums': await albums(m.id); break;
        case 'lyrics': await lyrics(); break;
        case 'again': last = ''; if (status) send({ t: 'status', s: status }); break;
      }
    } catch { fail('Apple Music couldn’t do that. Try again.'); }
    state();
  }

  async function watch() {
    let since = Date.now(), ready = false;
    for (;; await sleep(1000)) {
      const now = find();
      if (now && now !== mk) {
        mk = now; since = Date.now(); ready = false;
        try { mk.volume = volume; } catch {}
        for (const e of EVENTS) mk.addEventListener(e, e === 'playbackStateDidChange' ? onState : state);
        mk.addEventListener('mediaPlaybackError', onError);
      }
      if (!mk) { setStatus(Date.now() - since > 30000 ? 'broken' : 'loading'); continue; }
      if (mk.isAuthorized) {
        if (!ready) { ready = true; setStatus('ready'); playlists(); }
      } else if (ready || Date.now() - since > 5000) { if (ready) { loaded.clear(); results = []; pending = null; } ready = false; setStatus('signedOut'); }
      else setStatus('loading');
      state(); if (ready) guard();
    }
  }
  Object.defineProperty(window, '__coverdock', { value: Object.freeze({ cmd }) });
  send({ t: 'hello' });
  if (document.readyState === 'loading') addEventListener('DOMContentLoaded', watch); else watch();
})();
