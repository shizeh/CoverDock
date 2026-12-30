"""Moteur contre un faux MusicKit. Lancer : python3 tests/engine_test.py"""
import json, pathlib
from playwright.sync_api import sync_playwright
ROOT = pathlib.Path(__file__).parent.parent
FAKE = r'''
window.__coverdockStart={volume:0.3,last:null}; window.sent=[]; window.ipc={postMessage:m=>sent.push(JSON.parse(m))};
const L={}; const T=n=>Array.from({length:n},(_,i)=>({id:'i.'+i,attributes:{name:'Titre '+i,artistName:'X',durationInMillis:60000,playParams:{},artwork:{url:'https://a/{w}x{h}{c}.{f}'}}}));
window.lib=T(250); window.fails=0; window.slow=0;
window.mk={isAuthorized:false,nowPlayingItem:null,nowPlayingItemIndex:-1,playbackState:0,currentPlaybackTime:0,currentPlaybackDuration:0,shuffleMode:0,repeatMode:0,volume:1,storefrontId:'fr',queue:{items:[]},calls:[],
 set ps(v){this.playbackState=v;(L.playbackStateDidChange||[]).forEach(f=>f())}, addEventListener(e,f){(L[e]??=[]).push(f)},
 api:{async music(p,q,o){mk.calls.push([p,q]); const ok=d=>({status:200,data:d}), no=s=>({status:s,data:{errors:[{}]}});
  if(p.startsWith('/v1/me/ratings/')){const v=(window.rated??=new Set(['77'])).has(q.ids); return v?ok({data:[{attributes:{value:1}}]}):no(404)}
  if(p==='/v1/me/favorites'){const id=q['ids[songs]']||q['ids[library-songs]']; if(!o||!['POST','DELETE'].includes(o.method)) return no(405); if(window.favko) return no(403); rated[o.method==='POST'?'add':'delete'](id); if(window.favempty) throw new SyntaxError('empty'); return {status:202}}
  if(o?.method==='POST'&&p.endsWith('/tracks')){ if(p.includes('p.ferme')) return no(403); (window.put??=[]).push([p,o.body]); return {status:204} }
  const R=(id,name)=>({id,type:'playlists',attributes:name&&{name,artwork:{url:'https://a/{w}x{h}{c}.{f}'}}});
  if(p==='/v1/me/social-profile') return window.nome?no(403):ok({data:[{type:'social-profiles',attributes:{name:'Moi',handle:'moi',url:'https://music.apple.com/profile/moi'}}]});
  if(p==='/v1/me/music-summaries/search') return window.nome||q.period!=='year'&&!window.tout?no(400):window.tout?ok({data:[{id:'all-time',type:'music-summaries',relationships:{playlist:{data:[R('pl.rp-all','Replay All Time')]}}},{id:'year-2025',type:'music-summaries',relationships:{playlist:{data:[R('pl.rp-2025','Replay 2025')]}}}]}):ok({results:{'music-summaries':{data:[2024,2025].map(y=>({id:'year-'+y,type:'music-summaries',relationships:{playlist:{data:[R('pl.rp-'+y,y===2024?'':'Replay '+y)]}}}))}}});
  if(p==='/v1/catalog/fr/playlists/pl.rp-2024') return ok({data:[R('pl.rp-2024','Replay 2024')]});
  if(p==='/v1/me/recommendations/r1/contents') return ok({data:[R('pl.rp-all','Replay All Time'),R('pl.rp-2023','Replay 2023')]});
  if(p==='/v1/me/recommendations') return window.nome?no(403):q.name?no(400):ok({data:[{attributes:{title:{stringForDisplay:'Replay'}},relationships:{contents:{next:'/v1/me/recommendations/r1/contents?offset=1',data:[R('pl.rp-2025','Replay 2025')]}}},{attributes:{title:{stringForDisplay:'Pour toi'}},relationships:{contents:{data:[R('pl.pm-1','Mix'),{id:'8',type:'albums',attributes:{name:'Al'}},{id:'ra.1',type:'stations',attributes:{name:'Radio'}}]}}}]});
  if(p==='/v1/me/recent/played') return window.nome?no(403):q.limit>10?no(400):ok({data:q.offset?[]:[{id:'l.3',type:'library-albums',attributes:{name:'Mien'}},{id:'ra.2',type:'stations',attributes:{name:'R'}}]});
  if(p==='/v1/me/library/recently-added') return window.nome?no(403):ok({data:[{id:'p.8',type:'library-playlists',attributes:{name:'Neuve'}}]});
  if(p.endsWith('/songs/77/albums')) return ok({data:[{id:'55',type:'albums',attributes:{name:'Blonde'}}]}); if(p==='/v1/me/library/songs/i.7/albums') return ok({data:[{id:'l.9',type:'library-albums',attributes:{name:'Perso'}}]}); if(p.endsWith('/albums')) return no(404);
  if(p.endsWith('/library/playlists')) return ok({data:[{id:'p.1',attributes:{name:'<b>Une</b>'}},{id:'p.vide',attributes:{name:'Vide'}}]});
  if(p.includes('p.vide')) return no(404);
  if(p.includes('p.ko')) return no(403);
  if(p.includes('/tracks')){ if(window.fails-->0) return no(500); if(q.offset&&window.slow) await new Promise(r=>window.release=r); return ok({data:lib.slice(q.offset,q.offset+q.limit),next:q.offset+q.limit<250?'x':undefined,meta:{total:250}})}
  if(p.endsWith('/77/lyrics')) return ok({data:[{attributes:{ttml:'<tt/>'}}]});
  if(p.includes('lyrics')) return no(p.includes('/88/')?403:404);
  if(p.endsWith('/songs/77/artists')) return ok({data:[{id:'5',attributes:{name:'X',url:'https://music.apple.com/fr/artist/x/5'}},{id:'6',attributes:{name:'Y'}}]}); if(p.endsWith('/artists')) return no(404);
  if(p.endsWith('/view/top-songs')) return ok({data:T(3)}); if(p.includes('/view/')) return ok({data:[{id:'5',attributes:{name:'Disque'}}]});
  return ok({results:{songs:{data:[{id:'77',attributes:{name:'S',artistName:'X Y',playParams:{}}},{id:'78',attributes:{name:'S2',playParams:{}}}]},artists:{data:[{id:'9',attributes:{name:'Artiste'}}]}}})}},
 async setQueue(q){ if(q.station){ mk.calls.push(['station',q.station]); if(q.station==='ra.ko') throw {name:'X'}; mk.queue.items=[{id:'901',attributes:{name:'Radio 1',playParams:{}}}]; mk.nowPlayingItemIndex=0; mk.nowPlayingItem=mk.queue.items[0]; return }mk.calls.push(['setQueue',q.items.length,q.startWith]); mk.queue.items=[...q.items]; mk.nowPlayingItemIndex=q.startWith; mk.nowPlayingItem=q.items[q.startWith]},
 async playNext(q){mk.queue.items.splice(mk.nowPlayingItemIndex+1,0,...q.items)}, async playLater(q){mk.queue.items.push(...q.items)},
 async play(){mk.calls.push('play');mk.ps=2}, async pause(){mk.ps=3}, async skipToNextItem(){mk.calls.push('next')}, async skipToPreviousItem(){mk.calls.push('prev')},
 async seekToTime(s){mk.currentPlaybackTime=s; mk.calls.push(['seek',s])}, async changeToMediaAtIndex(i){mk.calls.push(['change',i]); mk.nowPlayingItemIndex=i; mk.nowPlayingItem=mk.queue.items[i]}};
window.MusicKit={getInstance:()=>window.hide?null:mk};'''
def main():
    with sync_playwright() as p:
        b = p.chromium.launch(); pg = b.new_page(); pg.clock.install()
        pg.route('**/*', lambda r: r.fulfill(body='<p>x', content_type='text/html'))
        pg.add_init_script(FAKE + (ROOT/'ui/engine.js').read_text())
        errs = []; pg.on('pageerror', lambda e: errs.append(str(e)))
        pg.goto('https://music.apple.com/')
        def cmd(**m): pg.evaluate('m=>__coverdock.cmd(m)', m); pg.wait_for_timeout(20)
        def last(t): return pg.evaluate("t=>sent.filter(m=>m.t===t).pop()", t)
        def ev(x): return pg.evaluate(x)
        assert last('hello'); assert last('status')['s'] == 'loading'; assert ev('mk.volume') == 0.3
        pg.clock.run_for(7000); assert last('status')['s'] == 'signedOut'
        ev('mk.isAuthorized=true'); pg.clock.run_for(1500); pg.wait_for_timeout(50)
        assert last('status')['s'] == 'ready'; assert [x['id'] for x in last('playlists')['items']] == ['p.1', 'p.vide']
        cmd(t='toggle'); assert 'playlist' in last('error')['msg']
        pg.evaluate("window.fails=1"); pg.evaluate("window.got=()=>{const o=[];sent.filter(m=>m.t==='tracks'&&m.id==='p.1'&&m.items).forEach(m=>{if(m.from===0)o.length=0;o.splice(m.from,1e9,...m.items)});return o}")
        cmd(t='tracks', id='p.1'); pg.clock.run_for(600); pg.wait_for_timeout(50)  # une erreur 500, puis ça marche
        assert ev('got().length') == 250 and ev('got()[249].id') == 'i.249'; assert last('tracks')['more'] is False
        assert ev('got()[0].img') == 'https://a/96x96bb.jpg'
        cmd(t='tracks', id='p.vide'); assert last('tracks')['items'] == [] and not last('tracks')['more']
        cmd(t='tracks', id='p.ko'); assert last('tracks')['items'] is None
        n = ev('mk.calls.length'); cmd(t='tracks', id='../x?y'); assert ev('mk.calls.length') == n
        # Un titre se lance sans rien redemander à Apple, avec toute la playlist derrière.
        n = ev('mk.calls.length'); cmd(t='play', id='p.1', name='Une', index=203, track='i.203')
        assert ev(f'mk.calls.slice({n})')[:2] == [['setQueue', 250, 203], 'play']; assert ev('mk.nowPlayingItem.id') == 'i.203'
        s = last('state'); assert s['playing'] and not s['loading'] and s['context']['id'] == 'p.1' and s['name'] == 'Titre 203'; assert last('last')['playlist']['name'] == 'Une'
        # Titre indisponible au milieu : on vise toujours le bon.
        ev('delete lib[5].attributes.playParams'); cmd(t='play', id='p.1', track='i.9'); assert ev('mk.nowPlayingItem.id') == 'i.9'
        cmd(t='toggle'); assert not last('state')['playing']; cmd(t='toggle'); assert last('state')['playing']
        cmd(t='play', id='p.1', shuffle=True); assert last('state')['shuffle'] and ev('mk.shuffleMode') == 1
        cmd(t='play', id='p.1', shuffle=False); assert ev('mk.shuffleMode') == 0 and ev('mk.nowPlayingItem.id') == 'i.0'
        # Longue playlist pas finie de charger : ça démarre tout de suite, la suite arrive après.
        ev('window.slow=1'); pg.clock.run_for(301000); pg.evaluate("__coverdock.cmd({t:'play',id:'p.1',track:'i.3'});0"); pg.wait_for_timeout(50)
        assert ev('mk.nowPlayingItem.id') == 'i.3' and ev('mk.queue.items.length') == 99
        ev('window.slow=0;window.release();0'); pg.clock.run_for(100); pg.wait_for_timeout(50)
        cmd(t='repeat', mode=2); assert last('state')['repeat'] == 2
        cmd(t='volume', v=9); assert ev('mk.volume') == 1
        cmd(t='seek', s=40); cmd(t='prev'); assert ev('mk.currentPlaybackTime') == 0; cmd(t='prev'); assert ev("mk.calls.includes('prev')")
        # Son bloqué : relance toute seule ; pause venue d'ailleurs : on n'insiste pas.
        ev('mk.calls.length=0;mk.ps=9'); pg.clock.run_for(8000); assert ['seek', 0] in ev('mk.calls') and 'play' in ev('mk.calls'); assert 'stuck' in str(ev("sent.filter(m=>m.t==='log')"))
        ev('mk.ps=2'); pg.clock.run_for(2000); ev('mk.calls.length=0;mk.ps=3'); pg.clock.run_for(20000); assert 'play' not in ev('mk.calls'); assert 'elsewhere' in last('log')['m']
        cmd(t='search', n=4, q=' été '); f = last('found'); assert f['n'] == 4 and f['artists'][0]['id'] == 'artist.9' and f['albums'] == []
        cmd(t='albums', id='artist.9'); assert [x['id'] for x in last('albums')['items']] == ['album.5', 'album.5']
        cmd(t='tracks', id='artist.9'); assert ev("mk.calls.filter(c=>c[0]==='/v1/catalog/fr/artists/9/view/top-songs').length") == 1; cmd(t='play', id='artist.9', name='Artiste', track='i.2'); assert last('state')['context']['id'] == 'artist.9'
        # File d'attente : la suite, un saut, « lire ensuite », ajout à une playlist.
        pg.evaluate("__coverdock.cmd({t:'play',id:'p.1',name:'Une',track:'i.50',shuffle:false});0"); pg.wait_for_timeout(50); cmd(t='queue'); qu = last('queue')['items']; assert 0 < len(qu) <= 100 and qu[0]['id'] == 'i.51' and qu[0]['n'] == ev('mk.nowPlayingItemIndex') + 1; k = qu[0]['n']
        cmd(t='jump', n=k+2, id='i.53'); assert ev('mk.nowPlayingItem.id') == 'i.53' and last('queue')['items'][0]['id'] == 'i.54'
        cmd(t='jump', n=3, id='i.70'); assert ev('mk.nowPlayingItem.id') == 'i.70', 'la file a bougé : on suit le titre'
        a = ev("mk.calls.filter(c=>c[0]==='change').length"); cmd(t='jump', n=3, id='zz'); assert ev("mk.calls.filter(c=>c[0]==='change').length") == a
        cmd(t='playNext', id='i.99'); assert last('queue')['items'][0]['id'] == 'i.99' and last('done')['msg'] == 'Plays next.'
        cmd(t='addTo', id='i.7', to='p.2', name='Été'); assert ev('put') == [['/v1/me/library/playlists/p.2/tracks', '{"data":[{"id":"i.7","type":"library-songs"}]}']] and last('done')['name'] == 'Été'
        cmd(t='addTo', id='i.7', to='p.ferme', name='X'); assert last('error')['msg'] == 'Couldn’t add to {name}.'; cmd(t='addTo', id='i.7', to='../x', name='X'); assert ev('put.length') == 1
        cmd(t='search', n=5, q='x'); cmd(t='addTo', id='77', to='p.2', name='Été'); assert '{"id":"77","type":"songs"}' in ev('put')[1][1]
        cmd(t='playSong', id='77'); assert ev('mk.nowPlayingItem.id') == '77' and ev('mk.queue.items.length') == 2
        assert last('state')['link'] == 'https://music.apple.com/fr/song/77'; assert last('state')['artistLink'] == 'https://music.apple.com/fr/artist/x/5'; cmd(t='lyrics'); assert last('lyrics') == dict(t='lyrics', id='77', ttml='<tt/>')
        cmd(t='artist', id='77'); assert [x['id'] for x in last('artist')['items']] == ['artist.5', 'artist.6'] and last('artist')['id'] == '77'
        cmd(t='artist', id='i.7'); print('artiste sans fiche :', last('artist')['id'], last('error'))
        # Album d'un titre, page « Toi », Replay venu de plusieurs endroits, tout refusé.
        cmd(t='album', id='77'); assert last('album')['items'][0]['id'] == 'album.55'; cmd(t='album', id='i.7'); assert last('album')['items'][0]['id'] == 'l.9'
        n = ev("sent.filter(m=>m.t==='album').length"); cmd(t='album', id='i.8'); assert ev("sent.filter(m=>m.t==='album').length") == n and 'album' in last('error')['msg']
        me = lambda k: ev(f"sent.filter(m=>m.t==='me'&&m.{k}).pop()?.{k}")
        cmd(t='me'); pg.wait_for_timeout(100); assert me('done') and me('profile')['name'] == 'Moi'; assert [x['name'] for x in me('replay')] == ['Replay All Time', 'Replay 2025', 'Replay 2024', 'Replay 2023'], me('replay')
        assert [x['id'] for x in me('recent')] == ['l.3', 'ra.2'] and [x['id'] for x in me('added')] == ['p.8'] and [(r['title'], [x['id'] for x in r['items']]) for r in me('rows')] == [('Pour toi', ['pl.pm-1', 'album.8', 'ra.1'])]
        n = ev('mk.calls.length'); cmd(t='me'); assert ev('mk.calls.length') == n and last('me')['replay']
        cmd(t='tracks', id='pl.rp-all'); assert ev("mk.calls.some(c=>c[0]==='/v1/catalog/fr/playlists/pl.rp-all/tracks')"); cmd(t='tracks', id='l.9'); assert ev("mk.calls.some(c=>c[0]==='/v1/me/library/albums/l.9/tracks')")
        keep = "[mk.queue.items,mk.nowPlayingItemIndex,mk.nowPlayingItem]"; ev(f"window.keep={keep};0")
        cmd(t='play', id='ra.1', name='Radio X'); s = last('state'); assert s['playing'] and not s['loading'] and s['name'] == 'Radio 1' and s['context'] == dict(id='ra.1', name='Radio X') and last('last')['playlist']['id'] == 'ra.1'; assert not ev("mk.calls.some(c=>String(c[0]).includes('ra.1/tracks'))")
        cmd(t='play', id='ra.ko', name='KO'); assert last('error')['name'] == 'KO' and not last('state')['loading']
        ev("[mk.queue.items,mk.nowPlayingItemIndex,mk.nowPlayingItem]=keep;0")
        ev('window.tout=1;sent.length=0'); pg.clock.run_for(601000); cmd(t='me'); pg.wait_for_timeout(80); assert [x['id'] for x in me('replay')] == ['pl.rp-all', 'pl.rp-2025']; ev('window.tout=0')
        ev('window.nome=1'); pg.clock.run_for(601000); ev('sent.length=0'); pg.evaluate("__coverdock.cmd({t:'me'});0"); pg.wait_for_timeout(50); pg.clock.run_for(5000); pg.wait_for_timeout(50); assert me('done') and me('replay') == [] and not me('profile') and not last('error'); ev("window.nome=0;last=''"); cmd(t='search', n=6, q='x'); cmd(t='again')
        # Favoris : lu, retiré, remis, refusé par Apple, réponse vide.
        assert last('state')['fav'] is True
        cmd(t='favorite', id='77', on=False); assert last('state')['fav'] is False and last('favorited')['on'] is False and not ev("rated.has('77')")
        ev('window.favko=1'); cmd(t='favorite', id='77', on=True); assert last('state')['fav'] is False and 'favorites' in last('error')['msg']; ev('window.favko=0;window.favempty=1')
        pg.evaluate("__coverdock.cmd({t:'favorite',id:'77',on:true});0"); pg.wait_for_timeout(20); pg.clock.run_for(1100); pg.wait_for_timeout(50); assert last('state')['fav'] is True and last('favorited')['on'] is True and ev("rated.has('77')")
        cmd(t='favorite', id='autre', on=False); assert ev("rated.has('77')")
        ev("mk.nowPlayingItem={id:'i.1',attributes:{playParams:{catalogId:'99'}}}"); cmd(t='lyrics'); assert last('lyrics')['ttml'] == ''
        ev("mk.nowPlayingItem={id:'i.1',attributes:{playParams:{catalogId:'88'}}}"); cmd(t='lyrics'); assert last('lyrics')['ttml'] is None
        cmd(t='play', id='p.ko', name='KO'); assert last('error')['name'] == 'KO'
        ev('mk.isAuthorized=false'); pg.clock.run_for(1500); assert last('status')['s'] == 'signedOut'
        pg.evaluate('sent.length=0'); cmd(t='again'); assert last('status') and last('state')
        assert not errs, errs
        # Site changé : MusicKit introuvable.
        pg2 = b.new_page(); pg2.clock.install(); pg2.route('**/*', lambda r: r.fulfill(body='x', content_type='text/html'))
        pg2.add_init_script(FAKE + 'window.hide=1;' + (ROOT/'ui/engine.js').read_text()); pg2.goto('https://music.apple.com/')
        pg2.clock.run_for(33000); assert pg2.evaluate("sent.filter(m=>m.t==='status').pop().s") == 'broken'
        # au repos : presque aucun message
        n = lambda: ev("sent.filter(m=>m.t==='state').length")
        def advance(sec, playing):
            for _ in range(sec): pg.clock.run_for(1000); ev(f"mk.currentPlaybackTime+={1 if playing else 0};0")
        ev("mk.playbackState=2;mk.nowPlayingItem??=mk.queue.items[0];0"); advance(3, True); a = n(); advance(30, True); print('états en 30 s de lecture :', n() - a); assert n() - a <= 5
        ev('mk.currentPlaybackTime+=40;0'); a = n(); pg.clock.run_for(1100); assert n() > a, 'un saut doit partir tout de suite'
        ev('mk.playbackState=3;0'); advance(3, False); a = n(); advance(60, False); assert n() == a, 'en pause, rien ne part'
        b.close(); print('moteur : OK')
main()
