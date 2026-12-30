//! Démarrage avec Windows : ce que le registre contient, et quand le remettre à jour.
use std::path::{Path, PathBuf};

/// Le programme désigné par une ligne de démarrage : `"C:\…\CoverDock.exe"`.
pub fn program(line: &str) -> PathBuf {
    let line = line.trim();
    PathBuf::from(line.strip_prefix('"').and_then(|l| l.split('"').next()).unwrap_or(line))
}

/// Le Gestionnaire des tâches garde son propre interrupteur : premier octet impair = désactivé.
pub fn switched_off(approved: &[u8]) -> bool {
    approved.first().is_some_and(|b| b & 1 == 1)
}

/// L'app a été mise à jour, déplacée ou renommée : Windows doit lancer celle-ci désormais.
/// Sauf si elle tourne depuis un dossier temporaire (ouverte dans un zip), qui va disparaître.
pub fn should_follow(line: &str, exe: &Path, temp: &Path) -> bool {
    program(line) != exe && !exe.starts_with(temp)
}

/// Proposer le lancement avec Windows : rien n'est en place, la personne n'a pas dit non, et le
/// fichier n'est pas dans un dossier temporaire. Vaut aussi si la ligne a disparu entre-temps.
pub fn should_ask(line: Option<&str>, declined: bool, exe: &Path, temp: &Path) -> bool {
    line.is_none() && !declined && !exe.starts_with(temp)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_line() {
        assert_eq!(program(r#""/a b/CoverDock.exe""#), Path::new("/a b/CoverDock.exe"));
        assert_eq!(program(r#" "/a/CoverDock.exe" --x"#), Path::new("/a/CoverDock.exe"));
        assert_eq!(program("/a/CoverDock.exe"), Path::new("/a/CoverDock.exe"));
    }
    #[test]
    fn task_manager_switch() {
        assert!(switched_off(&[3, 0, 0, 0, 9]) && switched_off(&[1]));
        assert!(!switched_off(&[2, 0, 0, 0]) && !switched_off(&[6]) && !switched_off(&[]));
    }
    #[test]
    fn asks_once_and_takes_no_for_an_answer() {
        let (exe, temp) = (Path::new("/apps/CoverDock.exe"), Path::new("/temp"));
        assert!(should_ask(None, false, exe, temp));
        assert!(!should_ask(None, true, exe, temp));
        assert!(!should_ask(Some("x"), false, exe, temp));
        assert!(!should_ask(None, false, Path::new("/temp/zip/CoverDock.exe"), temp));
    }
    #[test]
    fn follows_the_app_when_it_moves() {
        let (new, temp) = (Path::new("/apps/CoverDock.exe"), Path::new("/temp"));
        assert!(should_follow(r#""/old/CoverDock.exe""#, new, temp));
        assert!(!should_follow(r#""/apps/CoverDock.exe""#, new, temp));
        assert!(!should_follow(r#""/apps/CoverDock.exe""#, Path::new("/temp/zip/CoverDock.exe"), temp));
    }
}
