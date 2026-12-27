//! Statut Discord « Écoute … ». Parle à l'app Discord du PC par son canal local, sans compte ni mot de passe.
use serde_json::{json, Value};
use std::{
    io::{self, Read, Write},
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub name: String,
    pub artist: String,
    pub img: String,
    /// Pages du titre et de l'artiste sur Apple Music ; vides quand il n'y en a pas.
    pub link: String,
    pub artist_link: String,
    /// Début et fin, en millisecondes depuis 1970.
    pub start: i64,
    pub end: i64,
}

impl Song {
    /// Tiré de l'état du lecteur. Rien si rien ne joue.
    pub fn from_state(s: &Value) -> Option<Self> {
        if s["active"] != true || s["playing"] != true || s["loading"] == true {
            return None;
        }
        let start = s["at"].as_i64()? - (s["pos"].as_f64()? * 1000.0) as i64;
        let img = s["img"].as_str().unwrap_or("");
        Some(Self {
            name: s["name"].as_str()?.into(),
            artist: s["artist"].as_str().unwrap_or("").into(),
            img: if img.starts_with("https://") && img.len() <= 256 { img.into() } else { String::new() },
            link: page(&s["link"]),
            artist_link: page(&s["artistLink"]),
            start,
            end: start + s["dur"].as_i64().unwrap_or(0) * 1000,
        })
    }
    /// Même titre au même endroit, à deux secondes près : rien à renvoyer.
    fn same(&self, o: &Self) -> bool {
        self.name == o.name && self.artist == o.artist && self.img == o.img && self.link == o.link && self.artist_link == o.artist_link && (self.start - o.start).abs() < 2000 && (self.end - o.end).abs() < 2000
    }
}

/// Une adresse d'Apple Music que Discord accepte (256 caractères au plus), sinon rien.
fn page(v: &Value) -> String {
    v.as_str().filter(|u| u.starts_with("https://music.apple.com/") && u.len() <= 256).unwrap_or("").into()
}

/// Discord veut entre 2 et 128 caractères.
fn text(s: &str) -> String {
    let mut t: String = s.chars().take(127).collect();
    while t.chars().count() < 2 {
        t.push('\u{200b}');
    }
    t
}

fn activity(s: &Song) -> Value {
    // status_display_type 1 : la liste de membres montre l'artiste (2 montrerait le titre).
    let by = if s.artist.is_empty() { 2 } else { 1 };
    let mut a = json!({ "type": 2, "status_display_type": by, "details": text(&s.name), "timestamps": { "start": s.start } });
    if !s.artist.is_empty() {
        a["state"] = text(&s.artist).into();
        if !s.artist_link.is_empty() {
            a["state_url"] = s.artist_link.clone().into();
        }
    }
    if s.end > s.start {
        a["timestamps"]["end"] = s.end.into();
    }
    if !s.img.is_empty() {
        a["assets"] = json!({ "large_image": s.img });
        if !s.link.is_empty() {
            a["assets"]["large_url"] = s.link.clone().into();
        }
    }
    if !s.link.is_empty() {
        a["details_url"] = s.link.clone().into();
    }
    a
}

fn send(pipe: &mut impl Write, op: u32, body: &Value) -> io::Result<()> {
    let b = body.to_string();
    let mut m = Vec::with_capacity(8 + b.len());
    m.extend(op.to_le_bytes());
    m.extend((b.len() as u32).to_le_bytes());
    m.extend(b.as_bytes());
    pipe.write_all(&m)
}
/// Lit jusqu'à la réponse, en répondant aux « ping ».
fn answer(pipe: &mut (impl Read + Write)) -> io::Result<Value> {
    loop {
        let mut h = [0; 8];
        pipe.read_exact(&mut h)?;
        let op = u32::from_le_bytes(h[..4].try_into().unwrap());
        let len = u32::from_le_bytes(h[4..].try_into().unwrap()) as usize;
        if len > 1 << 20 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut b = vec![0; len];
        pipe.read_exact(&mut b)?;
        let v: Value = serde_json::from_slice(&b).unwrap_or(Value::Null);
        match op {
            1 => return Ok(v),
            3 => send(pipe, 4, &v)?,
            // Fermé par Discord : le numéro d'app est refusé.
            2 => return Err(io::Error::new(io::ErrorKind::PermissionDenied, "refusé")),
            _ => {}
        }
    }
}

pub fn hello(pipe: &mut (impl Read + Write), id: &str) -> io::Result<()> {
    send(pipe, 0, &json!({ "v": 1, "client_id": id }))?;
    answer(pipe).map(drop)
}
pub fn show(pipe: &mut (impl Read + Write), song: Option<&Song>, nonce: u64) -> io::Result<()> {
    let args = json!({ "pid": std::process::id(), "activity": song.map(activity) });
    send(pipe, 1, &json!({ "cmd": "SET_ACTIVITY", "args": args, "nonce": nonce.to_string() }))?;
    answer(pipe).map(drop)
}

#[derive(Default)]
pub struct Want {
    /// Numéro d'app ; vide quand le statut est coupé.
    pub id: String,
    pub song: Option<Song>,
}

/// Boucle du fil Discord. `said` reçoit « on », « closed » (Discord pas ouvert) ou « refused ».
pub fn run<P: Read + Write>(want: &Receiver<Want>, open: impl Fn() -> Option<P>, mut said: impl FnMut(&'static str)) {
    // Discord accepte cinq changements par 20 secondes.
    const PACE: Duration = Duration::from_secs(4);
    const RETRY: Duration = Duration::from_secs(15);
    let (mut now, mut pipe, mut shown, mut used) = (Want::default(), None::<P>, None::<Song>, String::new());
    let (mut next, mut nonce, mut fresh) = (Instant::now(), 0, false);
    loop {
        match want.recv_timeout(Duration::from_millis(500)) {
            Ok(w) => now = w,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        while let Ok(w) = want.try_recv() {
            now = w;
        }
        if now.id != used {
            // Fermer le canal efface aussi le statut.
            (pipe, used, next, fresh) = (None, now.id.clone(), Instant::now(), true);
        }
        if used.is_empty() || Instant::now() < next {
            continue;
        }
        let Some(p) = pipe.as_mut() else {
            match open().map(|mut p| hello(&mut p, &used).map(|()| p)) {
                Some(Ok(p)) => {
                    (pipe, shown, fresh) = (Some(p), None, true);
                    said("on");
                }
                Some(Err(e)) => {
                    said(if e.kind() == io::ErrorKind::PermissionDenied { "refused" } else { "closed" });
                    next = Instant::now() + RETRY;
                }
                None => {
                    said("closed");
                    next = Instant::now() + RETRY;
                }
            }
            continue;
        };
        let same = match (&now.song, &shown) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        };
        if same && !(fresh && now.song.is_some()) {
            continue;
        }
        nonce += 1;
        if show(p, now.song.as_ref(), nonce).is_ok() {
            (shown, fresh, next) = (now.song.clone(), false, Instant::now() + PACE);
        } else {
            (pipe, next) = (None, Instant::now() + RETRY);
            said("closed");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::VecDeque, sync::{mpsc, Arc, Mutex}, thread};

    /// Faux Discord : note ce qu'on lui écrit, répond ce qu'on a prévu.
    #[derive(Clone, Default)]
    struct Fake(Arc<Mutex<(Vec<u8>, VecDeque<u8>)>>);
    impl Fake {
        fn reply(&self, op: u32) {
            let mut v = vec![];
            send(&mut v, op, &json!({ "ok": 1 })).unwrap();
            self.0.lock().unwrap().1.extend(v);
        }
        fn got(&self) -> Vec<(u32, Value)> {
            let g = self.0.lock().unwrap();
            let (mut b, mut out) = (&g.0[..], vec![]);
            while b.len() >= 8 {
                let n = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
                out.push((u32::from_le_bytes(b[..4].try_into().unwrap()), serde_json::from_slice(&b[8..8 + n]).unwrap()));
                b = &b[8 + n..];
            }
            out
        }
    }
    impl Write for Fake {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().0.extend(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    impl Read for Fake {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            let mut g = self.0.lock().unwrap();
            let n = b.len().min(g.1.len());
            for x in &mut b[..n] {
                *x = g.1.pop_front().unwrap();
            }
            Ok(n)
        }
    }
    fn state() -> Value {
        json!({ "active": true, "playing": true, "loading": false, "name": "É", "artist": "Léa", "img": "https://x/1.jpg", "link": "https://music.apple.com/fr/song/1", "artistLink": "https://music.apple.com/fr/artist/lea/2", "pos": 10.5, "at": 1_000_000, "dur": 200 })
    }

    #[test]
    fn song_from_state() {
        let s = Song::from_state(&state()).unwrap();
        assert_eq!((s.start, s.end), (989_500, 1_189_500));
        let a = activity(&s);
        assert_eq!((&a["type"], &a["state"], &a["assets"]["large_image"]), (&json!(2), &json!("Léa"), &json!("https://x/1.jpg")));
        assert_eq!(a["details"].as_str().unwrap().chars().count(), 2);
        assert_eq!((&a["details_url"], &a["state_url"], &a["assets"]["large_url"], &a["status_display_type"]),
            (&json!("https://music.apple.com/fr/song/1"), &json!("https://music.apple.com/fr/artist/lea/2"), &json!("https://music.apple.com/fr/song/1"), &json!(1)));
        // Une adresse qui n'est pas d'Apple Music n'est jamais envoyée ; un fichier perso n'en a pas.
        let mut other = state();
        (other["link"], other["artistLink"]) = ("https://ailleurs.test/".into(), "".into());
        let o = activity(&Song::from_state(&other).unwrap());
        assert!(o.get("details_url").is_none() && o.get("state_url").is_none() && o["assets"].get("large_url").is_none());
        let mut p = state();
        p["playing"] = false.into();
        assert_eq!(Song::from_state(&p), None);
    }
    #[test]
    fn talks_to_discord() {
        let (tx, rx) = mpsc::channel();
        let fake = Fake::default();
        // Un « ping » s'intercale avant la vraie réponse.
        for op in [1, 3, 1] {
            fake.reply(op);
        }
        let (f, said) = (fake.clone(), Arc::new(Mutex::new(vec![])));
        let s2 = said.clone();
        let t = thread::spawn(move || run(&rx, || Some(f.clone()), |s| s2.lock().unwrap().push(s)));
        tx.send(Want { id: "42".into(), song: Song::from_state(&state()) }).unwrap();
        thread::sleep(Duration::from_millis(1400));
        drop(tx);
        t.join().unwrap();
        let g = fake.got();
        assert_eq!(g[0], (0, json!({ "v": 1, "client_id": "42" })));
        assert_eq!(g[1].1["cmd"], "SET_ACTIVITY");
        assert_eq!(g[2].0, 4);
        assert_eq!(g.len(), 3);
        assert_eq!(*said.lock().unwrap(), ["on"]);
    }
    #[test]
    fn refused_id() {
        let mut f = Fake::default();
        f.reply(2);
        assert_eq!(hello(&mut f, "x").unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    }
}
