<p align="center">
  <img src="packaging/icons/spotifast.svg" width="88" alt="Spotifast">
</p>

<h1 align="center">Spotifast · Lyrics Edition</h1>

<p align="center">
  <strong>A native Spotify client with animated lyrics and a local plugin manager.</strong><br>
  Rust &nbsp; · &nbsp; egui &nbsp; · &nbsp; WebAssembly &nbsp; · &nbsp; MIT
</p>

Known issue: Karaoke Mode is currently not working.

<p align="center">
  <a href="#quick-start">Quick start</a> &nbsp; / &nbsp;
  <a href="#sing-along">Karaoke</a> &nbsp; / &nbsp;
  <a href="plugins/README.md">Plugin guide</a> &nbsp; / &nbsp;
  <a href="plugins/examples/Ripple.wat">Example plugin</a>
</p>

---

This independent fork of [Spotifast](https://github.com/crmne/spotifast) that brings full plugin support and beautiful lyrics to the foreground. Open **Plugins** next to **Home**, choose a highlight style, and let the album artwork move behind the words. Your choices stay on your computer.

| Feature | What it does |
| --- | --- |
| **Beautiful Lyrics** | Follows synced lines with a bright highlight. Classic lifts each letter as the highlight passes. Soft Sweep keeps letters still. |
| **Ambient Flow** | Moves a blurred version of the cover behind fullscreen lyrics. Respects reduced motion. |
| **Karaoke Mode** | Enlarges lyrics and offers a vocal reduction switch in the side panel and fullscreen view. |
| **Plugin manager** | Discovers local WebAssembly effects, remembers your selection and reloads edits while the app runs. |

## Quick start

Download installer/portable version from the [releases tab](https://github.com/noobsphaire/spotifast-fork-plugins/releases/tag/v0.18.1) OR (if you want to build it yourself)

Use Rust 1.98 or newer. On Windows, install the Visual Studio C++ build tools and Windows SDK. From the repository root, build with native audio and without the optional MilkDrop visualizer.

```sh
cargo run --locked --no-default-features --features soloist-native-audio
```

For a release build, replace `run` with `build --release`. The Windows executable will be at `target/release/spotifast.exe`. See the [upstream build guide](https://spotifast.rocks/getting-started/#build-from-source) for Linux dependencies and MilkDrop prerequisites.

1. Sign in and play a track with synced lyrics.
2. Open **Plugins → Beautiful Lyrics → Settings** and choose **Classic** or **Soft Sweep**.
3. Open lyrics and expand to fullscreen. Click a timed line to jump to it.

The animation estimates progress between line timestamps. Plain lyrics have no timed sweep.

## Sing along

Turn on **Karaoke Mode** in Plugins. Use **Vocal reduction** in lyrics to compare the original mix with the reduced one. The switch affects playback even when you close lyrics.

> **Windows Soloist and remote devices** cannot apply the filter. Choose **Use built-in player**, resume playback on this computer and turn off mono. Switching players can stop the current track.

The filter reduces shared stereo content while preserving low bass. It can soften centered instruments, and vocals mixed to the sides can remain.

## Make a plugin

Try [Ripple](plugins/examples/Ripple.wat) with **Plugins → Install plugin**, then choose **Enable**. You can also drop a trusted `.wat` or `.wasm` file directly into the **Open plugins folder** location. The manager checks for edits about every two seconds.

The [developer guide](plugins/README.md#writing-a-plugin) walks through a first effect, the `lyrics_v1` interface and troubleshooting. Each plugin controls the brightness and lift of the active lyric. One lyric effect can run alongside both built-in modes.

## Source notes

- [Plugin host](src/plugins.rs) · [Lyrics renderer](src/ui/lyrics.rs) · [Audio processing](src/eq.rs) · [Plugin controls](src/ui/settings.rs)
- This is a source snapshot. The upstream updater can replace a custom build. Turn off automatic updates in Settings if you want to keep this fork.
- The upstream mock Cast signing key is excluded. Only tests that simulate a signing device need `SPOTIFAST_CAST_TEST_KEY` pointing to the original upstream test fixture. No key is needed to build or run the app.

## Credits

Based on [crmne/spotifast](https://github.com/crmne/spotifast) by Carmine Paolino and contributors. This fork is independent of Spotify. Distributed under the [MIT license](LICENSE).
