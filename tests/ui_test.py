"""Barre et panneau avec un faux Rust. Lancer : python3 tests/ui_test.py [dossier des captures]"""
import base64, pathlib, sys
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).parent.parent; OUT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else '/tmp')
CSP = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' https: data: blob:"
def svg(c1, c2, n): return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><rect width="9" height="9" fill="{c1}"/><circle cx="{3+n%4}" cy="{3+n%3}" r="2.400" fill="{c2}"/><path d="M0 {5+n%3}L9 {7-n%3}V9H0z" fill="{c2}" opacity=".6"/></svg>'
COL = [('#b8325e','#f0a06b'),('#1f2a63','#c9c4f2'),('#0d6b52','#e7d9a0'),('#7a2e12','#f3c05a'),('#2a5a8c','#bfe3ec'),('#4b2a6b','#e58fb4')]
FAILS = {}
def until(pg, js):
    for _ in range(100):
        if pg.evaluate(js): return
        pg.wait_for_timeout(50)
    raise AssertionError(js)
def serve(r):
    u = r.request.url
    if 'flaky' in u:
        FAILS[u] = FAILS.get(u, 0) + 1; return r.abort() if FAILS[u] < 3 else r.fulfill(body=svg(*COL[0], 0), content_type='image/svg+xml')
    if 'img.test' in u:
        n = int(u.rsplit('/', 1)[1]); return r.fulfill(body=svg(*COL[n % 6], n), content_type='image/svg+xml') if n < 90 else r.abort()
    f = ROOT/'ui'/u.split('?')[0].rsplit('/', 1)[1]
    r.fulfill(body=f.read_bytes(), content_type={'html': 'text/html', 'js': 'text/javascript', 'css': 'text/css', 'svg': 'image/svg+xml'}[f.suffix[1:]], headers={'Content-Security-Policy': CSP})
IMG = 'https://img.test/'
STATE = dict(t='state', fav=True, active=True, playing=True, name='Dernier métro', artist='Léa Morel', id='i.1', img=IMG+'0', thumb=IMG+'0', pos=74, dur=192, link='https://music.apple.com/fr/song/77', loading=False, shuffle=True, repeat=0, volume=.6, context=dict(id='p.1', name='Nuit blanche'))
LISTS = [dict(id=f'p.{i}', name=n, img=IMG+str(i)) for i, n in enumerate(['Été à la mer', 'Nuit blanche', 'Sur la route', 'Café du matin', 'Concentration', '<img src=x onerror=alert(1)>'])] + [dict(id='p.9', name='Sans pochette', img='')]
SONGS = [dict(id=f'i.{i}', name=n, artist=a, ms=180000+i*7000, img=IMG+str(i), ok=i != 4) for i, (n, a) in enumerate([('Quai numéro 9','Les Lampadaires'),('Dernier métro','Léa Morel'),('Bleu pétrole','Anton Vire'),('Ralentir','Léa Morel'),('Titre retiré','Inconnu'),('Un très long titre qui ne tient pas du tout sur la ligne','Orchestre du dimanche soir')])]
CFG = dict(t='config', view='A', theme='system', lang='en', dark=True, taskbarLight=False, mediaKeys=True, solo=False, nightLogo=False, version='0.3.0', author='Baptiste Shizeh', links=['Website', 'GitHub'], look=dict(panel=None, accent='#e8203f', back='none', color='#26262b', opacity=80, text=None, radius=6, width=170, title=True, artist=True, progress=False, round=False, controls='hover'), discord=False, discordId='', discordAsk=True, discordTold=True, discordSays='', autostart=False, keysLater=False)
WORDS = '''<tt xmlns="http://www.w3.org/ns/ttml" xmlns:ttm="http://www.w3.org/ns/ttml#metadata"><body><div><p begin="00:05.000" end="0" ttm:agent="v1">La la la, première ligne</p><p begin="0:30.5" end="0" ttm:agent="v1">Une ligne de test inventée</p><p begin="1:10.200" end="0" ttm:agent="v1">Celle-ci est chantée maintenant</p><p begin="1:25" end="0" ttm:agent="v2">La deuxième voix répond ici</p><p begin="95.5s" end="0" ttm:agent="v1">Et encore une ligne après</p><p begin="1:50" end="0" ttm:agent="v1">Puis la fin du faux texte</p></div></body></tt>'''
def main():
    with sync_playwright() as p:
        b = p.chromium.launch(); errs = []
        def page(name, w, h, lang='fr'):
            pg = b.new_page(viewport=dict(width=w, height=h), device_scale_factor=2); pg.route('**/*', serve)
            pg.on('pageerror', lambda e: errs.append(str(e))); pg.on('console', lambda m: errs.append(m.text) if m.type == 'error' and 'ERR_FAILED' not in m.text else None)
            pg.on('dialog', lambda d: errs.append('dialog'))
            pg.add_init_script('window.sent=[];window.ipc={postMessage:m=>sent.push(JSON.parse(m))}'); pg.goto('https://app.test/'+name+'?lang='+lang); return pg
        on = lambda pg, m: pg.evaluate('m=>__on(m)', m); sent = lambda pg: pg.evaluate('sent.pop()')
        shot = lambda pg, n: (pg.wait_for_timeout(1500), pg.screenshot(path=str(OUT/f'{n}.png')))
        pg = page('panel.html', 360, 640); on(pg, CFG)
        assert pg.locator('#gateTitle').is_visible(); on(pg, dict(t='status', s='offline')); pg.click('#gateBtn'); assert sent(pg) == dict(t='reload')
        on(pg, dict(t='status', s='signedOut')); shot(pg, 'gate'); pg.click('#gateBtn'); assert sent(pg) == dict(t='signIn')
        on(pg, dict(t='status', s='ready')); assert pg.locator('#now').is_visible()
        on(pg, STATE); on(pg, dict(t='playlists', items=LISTS)); shot(pg, 'A')
        pg.context.grant_permissions(['clipboard-read', 'clipboard-write']); pg.mouse.move(5, 600); pg.wait_for_timeout(250); assert pg.evaluate("getComputedStyle(document.getElementById('share')).opacity") == '0'; pg.hover('#cover'); shot(pg, 'lien'); pg.mouse.move(5, 600); t = pg.locator('.ttl').bounding_box(); assert t['height'] < 80, t; pg.keyboard.press('Control+c'); pg.wait_for_timeout(100); assert pg.evaluate('navigator.clipboard.readText()') == STATE['link'] and pg.inner_text('#toast') == 'Lien copié.'; assert 'Baptiste Shizeh' in pg.text_content('#about')
        pg.click('#repeat'); assert sent(pg) == dict(t='repeat', mode=2)
        # Paroles : la bonne ligne est mise en avant, un clic y va.
        pg.click('#words'); assert sent(pg) == dict(t='lyrics'); on(pg, dict(t='lyrics', id='autre', ttml=WORDS)); assert pg.locator('#lines button').count() == 0
        on(pg, dict(t='lyrics', id='i.1', ttml=WORDS)); assert pg.inner_text('#lines .on') == 'Celle-ci est chantée maintenant'; assert pg.locator('#lines .right').count() == 1; assert pg.locator('#vol').is_visible(); shot(pg, 'paroles')
        pg.locator('#lines button >> nth=1').evaluate('e=>e.click()'); assert sent(pg) == dict(t='seek', s=30.5); assert 'Une ligne' in pg.inner_text('#lines .on')
        # Paroles en image
        import base64 as b64
        pg.click('#quote'); assert sent(pg)['t'] == 'cardArt' and pg.locator('#pick').is_visible(); assert pg.locator('#choices [aria-pressed=true]').count() == 1
        n = pg.locator('#choices button').count(); pg.evaluate('quote.a=quote.b=0;choice(1)'); assert pg.locator('#choices [aria-pressed=true]').count() == 2; shot(pg, 'choixparoles')
        on(pg, dict(t='cardArt', url=STATE['img'], data='data:image/svg+xml;base64,'+b64.b64encode((svg(*COL[0], 0) if isinstance(svg(*COL[0], 0), bytes) else svg(*COL[0], 0).encode())).decode()))
        pg.click('#pkNext'); until(pg, "document.getElementById('shot').naturalWidth===1080"); pg.wait_for_timeout(400); shot(pg, 'carte')
        pg.click('#cdSave'); until(pg, "sent.at(-1)?.t==='saveCard'"); d = sent(pg); assert d['data'].startswith('data:image/png;base64,'); open('/tmp/carte-finale.png', 'wb').write(b64.b64decode(d['data'].split(',')[1]))
        pg.click('#cdPost'); until(pg, "sent.at(-1)?.t==='postCard'"); assert pg.evaluate("navigator.clipboard.read().then(x=>x[0].types)") == ['image/png']
        pg.keyboard.press('Escape'); assert pg.locator('#pick').is_visible(); pg.keyboard.press('Escape'); assert pg.locator('#lyrics').is_visible()
        on(pg, dict(t='lyrics', id='i.1', ttml='')); assert 'Pas de paroles' in pg.inner_text('#lines')
        on(pg, dict(t='lyrics', id='i.1', ttml=None)); assert 'Impossible' in pg.inner_text('#lines')
        on(pg, {**STATE, 'id': 'i.2', 'loading': True}); assert sent(pg) is None or sent(pg) != dict(t='lyrics'); on(pg, {**STATE, 'id': 'i.2'}); assert sent(pg) == dict(t='lyrics')
        on(pg, STATE); pg.click('#words'); pg.evaluate('sent.length=0'); assert pg.locator('#big').is_visible()
        # La position avance toute seule.
        import time; on(pg, {**STATE, 'at': int(time.time()*1000) - 5000}); assert pg.inner_text('#pos') == '1:19'
        pg.locator('#seek').evaluate("e=>{e.value=100;e.dispatchEvent(new Event('input'));}"); on(pg, STATE); assert pg.inner_text('#pos') == '1:40'
        pg.locator('#seek').evaluate("e=>e.dispatchEvent(new Event('change'))"); assert sent(pg) == dict(t='seek', s=100)
        pg.click('#nowFind'); assert pg.evaluate('document.activeElement.id') == 'q'; pg.click('#libBack'); pg.click('#lib'); assert pg.locator('.tile:visible').count() == 6 and pg.locator('.card:visible').count() == 0; pg.click('#home .more'); assert pg.locator('.card:visible').count() == 7 and pg.locator('.tile:visible').count() == 0; shot(pg, 'A-playlists')
        pg.fill('#q', 'ete'); assert pg.locator('.card:visible').count() == 1; pg.wait_for_timeout(450); s = sent(pg); assert s['t'] == 'search' and s['q'] == 'ete'
        on(pg, dict(t='found', n=s['n']-1, items=SONGS)); assert pg.locator('#songs .song').count() == 0
        on(pg, dict(t='found', n=s['n'], items=SONGS[:3], artists=[dict(id='artist.9', name='Léa Morel', img=IMG+'3'), dict(id='artist.8', name='Anton Vire', img=IMG+'4')], albums=[dict(id=f'album.{i}', name='Disque '+str(i), artist='Léa Morel', img=IMG+str(i)) for i in range(5)])); assert pg.locator('#songs .song').count() == 3; shot(pg, 'recherche')
        pg.click('#artists .card >> nth=0'); assert pg.evaluate('sent.slice(-2)') == [dict(t='albums', id='artist.9'), dict(t='tracks', id='artist.9')]
        on(pg, dict(t='albums', id='artist.9', items=[dict(id=f'album.{i}', name='Disque '+str(i), artist='x', img=IMG+str(i)) for i in range(5)])); on(pg, {'t': 'tracks', 'id': 'artist.9', 'from': 0, 'items': SONGS, 'more': False}); shot(pg, 'artiste')
        pg.click('#discs .card >> nth=2'); assert sent(pg) == dict(t='tracks', id='album.2'); pg.click('#plBack'); assert pg.inner_text('#plName') == 'Léa Morel'; pg.click('#plBack')
        pg.keyboard.press('Escape'); assert pg.locator('.card:visible').count() == 7
        pg.keyboard.press('Escape'); assert pg.locator('.tile:visible').count() == 6; pg.click('.tile >> nth=1'); assert sent(pg) == dict(t='tracks', id='p.1')
        T = lambda f, i, m: on(pg, {'t': 'tracks', 'id': 'p.1', 'from': f, 'items': i, 'more': m}); T(0, SONGS[:2], True); T(0, SONGS[:2], True); T(2, SONGS[2:], True); T(6, [], False); assert pg.locator('#tracks .song').count() == 6
        shot(pg, 'titres'); pg.click('#tracks .song >> nth=3'); assert sent(pg) == dict(t='play', id='p.1', name='Nuit blanche', track='i.3')
        on(pg, dict(t='open', settings=True)); shot(pg, 'reglages')
        pg.locator('#dc').evaluate('e=>e.click()'); assert 'Application ID' in pg.inner_text('#toast') and not pg.is_checked('#dc')
        pg.fill('#dcId', '12ab3456789012345678'); pg.locator('#dc').evaluate('e=>e.click()'); assert sent(pg) == dict(t='setDiscord', on=True, id='123456789012345678')
        on(pg, {**CFG, 'discord': True, 'discordId': '123456789012345678', 'discordSays': 'closed'}); assert 'pas ouvert' in pg.inner_text('#dcSays'); on(pg, CFG)
        pg.locator('#links button >> nth=1').scroll_into_view_if_needed(); shot(pg, 'credits'); pg.click('#links button >> nth=1'); assert sent(pg) == dict(t='openLink', n=1)
        on(pg, {**STATE, 'fav': False}); pg.locator('#fav').evaluate('e=>e.click()'); assert sent(pg) == dict(t='favorite', id='i.1', on=True)
        on(pg, {**STATE, 'fav': True}); assert pg.locator('#fav').get_attribute('aria-pressed') == 'true'; on(pg, {**STATE, 'fav': None}); assert pg.locator('#fav').get_attribute('hidden') is not None
        # clic droit, file d'attente, raccourcis, mise à jour
        on(pg, dict(t='playlists', items=[{**p, 'edit': i < 3} for i, p in enumerate(LISTS)])); on(pg, dict(t='open', settings=False)); pg.click('#next'); assert sent(pg) == dict(t='queue')
        on(pg, dict(t='queue', items=[{**x, 'ok': True, 'n': 7 + i, 'link': 'https://music.apple.com/fr/song/1'} for i, x in enumerate(SONGS)])); assert pg.locator('#ahead .song').count() == 6; shot(pg, 'file')
        pg.click('#ahead .song >> nth=1', button='right'); assert pg.locator('#menu button').count() == 4; pg.keyboard.press('Escape'); assert pg.locator('#menu').is_hidden() and pg.locator('#queue').is_visible()
        pg.click('#ahead .song >> nth=2', button='right'); assert pg.locator('#menu button').count() == 5; shot(pg, 'menu'); pg.click('#menu button >> nth=0'); assert sent(pg) == dict(t='playNext', id='i.2')
        pg.hover('#ahead .song >> nth=3'); shot(pg, 'points'); pg.evaluate('sent.length=0'); pg.click('#ahead .song >> nth=3 >> .dots'); assert pg.locator('#menu button').count() == 5 and pg.evaluate('sent.length') == 0; pg.keyboard.press('Escape')
        pg.locator('#ahead .song >> nth=0').dispatch_event('auxclick', dict(button=2)); assert pg.locator('#menu button').count() == 5; pg.keyboard.press('Escape')
        pg.click('#ahead .song >> nth=5', button='right'); pg.click('#menu button >> nth=1'); assert pg.locator('#menu button').count() == 3 and pg.locator('#menu').text_content().count('Nuit'); shot(pg, 'menu2'); pg.click('#menu button >> nth=1'); assert sent(pg) == dict(t='addTo', id='i.5', to='p.1', name='Nuit blanche'); assert pg.locator('#menu').is_hidden()
        on(pg, dict(t='done', msg='Added to {name}.', name='Nuit blanche')); assert 'Nuit blanche' in pg.locator('#toast').text_content()
        pg.click('#ahead .song >> nth=2'); assert sent(pg) == dict(t='jump', n=9, id='i.2'); on(pg, {**STATE, 'id': 'i.2'}); assert sent(pg) == dict(t='queue'); on(pg, STATE)
        on(pg, {**CFG, 'shortcuts': True, 'keysTaken': '← →', 'updates': True, 'newer': '1.2'}); on(pg, dict(t='open', settings=True)); assert pg.locator('#newer').is_visible() and '1.2' in pg.locator('#newer').text_content(); shot(pg, 'maj'); pg.click('#getNew'); assert sent(pg) == dict(t='getUpdate')
        pg.locator('#hotList').scroll_into_view_if_needed(); assert '← →' in pg.locator('#keysTaken').text_content(); shot(pg, 'touches'); on(pg, CFG); assert pg.locator('#newer').is_hidden(); on(pg, dict(t='playlists', items=LISTS))
        on(pg, dict(t='open', settings=False)); on(pg, dict(t='playlists', items=[{**p, 'edit': True} for p in LISTS])); pg.click('#more'); shot(pg, 'plus'); assert pg.locator('#menu button').count() == 4; pg.keyboard.press('Escape')
        # nom de l'artiste : sa page, ou le choix s'ils sont plusieurs ; le retour ramène au titre
        pg.click('#artist'); assert sent(pg) == dict(t='artist', id='i.1'); on(pg, dict(t='artist', id='i.1', items=[dict(id='artist.9', name='Léa Morel', img='')])); assert pg.locator('#plName').text_content() == 'Léa Morel' and pg.locator('#playlist').is_visible(); pg.click('#plBack'); assert pg.locator('#now').is_visible()
        pg.click('#artist'); on(pg, dict(t='artist', id='i.1', items=[dict(id='artist.9', name='Léa Morel', img=''), dict(id='artist.8', name='Anton Vire', img='')])); assert pg.locator('#menu button').count() == 2; shot(pg, 'choix'); pg.click('#menu button >> nth=1'); assert pg.locator('#plName').text_content() == 'Anton Vire'; pg.keyboard.press('Escape'); assert pg.locator('#now').is_visible()
        # nom du son : son album ; une réponse tardive pour l'artiste ne compte pas
        pg.click('#name'); assert sent(pg) == dict(t='album', id='i.1'); on(pg, dict(t='artist', id='i.1', items=[dict(id='artist.9', name='Non', img='')])); assert pg.locator('#now').is_visible()
        on(pg, dict(t='album', id='i.1', items=[dict(id='album.5', name='Ville basse', img=IMG+'2')])); assert pg.locator('#plName').text_content() == 'Ville basse' and sent(pg) == dict(t='tracks', id='album.5')
        on(pg, {'t': 'tracks', 'id': 'album.5', 'from': 0, 'items': [{**SONGS[1], 'id': '77', 'link': STATE['link']}, SONGS[0]], 'more': False}); assert pg.locator('#tracks .song.on').count() == 1; pg.click('#plBack'); assert pg.locator('#now').is_visible()
        # nom de la playlist en haut : on y retourne, au titre en cours ; une radio n'a rien à montrer
        pg.click('#from'); assert sent(pg) == dict(t='tracks', id='p.1') and pg.inner_text('#plName') == 'Nuit blanche'
        on(pg, {'t': 'tracks', 'id': 'p.1', 'from': 0, 'items': [{**SONGS[0], 'id': f'x.{i}'} for i in range(60)] + [SONGS[1]], 'more': False}); pg.wait_for_timeout(200); y = pg.locator('#tracks .song.on').bounding_box()['y']; assert 100 < y < 540, y
        pg.click('#plBack'); assert pg.locator('#now').is_visible(); on(pg, {**STATE, 'context': dict(id='ra.1', name='Radio')}); assert pg.locator('#from').is_disabled(); on(pg, {**STATE, 'context': None}); assert pg.locator('#from').is_disabled(); on(pg, STATE); pg.hover('#from'); shot(pg, 'haut'); assert pg.locator('#nowFind').bounding_box()['y'] == 12, 'le panneau a glissé'
        # page « Toi »
        pg.evaluate("youAt=0;sent.length=0"); pg.click('#lib'); assert pg.evaluate("sent.filter(m=>m.t==='me').length") == 1; pg.click('#you'); assert pg.evaluate("sent.filter(m=>m.t==='me').length") == 1 and 'Chargement' in pg.inner_text('#meMsg')
        disc = lambda k, n, i: dict(id=f'{k}{i}', name=n, artist='Léa Morel', img=IMG+str(i))
        on(pg, dict(t='me', profile=dict(name='Léa <b>M</b>', handle='lea', img=IMG+'3', link='https://music.apple.com/profile/lea')))
        on(pg, dict(t='me', replay=[dict(id='pl.rp-0', name='Replay All Time', artist='', img=IMG+'0')] + [dict(id=f'pl.rp-{y}', name=f'Replay {y}', artist='', img=IMG+str(y % 6)) for y in range(2026, 2018, -1)], added=[disc('album.', 'Neuf', i) for i in range(3)], recent=[dict(id='artist.4', name='Anton Vire', artist='', img=IMG+'4'), dict(id='p.4', name='Concentration', artist='', img=IMG+'4')] + [disc('album.', 'Disque', i) for i in range(4)], rows=[dict(title='Doublon', items=[disc('album.', 'Disque', i) for i in range(4)]), dict(title='Artistes préférés', items=[dict(id=f'ra.{i}', name=n, artist='', img=IMG+str(i)) for i, n in enumerate(['Léa Morel', 'Anton Vire', 'Les Lampadaires', 'Mina'])]), dict(title='Fait pour toi', items=[disc('pl.pm-', 'Mix', i) for i in range(4)])]))
        on(pg, dict(t='me', done=True)); assert pg.locator('#shelves .tri .card').count() == 9 and pg.inner_text('#whoHandle') == '@lea' and pg.inner_text('#whoName') == 'Léa <b>M</b>' and pg.inner_text('#meMsg') == ''; shot(pg, 'toi')
        pg.click('#shelves .tri .card >> nth=0'); assert sent(pg) == dict(t='tracks', id='pl.rp-0'); pg.click('#plBack'); assert pg.locator('#me').is_visible(); pg.keyboard.press('Escape'); assert pg.locator('#library').is_visible(); assert pg.inner_text('.tile >> nth=0') == 'Concentration' and 'Doublon' not in pg.inner_text('#home'); shot(pg, 'accueil')
        bx = pg.locator('#home .strip >> nth=0').bounding_box(); n = pg.evaluate('sent.length'); pg.mouse.move(bx['x']+250, bx['y']+40); pg.mouse.down(); pg.mouse.move(bx['x']+60, bx['y']+42, steps=6); pg.mouse.up(); pg.wait_for_timeout(120)
        assert pg.evaluate("document.querySelector('#home .strip').scrollLeft") > 100 and pg.evaluate('sent.length') == n and pg.locator('#library').is_visible(); pg.evaluate("document.querySelector('#home .strip').scrollLeft=0")
        assert len({round(c['y']) for c in [pg.locator('#home .strip >> nth=0 >> .card').nth(i).bounding_box() for i in range(3)]}) == 1; shot(pg, 'accueil')
        # un rayon qui arrive ne recharge pas les pochettes déjà là
        pg.evaluate("window.avant=[...document.querySelectorAll('#home img')]"); on(pg, dict(t='me', added=[disc('album.', 'Tout neuf', i) for i in range(2)])); on(pg, dict(t='me', done=True))
        assert pg.evaluate("avant.length>12 && avant.filter(i=>!i.isConnected).length") <= 3, pg.evaluate("avant.filter(i=>!i.isConnected).length"); assert 'Tout neuf' in pg.inner_text('#home')
        pg.locator('.radio >> nth=1').scroll_into_view_if_needed(); shot(pg, 'accueil2'); pg.click('.radio >> nth=1'); assert sent(pg) == dict(t='play', id='ra.1', name='Anton Vire'); assert pg.locator('#library').is_visible(); pg.keyboard.press('Escape')
        vide = page('panel.html', 360, 640); on(vide, CFG); on(vide, dict(t='status', s='ready')); vide.click('#lib'); vide.click('#you'); on(vide, dict(t='me', done=True)); assert 'rien envoyé' in vide.inner_text('#meMsg'); vide.close()
        on(pg, dict(t='open', settings=True))
        # une grande image qui échoue deux fois : la petite reste, puis la grande arrive
        big = lambda: pg.evaluate("[...document.querySelectorAll('#big img')].filter(i=>i.complete&&i.naturalWidth).map(i=>i.src)")
        on(pg, {**STATE, 'img': IMG+'flaky/1'}); pg.wait_for_timeout(300); assert big() == [IMG+'0'], big()
        pg.wait_for_timeout(3600); assert big() == [IMG+'flaky/1'], big(); assert pg.locator('#big svg').count() == 0
        on(pg, {**STATE, 'img': IMG+'flaky/2', 'thumb': ''}); pg.wait_for_timeout(300); assert pg.locator('#big svg').count() == 1
        pg.wait_for_timeout(3600); assert big() == [IMG+'flaky/2'] and pg.locator('#big svg').count() == 0; on(pg, STATE)
        pg.locator('#float').evaluate('e=>e.click()'); assert sent(pg) == dict(t='setFloat', on=True)
        pg.locator('[name=logo][value=night]').evaluate('e=>e.click()'); assert sent(pg) == dict(t='setLogo', night=True); on(pg, {**CFG, 'nightLogo': True}); pg.locator('.logos').scroll_into_view_if_needed(); shot(pg, 'logo'); on(pg, CFG)
        on(pg, {**CFG, 'discordAsk': False}); assert not pg.locator('#dcId').is_visible(); pg.locator('#dc').evaluate('e=>e.click()'); assert sent(pg)['on'] is True; on(pg, CFG)
        pg.click('#toLook'); shot(pg, 'perso'); pg.click('#tiles button >> nth=2'); v = sent(pg); assert v['t'] == 'setLook' and v['v']['panel'] == '#1f1d47'; shot(pg, 'perso-nuit')
        pg.evaluate('sent.length=0'); pg.fill('[data-pick=accent] input', '#zz'); assert sent(pg) is None
        pg.fill('[data-pick=accent] input', '#00AA88'); assert sent(pg)['v']['accent'] == '#00aa88'
        pg.click('#lookReset'); assert sent(pg)['v'] == CFG['look']; pg.keyboard.press('Escape'); assert pg.locator('#settings').is_visible()
        pg.locator('[value=B]').evaluate('e=>e.click()'); assert sent(pg) == dict(t='setView', v='B')
        on(pg, {**CFG, 'view': 'B', 'dark': False}); pg.click('#setBack'); assert pg.locator('#library').is_visible(); shot(pg, 'B')
        pg.click('#miniOpen'); shot(pg, 'B-titre'); pg.keyboard.press('Escape'); assert pg.locator('#library').is_visible(); pg.keyboard.press('Escape'); assert sent(pg) == dict(t='closePanel')
        on(pg, dict(t='playlists', items=None)); pg.click('#libMsg .cta'); assert sent(pg) == dict(t='playlists')
        on(pg, dict(t='playlists', items=[])); assert 'pas encore' in pg.inner_text('#libMsg')
        on(pg, dict(t='error', msg='<b>non</b>')); assert pg.inner_text('#toast') == '<b>non</b>'
        # Animations coupées dans Windows : le fond doit quand même tout remplir.
        rm = page('panel.html', 360, 640); rm.emulate_media(reduced_motion='reduce'); on(rm, CFG); on(rm, dict(t='status', s='ready')); on(rm, STATE); rm.wait_for_timeout(300); assert rm.locator('#bg img').bounding_box()['height'] > 700; rm.close()
        # Petit écran : tout reste visible.
        pg.set_viewport_size(dict(width=360, height=536)); pg.click('#miniOpen'); pg.wait_for_timeout(400); assert pg.locator('#lib').bounding_box()['y'] < 500; assert pg.locator('#big').bounding_box()['height'] > 120
        br = page('bar.html', 170, 48); on(br, CFG); on(br, dict(t='status', s='ready')); on(br, STATE); assert br.inner_text('#name') == 'Dernier métro'
        br.evaluate("document.body.style.background='#202020'"); shot(br, 'barre'); br.hover('#open', position=dict(x=15, y=20)); shot(br, 'barre-survol'); br.click('#next'); assert sent(br) == dict(t='next')
        br.click('#open', position=dict(x=15, y=20)); assert sent(br) == dict(t='togglePanel')
        br.mouse.move(50, 20); br.mouse.down(); br.mouse.move(15, 20, steps=4); br.mouse.up(); assert sent(br) == dict(t='dragEnd'); assert not any(m['t'] == 'togglePanel' for m in br.evaluate('sent.slice(-3)'))
        br.click('#open', position=dict(x=15, y=20)); assert sent(br) == dict(t='togglePanel')
        L = lambda n, w=170, **k: (br.set_viewport_size(dict(width=w, height=48)), on(br, {**CFG, 'look': {**CFG['look'], **k}}), shot(br, n))
        L('b1'); L('b2', 200, back='cover', opacity=90, radius=10, progress=True); L('b3', 230, back='color', color='#15152b', opacity=90, radius=12, controls='always'); L('b4', back='color', color='#bfe8d4', opacity=95, radius=20, round=True); L('b5', 132, title=False, artist=False, controls='always')
        br.mouse.wheel(0, -100); br.wait_for_timeout(50); assert sent(br) == dict(t='volume', v=.65); on(br, CFG)
        br.set_viewport_size(dict(width=40, height=48)); assert not br.locator('#name').is_visible(); shot(br, 'barre-seule')
        en = page('panel.html', 360, 640, 'en'); on(en, CFG); on(en, dict(t='status', s='ready')); on(en, STATE); on(en, dict(t='playlists', items=LISTS)); shot(en, 'en-A')
        on(en, dict(t='open', settings=True)); shot(en, 'en-settings'); on(en, dict(t='error', msg='Couldn’t play {name}.', name='X')); assert en.inner_text('#toast') == 'Couldn’t play X.'
        on(pg, dict(t='error', msg='Couldn’t play {name}.', name='X')); assert pg.inner_text('#toast') == 'Impossible de lire X.'
        import re; seen = en.content() + en.evaluate("[...document.querySelectorAll('[aria-label],[title],[placeholder]')].map(e=>[e.title,e.placeholder,e.ariaLabel]).join()")
        fr = pg.evaluate('Object.entries(FR)'); assert not [f for e, f in fr if e != f and len(f) > 6 and re.search(r'>\s*' + re.escape(f) + r'\s*<', seen)]
        assert pg.evaluate('Object.keys(FR).sort().join()===Object.keys(ES).sort().join()')
        es = page('panel.html', 360, 640, 'es'); on(es, {**CFG, 'lang': 'es'}); on(es, dict(t='status', s='ready')); on(es, STATE); on(es, dict(t='open', settings=True)); assert es.is_checked('[name=lang][value=es]'); es.locator('#lg').scroll_into_view_if_needed(); shot(es, 'es-settings')
        es.locator('[name=lang][value=fr]').evaluate('e=>e.click()'); assert sent(es) == dict(t='setLang', v='fr'); es.click('#toLook'); shot(es, 'es-look')
        keys = {e for e, _ in fr}; src = ''.join((ROOT/'ui'/n).read_text() for n in ('panel.js', 'bar.js', 'engine.js'))
        used = set(re.findall(r"(?:tr|fail)\('([^']+)'", src)); assert used <= keys, used - keys
        # Discord actif d'office : prévenu une fois, panneau ouvert, et on peut couper.
        d = page('panel.html', 360, 640); C = {**CFG, 'discord': True, 'discordAsk': False, 'discordTold': False}; on(d, C); on(d, dict(t='status', s='ready')); on(d, STATE); d.evaluate('sent.length=0')
        assert not d.locator('#note').is_visible(); on(d, dict(t='open', settings=False)); assert d.locator('#note').is_visible() and sent(d) == dict(t='discordTold'); shot(d, 'note')
        d.click('#noteOff'); assert not d.locator('#note').is_visible() and sent(d) == dict(t='setDiscord', on=False, id=''); on(d, dict(t='open', settings=False)); assert not d.locator('#note').is_visible()
        # Mise à jour en un clic : proposée, en cours, impossible (retour au téléchargement).
        u = page('panel.html', 360, 640); N = {**CFG, 'updates': True, 'newer': '1.5', 'direct': True}; on(u, dict(t='status', s='ready')); on(u, STATE); on(u, N); on(u, dict(t='open', settings=True))
        assert u.inner_text('#getNew') == 'Mettre à jour' and 'redémarrer' in u.inner_text('#newHow'); shot(u, 'maj14'); u.click('#getNew'); assert sent(u) == dict(t='getUpdate')
        on(u, {**N, 'updating': True}); assert u.locator('#getNew').is_disabled() and u.inner_text('#getNew') == 'Mise à jour…'
        on(u, {**N, 'direct': False}); assert u.inner_text('#getNew') == 'Télécharger' and u.inner_text('#newHow') == ''
        # Par-dessus un jeu : une croix, et le clavier demandé seulement pour écrire.
        assert u.locator('#game').is_hidden(); on(u, dict(t='open', settings=False, game=True)); assert u.locator('#game').is_visible(); shot(u, 'jeu')
        q = u.evaluate('sent.length'); u.click('#now .toggle'); assert u.evaluate("n=>sent.slice(n).some(m=>m.t==='typing')", q) is False
        u.click('#nowFind'); assert u.evaluate("sent.some(m=>m.t==='typing')") and u.locator('#library').is_visible(); shot(u, 'jeu2'); u.click('#gameX'); assert sent(u) == dict(t='closePanel')
        on(u, dict(t='open', settings=False)); q = u.evaluate('sent.length'); u.click('#q'); assert u.evaluate("n=>sent.slice(n).some(m=>m.t==='typing')", q) is False and u.locator('#game').is_hidden(); u.close()
        # Désinstaller : jamais sans confirmation.
        u = page('panel.html', 360, 640); on(u, CFG); on(u, dict(t='status', s='ready')); on(u, STATE); on(u, dict(t='open', settings=True)); n = "sent.some(m=>m.t==='uninstall')"
        u.click('#bye'); assert u.locator('#sure').is_visible() and not u.evaluate(n); shot(u, 'desinstaller'); u.keyboard.press('Escape'); assert u.locator('#sure').is_hidden() and u.locator('#settings').is_visible()
        u.click('#bye'); u.click('#byeNo'); assert u.locator('#sure').is_hidden() and not u.evaluate(n); u.click('#bye'); u.click('#byeYes'); assert u.evaluate(n); u.close()
        # Première fois : Windows d'abord, Discord seulement après la réponse. Un non est respecté.
        w = page('panel.html', 360, 640); on(w, {**C, 'askStartup': True}); on(w, dict(t='status', s='ready')); on(w, STATE); assert w.locator('#boot').is_hidden(); on(w, dict(t='open', settings=False)); assert w.locator('#boot').is_visible() and w.locator('#note').is_hidden() and not w.evaluate("sent.some(m=>m.t==='discordTold')"); shot(w, 'demarrage')
        w.click('#bootYes'); assert w.evaluate("sent.some(m=>m.t==='setAutostart'&&m.on===true)") and w.locator('#boot').is_hidden() and w.locator('#note').is_visible(); w.click('#noteOk'); on(w, dict(t='open', settings=False)); assert w.locator('#boot').is_hidden(); w.close()
        w = page('panel.html', 360, 640); on(w, {**CFG, 'askStartup': True}); on(w, dict(t='open', settings=False)); assert w.locator('#boot').is_hidden(); on(w, dict(t='status', s='ready')); w.click('#bootNo'); assert w.evaluate("sent.some(m=>m.t==='setAutostart'&&m.on===false)"); on(w, {**CFG, 'askStartup': False}); assert w.locator('#boot').is_hidden(); w.close()
        b.close(); assert not errs, errs; print('interface : OK')
main()
