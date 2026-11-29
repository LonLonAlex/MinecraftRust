# MinecraftRust

This repository now uses the **Weft** Rust voxel engine as its game implementation, pinned as a Git submodule at `engine/Weft`.

Weft is an independent Rust voxel sandbox project released under the Mozilla Public License 2.0 (MPL-2.0). It is not Minecraft and contains no Minecraft source code or bundled Mojang assets. The game engine provides a much fuller voxel foundation than the former small standalone prototype:

- 16×16×16 streamed voxel chunks, large terrain, caves, biomes and multiple dimensions
- Survival and creative play, block/item systems, crafting and smelting
- Mobs with pathfinding
- Animated block textures, glowing textures, Blockbench models and keyframe animations
- Colored block lighting, resource packs and shader packs
- Peer-to-peer multiplayer
- Mod support, recipe viewer, debug tools and reloadable UI/assets

## Use Minecraft Java Edition textures locally

Weft ships with its own textures. When Minecraft Java Edition is installed through the official launcher or Prism, Weft can build a resource pack locally from that installation.

1. Install and run Minecraft Java Edition through the official launcher or Prism on your PC.
2. Start the game from this repository's Windows build.
3. Open **Settings → Resource Packs** and enable the detected Minecraft resource pack.

The generated resource pack stays on your computer. It is not copied into this repository or uploaded to GitHub. This is the intended way to use files from your own Minecraft installation without redistributing Mojang-owned content.

Weft does not contain Minecraft's proprietary source code, and its resource-pack conversion does not turn it into an exact, version-perfect copy of Minecraft. Some game behavior, models, animations or assets may differ.

## Build from this repository

The Weft engine is pinned as a submodule. Clone it together with this repository:

```powershell
git clone --recurse-submodules https://github.com/LonLonAlex/MinecraftRust.git
cd MinecraftRust
```

The required Rust version is 1.95 or newer. To build the game manually:

```powershell
cd engine/Weft
cargo build --release --workspace
cargo run --release
```

## Download the Windows build

GitHub Actions automatically builds a complete Windows x64 distribution whenever code is pushed to `main`.

1. Open the **Actions** tab in this repository.
2. Select the latest successful **Build MinecraftRust** run.
3. Download **MinecraftRust-Windows-x64** from Artifacts.
4. Extract the ZIP and run `weft.exe`.

A Vulkan-capable GPU and current graphics drivers are required.

## Licenses and attribution

- Weft source code: Mozilla Public License 2.0. Its source is included as the `engine/Weft` submodule, with its original license and notices intact.
- Minecraft Java Edition: proprietary software and content owned by Mojang Studios / Microsoft. No Mojang source code, original textures, sounds, models or other proprietary files are committed to this repository or included in its GitHub Actions artifact.
- MinecraftRust is an independent project and is not affiliated with or endorsed by Mojang Studios or Microsoft.
