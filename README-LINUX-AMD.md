# VODKA v0.7.3 — Linux + AMD Radeon Edition (RDNA 2 / 3 / 4 · Mesa RADV)

Native Linux + AMD Radeon port of [skuza-oss/vodka](https://github.com/skuza-oss/vodka) (synced with **v0.7.3**), built and verified for **AMD Radeon RX 9070 XT (RDNA 4 / GFX1201, 16 GB VRAM)** and universally tuned for **RDNA 2 (RX 6000), RDNA 3 (RX 7000), and RDNA 4 (RX 9000)** GPUs running **Mesa RADV + GE-Proton11-16+ + `umu-run`**.

**This repository and its release archive contain no game files, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title and install verified runtimes (`SDL3`, `AMD FidelityFX FSR`, `Intel XeSS`) directly inside the launcher's **Runtimes** tab.

## Highlights

**v0.7.3 merge:** the launcher and `linux/` scripts are now upstream's native Linux ones (see [linux/README.md](linux/README.md)), with the Radeon defaults below applied by `linux/run.sh`. GUI toggles for them are under **Linux setup → Radeon (RADV)**.

- **Synced with Upstream VODKA v0.7.1**:
  - **RDNA 2 / RDNA 3 visual & stability fixes**: Conservative lighting math (fixes blown-out/flickering RT lighting on RX 6000/7000), RX 6000 car-glass workaround, 32-lane particle fix, water reflection & 3D texture fixes, Wave64 facial animation shader, and `ALLOW_COMPACTION` for AMD RT acceleration structures.
  - **Performance & streaming upgrades**: `HeapPass::begin` host overhead cut, dynamic texture mip-job scaling, DirectStorage worker priority aligned with command translators, and Wine `xmem` sentinel fix.
  - **Shader cache note**: Keep your existing shader cache when updating — `v0.7.1` rebuilds updated shaders once and reuses compatible driver pipeline blobs.
- **Linux + AMD RADV Enhancements (on top of v0.7.1)**:
  - **Wine VRAM headroom guard & right-sized mip cache**: Reserves 384–1024 MiB of VRAM headroom under Wine (overridable via `LARP_CARD_RESERVE_MB` / `LARP_CARD_BUDGET_MB`) and tunes `LARP_KEPT_MIPS_MB` (`1024` on 16 GB, `2048` on ≥ 20 GB) to prevent VRAM-to-GTT spillover and late-session frame drops.
  - **RADV transfer queue OFF by default**: Disabling `RADV_EXPERIMENTAL=transfer_queue` by default eliminates `0x887A0005` GPU hangs and improves p99 frame pacing & VRAM usage on Mesa RADV (still toggleable in **Settings → Game & Paths**).
  - **Smooth mouse & frame generation**: Dedicated raw-input mouse thread (`LARP_MOUSE_RAW_THREAD=1`, thanks to [@celiy](https://github.com/Mhyster/vodka-linux-amd/pull/9)) enabled by default to eliminate camera-pan hitching; fixed XeSS 2× Frame Generation (`UI_MODE_BACKBUFFER_HUDLESS` default + optional HUD-apart `frame_generation_ui`); sibling FidelityFX DLL preloader so `LARP_FSR_PATH` reliably loads **FSR 4.1.1 / 3.1.5 + FSR FG 4.0.1 / 3.1.6** under Wine; 16× anisotropic filtering default (`LARP_ANISO_MIN=16`).
  - **Desktop quality-of-life**: `systemd-inhibit` idle/sleep guard during gameplay (prevents KDE/GNOME screen dimming while playing on a controller), GE-Proton `< 11-16` compatibility warning + Exit Code 3 diagnostic hint, Linux `LARP_MODS_DIR` path & pressure-vessel mount fix, and GE-Proton 11-18+ FSR 4 / MLFG env var forwarding (`FSR4_UPGRADE`, `FSR4_MODEL`, `MLFG_UPGRADE`, `DXIL_SPIRV_CONFIG`, `PROTON_FSR4_INDICATOR`).
- **Universal RDNA 2 / RDNA 3 / RDNA 4 Compatibility**:
  - **Smart FSR defaults**: Auto-enables `PROTON_FSR4_UPGRADE=1` (native FP8 **FSR 4.1.1**) **only on RDNA 4** (`RX 9060` / `RX 9070` / `GFX12`); **RDNA 2 (`RX 6000`)** and **RDNA 3 (`RX 7000`)** default cleanly to native **FSR 3.1** (manual toggle remains available in **Settings → Game & Paths**).
  - **Automatic VRAM & multi-GPU setup**: Auto-selects `Series X` on ≥ 11 GB VRAM and `Series S` on 8 GB cards, and auto-pins the discrete Radeon GPU via `VKD3D_FILTER_DEVICE_NAME` on systems with an iGPU.
- **Native Linux Desktop Launcher (`vodka-launcher` v0.7.1)**:
  - Full Tauri 2 / GTK3 / WebKit2GTK desktop app with **Play**, **Mods**, **PC Setup** (Linux/RADV/Proton checks), **Settings** (Graphics, Upscaling, Controls, Game & Paths, Advanced), **Runtimes**, **Console**, `xdg-open` folder buttons, and App Finder entry (**`GTA VI - Vodka - Linux`**).

## Requirements (Linux / AMD)

- **GPU**: AMD Radeon RX 6000 / 7000 / 9000 series (RDNA 2 / 3 / 4 with DXR/RT; verified on **RX 9070 XT**).
- **Driver**: Mesa RADV **26.3.1+** for RDNA 4 (or **25.0+** for RDNA 2/3).
- **Proton & Runner**: `umu-launcher` (`umu-run`) and **GE-Proton11-16+** (e.g. `GE-Proton11-17` / `11-18` via ProtonUp-Qt or Steam `compatibilitytools.d`).
- **System Libraries (for GUI launcher)**: `webkit2gtk-4.1`, `gtk3`, `libappindicator` (standard on Arch/CachyOS/Fedora/Ubuntu).

## Quick Install

### Option A — Prebuilt Release Tarball (Fastest)

1. Download `vodka-v0.7.1-linux-amd.tar.gz` from the **Releases** page.
2. Extract and run the installer:
   ```bash
   tar -xzf vodka-v0.7.1-linux-amd.tar.gz
   cd vodka-v0.7.1-linux-amd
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
./linux/setup.sh --install-compiler   # once; downloads Microsoft's d3dcompiler_47.dll
./linux/run.sh "/path/to/Grand Theft Auto VI/game/game_scarlett_master.exe"
```

## Useful In-Game Hotkeys

- `F9` — Toggle Performance Overlay (FPS, frame time, VRAM; scalable 75%–200% in Graphics)
- `F10` — In-game Settings & Controls menu (including First-Person FOV 70°–120°)
- `Alt+Enter` — Toggle Borderless / Windowed
