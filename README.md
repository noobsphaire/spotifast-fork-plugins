<p align="center">
  <img src="packaging/icons/spotifast.svg" width="88" alt="Spotifast">
</p>

<h1 align="center">Spotifast · Lyrics Edition</h1>

<p align="center">
  <strong>Synced lyrics, moving album colors and animated playlist covers.</strong><br>
  A native Spotify client built with Rust, egui and WebAssembly.
</p>

<p align="center">
  <a href="https://github.com/noobsphaire/spotifast-fork-plugins/releases/latest"><strong>Download for Windows x64</strong></a>
  &nbsp; · &nbsp; <a href="#quick-start">Quick start</a>
  &nbsp; · &nbsp; <a href="#plugins">Plugins</a>
  &nbsp; · &nbsp; <a href="plugins/README.md">Developer guide</a>
</p>

## Quick start

1. Open the [latest release](https://github.com/noobsphaire/spotifast-fork-plugins/releases/latest) and expand **Assets**. Choose the **.msi** installer or extract the Windows **.zip** and run `spotifast.exe`.
2. Sign in, play a song with synced lyrics and open **Lyrics**. Click a timed line to jump to it.
3. Select **Plugins** next to **Home**. Open **Beautiful Lyrics → Settings** to choose a highlight style, then try **Ambient Flow** to bring the album colors into the rest of the window.

## Plugins

| Plugin | What you can do |
| --- | --- |
| **Beautiful Lyrics** | Follow the current line in the sidebar or fullscreen. **Classic** lifts each letter as it lights up. **Soft Sweep** keeps the letters still. |
| **Ambient Flow** | Animate blurred album artwork behind the lyrics. In **Settings**, blend it into the main page, library sidebar and player bar independently. |
| **GIF playlist covers** | Animate your playlist artwork in the playlist header and library sidebar. |
| **Discord Rich Presence** | Show the current song, artist and available Spotify artwork on your Discord profile. Off by default on Windows. |
| **Karaoke Mode** | Enlarge the lyrics for singing along. See the [vocal reduction limitation](#karaoke-mode). |

Beautiful Lyrics estimates the sweep between line timestamps. Untimed lyrics stay still. Reduced motion keeps Ambient Flow and GIF covers static.

### Animated playlist covers

Enable **Plugins → GIF playlist covers**, open a playlist you can edit and choose a GIF in **Edit playlist**. Save the change to see it animate.

**The animation stays on this computer.** Spotify receives a JPEG of the first frame, which is what other listeners see. Choose a still image to remove the local animation.

| File size | Dimensions | Frames | Total pixels |
| --- | --- | --- | --- |
| Up to 20 MB | Up to 1024 × 1024 | Up to 180 | Up to 12 million |

All four limits apply together. For example, a 320 × 320 GIF with 110 frames uses 11,264,000 pixels and fits the pixel budget.

### Discord Rich Presence

Open Discord desktop, allow activity sharing in Discord and turn on **Plugins → Discord Rich Presence**. Start a song to share it. Pause playback or turn the plugin off to clear your activity. No Discord developer account or bot token is needed.

### Karaoke Mode

> [!IMPORTANT]
> Vocal reduction does not work with Soloist or remote playback. You can still use the larger lyrics.

To try vocal reduction, choose **Use built-in player**, play locally in stereo with mono turned off, then open **Lyrics → Vocal reduction**. Switching players can stop the current track. The filter can soften centered instruments and leave some vocals audible.

## Updates

Open **Settings → Check for updates** to check manually. Automatic checks run at startup and every six hours when network settings allow. With **Update automatically** enabled, fully quit Spotifast, including the tray icon, and reopen it to apply a downloaded update.

Windows x64 builds verify the publisher’s signature and package hash before installation. Stable builds skip prereleases. If you use a version older than **0.18.2**, install the latest Lyrics Edition manually once to switch to this fork’s update channel.

## Make a lyrics plugin

Start with [Ripple](plugins/examples/Ripple.wat). Choose **Plugins → Install plugin**, select the file and click **Enable**. You can also use **Open plugins folder** and drop in a trusted `.wat` or `.wasm` file. Spotifast looks for changes about every two seconds.

The [plugin guide](plugins/README.md#writing-a-plugin) explains how to control brightness and letter lift through `lyrics_v1`. This interface is for lyric effects. Features such as Discord Rich Presence are built into the app.

## Build from source

Use Rust 1.98 or newer. Windows builds need the Visual Studio C++ build tools and Windows SDK. From the repository root, build with native audio and the optional MilkDrop visualizer disabled.

```sh
cargo build --release --locked --no-default-features --features soloist-native-audio
```

The Windows executable is at `target/release/spotifast.exe`. See the [upstream build guide](https://spotifast.rocks/getting-started/#build-from-source) for Linux dependencies and MilkDrop prerequisites.

The upstream mock Cast signing key is excluded. Only tests that simulate a signing device need `SPOTIFAST_CAST_TEST_KEY` pointing to the upstream fixture.

[Plugin host](src/plugins.rs) · [Lyrics renderer](src/ui/lyrics.rs) · [Discord integration](src/discord.rs) · [Publishing updates](packaging/windows/updates.md)

## Credits

Built with ❤️ by [Carmine Paolino](https://github.com/crmne), [noobsphaire](https://github.com/noobsphaire) and contributors.

Lyrics Edition is an independent fork of [Spotifast](https://github.com/crmne/spotifast). It is unaffiliated with Spotify. Distributed under the [MIT license](LICENSE).
