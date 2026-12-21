<p align="center">
  <img src="packaging/icons/spotifast.svg" width="76" alt="">
</p>

<h1 align="center">Spotifast Plus</h1>

<p align="center">
  A native Spotify client with floating lyrics, animated artwork and local plugins.
</p>

<p align="center">
  <a href="https://github.com/noobsphaire/spotifast-fork-plugins/releases/latest"><strong>Download for Windows x64</strong></a>
  &nbsp; · &nbsp; <a href="#desktop-lyrics">Desktop Lyrics</a>
  &nbsp; · &nbsp; <a href="#lyrics-studio">Lyrics Studio</a>
  &nbsp; · &nbsp; <a href="plugins/README.md">Plugin guide</a>
  &nbsp; · &nbsp; <a href="LICENSE">MIT license</a>
</p>

---

**Lyrics Edition is now Spotifast Plus.** Version 0.19.2 adds a floating lyrics window, a live style editor and a shortcut for the player bar visualizer. Look for the white play icon. [Read the release notes](packaging/release-notes/v0.19.2.md).

## Get started

1. Open the [latest release](https://github.com/noobsphaire/spotifast-fork-plugins/releases/latest) and expand **Assets**.
2. Choose the **.msi** for a Start menu shortcut, or extract the **Windows x64 .zip** to a writable folder and run `spotifast.exe`. Keep `spotifast-portable.txt` beside it.
3. Sign in, start a song with synced lyrics and click **Plugins** next to **Home**.

Upgrading from Lyrics Edition? Keep using the same installation type. The installer retains the previous folder name for compatibility. Your existing tray color choice takes priority over the new white default.

## Desktop Lyrics

Turn on **Plugins → Desktop Lyrics** to see the current line above your other windows. The next line appears underneath so you can see what’s coming.

| To… | Do this |
| --- | --- |
| Move the overlay | Drag the words to another position or monitor. |
| Hide the background | Set **Background opacity** to **0%** in Lyrics Studio. |
| Show only the current line | Clear **Show the next line** in Lyrics Studio. |
| Close the overlay | Hover over the window and click **×**, or turn it off in Plugins. |

Before the first line, the overlay shows the song title. If a track has no timing information, open the lyrics panel to read any available plain lyrics.

## Lyrics Studio

Open **Plugins → Lyrics Studio → Settings**. Try a combination in the live preview, then adjust it while the song plays. Changes save automatically.

| Control | What changes |
| --- | --- |
| **Font** | Choose Original, Regular, Bold or Mono. |
| **Size and alignment** | Scale text from 75% to 150%. Follow the reading direction with Auto, or choose left, center or right. |
| **Spacing and blur** | Give lines more room and soften inactive words. Hover over a blurred line in the lyrics panel to read it clearly. |
| **Animation** | Turn off the moving highlight while keeping the current line visible. |
| **Desktop overlay** | Adjust window width, background opacity and the next-line preview. |

**Try it for sing-alongs** · Choose Bold, center the text, set size to 125% and leave the next line visible. **Reset to defaults** restores the Studio settings.

## More in Plugins

| Feature | How it works |
| --- | --- |
| **Beautiful Lyrics** | Classic lifts letters as the highlight passes. Soft Sweep keeps them still. Progress is estimated between line timestamps. Click a timed line in the sidebar or fullscreen to seek. |
| **Ambient Flow** | Blurred album artwork moves behind lyrics. Blend it into the main page, library sidebar and player bar independently. |
| **Player Bar Visualizer** | Toggle the effect behind the playback controls. Turning it back on restores the previous spectrum or waveform. Choose the style in Settings. |
| **GIF playlist covers** | Animate artwork in the playlist header and library list or grid. |
| **Karaoke Mode** | Enlarge lyrics and try vocal reduction on local stereo playback. |

### Animated covers

Enable **GIF playlist covers**, open a playlist you can edit, choose a GIF in **Edit playlist** and save. Spotify receives a JPEG of the first frame. The animation stays on this computer. Replace the GIF with a still image to remove the local animation.

A GIF must fit all four limits: **20 MB**, **1024 pixels per side**, **180 frames** and **12 million total pixels**. For example, 320 × 320 × 110 frames uses 11,264,000 pixels. Reduced motion keeps animated covers and Ambient Flow still.

### Karaoke on Windows

The built-in player filters local stereo audio directly. With **Soloist**, turn off mono, play on the default output and select **Vocal reduction off** in Lyrics to start the experimental filter. Switch it off again to restore the original mix. No virtual cable is required.

> [!IMPORTANT]
> Soloist Karaoke temporarily lowers the Soloist session in the Windows mixer and plays a filtered copy. A short delay and faint vocals can remain. If the app crashes and Soloist stays quiet, restore its mixer slider. Remote devices cannot use the filter.

## Updates

Use **Settings → Check for updates** to check now. Automatic checks run at startup and every six hours when network settings allow. With **Update automatically** enabled, fully quit the app, including the tray icon, and reopen it to apply a downloaded update.

The Windows updater verifies the publisher’s signature on the checksum file and the downloaded package hash. Stable builds skip prereleases. Versions older than 0.18.2 need a one-time manual upgrade to use this fork’s update channel.

## Create a lyrics plugin

Try [Ripple](plugins/examples/Ripple.wat) with **Plugins → Install plugin**, then choose **Enable**. You can also drop a trusted `.wat` or `.wasm` file into **Open plugins folder**. The manager looks for changes about every two seconds.

The [developer guide](plugins/README.md#writing-a-plugin) explains how the `lyrics_v1` interface controls letter brightness and lift.

## Build from source

Use Rust 1.98 or newer. On Windows, install the Visual Studio C++ build tools and Windows SDK. From the repository root, build with native audio and without the optional MilkDrop visualizer.

```sh
cargo build --release --locked --no-default-features --features soloist-native-audio
```

The Windows executable is at `target/release/spotifast.exe`. See the [upstream build guide](https://spotifast.rocks/getting-started/#build-from-source) for platform dependencies. The Plus packages described here target Windows x64.

The upstream mock Cast signing key is excluded. Only tests simulating a signing device need `SPOTIFAST_CAST_TEST_KEY` pointing to the upstream fixture.

[Desktop and Studio](src/ui/studio.rs) · [Lyrics renderer](src/ui/lyrics.rs) · [Plugin host](src/plugins.rs) · [Publishing updates](packaging/windows/updates.md)

## Credits

Built with ❤️ by [Carmine Paolino](https://github.com/crmne), [noobsphaire](https://github.com/noobsphaire) and contributors.

Spotifast Plus is an independent fork of [Spotifast](https://github.com/crmne/spotifast). It is unaffiliated with Spotify and distributed under the [MIT license](LICENSE).
