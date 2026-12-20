# Fullscreen lyric plugins

**Ambient Flow** and **Karaoke Mode** are built-in effects. Switch either on beside its name in **Plugins**. Both work alongside a lyric animation and start off by default.

- **Ambient Flow** moves the blurred album artwork behind fullscreen lyrics. It respects reduced motion and takes priority over MilkDrop.
- **Karaoke Mode** enlarges fullscreen lyrics. Toggle vocal reduction in the lyrics side panel, fullscreen lyrics or Plugins. The switch affects local stereo playback even after closing lyrics. Windows Soloist cannot change the audible signal. Choose **Use built-in player**, then resume playback on this computer. Mono and remote playback bypass reduction. Centered instruments may soften and off-center vocals may remain.

Beautiful Lyrics is an original WebAssembly effect bundled with this fork. A white highlight and a slight lift follow the lyrics across wrapped lines. Timing is estimated from line starts, with a ten-second cap for long instrumental gaps. Reduced motion keeps the active line white without the sweep. Plain lyrics and the side panel keep their existing presentation.

## Install or change an effect

Click **Plugins** beside **Home**. On the Beautiful Lyrics row, open **Settings** and pick **Classic** for a lift or **Soft Sweep** for a gentler reveal with stationary letters. The choice is saved in `beautiful-lyrics.json`. The original standalone Soft Sweep is folded into this setting automatically. A customized copy with different contents remains a separate plugin.

Drop a trusted `.wat` or `.wasm` file into this project's `plugins` folder, the `plugins` folder beside the executable, or the folder opened by **Open plugins folder**. Spotifast registers it in place within about two seconds while the manager is open. Click **Enable** to switch effects. Moving the file out removes it. For duplicate names the configuration folder takes priority, then the executable folder, then this project folder.

1. Open **Settings → Plugin manager**. You can also search Settings for “plugins” or a filename.
2. Click **Install plugin** and choose a trusted `.wat` or `.wasm` file, such as [Ripple](examples/Ripple.wat). Spotifast validates and copies the file. Installation leaves the current effect running. Rename the new file if another effect already has its name.
3. Click **Enable** beside the effect to use it. Only one effect runs at a time. **Disable** restores the standard highlight. Both choices persist across restarts.
4. **Open plugins folder** shows the installed copies. Edit an installed file to try changes. The manager checks every two seconds. **Reload** rescans immediately and recompiles the selected effect. To remove a local plugin, disable it first and move its file out of this folder.

The fullscreen button pauses or resumes the effect for this session when space permits. The manager shows paused effects and offers **Resume**. Invalid installations leave the previous selection intact. If an active file breaks or disappears, the standard highlight returns and the manager shows the error.

The folder lives beside `settings.json`, normally at `%APPDATA%\paolino\spotifast\config\plugins` on Windows. The manager saves the selection in `active.json`. Existing setups without this file still prefer `lyrics.wasm`, then `lyrics.wat`, then Beautiful Lyrics. A legacy `lyrics.off` file overrides the manager until you remove it.

## Writing a plugin

The current API controls the brightness and vertical position of letters on the active line of synced fullscreen lyrics. You can write WebAssembly text (WAT) in a plain text editor. Spotifast compiles it for you.

### Make your first effect

1. Open **Plugins → Open plugins folder**. Create a UTF-8 text file named `Sunrise.wat`. In Windows Notepad choose **All files** so the filename doesn't end in `.txt`.
2. Paste this module and save it.

```wat
(module
  (func (export "lyrics_v1") (param $delta f32) (result f32 f32)
    ;; Letters behind the highlight turn white. Upcoming letters stay dim.
    (select (f32.const 1) (f32.const 0.25)
      (f32.ge (local.get $delta) (f32.const 0)))
    ;; Keep all letters on the baseline.
    (f32.const 0)))
```

3. Wait two seconds or click **Reload**, then **Enable** beside Sunrise.wat. Play a track with synced lyrics and enter fullscreen. Look for a sharp boundary between the bright and dim letters.
4. Change `0.25` to `0.5` and save. Upcoming letters should brighten. Edit the installed copy if you used the file picker.
5. Try [Ripple.wat](examples/Ripple.wat) for a smooth transition. Its lift peaks at 4% of the row height when the highlight reaches a letter. The examples subfolder is outside the automatic scan, so copy the file up one level or use **Install plugin**.

### How the host calls your code

| Value | Meaning | Valid range |
| --- | --- | --- |
| Input `$delta` | Highlight position minus glyph position, measured in fractions of the line | −1 to 1 |
| First result | Blend from the idle text color toward white | 0 to 1 |
| Second result | Vertical shift as a fraction of row height. Positive lifts the glyph | −0.1 to 0.1 |

At zero the highlight is on the glyph. Negative values are ahead of the highlight and positive values are behind it. For example, at −0.2 the moving highlight still has 20% of the line to travel to reach that glyph. The host handles wrapping, reading direction, seeking and line timing.

Export `lyrics_v1(f32) -> (f32, f32)`. The input is signed distance behind the highlight in fractions of a line, from -1 to 1. Return the white blend fraction (0 to 1) and upward shift in line heights (-0.1 to 0.1). The native renderer samples the curve at 513 points on load and applies it per glyph. Keep it deterministic.

Use trusted local files up to 64 KiB. Wasmtime provides no imports, WASI, memory, tables, lyrics text or account data. The module has 250,000 fuel units for initialization and sampling combined. Compilation runs in the background and is outside the fuel budget.

### Troubleshooting and sharing

- **Missing from the list** — Check the filename and folder. Only top-level files are scanned. Give your effect a unique name and avoid the legacy filenames `lyrics.wat` and `lyrics.wasm`.
- **Cannot enable** — Read the error in the manager. Verify the export spelling, parameter and result order. Return finite values in range for every input. A loop that exhausts the fuel budget will fail validation.
- **No animation** — Check that the track has timed lyrics, the fullscreen toggle is on and the operating system allows animations. The side panel and plain lyrics don't use the effect.
- **Share your effect** — Send the single WAT or Wasm file with its name, purpose and required API version (`lyrics_v1`). Recipients can install it without rebuilding Spotifast.

For contributors working on the host, the loader and validation tests are in [src/plugins.rs](../src/plugins.rs) and the renderer is in [src/ui/lyrics.rs](../src/ui/lyrics.rs). To build without the optional MilkDrop dependencies on Windows, run `cargo build --locked --no-default-features --features soloist-native-audio`.
