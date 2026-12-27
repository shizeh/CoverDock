//! Y a-t-il une version plus récente ? Une question à GitHub par jour, rien d'autre n'est envoyé.
use serde_json::Value;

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
}
