//! Désinstaller : depuis les réglages de CoverDock, ou depuis les applications installées de Windows.
//! CoverDock se relance avec `--uninstall`, attend que la copie ouverte soit fermée, puis enlève tout.
use std::{fs, io, path::Path, thread::sleep, time::Duration};

pub const UNINSTALL: &str = "--uninstall";
/// Déjà confirmé dans CoverDock : ne pas redemander.
pub const SURE: &str = "--yes";

/// Efface le dossier de l'app (connexion, réglages). Le navigateur met parfois quelques secondes à
/// rendre ses fichiers. Refuse tout dossier qui ne porte pas notre nom.
pub fn clean(dir: &Path, tries: u32, pause: Duration) -> io::Result<()> {
    if dir.file_name().is_none_or(|n| n != "CoverDock") {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut last = Ok(());
    for n in 0..tries {
        if n > 0 {
            sleep(pause);
        }
        last = match fs::remove_dir_all(dir) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            r => r,
        };
        if last.is_ok() {
            break;
        }
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_our_own_folder_is_removed() {
        let top = std::env::temp_dir().join(format!("coverdock-un-{}", std::process::id()));
        let (ours, other) = (top.join("CoverDock"), top.join("Documents"));
        fs::create_dir_all(ours.join("WebView2/x")).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::write(ours.join("settings.json"), "{}").unwrap();
        let now = Duration::ZERO;
        assert!(clean(&other, 2, now).is_err() && clean(&top, 1, now).is_err() && other.exists());
        assert!(clean(&ours, 2, now).is_ok() && !ours.exists());
        assert!(clean(&ours, 1, now).is_ok(), "déjà parti");
        fs::remove_dir_all(&top).unwrap();
    }
}
