# Mochy Desktop 1.0.9 · Bento y Monochrome

Esta versión parte de [Mochy Desktop 1.0.8 de ryukeicii](https://github.com/ryukeicii/Mochy-Desktop). Puedes probar el reproductor desde el código fuente sin instalar una versión anterior.

## Configuración gráfica en Windows

Después de elegir el idioma, el instalador prueba el rendimiento gráfico del equipo y recomienda un perfil. Puedes elegir otra opción antes de continuar.

- **Equilibrado** adapta los efectos al equipo.
- **Alto rendimiento** prioriza la fluidez y los efectos visuales con mayor consumo de recursos.
- **Compatibilidad** reduce la carga gráfica para equipos antiguos o con problemas de visualización.

Mochy aplica la elección una sola vez por instalación. Si luego cambias el perfil en **Ajustes → Personalización**, la aplicación respeta tu elección al reiniciarse.

![Selección del perfil gráfico durante la instalación en Windows](docs/capturas/graficos.png)

## Cambios desde la 1.0.8

- **Interfaz Bento.** La barra lateral compacta deja más espacio para las carátulas. El reproductor queda abajo y puedes recorrer las filas con las flechas o arrastrando con el ratón.
- **Música y descargas.** Se añadió una vista de descargas y se incorporaron Monochrome y Navidrome como fuentes de reproducción.
- **Audio.** El laboratorio de audio incorpora efectos y opciones de mezcla entre canciones. La lógica de reproducción contempla el cambio de fuente si se interrumpe la pista.
- **Personalización.** Puedes ajustar el desenfoque, editar módulos de tema y cambiar el perfil gráfico en Ajustes → Personalización.
- **Correcciones.** Al marcar o desmarcar una canción desde su menú se conservan los demás favoritos. Al restaurar la ventana, su posición se ajusta al área útil de la pantalla. Hay pruebas para ambos casos en [el motor](core/tests/song_menu_likes.rs) y [la interfaz](native/src/placement.rs).

![Búsqueda con navegación Bento y reproductor inferior](docs/capturas/buscar.png)

## Probar sin instalador

Instala [Rust estable](https://rustup.rs) y Git. En Windows necesitas Visual Studio Build Tools con Desarrollo para el escritorio con C++, el SDK de Windows y .NET Framework 4.x. Para Monochrome en Windows x64 instala el entorno de ejecución de WebView2. Se incluyen las bibliotecas necesarias del SDK 1.0.2903.40 con sus avisos de licencia. En macOS instala las herramientas de línea de comandos de Xcode. En Linux consulta [las dependencias por distribución](#building-on-linux).

Cargo descarga las dependencias la primera vez.

~~~
git clone https://github.com/SeaTobias3434/Mochy-Desktop-Bento-Monochrome.git
cd Mochy-Desktop-Bento-Monochrome
cargo build --locked --manifest-path native/Cargo.toml --bins
cargo run --locked --manifest-path native/Cargo.toml --bin mochy-native
~~~

El reproductor y la herramienta MCP quedan en `native/target/debug/`. Para una compilación optimizada añade `--release` a ambos comandos de Cargo. Para ejecutar las pruebas desde la raíz usa los comandos siguientes.

~~~
cargo test --locked --manifest-path core/Cargo.toml
cargo test --locked --manifest-path native/Cargo.toml
~~~

## Empaquetado opcional para Windows

Con PowerShell 7 ejecuta `pwsh -File ./Installer28/windows/build.ps1`. Este script compila los dos ejecutables y llama al kit compartido. Para x86 instala primero el destino con `rustup target add i686-pc-windows-msvc` y añade `-Arch x86` al comando de PowerShell.

### Building on Linux

Install the build packages for your distro first.

**Debian, Ubuntu, Linux Mint, Pop!_OS**

```bash
sudo apt update && sudo apt install -y \
  build-essential pkg-config \
  libasound2-dev libfontconfig1-dev libxkbcommon-dev libwayland-dev \
  libx11-dev libxcursor-dev libxrandr-dev libxi-dev libvulkan-dev
```

**Fedora, Nobara and other RHEL-based distros**

```bash
sudo dnf install -y \
  gcc gcc-c++ make pkgconf-pkg-config \
  alsa-lib-devel fontconfig-devel libxkbcommon-devel wayland-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel vulkan-loader-devel
```

**Arch, EndeavourOS, Manjaro, CachyOS**

```bash
sudo pacman -S --needed \
  base-devel pkgconf \
  alsa-lib fontconfig libxkbcommon wayland \
  libx11 libxcursor libxrandr libxi vulkan-icd-loader vulkan-headers
```

**openSUSE Tumbleweed and Leap**

```bash
sudo zypper install -y \
  gcc gcc-c++ make pkg-config \
  alsa-devel fontconfig-devel libxkbcommon-devel wayland-devel \
  libX11-devel libXcursor-devel libXrandr-devel libXi-devel vulkan-devel
```

Then build it, or let the helper script install the packages, build Mochy and add it to your app launcher in one go:

```bash
cargo build --release --manifest-path native/Cargo.toml   # build only
./scripts/build-linux.sh --deps --install                 # or everything at once
```

### Optional keys

Mochy builds fine without these, people then type their own under Settings → Integrations. To bake them in, set them in your terminal before building (or as repository secrets for the GitHub workflow):

```bash
export LASTFM_API_KEY=...
export LASTFM_SECRET=...
export DISCORD_CLIENT_ID=...
```

Never commit your keys.

### Check your change

```bash
cd native
cargo check    # does it compile?
cargo test     # engine, toolkit and layout tests
```

Use `cargo run` (a dev build) while you're playing around, it compiles much much faster. Judge smoothness on a `--release` build.

---

## Contributing

Want to send a fix? The short version:

1. Fork, make a short branch, keep one fix or feature per pull request.
2. Match the code around you. make comment readable lol. says why, not what.
3. Test it on your system, then open the pull request.

> [!NOTE]
> AI written code is fine, blind AI slop is not. Read it, run it and understand it before you send it.

Found a bug? Report it on [issues](https://github.com/SeaTobias3434/Mochy-Desktop-Bento-Monochrome/issues) with your Mochy version, your system (macOS, Windows or which Linux distro), and what happened. Running Mochy from a terminal prints what went wrong, so paste that too, plus a screenshot if you can.

---

## Disclaimer

Mochy is an independent, unofficial project made for personal and educational use. It is provided as is, without warranty of any kind.

- Mochy is fully open source and made purely for educational and personal use. That's why we don't sell or monetize it, and we have no plans to. Thanks!
- We deeply respect the hard work of artists, musicians and content creators. Without them there is no Mochy either. Please subscribe to Apple Music or YouTube Premium to support the creators you listen to.
- It is **not affiliated with, endorsed by, or sponsored by** YouTube, YouTube Music, Google, Apple, Last.fm, ListenBrainz, Discord or any other service it can connect to. All names, logos and brands belong to their respective owners.
- Mochy does not host, store or distribute any music. Everything is fetched from third-party services when you ask for it, and those services can change or stop working at any time.
- You are responsible for how you use the app, including the terms of service of the accounts and services you connect and the copyright laws where you live.

---

## Forking Mochy

Forks are welcome, that's what open source is for! Just two asks:

- **Keep the credit.** If you rename it, please keep the credits of this app and of the projects that made Mochy possible.
- **Keep it free.** Mochy is not monetized and never will be. Please don't put features behind a paywall. A donation page is fine.

---

## These incredible projects helped mochy a lot! check them out too :3

- **[Mochy Music](https://github.com/realidkroo/mochy-music)**, the Android app this one comes from. The design, the transport animations and the Mochy Link protocol all started there.
- **[AutoEq](https://github.com/jaakkopasanen/AutoEq)** ([Web](https://autoeq.app)), the headphone equalizer profiles.
- **[Inter](https://github.com/rsms/inter)** by [rsms](https://github.com/rsms), the typeface.
- **[wgpu](https://github.com/gfx-rs/wgpu)**, drawing on Metal, DirectX 12 and Vulkan from one codebase.
- **[winit](https://github.com/rust-windowing/winit)**, the window and input.
- **[cosmic-text](https://github.com/pop-os/cosmic-text)**, text shaping and font fallback.
- **[taffy](https://github.com/DioxusLabs/taffy)**, flexbox and grid layout.
- **[Symphonia](https://github.com/pdeljanov/Symphonia)** and **[cpal](https://github.com/RustAudio/cpal)**, decoding and playing the audio.
- **[resvg](https://github.com/linebender/resvg)**, the icons.
- **[Lindera](https://github.com/lindera/lindera)**, Japanese lyric readings.
- **[Tokio](https://github.com/tokio-rs/tokio)** and **[reqwest](https://github.com/seanmonstar/reqwest)**, talking to YouTube Music, the lyrics sites and everything else.
- **[lofty](https://github.com/Serial-ATA/lofty-rs)**, reading tags and artwork from your local files.
- **[rusqlite](https://github.com/rusqlite/rusqlite)**, reading the phone's library when it syncs.
- **[mdns-sd](https://github.com/keepsimple1/mdns-sd)** and **[ring](https://github.com/briansmith/ring)**, finding your phone on the wi-fi and pairing with it safely.

---

## Open source APIs mochy talks to!!

These are the open source APIs mochy gets its lyrics from. They r free for everyone because of these good people, so go give them a star!

- **Better Lyrics API** by [Boidushya](https://github.com/boidushya) ([repos](https://github.com/better-lyrics/api))
- **LyricsPlus** by [Ibra Al Tabian](https://github.com/ibratabian17) ([repos](https://github.com/ibratabian17/LyricsPlus))
- **SimpMusic Lyrics** by [maxrave-dev](https://github.com/maxrave-dev) ([repos](https://github.com/maxrave-dev/SimpMusic))
- **LRCLIB** by [tranxuanthang](https://github.com/tranxuanthang) ([repos](https://github.com/tranxuanthang/lrclib) / [Website](https://lrclib.net/))
- **Unison Lyrics** ([repos](https://github.com/better-lyrics/unison))
- **lrc.red** ([Web](https://lrc.red)), word timed lyrics for millions of songs, free for everyone

---

<div align="center">
  <sub>star the repo plssss apreciate it!!!!!</sub>
</div>
