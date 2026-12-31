//! Tri des messages. Ce qui n'est pas listé ici est ignoré.
use crate::lang::Lang;
use crate::settings::{Look, Playlist, Theme, View};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, PartialEq, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase")]
pub enum Ui {
    /// La page est prête à recevoir l'état.
    Ready,
    TogglePanel,
    OpenSettings,
    ClosePanel,
    DragStart,
    Drag,
    DragEnd,
    SignIn,
    SignOut,
    Reload,
    Quit,
    SetView { v: View },
    SetTheme { v: Theme },
    SetLang { v: Lang },
    SetMediaKeys { on: bool },
    SetAutostart { on: bool },
    SetSolo { on: bool },
    SetFloat { on: bool },
    SetShortcuts { on: bool },
    SetUpdates { on: bool },
    /// Installe la nouvelle version, ou ouvre sa page si ce n'est pas possible.
    GetUpdate,
    /// Confirmé dans les réglages.
    Uninstall,
    /// Un champ de texte a besoin du clavier, par-dessus un jeu.
    Typing,
    /// Paroles en image : la pochette, l'enregistrement, la page de X.
    CardArt { url: String },
    SaveCard { data: String, name: String },
    PostCard { name: String, artist: String, link: String },
    SetLogo { night: bool },
    CopyLog,
    /// Ouvre un des liens de l'auteur, par son rang : la page n'envoie jamais d'adresse.
    OpenLink { n: usize },
    SetLook { v: Look },
    SetDiscord { on: bool, id: String },
    DiscordTold,
}

#[derive(Debug, PartialEq)]
pub enum Action {
    Ui(Ui),
    /// À transmettre tel quel au moteur.
    Engine(Value),
}

const ENGINE: [&str; 22] = ["me", "album", "artist", "queue", "jump", "playNext", "addTo", "favorite", "toggle", "next", "prev", "seek", "volume", "shuffle", "repeat", "playlists", "tracks", "search", "play", "playSong", "lyrics", "albums"];

pub fn from_ui(body: &str) -> Option<Action> {
    let v: Value = serde_json::from_str(body).ok()?;
    if ENGINE.contains(&v.get("t")?.as_str()?) {
        return Some(Action::Engine(v));
    }
    serde_json::from_value(v).ok().map(Action::Ui)
}

#[derive(Debug, PartialEq)]
pub enum FromEngine {
    Hello,
    Status(Value),
    Last(Playlist),
    Log(String),
    /// Pour le panneau et la barre.
    Show(Value),
}

pub fn from_engine(body: &str) -> Option<FromEngine> {
    let mut v: Value = serde_json::from_str(body).ok()?;
    Some(match v.get("t")?.as_str()? {
        "hello" => FromEngine::Hello,
        "status" => FromEngine::Status(v),
        "last" => FromEngine::Last(serde_json::from_value(v.get_mut("playlist")?.take()).ok()?),
        "log" => FromEngine::Log(v.get("m")?.as_str()?.chars().take(200).collect()),
        "state" | "playlists" | "tracks" | "found" | "error" | "lyrics" | "albums" | "queue" | "artist" | "album" | "me" | "done" | "favorited" => FromEngine::Show(v),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_or_broken_is_ignored() {
        for m in ["", "[]", "{}", r#"{"t":3}"#, r#"{"t":"eval","js":"x"}"#, r#"{"t":"setView","v":"C"}"#] {
            assert_eq!(from_ui(m), None, "{m}");
            assert_eq!(from_engine(m), None, "{m}");
        }
    }
    #[test]
    fn ui_messages() {
        assert_eq!(from_ui(r#"{"t":"setView","v":"B"}"#), Some(Action::Ui(Ui::SetView { v: View::B })));
        assert_eq!(from_ui(r#"{"t":"setTheme","v":"dark"}"#), Some(Action::Ui(Ui::SetTheme { v: Theme::Dark })));
        assert!(matches!(from_ui(r#"{"t":"setLook","v":{"controls":"always"}}"#), Some(Action::Ui(Ui::SetLook { .. }))));
        assert!(matches!(from_ui(r#"{"t":"seek","s":12}"#), Some(Action::Engine(_))));
    }
    /// Les noms de messages écrits après `start` dans un fichier de l'interface.
    fn names(file: &'static str, start: &str) -> Vec<&'static str> {
        let mut all: Vec<_> = file.split(start).skip(1).filter_map(|r| r.split('\'').next()).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    #[test]
    fn everything_the_engine_says_gets_through() {
        let said = names(include_str!("../ui/engine.js"), "send({ t: '");
        assert!(said.len() > 10, "{said:?}");
        let lost: Vec<_> = said.into_iter().filter(|t| !matches!(*t, "last" | "log") && from_engine(&format!(r#"{{"t":"{t}"}}"#)).is_none()).collect();
        assert!(lost.is_empty(), "messages perdus : {lost:?}");
    }
    #[test]
    fn everything_the_interface_asks_is_known() {
        for file in [include_str!("../ui/panel.js"), include_str!("../ui/bar.js"), include_str!("../ui/common.js")] {
            for t in [names(file, "post({ t: '"), names(file, "act({ t: '")].concat() {
                let known = ENGINE.contains(&t)
                    || serde_json::from_str::<Ui>(&format!(r#"{{"t":"{t}"}}"#)).map_or_else(|e| !e.to_string().contains("unknown variant"), |_| true);
                assert!(known, "demande inconnue : {t}");
            }
        }
    }
    #[test]
    fn engine_cannot_use_ui_commands() {
        assert_eq!(from_engine(r#"{"t":"quit"}"#), None);
        assert_eq!(from_engine(r#"{"t":"last","playlist":{"id":"p.1","name":"N"}}"#), Some(FromEngine::Last(Playlist { id: "p.1".into(), name: "N".into() })));
    }
}
