# Build notes

The Windows executable is compiled by the GitHub Actions workflow at
`.github/workflows/build.yml`.

Every push to `main` starts a Windows x64 release build. The resulting
`voxel-rust.exe` is published as the `MinecraftRust-Windows-x64` artifact.
A tag such as `v0.1.0` also attaches the executable to a GitHub Release.
