//! Y a-t-il une version plus récente ? Une question à GitHub par jour, rien d'autre n'est envoyé.
//! Et, seulement quand la personne clique, le remplacement de l'app par cette version.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const HOST: &str = "api.github.com";
pub const PATH: &str = "/repos/shizeh/CoverDock/releases/latest";
pub const PAGE: &str = "https://github.com/shizeh/CoverDock/releases/latest";

fn numbers(v: &str) -> Option<[u32; 3]> {
    let mut parts = v.trim().trim_start_matches(['v', 'V']).split('.');
    let mut out = [0; 3];
    for n in &mut out {
        match parts.next() {
            Some(p) => *n = p.parse().ok()?,
            None => break,
        }
    }
    parts.next().is_none().then_some(out)
}

/// La version proposée par GitHub, si elle est plus récente que celle-ci.
pub fn newer(answer: &str, current: &str) -> Option<String> {
    let tag = serde_json::from_str::<Value>(answer).ok()?["tag_name"].as_str()?.to_owned();
    let [a, b, c] = numbers(&tag).filter(|n| Some(*n) > numbers(current))?;
    Some(if c == 0 { format!("{a}.{b}") } else { format!("{a}.{b}.{c}") })
}

pub const DOWNLOADS: &str = "github.com";
const FILE: &str = "CoverDock.exe";
/// Ajouté par la version qui vient d'en remplacer une autre, pour attendre qu'elle ait fini.
pub const UPDATED: &str = "--updated";

/// Le fichier d'une version : où il est, et de quoi le reconnaître.
#[derive(Debug, PartialEq)]
pub struct File {
    pub path: String,
    size: usize,
    sha256: String,
}
impl File {
    /// Exactement le fichier publié, ou rien.
    pub fn matches(&self, bytes: &[u8]) -> bool {
        let sum: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
        bytes.len() == self.size && bytes.starts_with(b"MZ") && sum == self.sha256
    }
}

/// Le programme joint à la version la plus récente. L'adresse est refaite ici : celle de la réponse n'est pas suivie.
pub fn file(answer: &str, current: &str) -> Option<File> {
    newer(answer, current)?;
    let v: Value = serde_json::from_str(answer).ok()?;
    let tag = v["tag_name"].as_str().filter(|t| t.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'v'))?;
    let a = v["assets"].as_array()?.iter().find(|a| a["name"] == FILE && a["state"] == "uploaded")?;
    let sha256 = a["digest"].as_str()?.strip_prefix("sha256:").filter(|h| h.len() == 64)?.to_ascii_lowercase();
    Some(File { path: format!("/shizeh/CoverDock/releases/download/{tag}/{FILE}"), size: usize::try_from(a["size"].as_u64()?).ok()?, sha256 })
}

fn beside(exe: &Path, end: &str) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_owned();
    name.push(end);
    exe.with_file_name(name)
}
/// Pose la nouvelle version à côté de l'actuelle, sans y toucher.
pub fn put(exe: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::write(beside(exe, ".new"), bytes)
}
/// Windows laisse renommer un programme qui tourne, pas l'écraser.
/// Si `start` échoue (fichier bloqué, par exemple), l'ancienne version reprend sa place.
pub fn swap(exe: &Path, start: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let (new, old) = (beside(exe, ".new"), beside(exe, ".old"));
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old)?;
    let done = fs::rename(&new, exe).and_then(|()| start());
    if done.is_err() {
        let _ = fs::remove_file(exe);
        fs::rename(&old, exe)?;
        let _ = fs::remove_file(&new);
    }
    done
}
/// Au lancement : ce qu'une mise à jour a laissé.
pub fn tidy(exe: &Path) {
    for end in [".new", ".old"] {
        let _ = fs::remove_file(beside(exe, end));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_newer_versions_are_offered() {
        let says = |tag: &str| format!(r#"{{"tag_name":"{tag}","name":"x"}}"#);
        assert_eq!(newer(&says("v1.2.0"), "1.1.0").as_deref(), Some("1.2"));
        assert_eq!(newer(&says("v1.10.3"), "1.9.0").as_deref(), Some("1.10.3"));
        assert_eq!(newer(&says("2"), "1.9.9").as_deref(), Some("2.0"));
        for old in ["v1.1.0", "v1.0.9", "1.1", "beta", "v1.2.0-beta", "v1.2.0.1"] {
            assert_eq!(newer(&says(old), "1.1.0"), None, "{old}");
        }
        assert_eq!(newer("<html>", "1.1.0"), None);
        assert_eq!(newer(r#"{"message":"rate limit"}"#, "1.1.0"), None);
    }
    fn release(tag: &str, bytes: &[u8]) -> String {
        let sum: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
        format!(r#"{{"tag_name":"{tag}","assets":[{{"name":"notes.txt","state":"uploaded","size":1,"digest":"sha256:00"}},{{"name":"CoverDock.exe","state":"uploaded","size":{},"digest":"sha256:{sum}","browser_download_url":"https://evil.test/x.exe"}}]}}"#, bytes.len())
    }
    #[test]
    fn only_the_published_file_is_accepted() {
        let f = file(&release("v1.5.0", b"MZ new"), "1.4.0").unwrap();
        assert_eq!(f.path, "/shizeh/CoverDock/releases/download/v1.5.0/CoverDock.exe");
        assert!(f.matches(b"MZ new"));
        assert!(!f.matches(b"MZ bad") && !f.matches(b"MZ new ") && !f.matches(b""));
        assert!(!file(&release("v1.5.0", b"<html>"), "1.4.0").unwrap().matches(b"<html>"));
        assert_eq!(file(&release("v1.4.0", b"MZ"), "1.4.0"), None);
        assert_eq!(file(r#"{"tag_name":"v1.5.0","assets":[]}"#, "1.4.0"), None);
        assert_eq!(file(&release("v1.5.0", b"MZ").replace("sha256:", "md5:"), "1.4.0"), None);
    }
    #[test]
    fn the_old_version_comes_back_if_the_new_one_cannot_start() {
        let dir = std::env::temp_dir().join(format!("coverdock-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("CoverDock (1).exe");
        let read = || fs::read(&exe).unwrap();
        fs::write(&exe, "old").unwrap();
        // Rien de téléchargé : rien ne bouge.
        assert!(swap(&exe, || Ok(())).is_err() && read() == b"old");
        put(&exe, b"new").unwrap();
        assert!(swap(&exe, || Err(io::Error::other("blocked"))).is_err() && read() == b"old");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        put(&exe, b"new").unwrap();
        assert!(swap(&exe, || Ok(())).is_ok() && read() == b"new");
        tidy(&exe);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}
