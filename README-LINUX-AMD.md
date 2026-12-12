# VODKA v0.7.0 — Linux + AMD Radeon Edition (RDNA 2 / 3 / 4 · Mesa RADV)

Native Linux + AMD Radeon port of [skuza-oss/vodka](https://github.com/skuza-oss/vodka) (synced with **v0.7.0**), built and verified for **AMD Radeon RX 9070 XT (RDNA 4 / GFX1201, 16 GB VRAM)** and universally tuned for **RDNA 2 (RX 6000), RDNA 3 (RX 7000), and RDNA 4 (RX 9000)** GPUs running **Mesa RADV + GE-Proton11-16+ + `umu-run`**.

**This repository and its release archive contain no game files, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title and install verified runtimes (`SDL3` and `AMD FidelityFX FSR`) directly inside the launcher's **Runtimes** tab.

## Highlights

- **Synced with Upstream VODKA v0.7.0**:
  - **Upstream AMD Radeon workarounds**: `bvh_fences`, `heap_first_lane`, `coherent_views`, `plain_ints`, `no_live_quads`, `kills_go_on`, RDNA 2 detection, texture copy ordering, and SEH shader compiler guard — all active automatically on Radeon GPUs.
  - **Lighting, shadow & reflection fixes**: Fixes grainy columns and square blocks in local ray-traced shadows, fixes striped Ultra GI reflections, and extends indirect lighting coverage to native 4K.
  - **Tighter VRAM & CPU overhead reductions**: Less repeated work in command recording, descriptor updates, and pipeline preparation, plus improved memory use on 8 GB cards.
  - **New launcher features**: **Mods** page (native mods + VISE plugins/scripts), **First-Person FOV** (`70°–120°`), **F9 overlay scaling** (`75%–200%`), **3440×1440** direct ultrawide preset, **DualSense PlayStation input selector** (`Auto / Native / SDL` in Controls → DualSense Controller — fixes Bluetooth PS5 controllers showing as Xbox under Proton), **Full / Balanced / Fast** shader preparation modes, background saves, and partial trigger pressure keys (`U`/`O` + `7/8`/`9/0`).
  - **Shader cache note**: Keep your existing shader cache when updating — shader translations rebuild once, and compatible driver pipelines are reused.
- **Universal RDNA 2 / RDNA 3 / RDNA 4 Compatibility**:
  - **Smart FSR defaults**: Auto-enables `PROTON_FSR4_UPGRADE=1` (native FP8 **FSR 4.1.1**) **only on RDNA 4** (`RX 9060` / `RX 9070` / `GFX12`); **RDNA 2 (`RX 6000`)** and **RDNA 3 (`RX 7000`)** default cleanly to native **FSR 3.1** (manual toggle remains available in **Settings → Game & Paths**).
  - **Automatic VRAM & multi-GPU setup**: Auto-selects `Series X` on ≥ 11 GB VRAM and `Series S` on 8 GB cards, and auto-pins the discrete Radeon GPU via `VKD3D_FILTER_DEVICE_NAME` on systems with an iGPU.
- **Native Linux Desktop Launcher (`vodka-launcher` v0.7.0)**:
  - Full Tauri 2 / GTK3 / WebKit2GTK port with **Play**, **Mods**, **PC Setup** (Linux/RADV/Proton checks), **Settings** (Graphics, Upscaling, Controls, Game & Paths, Advanced), **Runtimes**, **Console**, `xdg-open` folder buttons, and App Finder entry (**`GTA VI - Vodka - Linux`**).
- **All AMD RADV Fixes Preserved**:
  - Dedicated SM 6.6 open-mouth / facial animation shader ([`0aa7934094794dbf.compute.hlsl`](shaders/replace/0aa7934094794dbf.compute.hlsl)), `LARP_FG_MIDFRAME=1` closed-loop FSR 2× FG pacer + descending `4.0.1 → 3.1.6` FSR FG provider fallback, 4-worker texture detile pool, `LARP_LATE_MOST=512`, `LARP_ASYNC_COMPUTE=0` default on AMD/Wine, 64 MiB shader-compiler stacks, Wine `MEM_MAPPED` fault filter, Wayland/XWayland mouse fix (`LARP_MOUSE_RAW_THREAD=0`), and AZERTY positional input.

## Requirements (Linux / AMD)

- **GPU**: AMD Radeon RX 6000 / 7000 / 9000 series (RDNA 2 / 3 / 4 with DXR/RT; verified on **RX 9070 XT**).
- **Driver**: Mesa RADV **26.3.1+** for RDNA 4 (or **25.0+** for RDNA 2/3).
- **Proton & Runner**: `umu-launcher` (`umu-run`) and **GE-Proton11-16+** (e.g. `GE-Proton11-17` / `11-18` via ProtonUp-Qt or Steam `compatibilitytools.d`).
- **System Libraries (for GUI launcher)**: `webkit2gtk-4.1`, `gtk3`, `libappindicator` (standard on Arch/CachyOS/Fedora/Ubuntu).

## Quick Install

### Option A — Prebuilt Release Tarball (Fastest)

1. Download `vodka-v0.7.0-linux-amd.tar.gz` from the **Releases** page.
2. Extract and run the installer:
   ```bash
   tar -xzf vodka-v0.7.0-linux-amd.tar.gz
   cd vodka-v0.7.0-linux-amd
   ./linux/install.sh
   ```
3. Open your desktop app finder and launch **`GTA VI - Vodka - Linux`**.
4. In **Settings → Game & Paths**, select your folder containing `game_scarlett_master.exe`.
5. In **Runtimes**, click **Install** for **SDL3** and **AMD FidelityFX FSR** (or import your AMD-signed FSR 4 DLLs).
6. In **PC Setup**, verify everything is green, then click **Play** (or **Prepare Shaders** once to pre-warm pipelines).

### Option B — Build From Source

Install build dependencies (Arch / CachyOS example):
```bash
sudo pacman -S clang lld llvm cargo-xwin directx-shader-compiler umu-launcher webkit2gtk-4.1 gtk3 nodejs npm
rustup target add x86_64-pc-windows-msvc
```

Clone and run the one-command build + install script:
```bash
git clone https://github.com/Mhyster/vodka-linux-amd.git
cd vodka-linux-amd
./linux/install.sh
```

### Option C — CLI Launch

```bash
./linux/setup.sh
./linux/run.sh --execute "/path/to/Grand Theft Auto VI/game/game_scarlett_master.exe"
```

## Useful In-Game Hotkeys

- `F9` — Toggle Performance Overlay (FPS, frame time, VRAM; scalable 75%–200% in Graphics)
- `F10` — In-game Settings & Controls menu (including First-Person FOV 70°–120°)
- `Alt+Enter` — Toggle Borderless / Windowed
