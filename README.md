<h1 align="center">Fakeyou Pro - AI Voice Synthesis and TTS Studio on Windows 10/11</h1>

<p align="center"><i>Fakeyou Pro renders typed scripts into AI voiceovers, podcast narration, and character dialogue using built-in voices and language packs. This page documents system requirements, configuration paths, CLI flags, and fixes for the most common Windows rendering issues faced by creators and admins.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3fb950?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Fakeyou Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://yashramirez.github.io/fakeyou-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Fakeyou Pro is a desktop text-to-speech workstation that converts scripts into synthesized voice audio, with per-line voice assignment, timeline preview, and batch export to WAV or MP3.

### What It Does

The app takes a script, splits it into segments, assigns a voice and language to each segment, and renders speech locally before optional cloud voice-pack lookup. A timeline editor lets you scrub, re-render single lines, and export a stitched track.

### Who It Is For

Video editors narrating gameplay and documentary footage, podcast producers drafting scratch tracks, and game developers generating placeholder character VO. It also suits accessibility workflows that need fast spoken drafts of written content.

### What Ships in the Build

The installer bundles the desktop client, the `fypro-cli` helper binary, a default voice index, and a local render cache. Cloud voice packs are downloaded on first use and are not part of the offline installer payload.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4 cores, SSE4.2 | 8 cores with AVX2 |
| RAM | 8 GB | 16 GB |
| GPU / display | DirectX 11 GPU, 1280x720 | DirectX 12 GPU, 1920x1080 |
| Storage | 6 GB free on system drive | 20 GB free SSD |
| Voice model cache | 2 GB reserved for local index | 10 GB for offline packs |

## Key Features

* **Segment timeline** , splits scripts into editable blocks with per-block voice, pitch, and rate overrides.
* **Batch render** , queues multiple scripts and exports a folder of named WAV or MP3 files in one run.
* **Voice preview** , renders a single highlighted segment without touching the rest of the project.
* **Language packs** , swaps the synthesis language per segment from installed locale packs.
* **SRT import** , maps subtitle cues to segments and preserves timings on export.
* **Render cache** , reuses previously synthesized segments across projects to cut re-render time.
* **CLI parity** , exposes script-to-audio rendering from `fypro-cli` for scheduled jobs.
* **Project autosave** , writes incremental snapshots to the local app data folder every 120 seconds.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\FakeyouPro\config.json` | Per-user settings, voice defaults, render preferences |
| `%LOCALAPPDATA%\FakeyouPro\cache\` | Rendered segment cache and waveform previews |
| `%APPDATA%\FakeyouPro\projects\` | Default project library and autosave snapshots |
| `%PROGRAMDATA%\FakeyouPro\voicemodels\` | Machine-wide downloaded voice index and language packs |
| `%LOCALAPPDATA%\FakeyouPro\logs\` | Rolling application and render logs |
| `%PROGRAMDATA%\FakeyouPro\policy.json` | Admin-set defaults applied before user config |

| Setting | Default | Notes |
| --- | --- | --- |
| `render.threads` | Auto (cores/2) | Raise on AVX2 CPUs, lower to reduce fan noise |
| `render.cacheEnabled` | `true` | Disable to force clean renders for delivery |
| `ui.autoStartTray` | `false` | Starts minimized to tray on login |
| `update.channel` | `stable` | `stable`, `beta`, or `pinned` |
| `logging.level` | `info` | `debug` writes per-segment render traces |
| `telemetry.crashReports` | `true` | Sends anonymized render crash dumps |
| `export.format` | `wav` | `wav`, `mp3`, or `flac` for batch exports |

## Engine Comparison

| Engine mode | Render speed | CPU load | Memory peak | When to pick |
| --- | --- | --- | --- | --- |
| Fast (local short) | ~4x realtime | 35% | 1.2 GB | Drafts, scratch narration |
| Balanced (local) | ~1.5x realtime | 60% | 2.8 GB | Podcast and video final takes |
| High Fidelity (local) | ~0.6x realtime | 85% | 5.4 GB | Character VO, trailer lines |
| Cloud Voice Pack | ~3x realtime | 15% | 900 MB | Voices not present in offline index |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New project | `Ctrl+N` |
| Import script or SRT | `Ctrl+O` |
| Render current segment | `F5` |
| Render full project | `Ctrl+F5` |
| Play / pause preview | `Space` |
| Split segment at cursor | `Ctrl+K` |
| Assign voice to segment | `Ctrl+Shift+V` |
| Export audio | `Ctrl+E` |
| Toggle render cache | `Ctrl+Shift+C` |
| Minimize to tray | `Ctrl+Shift+M` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--script` | `path` | Input script file (TXT, SRT, or project JSON) |
| `--out` | `path` | Output file or directory for rendered audio |
| `--voice` | `id` | Default voice ID applied to unassigned segments |
| `--engine` | `fast\|balanced\|hifi` | Selects local render engine mode |
| `--format` | `wav\|mp3\|flac` | Sets export container and codec |
| `--threads` | `n` | Overrides render thread count |
| `--no-cache` | none | Skips the segment cache for a clean render |
| `--lang` | `locale` | Forces synthesis language, e.g. `en-US` |

```bash
fypro-cli --script nar01.txt --voice en-US-Ava --engine balanced --format mp3 --out .\renders\nar01.mp3
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Render completed and files written |
| `2` | Invalid flag or missing argument |
| `3` | Script parse error (bad SRT timing or encoding) |
| `4` | Voice ID not found in local or cloud index |
| `5` | Render aborted, disk write or codec failure |

## Troubleshooting

### Render stalls at 0% after pressing Render

The segment shows queued but no audio is produced, usually when the voice index is missing locally.

1. Open Settings > Voice Models and confirm the selected voice shows Installed.
2. Run `fypro-cli --list-voices` in a terminal to verify the ID resolves.
3. Clear `%LOCALAPPDATA%\FakeyouPro\cache\` if the index file is corrupt.
4. Re-download the voice pack from the Models tab and retry the render.

### Exported MP3 is silent or truncated

The playhead completes but the file is empty or cuts off mid-sentence.

1. Switch `export.format` to `wav` and re-export to isolate the codec.
2. Confirm free space on the output drive exceeds twice the project size.
3. Disable `render.cacheEnabled` and re-render the affected segments.
4. Check `logs\render.log` for a `codec_flush` warning on the last segment.

### High-pitched artifacts on long segments

Segments over roughly 60 seconds develop pitch drift or clicks.

1. Lower `render.threads` to half the detected core count.
2. Split long segments with `Ctrl+K` into blocks under 45 seconds.
3. Switch the engine from High Fidelity to Balanced for that project.
4. Update your audio driver if artifacts persist across engine modes.

### App fails to launch after a Windows update

The splash appears then closes with no window, often after a .NET or VC++ runtime update.

1. Check `logs\app.log` for a runtime or assembly load exception.
2. Reinstall the bundled VC++ redistributable from the installer's `redist` folder.
3. Launch with `fypro-cli --version` to confirm the core binary still runs.
4. Reset user config by renaming `config.json` to `config.bak` and relaunching.

## FAQ

### Can I render one script with different voices per line?

Yes. Each segment in the timeline stores its own voice ID, language, pitch, and rate, so a single project can mix narrators or character voices without separate renders.

### Does Fakeyou Pro keep my scripts or rendered audio on any server?

Local engine renders stay on disk. Cloud Voice Pack renders send only the segment text needed for synthesis, and crash telemetry can be disabled under `telemetry.crashReports`.

### How do I move a project and its voices to another Windows machine?

Copy the project folder from `%APPDATA%\FakeyouPro\projects\`, then re-download the referenced voice packs on the target machine, since the program-data voice index is machine-specific.

## Notes

Fakeyou Pro is a third-party Windows application. Voice names, engine labels, and cloud pack availability are set by the vendor and may change between releases. Windows is a trademark of Microsoft Corporation. Refer to the vendor's own documentation for licensing and current voice catalog details.