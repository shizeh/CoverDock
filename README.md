<div align="center">

<img src="ui/logo-night.svg" width="128" alt="CoverDock">

# CoverDock

**Your Apple Music playlists, right on the Windows taskbar.<br>No Apple Music app needed.**

**English** · [Français](docs/README.fr.md) · [Español](docs/README.es.md)

<a href="docs/demo.mp4"><img src="docs/demo.webp" width="840" alt="A taskbar player for Apple Music on Windows"></a>

### [⬇️&nbsp; Download CoverDock.exe](../../releases/latest/download/CoverDock.exe)

[▶️&nbsp; Watch with sound](docs/demo.mp4)

<sub>Free and open source · Windows 10 and 11 · Apple Music subscription required</sub>

</div>

---

## Get started

<table>
<tr>
<td width="50%" valign="top"><img src="docs/step-1.jpg" alt=""><br><b>1.</b> <b><a href="../../releases/latest/download/CoverDock.exe">Download CoverDock.exe</a></b> and put it where you want to keep it.</td>
<td width="50%" valign="top"><img src="docs/step-2.jpg" alt=""><br><b>2.</b> Open it. If Windows shows a warning, click <b>More info</b>, then <b>Run anyway</b>. You see it because the app isn’t signed.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/step-3.jpg" alt=""><br><b>3.</b> Click CoverDock on the taskbar, then <b>Sign in</b>. You sign in on Apple’s own page.</td>
<td width="50%" valign="top"><img src="docs/step-4.jpg" alt=""><br><b>4.</b> Pick a playlist and press play. That’s it.</td>
</tr>
</table>

## What you get

<table>
<tr>
<td width="50%" valign="top"><img src="docs/taskbar.jpg" alt=""><h3>Always there, never in the way</h3>Cover, song and artist on the taskbar. Hover for the controls, scroll to change the volume, drag to move it.</td>
<td width="50%" valign="top"><img src="docs/playlists.jpg" alt=""><h3>Your playlists, one click away</h3>Open the panel, pick a song, and close it by clicking anywhere else.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/lyrics.jpg" alt=""><h3>Lyrics that keep up</h3>Synced with the music. Click a line to jump to it.</td>
<td width="50%" valign="top"><img src="docs/search.jpg" alt=""><h3>Search all of Apple Music</h3>Songs, artists and albums, from the same small panel.</td>
</tr>
<tr>
<td width="50%" valign="top"><img src="docs/customize.jpg" alt=""><h3>Make it yours</h3>Colors, background, size, buttons, two views and two logos. In English, French or Spanish.</td>
<td width="50%" valign="top"><img src="docs/discord.jpg" alt=""><h3>Friends see what you’re playing</h3>Your song in your Discord status, with links to the song and the artist.</td>
</tr>
</table>

## Handy to know

| You want to | Do this |
| --- | --- |
| Open or close the panel | Click CoverDock on the taskbar |
| Move it | Drag it along the taskbar |
| Change the volume | Scroll on it |
| Copy the song’s link | Hover the cover, or press **Ctrl+C** in the panel |
| Open settings | Right-click it |
| Quit | Right-click the icon near the clock, then **Quit CoverDock** |
| See what plays next | The **Up next** button, under the player |
| Play next, add to a playlist, copy a link | Right-click a song |
| See more from an artist | Click their name under the title |
| Add to your favorites | The star next to the title |
| Use shortcuts in any app or game | Settings, then **Shortcuts everywhere** |
| Keep it visible over games | Settings, then **Stay visible in fullscreen** (borderless mode) |
| Turn off the Discord status | Settings, then **Show the current song** |

## Good to know

- **This is unofficial.** CoverDock plays through music.apple.com in a hidden window, and lyrics come from the same site. Apple doesn’t provide or support this, so a change on their side can break it at any time.
- **Privacy.** CoverDock never reads your password and has no tracking. Your sign-in and settings stay on your PC, in `%LOCALAPPDATA%\CoverDock`. It talks to Apple, to the Discord app on your PC if it’s open, and to GitHub once a day to check for a new version (you can turn that off).
- **Discord status** is on by default. Anyone who can see your status can see your song. CoverDock tells you the first time, before anything is shared.
- **Something wrong?** Go to Settings, click **Copy diagnostics**, and paste it in an [issue](../../issues). It holds times and error codes, not your songs or account.

<details>
<summary><b>Build it yourself</b></summary>

Install [Rust](https://rustup.rs), then run `cargo build --release` on Windows. `build.sh` cross-compiles a single file from Ubuntu 24.04.

- `src/`: windows, taskbar, tray icon, Discord (Rust, [tao](https://github.com/tauri-apps/tao) and [wry](https://github.com/tauri-apps/wry))
- `ui/`: the taskbar player and the panel, and `engine.js`, which talks to Apple Music’s web player
- `ui/i18n.js`: translations. To add a language, copy one of the lists
- Tests: `cargo test`, `python3 tests/engine_test.py`, `python3 tests/ui_test.py` (needs Playwright)

Code comments are in French.

</details>

---

<div align="center">

Made by **Baptiste Shizeh**

[shizeh.com](https://shizeh.com) · [GitHub](https://github.com/shizeh)

</div>

<sub>The idea was inspired by [Aux](https://github.com/ahizechi/Aux), which does this for Spotify. CoverDock is written from scratch. The songs, artists and covers in the images and the film are invented.</sub>

<sub>[MIT license](LICENSE). The app includes the [WebView2](https://www.nuget.org/packages/Microsoft.Web.WebView2) loader, © Microsoft. CoverDock is an independent project, not affiliated with, endorsed or supported by Apple or Discord. Apple Music is a trademark of Apple Inc.</sub>
