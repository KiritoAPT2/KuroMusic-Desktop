<div align="center">

  <img src="native/assets/app-icons/icon.png" width="128" height="128" alt="KuroMusic Desktop icon"/>

  <h1>KuroMusic Desktop</h1>

  <p><strong>Native GPU-rendered desktop music player crafted in Rust, matching <a href="https://github.com/KiritoAPT2/KuroMusic">KuroMusic for Android</a>.</strong></p>

<p align="center">
  <a href="https://github.com/KiritoAPT2/KuroMusic-Desktop/releases">
    <img src="https://shieldcn.dev/github/downloads/KiritoAPT2/KuroMusic-Desktop.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=1e1e2e&labelTextColor=ffffff&color=313244&valueColor=ffffff&logoColor=fab387" alt="Downloads">
  </a>
  <a href="https://github.com/KiritoAPT2/KuroMusic-Desktop/stargazers">
    <img src="https://shieldcn.dev/github/stars/KiritoAPT2/KuroMusic-Desktop.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=1e1e2e&labelTextColor=ffffff&color=313244&valueColor=ffffff&logoColor=f9e2af" alt="Stars">
  </a>
  <a href="https://github.com/KiritoAPT2/KuroMusic-Desktop/releases/latest">
    <img src="https://shieldcn.dev/github/release/KiritoAPT2/KuroMusic-Desktop.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=1e1e2e&labelTextColor=ffffff&color=313244&valueColor=ffffff&logoColor=cba6f7" alt="Release">
  </a>
  <a href="#installation">
    <img src="https://shieldcn.dev/badge/Desktop-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-313244.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=1e1e2e&labelTextColor=ffffff&color=313244&valueColor=ffffff&logoColor=94e2d5" alt="macOS, Windows and Linux">
  </a>
  <a href="https://github.com/KiritoAPT2/KuroMusic">
    <img src="https://shieldcn.dev/badge/Android-Get%20the%20app-313244.svg?mode=dark&radius=999&font=geist&split=true&height=28&fontSize=13&labelColor=1e1e2e&labelTextColor=ffffff&color=313244&valueColor=ffffff&logo=android&logoColor=a6e3a1" alt="KuroMusic for Android">
  </a>
</p>
</div>

> [!WARNING]
> KuroMusic Desktop is currently in active alpha development. Expect occasional rough edges and please report any issues you encounter!

---

## Screenshots

### Home (`Hero + Aurora` & Floating Mini-Player)
<p align="center">
  <img src=".github/assets/home.png" alt="KuroMusic Desktop Home with Dynamic Aurora and Hero" width="100%"/>
</p>

### Full Player (`Now Playing & Ambient Backdrop`)
<p align="center">
  <img src=".github/assets/player.png" alt="KuroMusic Desktop Full Player" width="100%"/>
</p>

### Customisation (`Dark AMOLED & Aurora Settings`)
<p align="center">
  <img src=".github/assets/settings.png" alt="KuroMusic Desktop Dark AMOLED Settings" width="100%"/>
</p>

---

## Highlights

- **Kuro Aurora & Home Styles**: Switch between **Hero + Aurora**, **Aurora**, and **Cover wash** in Settings → Customisation. **Dynamic Aurora** extracts vibrant artwork accents in real time over a pure `#000000` background, or disable it to pick curated **Kuro Theme** presets and custom HSV colors.
- **Dark AMOLED Desktop Experience**: Deep `#000000` / AMOLED frosted surfaces, collapsible glass navigation rail, full-height Queue & Lyrics side pane, and a compact floating bottom glass player pill.
- **GPU-Accelerated Custom UI (`wgpu`)**: Renders via Vulkan, Metal, and DirectX 12 with custom AGSL runtime shaders for Aurora waves, ambient warped covers, progressive glass blur, and word-synced lyrics bloom.
- **Audio Lab & Local Music**: 6-band parametric equalizer, AutoEq headphone profiles, crossfade transitions, and native FLAC / MP3 / M4A local library support.
- **Kuro Link & Integrations**: Pair over LAN with [KuroMusic for Android](https://github.com/KiritoAPT2/KuroMusic), plus Discord Rich Presence, Last.fm, ListenBrainz, MPRIS, and Linux system tray controls.

---

## Installation

1. Open the [latest release](https://github.com/KiritoAPT2/KuroMusic-Desktop/releases/latest).
2. Download the installer or package matching your OS from the table below.
3. Install and launch **KuroMusic**.

| Operating System | Package / Installer |
|---|---|
| **Windows 10 / 11 (x64)** | `KuroMusic-<version>-win64.exe` or `KuroMusic-<version>-windows-x64.zip` |
| **Windows (32-bit)** | `KuroMusic-<version>-win32.exe` or `KuroMusic-<version>-windows-x86.zip` |
| **macOS (Apple Silicon)** | `KuroMusic-<version>-arm64.dmg` |
| **macOS (Intel / Universal)** | `KuroMusic-<version>-x86_64.dmg` or `KuroMusic-<version>-universal.dmg` |
| **Debian, Ubuntu, Mint, Pop!_OS** | `kuromusic_<version>_amd64.deb` |
| **Fedora, Nobara** | `kuromusic-<version>-1.x86_64.rpm` |
| **Arch, CachyOS, Manjaro, EndeavourOS** | `kuromusic-<version>-1-x86_64.pkg.tar.zst` |
| **Other Linux (x64)** | `KuroMusic-<version>-linux-x64.tar.gz` |
| **Linux (ARM64)** | Build from source — see [Building from source](#building-from-source) |

On macOS, open the `.dmg` and drag **KuroMusic** into Applications. On Linux, install `.deb`, `.rpm`, or `.pkg.tar.zst` with your package manager (or extract `.tar.gz` into `~/.local/bin`).

> [!TIP]
> Only download KuroMusic Desktop directly from this repository's official releases page.

### Animated Covers Require `ffmpeg`

Animated album covers are decoded via `ffmpeg`. Without it installed, covers remain static while everything else keeps working normally.

| System | Command |
|---|---|
| macOS | `brew install ffmpeg` |
| Windows | `winget install ffmpeg` |
| Linux | Install your distro's `ffmpeg` package (e.g. `sudo pacman -S ffmpeg` / `sudo apt install ffmpeg`) |

---

## FAQ

**Do I need the Android app?**  
No, KuroMusic Desktop runs completely standalone. If you use [KuroMusic](https://github.com/KiritoAPT2/KuroMusic) on Android, you can pair them in **Settings → Device integration** to keep your library and state synced.

**macOS says KuroMusic cannot be opened because Apple cannot check it for malicious software**  
The builds are not Apple-notarized. Open **System Settings → Privacy & Security**, scroll down, and click **Open Anyway**.

**Windows SmartScreen warns about an unrecognized app**  
Select **More info**, then click **Run anyway**.

**The window does not open on Linux**  
KuroMusic renders through Vulkan, so ensure your GPU Vulkan drivers are installed (`mesa-vulkan-drivers` / `vulkan-radeon` / `vulkan-intel` or the proprietary NVIDIA driver). On Wayland compositors, you can also compare with XWayland using `WAYLAND_DISPLAY= kuromusic`.

**Where is my data stored?**  
Locally on your device (`~/.local/share/KuroMusic` on Linux). No data is sent to any server controlled by us.

---

## Building from source

### Prerequisites

- Latest stable [Rust](https://rustup.rs) toolchain
- Around 10 GB of free disk space for Cargo dependencies and build artifacts
- **macOS:** Xcode Command Line Tools (`xcode-select --install`)
- **Windows:** [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**
- **Linux:** Native system development headers (listed below)

### Quick start

```bash
git clone https://github.com/KiritoAPT2/KuroMusic-Desktop.git
cd KuroMusic-Desktop/native
cargo run --release
```

The compiled executable lands at `native/target/release/kuro-native` (`kuro-native.exe` on Windows).

### Linux dependencies

**Debian, Ubuntu, Linux Mint, Pop!_OS**
```bash
sudo apt update && sudo apt install -y \
  build-essential pkg-config \
  libasound2-dev libfontconfig1-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev libvulkan-dev
```

**Fedora, Nobara and RHEL-based distros**
```bash
sudo dnf install -y \
  gcc gcc-c++ make pkgconf-pkg-config \
  alsa-lib-devel fontconfig-devel libxkbcommon-devel wayland-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel vulkan-loader-devel
```

**Arch, CachyOS, Manjaro, EndeavourOS**
```bash
sudo pacman -S --needed \
  base-devel pkgconf \
  alsa-lib fontconfig libxkbcommon wayland \
  libx11 libxcursor libxrandr libxi vulkan-icd-loader vulkan-headers
```

**openSUSE Tumbleweed & Leap**
```bash
sudo zypper install -y \
  gcc gcc-c++ make pkg-config \
  alsa-devel fontconfig-devel libxkbcommon-devel wayland-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel vulkan-devel
```

To install dependencies, compile `--release`, and register the desktop entry & icon into `~/.local` in one command:

```bash
./scripts/build-linux.sh --deps --install
```

### Optional YouTube Music sign-in helper (`login/`)

Signing in to your YouTube Music account uses a standalone helper binary (`login/`) so the main player stays lightweight and never stores browser cookies in your library file. Session credentials live only in your OS keychain (Secret Service on Linux, Credential Manager on Windows, Keychain on macOS).

```bash
# On Linux (requires WebKitGTK & GTK3 dev packages)
cargo build --release --manifest-path login/Cargo.toml
```

### Optional integration keys

You can provide default API keys at build time (or configure your own directly in **Settings → Integrations**):

```bash
export LASTFM_API_KEY=...
export LASTFM_SECRET=...
export DISCORD_CLIENT_ID=...
```

Never commit private keys.

### Running tests

```bash
cd native
cargo check
cargo test --lib
```

---

## Contributing

1. Fork the repository and create a focused branch for one fix or feature.
2. Follow the existing codebase style and comment the *why* where logic is non-obvious.
3. Verify compilation and tests locally before opening a pull request.

Found a bug? Open an issue on [GitHub Issues](https://github.com/KiritoAPT2/KuroMusic-Desktop/issues) with your KuroMusic version, OS/distro, logs, and a screenshot if applicable.

---

## Disclaimer

KuroMusic Desktop is an independent, unofficial open-source project provided for personal and educational use, without warranty of any kind.

- KuroMusic Desktop is free and open source under GPL-3.0 and is not monetized.
- We deeply respect the work of artists, musicians, and creators — please support them through official platforms such as YouTube Premium or Apple Music.
- This project is **not affiliated with, endorsed by, or sponsored by** YouTube, YouTube Music, Google, Apple, Last.fm, ListenBrainz, Discord, or any third-party service.
- KuroMusic does not host, store, or distribute copyrighted audio; playback and metadata are fetched directly from third-party services or your own local files.

---

## Credits & Acknowledgments

- **[KuroMusic](https://github.com/KiritoAPT2/KuroMusic)** — the Android app inspiring KuroMusic Desktop's Aurora engine, theme customization, and Kuro Link sync.
- **[Mochy Desktop](https://github.com/ryukeicii/Mochy-Desktop)** by ryukeicii and contributors — the GPL-3.0 native Rust/wgpu desktop player that served as the foundation for this fork.
- **[AutoEq](https://github.com/jaakkopasanen/AutoEq)** ([Web](https://autoeq.app)) — headphone equalizer profiles.
- **[Inter](https://github.com/rsms/inter)** by [rsms](https://github.com/rsms) — UI typography.
- **[wgpu](https://github.com/gfx-rs/wgpu)** — cross-platform GPU rendering (Vulkan / Metal / DX12).
- **[winit](https://github.com/rust-windowing/winit)** — native windowing and input.
- **[cosmic-text](https://github.com/pop-os/cosmic-text)** — text shaping and font fallback.
- **[taffy](https://github.com/DioxusLabs/taffy)** — flexbox and grid layout.
- **[Symphonia](https://github.com/pdeljanov/Symphonia)** and **[cpal](https://github.com/RustAudio/cpal)** — audio decoding and playback.
- **[resvg](https://github.com/linebender/resvg)** — SVG icon rasterization.
- **[Lindera](https://github.com/lindera/lindera)** — Japanese lyric readings.
- **[Tokio](https://github.com/tokio-rs/tokio)** and **[reqwest](https://github.com/seanmonstar/reqwest)** — async runtime and networking.
- **[lofty](https://github.com/Serial-ATA/lofty-rs)** — local audio tag and cover art parsing.
- **[rusqlite](https://github.com/rusqlite/rusqlite)** — database syncing support.
- **[mdns-sd](https://github.com/keepsimple1/mdns-sd)** and **[ring](https://github.com/briansmith/ring)** — local network discovery and encrypted Kuro Link pairing.

### Lyrics APIs
- **Better Lyrics API** by [Boidushya](https://github.com/boidushya)
- **LyricsPlus** by [Ibra Al Tabian](https://github.com/ibratabian17/LyricsPlus)
- **SimpMusic Lyrics** by [maxrave-dev](https://github.com/maxrave-dev/SimpMusic)
- **LRCLIB** by [tranxuanthang](https://github.com/tranxuanthang/lrclib)
- **Unison Lyrics** ([better-lyrics/unison](https://github.com/better-lyrics/unison))
