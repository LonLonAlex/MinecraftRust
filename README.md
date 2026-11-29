# MinecraftRust / Voxel Rust

An original 3D voxel sandbox prototype written in Rust with Macroquad. This is not a complete or exact reimplementation of Minecraft.

## Included in this prototype

- First-person camera with mouse look
- WASD movement, sprint and jump
- Procedurally generated hilly terrain and simple trees
- Grass, dirt, stone, sand, wood and leaves blocks
- Mine blocks with left mouse button and place blocks with right mouse button
- Five-slot hotbar and mouse-wheel selection
- Save world edits with `F5` to `world_save.txt`

## Controls

| Control | Action |
|---|---|
| WASD | Move |
| Mouse | Look around |
| Space | Jump |
| Left Shift | Sprint |
| Left mouse | Mine block |
| Right mouse | Place selected block |
| 1-5 / mouse wheel | Select hotbar slot |
| Esc | Release / capture mouse |
| F5 | Save world changes |

## Build locally

Install the stable Rust toolchain, then run:

```powershell
cargo run --release
```

## Download the Windows build from GitHub Actions

1. Open the **Actions** tab in this repository.
2. Select the latest `Build Voxel Rust` run.
3. Download the `voxel-rust-windows-x64` artifact. It contains `voxel-rust.exe`.

Pushing a tag like `v0.1.0` also publishes the executable as a GitHub Release asset.
