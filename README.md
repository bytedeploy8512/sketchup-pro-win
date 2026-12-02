<h1 align="center">SketchUp Pro - 3D Modeling Software for Windows 10/11</h1>

<p align="center"><i>SketchUp Pro is a 3D modeling application for architectural design, interior planning, and construction documentation. The Windows build renders models with a hardware-accelerated OpenGL viewport and exports layouts to PDF and CAD formats. It is published by Trimble and installed per-user or per-machine on Windows 10 and 11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-ea580c?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="SketchUp Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://bytedeploy8512.github.io/sketchup-pro-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

SketchUp Pro is a desktop 3D modeling program that builds geometry from edges and faces rather than parametric features. On Windows it runs as a native x64 application with a single document window, a Ruby API extension host, and separate companion installers for LayOut and Style Builder. Models are saved as `.skp` files, and LayOut documents are saved as `.layout` files.

The Windows build integrates with the shell through file associations for `.skp`, `.skb`, `.layout`, and `.style` files, and it registers a thumbnail provider so Explorer previews model files. It reads and writes to user-chosen paths under the local filesystem and respects Windows roaming profiles for preferences while keeping caches local. The installer chooses the install directory, the extension and plugin data location, and whether to associate file types. The user chooses the workspace template, default units, and which extension warehouse items to install.

## Capabilities

* Renders the model viewport through OpenGL and exposes a DirectX fallback when the graphics driver does not report a compatible OpenGL context.
* Hosts a Ruby extension API that loads `.rb` plugins from the user plugins folder at startup and lets scripts add tools, menu items, and observers.
* Writes crash and Ruby console logs to a per-user logs directory that can be opened from the Help menu.
* Registers a thumbnail handler so `.skp` files show a rendered preview in File Explorer.
* Exports the active model to `.dae`, `.fbx`, `.obj`, `.stl`, and `.ifc` through built-in exporters and to `.dwg` and `.dxf` through 2D and 3D export options.
* Provides LayOut, a separate executable that links to the `.skp` model and writes multi-page `.layout` documents to PDF.
* Stores workspace preferences in the Windows registry and in per-user JSON files that persist across sessions.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 2.0 GHz dual-core | 3.0 GHz quad-core or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | 512 MB VRAM, OpenGL 3.1 | 2 GB VRAM, OpenGL 4.0 |
| Storage | 2 GB free space | 10 GB free space on SSD |
| File format | `.skp` 2017 and newer | `.skp` current version |

## Edition Comparison

| Edition | License model | LayOut included | Style Builder included | Best for |
|---|---|---|---|---|
| SketchUp Free | Web only, no offline install | No | No | Viewing and light editing in a browser |
| SketchUp Go | Subscription, web plus iPad | No | No | Mobile review and markup |
| SketchUp Pro | Subscription or classic license | Yes | Yes | Desktop modeling, documentation, and CAD export |
| SketchUp Studio | Subscription bundle | Yes | Yes | Teams needing rendering and point cloud tools |

Pick Pro when the work runs on a Windows desktop and requires LayOut documents or CAD export. Pick Studio when the same project also needs the bundled rendering and point cloud add-ons.

## Configuration Reference

SketchUp Pro keeps preferences, plugins, caches, and logs under the user profile and the shared program data folder.

| Path | Purpose |
|---|---|
| `%APPDATA%\SketchUp\SketchUp 2024\SketchUp` | Per-user preferences, workspace templates, and default settings |
| `%APPDATA%\SketchUp\SketchUp 2024\SketchUp\Plugins` | User-installed Ruby extensions and plugin scripts |
| `%LOCALAPPDATA%\SketchUp\SketchUp 2024\SketchUp` | Local cache, recent file list, and browser component cache |
| `%LOCALAPPDATA%\SketchUp\SketchUp 2024\SketchUp\Logs` | Ruby console output and diagnostic logs |
| `%PROGRAMDATA%\SketchUp\SketchUp 2024` | Shared program data, license state, and machine-wide extension records |
| `%PROGRAMFILES%\SketchUp\SketchUp 2024` | Application binaries, LayOut, and Style Builder executables |

## Everyday Usage

* Launch SketchUp Pro, pick a template from the welcome window, and start drawing edges with the Line tool.
* Open the Extension Manager from the Window menu to install a plugin from the Extension Warehouse or a local `.rbz` file.
* Switch to LayOut from the File menu to insert the current model into a new `.layout` document and export to PDF.
* Open Preferences under the Window menu to change autosave interval, default units, and the OpenGL versus DirectX rendering backend.

## FAQ

### Does SketchUp Pro support Ruby extensions on Windows?

Yes. The Windows build loads `.rb` plugins from the user Plugins folder and from the Extension Warehouse, and the Ruby Console is available from the Window menu for scripting and debugging.

### Can LayOut run without SketchUp Pro installed?

No. LayOut is installed alongside SketchUp Pro and links to the `.skp` model file, so it requires the Pro license and the SketchUp Pro installation on the same machine.

### How does SketchUp Pro handle file type associations?

The installer registers `.skp`, `.skb`, `.layout`, and `.style` associations and a thumbnail handler for Explorer previews. The user can change or remove these associations through Windows Settings after installation.

### What happens to my models if the graphics driver lacks OpenGL support?

SketchUp Pro falls back to a DirectX rendering path when the OpenGL context is unavailable, and the OpenGL preferences page lets the user force either backend. A driver that supports neither will prevent the viewport from drawing.

## Notes

SketchUp, LayOut, Style Builder, and Trimble are trademarks of Trimble Inc. This page describes the Windows desktop build only and is not affiliated with or endorsed by Trimble. Feature availability and file paths vary by release year.