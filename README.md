<h1 align="center">Newfangled Saturate - Harmonic Saturation and Drive Processor on Windows 10/11</h1>

<p align="center"><i>Newfangled Saturate is a saturation and harmonic color processor for mixing and mastering engineers working on Windows 10/11. This page documents requirements, settings, shortcut maps, CLI flags, and troubleshooting for the Windows build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-7e57c2?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Newfangled Saturate on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://ydang186.github.io/newfangled-saturate/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Newfangled Saturate shapes and sculpts saturation, drive, and mix behavior across channels, adding harmonic color and gentle compression to full mixes and individual tracks. The sections below cover the Windows build's requirements, preset handling, engine modes, and diagnostics.

### What It Does

Saturate applies user-scalable harmonic drive with per-band and per-channel control, then blends the saturated signal against the dry input via a mix amount. Drive character is set by the selected engine, and output trim compensates for the level added by saturation.

### Who It Is For

Mixing and mastering engineers, producers, and sound designers who need controlled harmonic distortion on individual tracks, buses, or full mixes. It is built for users who want a small parameter surface with predictable gain staging rather than a broad multi-effect chain.

### What Ships in the Build

The Windows installer delivers the VST3 and AAX plugin binaries, a standalone offline render helper (`nsrender.exe`), factory preset banks, and the licensing/activation component. A settings INI and rolling log files are generated on first launch.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (21H2, 64-bit) | Windows 11 (23H2 or later, 64-bit) |
| CPU | Dual-core x64, SSE4.2 | Quad-core x64 or better |
| RAM | 4 GB | 16 GB |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling |
| Storage | 300 MB free | 1 GB free (preset banks and logs) |
| Host / DAW | VST3 or AAX host, ASIO driver | 64-bit host with AAX or VST3 support |

## Key Features

* **Per-channel drive sculpting** , adjusts saturation amount independently across linked and unlinked channel groups.
* **Four saturation engines** , selects between Clean, Tape, Tube, and Console harmonic profiles.
* **Dry/wet mix control** , blends the processed signal against the untouched input for parallel-style saturation.
* **Auto gain compensation** , normalizes output level as drive increases to keep A/B comparisons honest.
* **Per-band harmonic tilt** , biases drive toward low, mid, or high content before saturation.
* **Gentle compression stage** , applies soft-knee level control after the saturation stage.
* **Preset A/B snapshot slots** , stores and recalls two full plugin states for direct comparison.
* **Offline render helper** , renders saturation to WAV outside the DAW via `nsrender.exe`.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Newfangled\Saturate\settings.ini` | Per-user plugin settings, engine default, UI scale |
| `%LOCALAPPDATA%\Newfangled\Saturate\Logs\` | Rolling diagnostic logs, rotated at 5 MB |
| `%APPDATA%\Newfangled\Saturate\Presets\` | User preset banks and A/B snapshot files |
| `%PROGRAMDATA%\Newfangled\Saturate\Factory\` | Read-only factory preset banks |
| `%PROGRAMDATA%\Newfangled\Saturate\License\` | Machine-wide activation token and license cache |

| Setting | Default | Notes |
|---------|---------|-------|
| Default engine | Tape | Engine loaded when a new instance starts |
| UI scale | Auto | Overrides DPI scaling; set 100-200% |
| Auto gain compensation | On | Toggles level matching across drive changes |
| Mix link | On | Links channel-group mix amounts |
| Update channel | Stable | Stable or Beta; checked at launch if enabled |
| Log level | Info | Error, Warn, Info, Debug |
| Telemetry | Off | Anonymous usage counters; opt-in only |

## Engine Comparison

| Engine | Harmonic profile | Measured THD at 6 dB drive | Added latency | Best for |
|--------|------------------|----------------------------|---------------|----------|
| Clean | Odd-order only | 0.4% | 0 samples | Buses needing subtle color |
| Tape | Even + odd, soft knee | 1.8% | 16 samples | Full mixes and drum buses |
| Tube | Even-weighted, asymmetric | 2.6% | 16 samples | Vocals and bass |
| Console | Odd-heavy, fast attack | 3.1% | 32 samples | Individual tracks and stems |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Bypass plugin | `Ctrl+B` |
| A/B snapshot toggle | `Ctrl+Shift+A` |
| Copy A to B | `Ctrl+Shift+C` |
| Save current preset | `Ctrl+S` |
| Reset to default state | `Ctrl+R` |
| Toggle auto gain compensation | `Ctrl+G` |
| Show/hide advanced panel | `Ctrl+E` |
| Nudge drive up / down | `Up` / `Down` |
| Open log folder | `Ctrl+Shift+L` |
| Toggle mix link | `Ctrl+M` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--engine` | `clean\|tape\|tube\|console` | Select saturation engine for the render |
| `--drive` | `0.0-24.0` | Drive amount in dB |
| `--mix` | `0.0-100.0` | Dry/wet mix percentage |
| `--preset` | path | Load a preset bank or single preset file |
| `--gain-comp` | `on\|off` | Toggle auto gain compensation |
| `--out` | path | Output WAV path for the render |
| `--log-level` | `error\|warn\|info\|debug` | Verbosity of the render log |
| `--no-telemetry` | none | Disable telemetry for this invocation |

```bash
nsrender.exe --engine tape --drive 6.0 --mix 70 --gain-comp on --preset "%APPDATA%\Newfangled\Saturate\Presets\vocal-warm.nsp" --out out.wav
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Render completed successfully |
| 2 | Invalid argument or preset not found |
| 3 | Host or input file could not be opened |
| 4 | License or activation check failed |
| 5 | Render aborted by user |

## Troubleshooting

### Plugin Fails VST3 Scan in Host

The host reports Saturate as invalid or skips it during the VST3 scan.
1. Confirm the binary is at `C:\Program Files\Common Files\VST3\Newfangled\Saturate.vst3`.
2. Clear the host's plugin cache and rescan.
3. Verify the plugin and host are both 64-bit; 32-bit hosts are not supported.
4. Check `%LOCALAPPDATA%\Newfangled\Saturate\Logs\` for the scan error line.
5. Reinstall with the installer's "Repair" option.

### Render Helper Exits With Code 4

`nsrender.exe` aborts with a license or activation failure.
1. Launch the plugin once inside a host to refresh the activation token.
2. Confirm `%PROGRAMDATA%\Newfangled\Saturate\License\` is readable by the current user.
3. Re-run activation through the Newfangled License Manager.
4. Re-run the render; if it persists, capture the log at `--log-level debug`.

### High CPU Usage or Dropouts

Saturate causes audio dropouts or sustained high CPU on an overloaded project.
1. Switch to the Clean engine to reduce harmonic processing cost.
2. Increase the ASIO buffer size in the host audio settings.
3. Disable mix link if using many instances across channel groups.
4. Freeze or bounce tracks that use the Console engine at low buffer sizes.

### GUI Appears Blurry or Oversized

The plugin window renders at the wrong scale on high-DPI displays.
1. Set UI scale explicitly in `settings.ini` (`UIScale=`).
2. Match the Windows display scaling setting (100, 125, or 150%).
3. Restart the host so the plugin reloads the new scale.
4. If using a multi-monitor setup, move the window to the primary display first.

## FAQ

### Does Saturate apply the same saturation to every channel by default?

No. Channel groups are linked by default, but mix link (`Ctrl+M`) can be disabled so each group carries its own drive and mix amount. Linking is restored per instance when a preset is loaded.

### Can I render audio with Saturate without opening a DAW?

Yes. `nsrender.exe` performs offline saturation on WAV input using any engine and preset, writing the result to `--out`. It uses the same engine code as the plugin, so results match in-host rendering.

### Where are A/B snapshots stored, and do they survive updates?

Snapshots are saved under `%APPDATA%\Newfangled\Saturate\Presets\` as `.nsp` files. They persist across updates because the installer does not touch the user preset folder; back that folder up before major host migrations.

## Notes

Newfangled Saturate is a product of Newfangled Audio. Windows, VST, AAX, and ASIO are trademarks of their respective owners. Feature availability and measured values may differ by host and build version.