//! Réglages gardés dans un petit fichier JSON. Absent ou abîmé : valeurs par défaut.
use crate::lang::Lang;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum View {
    /// Grande pochette.
    #[default]
    A,
    /// Bibliothèque.
    B,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BarBack {
    #[default]
    None,
    Cover,
    Color,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Controls {
    #[default]
    Hover,
    Always,
    Never,
}

/// Couleurs et allure, au choix de la personne. Une couleur absente veut dire « automatique ».
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Look {
    pub panel: Option<String>,
    pub accent: String,
    pub back: BarBack,
    pub color: String,
    pub opacity: u8,
    pub text: Option<String>,
    pub radius: u8,
    pub width: u16,
    pub title: bool,
    pub artist: bool,
    pub progress: bool,
    pub round: bool,
    pub controls: Controls,
}

impl Default for Look {
    fn default() -> Self {
        Self { panel: None, accent: "#e8203f".into(), back: BarBack::None, color: "#26262b".into(), opacity: 80, text: None, radius: 6, width: 170,
            title: true, artist: true, progress: false, round: false, controls: Controls::Hover }
    }
}

fn is_color(c: &str) -> bool {
    c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

impl Look {
    /// Ramène tout dans les bornes : ces valeurs finissent dans du CSS et des tailles de fenêtre.
    pub fn clean(mut self) -> Self {
        let d = Self::default();
        self.panel = self.panel.filter(|c| is_color(c));
        self.text = self.text.filter(|c| is_color(c));
        if !is_color(&self.accent) {
            self.accent = d.accent;
        }
        if !is_color(&self.color) {
            self.color = d.color;
        }
        self.opacity = self.opacity.min(100);
        self.radius = self.radius.min(24);
        self.width = self.width.clamp(110, 340);
        self
    }
    /// Largeur voulue dans la barre, à 100 %.
    pub fn bar_width(&self) -> f64 {
        match (self.title || self.artist, self.controls) {
            (true, _) => f64::from(self.width),
            (false, Controls::Never) => 40.0,
            (false, _) => 132.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: Lang,
    pub view: View,
    pub theme: Theme,
    pub media_keys: bool,
    /// Seulement la pochette dans la barre.
    pub solo: bool,
    /// Reste visible par-dessus les jeux et les vidéos en plein écran.
    pub float: bool,
    /// Raccourcis Ctrl+Alt : coupés au départ, d'autres logiciels peuvent s'en servir.
    pub shortcuts: bool,
    /// Prévenir quand une nouvelle version existe.
    pub updates: bool,
    /// « Non » au lancement avec Windows : on ne repose pas la question.
    pub startup_declined: bool,
    pub volume: f64,
    /// Espace entre le lecteur et l'horloge, en pixels à 100 %. Jamais déplacé : à gauche.
    pub offset: Option<f64>,
    pub last: Option<Playlist>,
    pub look: Look,
    /// Logo sombre dans l'app et près de l'horloge.
    /// (Rangé sous un nouveau nom : le sombre est devenu le logo principal en 1.0.)
    #[serde(rename = "dark_logo")]
    pub night_logo: bool,
    pub discord: bool,
    /// Le message « ta musique s'affiche sur Discord » a été vu : rien n'est partagé avant.
    pub discord_told: bool,
    /// Numéro de l'app Discord (public, ce n'est pas un secret).
    pub discord_id: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self { lang: Lang::En, view: View::A, theme: Theme::System, media_keys: true, solo: false, float: false, shortcuts: false, updates: true, startup_declined: false, volume: 0.6, offset: None, last: None, look: Look::default(), night_logo: true, discord: true, discord_told: false, discord_id: String::new() }
    }
}

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut s: Settings = serde_json::from_str(text).unwrap_or_default();
        s.volume = s.volume.clamp(0.0, 1.0);
        s.offset = s.offset.map(|o| o.clamp(0.0, 20000.0));
        s.look = s.look.clean();
        s
    }
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path).map(|t| Self::parse(&t)).unwrap_or_default()
    }
    /// Écrit à côté puis remplace, pour ne jamais laisser un fichier à moitié écrit.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broken_or_missing_file_gives_defaults() {
        assert_eq!(Settings::parse("{oups"), Settings::default());
        assert_eq!(Settings::load(Path::new("/nulle/part")), Settings::default());
        assert_eq!(Settings::default().view, View::A);
    }
    #[test]
    fn partial_file_and_bounds() {
        let s = Settings::parse(r#"{"view":"B","volume":7,"offset":-3}"#);
        assert_eq!((s.view, s.volume, s.offset, s.media_keys, s.lang), (View::B, 1.0, Some(0.0), true, Lang::En));
    }
    #[test]
    fn dark_logo_is_the_default_even_with_older_settings() {
        assert!(Settings::parse(r#"{"night_logo":false}"#).night_logo);
        assert!(!Settings::parse(r#"{"dark_logo":false}"#).night_logo);
    }
    #[test]
    fn look_is_kept_within_bounds() {
        let s = Settings::parse(r##"{"look":{"accent":"red;x","text":"#12345g","panel":"#AABBCC","width":9000,"radius":200,"back":"cover"}}"##);
        assert_eq!((s.look.accent.as_str(), s.look.text, s.look.panel.as_deref()), ("#e8203f", None, Some("#AABBCC")));
        assert_eq!((s.look.width, s.look.radius, s.look.back), (340, 24, BarBack::Cover));
        assert!(!is_color("#é1234"));
    }
    #[test]
    fn round_trip() {
        let p = std::env::temp_dir().join(format!("coverdock-{}.json", std::process::id()));
        let s = Settings { theme: Theme::Light, last: Some(Playlist { id: "p.1".into(), name: "Été".into() }), ..Default::default() };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
        fs::remove_file(p).unwrap();
    }
}
