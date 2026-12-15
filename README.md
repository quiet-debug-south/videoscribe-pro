<h1 align="center">Videoscribe Pro - Whiteboard Animation Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-7e57c2?style=flat&labelColor=24292e" alt="Version v1.0"></p>

<p align="center"><i>Videoscribe Pro - whiteboard animation, hand-drawn scenes, voiceover sync, export presets</i></p>

<p align="center"><img src="./assets/cover.png" alt="Videoscribe Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Grab the Installer</h2>

<p align="center">
  <a href="https://quiet-debug-south.github.io/videoscribe-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a scene timing inspector in View > Timeline that shows per-stroke draw durations and audio alignment markers.
* Fixed voiceover drift that occurred when importing MP3 narration longer than 10 minutes at 48 kHz.
* Improved export speed for 1080p MP4 renders by roughly 18 percent through a reworked frame pipeline.
* Removed the legacy Flash SWF export preset from File > Export because no supported player still accepts it.
* Updated the bundled FFmpeg encoder to 6.1.1 and the drawing engine to build 4.9.2.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-10 | Scene timing inspector, MP3 drift fix, faster MP4 export |
| 2026.1 | 2026-01-14 | Stroke smoothing controls, WAV import fix, new render queue |
| 2025.4.2 | 2025-11-25 | High DPI canvas fix, crash on long projects, encoder bump |
| 2025.4.1 | 2025-10-30 | Hand-drawn brush presets, timeline zoom, export preset reset |
| 2025.4 | 2025-10-08 | New project format, voiceover sync panel, ripple delete |

## Core features

* Render scenes as hand-drawn whiteboard sequences with adjustable stroke speed and pressure.
* Synchronize imported voiceover tracks to scene draw starts using the voiceover sync panel.
* Export to MP4, MOV, and WMV through presets for 720p, 1080p, and 4K.
* Import narration as WAV, MP3, M4A, or FLAC and trim it on the timeline.
* Save reusable scenes as project assets for use across multiple videos.
* Edit stroke order, erase fades, and camera pans directly on the timeline.
* Run batch exports from the render queue without opening each project.

## Migration from previous versions

Version 2026.2 reads every project created in 2025.4.x and earlier without conversion, and it writes the updated `.vsp` project format with stroke metadata that older builds cannot open. Settings have moved from `%APPDATA%\VideoscribePro\config.ini` to `%LOCALAPPDATA%\VideoscribePro\settings.json`, so custom export presets and keyboard shortcuts are not picked up automatically. The Flash SWF export preset is no longer available in any build.

Back up your existing projects folder and export a preset list from Preferences > Export Presets before upgrading, then install 2026.2 over the previous version and use File > Import Settings to load the exported preset file from its new location.

## FAQ

### Can I open a project saved in an older 2025.4 build?

Yes. Open the `.vsp` file directly and Videoscribe Pro will load it, then resave it in the current format the first time you make changes.
​
### Where did my custom export presets go after upgrading?

They are not deleted. Use File > Import Settings and point it at the exported preset file, or copy the old `config.ini` entry into `settings.json` by hand.

### Does the render queue keep running if I close the main window?

Yes. Run the queue from the tray icon or leave the window minimized, and exports resume from the next item.
​
### What happens to voiceover tracks that no longer line up?

Open View > Timeline and drag the scene draw start marker, or right click the audio clip and choose Realign to Scenes to reset the offsets.

## Notes

Videoscribe Pro is a Windows desktop application. Windows, MP4, and FFmpeg are trademarks of their respective owners. Version numbers and dates refer to builds published by the Videoscribe Pro release channel.

<!-- m:17507079eb -->
