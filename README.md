<h1 align="center">V Ray 7 - GPU Ray Tracing Renderer for Windows 10/11</h1>

<p align="center"><i>V Ray 7 is a photorealistic renderer used by architects, visualization studios, and 3D artists to preview global illumination, ray-traced reflections, and materials before final output. This page documents requirements, configuration paths, engine modes, shortcuts, CLI flags, and fixes for common issues on Windows.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-1f6feb?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="V Ray 7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://tree-kernel-west-02.github.io/v-ray-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

V Ray 7 couples a CPU/GPU hybrid path tracer with a real-time preview that shares shaders and light data with the final frame. The sections below cover what ships, how it is configured, and how to operate it from the command line.

### What It Does

V Ray 7 computes physically based global illumination, progressive light caching, and ray-traced reflections and refractions across supported render engines. Previews update interactively so lighting and material decisions are made before committing to a full-resolution render.

### Who It Is For

Architectural visualization teams, product and interior designers, and 3D generalists who need predictable render output on Windows workstations and render nodes. Command-line automation is supported for batch and farm workflows.

### What Ships in the Build

The installer includes the render engines, the V-Ray Frame Buffer, the material and light libraries, the V-Ray GPU device selector, and the `vray.exe` CLI helper used for headless rendering and diagnostics.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4 cores, AVX2 | 16 cores or higher for CPU rendering |
| RAM | 16 GB | 64 GB for large scenes and light caches |
| GPU | 8 GB VRAM, CUDA or OptiX capable | 24 GB VRAM RTX-class GPU for GPU rendering |
| Display | 1920x1080 | 2560x1440 or higher, 100% scaling |
| Storage | 10 GB free for install, 50 GB scratch | NVMe SSD with 200 GB scratch for caches and output |

## Key Features

* **Progressive Path Tracing** , resolves noise across frames using an adaptive sampler with per-pixel variance tracking.
* **GPU Device Selector** , lets you enable or disable individual CUDA and OptiX devices and set a VRAM budget per render.
* **Light Cache and Irradiance Maps** , stores indirect lighting in a reusable cache to accelerate repeated camera angles.
* **V-Ray Frame Buffer** , exposes render history, denoiser passes, and exposure controls without leaving the render session.
* **Material Library Sync** , pulls updated V-Ray material presets from the local content library on project open.
* **Denoiser Passes** , applies NVIDIA OptiX or Intel Open Image Denoise to the beauty pass and individual render elements.
* **Headless CLI Rendering** , renders `.vrscene` files from a terminal with device, resolution, and sampling overrides.
* **Render Node Licensing** , runs distributed buckets and DR spawner nodes from a shared license server on the LAN.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\Chaos\V-Ray\7\` | Per-user cache, GPU device state, and preview thumbnails |
| `%APPDATA%\Chaos\V-Ray\7\vrayconfig.xml` | User preferences: engine defaults, denoiser, log verbosity |
| `%APPDATA%\Chaos\V-Ray\7\licenses\` | Local license borrow files and server pointers |
| `%PROGRAMDATA%\Chaos\V-Ray\7\` | Machine-wide render engine definitions and DR spawner config |
| `%PROGRAMDATA%\Chaos\V-Ray\7\vray.log` | Rolling render and licensing log written by `vray.exe` |
| `%USERPROFILE%\Documents\V-Ray Assets\` | Default asset root for materials, lights, and IES profiles |

| Setting | Default | Notes |
|---|---|---|
| `render.engine` | `GPU_CUDA` | Switch to `CPU` or `GPU_OPTIX` in vrayconfig.xml or via `--engine` |
| `render.samples` | `512` | Max adaptive samples per pixel before the render stops |
| `denoiser.enabled` | `true` | Set `false` to keep raw noise for compositing |
| `gpu.vram.budgetMB` | `0` (auto) | Caps VRAM usage; lower it when other apps share the GPU |
| `logging.level` | `info` | Values: `error`, `warn`, `info`, `debug`, `trace` |
| `update.channel` | `stable` | `beta` opts into pre-release builds for the render engine |
| `telemetry.usage` | `false` | Opt-in usage statistics; off by default for render nodes |

## Engine Comparison

| Engine | Device | Preview Latency | VRAM / RAM Use | When to Pick |
|---|---|---|---|---|
| CPU | All cores (AVX2) | High (view-dependent) | RAM-heavy, VRAM-free | Final frames on nodes without capable GPUs |
| GPU CUDA | CUDA-capable NVIDIA | Low | 6 to 20 GB VRAM | Interactive lookdev on single-GPU workstations |
| GPU OptiX | RTX-class NVIDIA | Very low | 8 to 24 GB VRAM | Fast previews and final frames with RT cores |
| GPU Multi-Device | 2+ NVIDIA GPUs | Lowest | Scales with device count | Render nodes and heavy scenes split across GPUs |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start interactive render | `Shift+Q` |
| Stop render | `Esc` |
| Render current frame to Frame Buffer | `F9` |
| Open V-Ray Frame Buffer | `Alt+V` |
| Toggle denoiser on/off | `Alt+D` |
| Switch active render engine | `Alt+E` |
| Copy render element to clipboard | `Ctrl+Shift+C` |
| Toggle GPU device list | `Alt+G` |
| Save current Frame Buffer image | `Ctrl+S` |
| Toggle render history panel | `Alt+H` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scene` | `<path.vrscene>` | Scene file to render headlessly |
| `--engine` | `cpu` \| `cuda` \| `optix` | Overrides `render.engine` for this run |
| `--samples` | `<int>` | Max adaptive samples per pixel |
| `--resolution` | `<WxH>` | Output resolution, e.g. `1920x1080` |
| `--denoise` | `on` \| `off` | Toggles the denoiser pass for this render |
| `--vram` | `<MB>` | Caps VRAM usage in megabytes, `0` for auto |
| `--log-level` | `error`..`trace` | Overrides `logging.level` and writes to `vray.log` |
| `--devices` | `<id,id,...>` | Explicit GPU device IDs to use |

```bash
vray.exe --scene "D:\scenes\atrium.vrscene" --engine optix --samples 1024 --resolution 3840x2160 --denoise on --log-level info
```

| Exit Code | Meaning |
|---|---|
| `0` | Render completed and output written |
| `1` | Invalid arguments or unreadable scene file |
| `2` | License not available or server unreachable |
| `3` | GPU device error, insufficient VRAM, or driver fault |
| `4` | Render aborted by user or timeout |

## Troubleshooting

### Render Falls Back to CPU on an RTX GPU
The GPU render starts but `vray.log` reports the device was skipped and the render runs on CPU.

1. Open the V-Ray GPU device selector and confirm the GPU is checked.
2. Update the NVIDIA Studio driver to the current branch and reboot.
3. Raise `gpu.vram.budgetMB` or set it to `0` (auto) if the scene exceeds the cap.
4. Confirm the scene does not exceed available VRAM; reduce resolution or texture size and retry.

### Light Cache Takes Extremely Long to Build
Preview stalls at the "building light cache" stage on scenes with many emissive lights.

1. Lower light cache subdivs in render settings or via the scene override.
2. Switch to brute-force GI for a quick preview pass.
3. Cap the light cache path count and re-run the build.
4. Confirm `%PROGRAMDATA%\Chaos\V-Ray\7\` is on an SSD, not a spinning disk.

### Frame Buffer Shows Black or Nan Pixels
Rendered beauty pass is black, or scattered NaN pixels appear in the frame.

1. Toggle the denoiser off (`Alt+D`) to isolate whether the denoiser introduced the artifact.
2. Reset exposure in the Frame Buffer to defaults.
3. Verify material shaders do not reference missing texture paths in the asset root.
4. Re-render with `logging.level` set to `debug` and inspect `vray.log` for shader errors.

### License Server Not Reachable from Render Nodes
DR spawner nodes start but fail to check out a license from the LAN server.

1. Confirm the license server hostname and port are set in `vrayconfig.xml` on each node.
2. Allow the license port inbound through Windows Defender Firewall on the server.
3. Synchronize system clocks across nodes with the domain time source.
4. Check borrow files under `%APPDATA%\Chaos\V-Ray\7\licenses\` and re-borrow if expired.

## FAQ

### Can V-Ray 7 render the same .vrscene on CPU and GPU with identical results?
Results are not bit-identical. Sampling, light cache, and denoise passes differ between engines, so use the CPU engine for archival renders and GPU for iteration, then confirm final frames on the engine you publish with.

### How do I run V-Ray 7 on a machine with more than one GPU?
Set `--devices` with explicit device IDs, or use the GPU device selector to check the GPUs you want to contribute. Set `gpu.vram.budgetMB` per device if you need to reserve VRAM for the display or other applications.

### Does the V-Ray Frame Buffer store render history across sessions?
Yes, history entries persist under `%LOCALAPPDATA%\Chaos\V-Ray\7\`. Clearing that folder resets history; the folder is included in profile roaming and can be pruned to reclaim disk space on render nodes.

## Notes

V Ray 7 and V-Ray are trademarks of Chaos. Windows, NVIDIA CUDA, and OptiX are trademarks of their respective owners. Feature availability and defaults vary by build; consult the vendor release notes for the specific version installed.