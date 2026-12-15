# VODKA v0.7.5 — Linux + AMD Radeon Edition (RDNA 2 / 3 / 4 · Mesa RADV)

Native Linux + AMD Radeon edition of [skuza-oss/vodka](https://github.com/skuza-oss/vodka) (synced with **v0.7.5**), built and verified on **AMD Radeon RX 9070 XT (RDNA 4 / GFX1201, 16 GB VRAM)** and tuned for **RDNA 2 (RX 6000), RDNA 3 (RX 7000), and RDNA 4 (RX 9000)** GPUs running **Mesa RADV + GE-Proton11-16+ + `umu-run`**.

> **On Windows?** You don't need this fork: install upstream VODKA with its one-click `VODKA-Setup.exe` from **[skuza-oss/vodka releases](https://github.com/skuza-oss/vodka/releases/latest)**. This repository only ships Linux builds.

**This repository and its release archive contain no game files, game assets, saves, caches, or proprietary SDK binaries.** Supply your own copy of the Xbox Series title and install verified runtimes (`SDL3`, `AMD FidelityFX FSR`, `Intel XeSS`) inside the launcher.

## Highlights

- **Synced with Upstream VODKA v0.7.5** (includes v0.7.2 + v0.7.3 + v0.7.4 + v0.7.5):
  - **Direct shader resource bindings (`v0.7.2`)** + **2× faster BCPack decompression (`fast-bcpack`, `v0.7.3`)** + **16 MiB GPU detile scratch pool** + **demand-driven CPU scheduling** + **scoped GPU card-copy barriers (`v0.7.4`)** + **8C/16T audio & `prep_ms` fix** + **rain VAD-lock fix & Rain Fix toggle** + **unified cross-platform Tauri launcher** (Save Backup/Import, Settings Search, Crash Recovery, 1-click shader compiler & Reflex 2 Frame Warp runtime installers, 12 languages).
- **Linux + AMD Radeon Enhancements (not yet in upstream v0.7.5)**:
  - **RADV / Wine 3–4 GB VRAM leak fix** (open upstream [PR #2375](https://github.com/skuza-oss/vodka/pull/2375); a #13 reporter confirmed it stopped the growth): Retires D3D12 command allocators after 600 resets (at most 1 per frame, `LARP_ALLOCATOR_RESETS`) so RADV releases write-combined command-buffer VRAM instead of growing indefinitely over long sessions.
  - **AMD startup ray-tracing hang guard** ([PR #3063](https://github.com/skuza-oss/vodka/pull/3063), addresses #14): Holds back the first 60 tracing frames on world load (`LARP_RT_HOLD_FRAMES=60` on AMD) a workaround aimed at the world-entry `0x887A0005` device loss, without the RDNA 4 BVH4 runtime cost. Long-run confirmation is still pending on #14; if a launch still crashes, turn on **System → Linux setup → Radeon driver workarounds → RDNA 4 BVH4 compatibility** (or `LARP_RADV_BVH4=1` on the command line).
  - **Upgrading from v0.7.1 keeps your setup**: the launcher carries over your Proton folder, Wine prefix and the BVH4 / transfer-queue switches from the old launcher's settings.
  - **Wine VRAM headroom guard & right-sized mip cache**: Reserves 384–1024 MiB VRAM headroom under Wine (`LARP_CARD_RESERVE_MB` / `LARP_CARD_BUDGET_MB`) and tunes `LARP_KEPT_MIPS_MB` (`1024` on 16 GB, `2048` on ≥ 20 GB).
  - **Out-of-the-box AMD / Linux defaults in `linux/run.sh`** (automatically active for both GUI launcher and CLI): `AMD_VULKAN_ICD=RADV`, automatic discrete Radeon GPU pinning (`VKD3D_FILTER_DEVICE_NAME`), smart RDNA 4-only `PROTON_FSR4_UPGRADE=1` (keeping RDNA 2/3 safe!), `LARP_ASYNC_COMPUTE=0`, `RADV_EXPERIMENTAL=transfer_queue` Off by default, `LARP_MOUSE_RAW_THREAD=1` default (credit [@celiy](https://github.com/Mhyster/vodka-linux-amd/pull/9), fixes #2), `systemd-inhibit` idle/sleep guard during gameplay (fixes #6), sibling FidelityFX DLL preloader (`LARP_FSR_PATH` works cleanly under Wine for FSR 4.1.1 / 3.1.5 + FSR FG 4.0.1 → 3.1.6 fallback), fixed XeSS 2× FG + HUD-apart option (`frame_generation_ui`, #5), and 16× anisotropic filtering default (`LARP_ANISO_MIN=16`).

## Requirements (Linux / AMD)

- **GPU**: AMD Radeon RX 6000 / 7000 / 9000 series (RDNA 2 / 3 / 4 with DXR/RT; verified on **RX 9070 XT**).
- **Driver**: Mesa RADV **26.3.1+** for RDNA 4 (or **25.0+** for RDNA 2/3).
- **Proton & Runner**: `umu-launcher` (`umu-run`), `cabextract`, `curl`, and **GE-Proton11-16+** (e.g. `GE-Proton11-17` / `11-18`).
- **System Libraries (for GUI launcher)**: `webkit2gtk-4.1`, `gtk3`.

## Quick Install

### Option A — Prebuilt Release Tarball (Fastest)

1. Download `vodka-v0.7.5-linux-amd.tar.gz` from the **Releases** page.
2. Extract and run the installer:
   ```bash
   tar -xzf vodka-v0.7.5-linux-amd.tar.gz
   cd vodka-v0.7.5-linux-amd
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
./linux/setup.sh --install-compiler   # once: adds the verified d3dcompiler_47.dll (without it interiors render with broken lighting)
./linux/run.sh "/path/to/Grand Theft Auto VI/game/game_scarlett_master.exe"
```

`./linux/setup.sh` alone only checks the setup. `./linux/run.sh --print-env …` previews the command without starting anything; options for VODKA itself go after `--` (see `linux/README.md`).

## Useful In-Game Hotkeys

- `F9` — Toggle Performance Overlay (FPS, frame time, VRAM; scalable 75%–200% in Graphics)
- `F10` — In-game Settings & Controls menu (including First-Person FOV 70°–120°)
- `Alt+Enter` — Toggle Borderless / Windowed
