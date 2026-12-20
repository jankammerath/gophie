# Gophie

[![Download Linux DEB](https://img.shields.io/badge/Linux-DEB%20(amd64)-A81D33?style=for-the-badge&logo=debian&logoColor=white)](https://github.com/jankammerath/Gophie/releases/latest)
[![Download Linux RPM](https://img.shields.io/badge/Linux-RPM%20(x86__64)-EE0000?style=for-the-badge&logo=redhat&logoColor=white)](https://github.com/jankammerath/Gophie/releases/latest)
<br />
[![Download Windows x64 ZIP](https://img.shields.io/badge/Windows-x64%20ZIP-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/jankammerath/Gophie/releases/latest)
[![Download Windows Arm64 ZIP](https://img.shields.io/badge/Windows-Arm64%20ZIP-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/jankammerath/Gophie/releases/latest)
<br />
[![Download macOS Universal DMG](https://img.shields.io/badge/macOS-Universal%20DMG-248AC2?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/jankammerath/Gophie/releases/latest)

[![GitHub Sponsor](https://img.shields.io/badge/sponsor-30363D?style=flat&logo=GitHub-Sponsors&logoColor=ea4aaa)](https://github.com/sponsors/jankammerath)

**Gophie 2 is entirely rewritten in Rust!** Gophie is a fast, native, cross-platform graphical browser for **The Internet Gopher** (RFC 1436 & RFC 4266), rewritten in Rust for high performance and low memory usage on **macOS, Windows, and Linux**.

![Gophie 2 on macOS](screenshots/gophie2.png)

## Download

Grab the latest pre-built release from the [GitHub Releases](https://github.com/jankammerath/Gophie/releases/latest) page — no external runtime required:

| Platform | Architecture | Package |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon & Intel (Universal) | [Download `.dmg`](https://github.com/jankammerath/Gophie/releases/latest) |
| **Windows** | x64 (self-contained `.exe`) | [Download `x64 .zip`](https://github.com/jankammerath/Gophie/releases/latest) |
| **Windows** | Arm64 (self-contained `.exe`) | [Download `arm64 .zip`](https://github.com/jankammerath/Gophie/releases/latest) |
| **Linux** (Debian / Ubuntu) | amd64 & arm64 | [Download `.deb`](https://github.com/jankammerath/Gophie/releases/latest) |
| **Linux** (Fedora / RHEL / openSUSE) | x86_64 & aarch64 | [Download `.rpm`](https://github.com/jankammerath/Gophie/releases/latest) |

## Features

- **Full RFC 1436 & RFC 4266 Support**: Renders Gopher menus with line numbers and item-type icons, plain text documents, inline images (PNG, JPEG, GIF, BMP, TIFF, ICO, WebP), Type-7 full-text search (e.g. Veronica-2), external `URL:` links, `mailto:`, and `telnet://` / CCSO sessions.
- **Native Performance**: Hardware-accelerated GPU rendering (`eframe`/`egui`), virtualized row scrolling for massive Gopher menus and text files, zero-copy magic-byte file signature detection, cached image textures, and event-driven idle rendering (~0% idle CPU).
- **Integrated Download Manager & Bookmarks**: Parallel streaming downloads with persistent history (`~/Gophie/downloads.tsv`), native Save File dialogs, and a searchable Bookmarks window (`~/Gophie/bookmarks.tsv`).
- **`caps.txt` Support**: Automatically queries and caches server `caps.txt` capabilities for clickable path breadcrumbs and a Server Info dialog.
- **Built-in Settings & `config.ini` Compatibility**: Configure theme presets, custom colors, system fonts, font sizes, Dark/Light window chrome, line numbers, top/bottom address bar, search engine, and charset directly in the Settings dialog or via `~/Gophie/config.ini`.

## Keyboard Control & Shortcuts

Gophie supports Lynx- and Vim-style keyboard browsing so you can navigate Gopherspace without touching the mouse. Single-key shortcuts are automatically disabled while typing in the address bar or search bar.

| Key(s) | Action |
| :--- | :--- |
| `↓` or `j` | Select next link in Gopher menus (starts at first visible link; scrolls on text/image pages or at the bottom) |
| `↑` or `k` | Select previous link in Gopher menus (starts at last visible link; scrolls on text/image pages or at the top) |
| `Tab` / `Shift + Tab` | Cycle forward / backward through links (wraps around) |
| `Enter` | Open the currently focused link |
| `←` or `h` or `Backspace` | Navigate back in history (also `Alt + Left` / `Cmd + [`) |
| `→` or `l` | Navigate forward in history (also `Alt + Right` / `Cmd + ]`) |
| `PageUp` / `PageDown` | Scroll up / down one viewport page |
| `Home` (`Pos1`) / `End` | Jump to the top / bottom of the page |
| `Cmd/Ctrl + L` | Focus the address bar |
| `Cmd/Ctrl + R` or `F5` | Reload the current page |
| `Cmd/Ctrl + A` / `Cmd/Ctrl + C` | Select all & copy page text |
| `Escape` | Stop loading, clear link focus/selection, or close the active search/banner/dialog |

## Building & Running

Requires a recent Rust toolchain (`rustc` / `cargo`).

```bash
# Run in debug mode
cargo run

# Build optimized native binary (macOS, Windows, or Linux)
cargo build --release

# Run unit tests
cargo test
```

The release binary is produced at `target/release/gophie` (or `target/release/gophie.exe` on Windows) with all fonts (`Inconsolata`, `OpenSans`, `Feather`) and icons embedded — no external runtime required.

## Creating a Release

Pushing a version tag matching `v*` automatically triggers the GitHub Actions [Release workflow](.github/workflows/release.yml) to build and publish the macOS Universal `.dmg`, Windows `x64`/`Arm64` `.zip`, Linux `.deb`/`.rpm`, and `SHA256SUMS.txt`:

```bash
git tag v2.1.0
git push origin v2.1.0
```

You can also trigger a release manually under **Actions → Release → Run workflow**.

## Configuration (`~/Gophie/config.ini`)

See [config/config.ini](config/config.ini) for a full sample configuration.

| Section | Setting | Default | Description |
| :--- | :--- | :--- | :--- |
| `Navigation` | `GOPHERHOME` | `gopher.floodgap.com` | Default homepage loaded on startup |
| `Navigation` | `SELECTOR_PREFIX_ENABLED` | `yes` | Show RFC 4266 `/<type>/` prefix in address bar |
| `Network` | `DEFAULT_CHARSET` | `UTF-8` | Character encoding for menus and text files |
| `Appearance` | `PAGE_FONT_SIZE` | `17` | Monospace font size in page view |
| `Appearance` | `PAGE_ICON_FONT_SIZE` | `12` | Feather icon size in menu gutter |
| `Appearance` | `VIEW_BACKGROUND` / `VIEW_TEXTCOLOR` / `PAGE_LINK_COLOR` / … | `#1b1b1b` / `#e8e8e8` / `#22c75c` | Full theme customization via hex colors |

## Architecture

- `src/config/`: `ConfigFile` (INI parser/serializer), `ConfigManager`, `Theme`, and `SystemUtility`.
- `src/io/`: `FileSignature` magic-byte and text-heuristic detector.
- `src/net/`: `GopherUrl`, `GopherItem` / `GopherItemType`, `GopherPage`, `GopherError`, `GopherClient`, and `DownloadManager`.
- `src/ui/`: `MainWindow`, `NavigationBar`, `PageView`, `PageMenu`, `MessageView`, `SearchInput`, `DownloadWindow`, and embedded `assets`.

## License

Licensed under the GNU General Public License v3.0 (GPLv3). See [LICENSE](LICENSE).
