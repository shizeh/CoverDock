//! Partage des paroles en image : la pochette arrive par ici, l'image finie repart par ici.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            out.push(if i <= c.len() { LETTERS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    for c in text.chunks(4) {
        let mut n = 0u32;
        for i in 0..4 {
            n = n << 6 | c.get(i).map_or(Some(0), |l| LETTERS.iter().position(|x| x == l).map(|p| p as u32))?;
        }
        out.extend_from_slice(&n.to_be_bytes()[1..c.len().max(1)]);
    }
    Some(out)
}

/// L'image dessinée par le panneau : un PNG, de taille raisonnable.
pub fn png(data: &str) -> Option<Vec<u8>> {
    if data.len() > 12 << 20 {
        return None;
    }
    decode(data.strip_prefix("data:image/png;base64,")?).filter(|b| b.starts_with(b"\x89PNG\r\n\x1a\n"))
}

/// Serveur et chemin d'une pochette d'Apple ; rien pour toute autre adresse.
pub fn artwork(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let (host, path) = rest.split_at(rest.find('/')?);
    let clean = |s: &str, more: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || more.contains(c));
    (host.ends_with(".mzstatic.com") && clean(host, ".-") && clean(path, "/.-_%,()=&?+~")).then_some((host, path))
}

/// Un nom de fichier que Windows accepte.
pub fn file_name(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { ' ' } else { c }).take(80).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim_matches(['.', ' ']);
    if s.is_empty() { "CoverDock".into() } else { format!("{s} - CoverDock") }
}

/// La page de rédaction de X, texte déjà rempli. X ne permet à personne d'y joindre l'image.
pub fn post_url(name: &str, artist: &str, link: &str) -> String {
    let mut text = if artist.is_empty() { name.to_owned() } else { format!("{name} · {artist}") };
    if link.starts_with("https://music.apple.com/") {
        text = format!("{text}\n{link}");
    }
    let mut url = String::from("https://x.com/intent/post?text=");
    for b in text.bytes().take(1000) {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { url.push(b as char) } else { url += &format!("%{b:02X}") }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_round_trip() {
        for (b, t) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(encode(b.as_bytes()), t);
            assert_eq!(decode(t).as_deref(), Some(b.as_bytes()));
        }
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&all)), Some(all));
        assert_eq!(decode("Zm9v!"), None);
    }
    #[test]
    fn only_real_pngs_are_saved() {
        let ok = format!("data:image/png;base64,{}", encode(b"\x89PNG\r\n\x1a\n123"));
        assert!(png(&ok).is_some());
        assert!(png(&format!("data:image/png;base64,{}", encode(b"MZ programme"))).is_none());
        assert!(png("data:text/html;base64,PGI+").is_none());
    }
    #[test]
    fn only_apple_artwork_is_fetched() {
        assert_eq!(artwork("https://is1-ssl.mzstatic.com/image/thumb/a/600x600bb.jpg"), Some(("is1-ssl.mzstatic.com", "/image/thumb/a/600x600bb.jpg")));
        for bad in ["http://is1-ssl.mzstatic.com/a", "https://mzstatic.com.pirate.test/a", "https://x@is1-ssl.mzstatic.com/a", "https://pirate.test/.mzstatic.com", "file:///c"] {
            assert_eq!(artwork(bad), None, "{bad}");
        }
    }
    #[test]
    fn names_and_links() {
        assert_eq!(file_name("AC/DC: Live?"), "AC DC Live - CoverDock");
        assert_eq!(file_name("..."), "CoverDock");
        assert_eq!(post_url("É & b", "X", "https://music.apple.com/fr/song/1"), "https://x.com/intent/post?text=%C3%89%20%26%20b%20%C2%B7%20X%0Ahttps%3A%2F%2Fmusic.apple.com%2Ffr%2Fsong%2F1");
        assert_eq!(post_url("a", "", "https://pirate.test/"), "https://x.com/intent/post?text=a");
    }
}
