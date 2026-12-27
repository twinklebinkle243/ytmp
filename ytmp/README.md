# ytmp

A Windows x64 desktop app built in Rust. Paste a video link, choose MP3 or MP4, and select **Convert**. Files go to your Windows Downloads folder. If a filename already exists, ytmp adds a number to the new file.

## First launch

Run the EXE from Releases. Choose a new or empty local folder and select **Install** to approve the media tools. Cancel closes setup before it contacts GitHub. Allow about 276 MB of downloads and 750 MB of free space during setup.

The application checks the SHA-256 digest of each release before unpacking it. It remembers the folder in `%LOCALAPPDATA%\ytmp\tools-v1.txt`. Existing compatible installations are reused. The download worker is part of the application.

## Build for Windows x64

Use a current stable Rust toolchain. With the MSVC toolchain, run from a Visual Studio Developer PowerShell with the C++ build tools and Windows SDK resource compiler on PATH. With the GNU toolchain, provide MinGW binutils including dlltool, as and windres.

```powershell
cargo build --release --locked
cargo test --release --locked
```

Upload `target/release/ytmp.exe` as the GitHub release asset. The source folder contains the full Cargo project and its lockfile. The optional ignored integration test downloads the pinned releases and converts a local video with audio. Set YTMP_SAMPLE to its absolute path and run `cargo test --release --locked -- --ignored`.

## Project files

- src/main.rs manages the application, events, link parsing and previews.
- src/view.rs draws the setup window, converter, animations and notifications with egui.
- src/setup.rs handles consent-driven package installation and verification.
- src/worker.rs manages media conversion, progress and filenames.
- build.rs embeds logo.ico into the Windows EXE.

The external tools are [yt-dlp](https://github.com/yt-dlp/yt-dlp), [Deno](https://github.com/denoland/deno) and [FFmpeg and ffprobe](https://github.com/yt-dlp/FFmpeg-Builds). Their licenses apply separately. Pinned package URLs and digests are in src/setup.rs.
