# Romus

[简体中文](README.zh-CN.md)

A local and online music player built with [gpui-kit](https://crates.io/crates/gpui-kit) and the [dtk-gpui](https://github.com/re2zero/dtk-gpui) widget library.

Romus is a Linux desktop music player. The local library, playlists, and playback state stay on the machine, while optional NetEase Cloud Music integration adds discovery, playlists, and saved content. The window frame, title bar, sidebar, and standard widgets are drawn with DTK widgets and follow the system light/dark palette; the four themed player stages are painted directly with GPUI.

### Features

- DTK window frame, title bar, and sidebar
- Five player-area styles: Classic (compact bar), Ink wash, Neon pulse, Club, and Vaporwave, shared by the main player and the floating mini player
- Local library import with songs, albums, artists, and search, including recent search history that can be cleared
- Playlist create/rename/delete, song likes, album/playlist favorites, and a Favorites page
- Play-queue management
- Embedded metadata, artwork, and LRC lyrics (line/word timing, end times, translations, and offset)
- Now Playing detail page with large artwork, transport controls, and click-to-seek lyrics
- Queue and lyrics side panels
- Floating mini player with always-on-top, remembered position, and configurable opacity
- Restores the last queue and playback position at launch when signed in, and remembers the main-window geometry
- Linux MPRIS integration for desktop panels and media keys
- NetEase Cloud Music discovery, playlists, saved playlists, and liked songs
- QR-code sign-in and guest mode, with a “Trial” badge for preview-only tracks
- English and Simplified Chinese UI, switchable in Settings or following the system locale
- Light, dark, and follow-system color schemes

### Run it

You need Linux (X11 or Wayland), a Rust toolchain, and the system development libraries required by GPUI and audio output. On Debian/Deepin:

```bash
sudo apt install build-essential pkg-config libasound2-dev libfontconfig1-dev \
    libfreetype-dev libwayland-dev libx11-dev libx11-xcb-dev libxcb1-dev \
    libxkbcommon-dev libxkbcommon-x11-dev
cargo run --release
```

After startup, import local audio or LRC files through the interface.

### Configuration and data

On first launch Romus creates `~/.config/romus/config.toml` from [config.toml.example](config.toml.example). Common settings:

- `language`: `auto` (follow the system locale), `en`, or `zh-CN`
- `theme`: `auto`, `light`, or `dark`
- `search_history`: recent search terms, maintained by the app
- `player_theme`: `classic`, `ink`, `cyber` (default), `dj`, or `vapor`
- `[online]`: hide restricted VIP tracks and choose the NetEase stream quality
- `[playback] resume_session`: restore the queue and position on launch when signed in
- `[window]`, `[mini_player]`: window/mini-player position, always-on-top, and opacity
- `[logging]`: log directory, filter, and rotation

The UI language follows the system locale (`LANGUAGE` / `LC_ALL` / `LC_MESSAGES` / `LANG`) by default and can be switched live in **Settings → Language**. Change the color scheme and player style in **Settings → Appearance** and **Settings → Player area**; the choice is written back to the config file.

| Item | Location |
| --- | --- |
| Client config | `~/.config/romus/config.toml` |
| Library and playlists | `~/.config/romus/library.toml` |
| NetEase account session (mode 0600) | `~/.config/romus/online.toml` |
| Play queue and position | `~/.local/state/romus/playback.json` |
| Logs | `~/.local/state/romus/logs` |
| Playlist cover cache | `~/.cache/romus/playlist-covers` |
| Online playback cache | `~/.cache/romus/online/v2` |
| Local copies of liked/saved tracks | `~/.local/share/romus/online` |

### Online music

Online music is optional. Guest browsing covers discovery and playlists. Some tracks are limited to a 30-second preview and are marked “Trial”. Signing in syncs liked songs and saved playlists, and the account session stays on the local machine.

### Debian package

The repository includes Debian packaging under `debian/`. With the build dependencies above and `debhelper` installed:

```bash
sudo apt install debhelper
dpkg-buildpackage -us -uc -b
sudo apt install ../romus_*.deb
```

Add `-d` when Rust comes from rustup and the distro `cargo` / `rustc` packages are absent, to skip the Build-Depends check (install the other build dependencies manually). If `dh_strip` fails on the release binary, use:

```bash
DEB_BUILD_OPTIONS=nostrip dpkg-buildpackage -us -uc -b -d
```

### Android demo

`apps/android` is a standalone Cargo package with the mobile layout demo and Android build configuration. See [apps/android/README.md](apps/android/README.md) for build and preview instructions.

### Dependencies

`gpui-kit` comes from crates.io at 0.13.0; `dtk-gpui` is pulled in as a remote git dependency pinned to a revision for reproducible builds:

```toml
gpui-kit = { version = "0.13.0", features = ["gpui-fast"] }
dtk-gpui = { git = "https://github.com/re2zero/dtk-gpui.git", rev = "08a15646ba55d86c49956b42ff60186d8121ecb2" }
```

Audio playback and the async runtime live in this repository (`src/audio` using cpal + symphonia, and `src/runtime.rs` as the Tokio bridge).

## License and credits

This project is available under the [MIT License](LICENSE).

### Provenance

Romus originated from [cradiy/gpui-apple-music-demo](https://github.com/cradiy/gpui-apple-music-demo). Thanks to cradiy for the groundwork.
