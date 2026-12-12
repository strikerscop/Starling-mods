# Skin Deep

A native Horizon mod for Starling that recreates the **Skin Deep** experience — transforming the player into voxel forms cut directly from their skin texture.

## What It Does

Skin Deep replaces the vanilla player model with custom voxel forms generated from the player's skin. Each form slices the skin texture into 3D voxels and animates them with unique behaviors. The mod runs entirely on Horizon's native modding API — no Fabric, Forge, or NeoForge required.

## Forms Available

| Form | Description | Hitbox | Speed | Jump | Special |
|------|-------------|--------|-------|------|---------|
| **Normal** | Vanilla player | 0.6×1.8×0.6 | 1.0× | 1.0× | — |
| **Swarm** | Cloud of tiny skin voxels | 0.6×1.8×0.6 | 1.2× | 1.0× | Voxel size: 1/8 block |
| **Cube** | Single rotating cube | 1.0×1.0×1.0 | 0.7× | 0.5× | Voxel size: 1/4 block |
| **Slime** | Bouncy slime-like form | 0.8×0.8×0.8 | 0.5× | 1.5× | Wall climbing, no fall damage |
| **Block** | Solid 1×1×1 block | 1.0×1.0×1.0 | 0.3× | 0.2× | Voxel size: 1 block |
| **Water Puddle** | Flat animated puddle | 0.8×0.2×0.8 | 0.8× | 0.5× | Floats, no fall damage |
| **Mob** | Humanoid voxel figure | 0.6×1.8×0.6 | 1.0× | 1.0× | Voxel size: 1/8 block |
| **Boat** | Boat-shaped voxel form | 1.5×0.6×1.5 | 1.5× | 0.0× | Floats, wider FOV |

## Controls

| Key | Action |
|-----|--------|
| **G** | Cycle to next form |
| **Shift + G** | Cycle to previous form |

A chat message confirms each form change (e.g., `§eSkin Deep: §rForm changed to §6Slime`).

## Installation (Starling Android)

1. **Download** the latest `skin_deep.hmod` from releases (or build from source below).
2. **Copy** the `.hmod` file to your Starling mods folder:
   ```
   /storage/emulated/0/Android/data/com.termux/files/home/starling/mods/
   ```
   Or if using the Starling app directly:
   ```
   /storage/emulated/0/Starling/mods/
   ```
3. **Restart** Starling / reload mods in-game.
4. The mod will appear in the mod list as **Skin Deep v1.0.0**.

> **Note:** This is a native Horizon mod (`.hmod`). It will **not** work on Fabric/Forge/NeoForge launchers.

## Build Requirements

To build from source:

- **Rust** 1.75+ (2021 edition)
- **Android NDK** r26+ (for `aarch64-linux-android` target)
- **Horizon Mod SDK** — available at `.horizon/sdk/horizon-mod-api` in the Starling source tree

### Build Commands

```bash
# From the skin-deep/ directory
cargo build --target aarch64-linux-android --release

# Output: target/aarch64-linux-android/release/libskin_deep.so
# Package into .hmod using horizon-mod CLI or the provided skin_deep.hmod
```

The pre-built `skin_deep.hmod` in this folder is ready to install.

## License

MIT — see `Cargo.toml` for details.