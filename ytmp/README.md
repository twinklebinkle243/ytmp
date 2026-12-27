# ytmp
Run ytmp.exe to open the standalone Windows x64 app. Paste a supported media URL, choose MP3 or MP4, and convert at the highest available quality. Files save to Downloads.

## Project files
- src/worker.rs implements the Rust media worker.
- src/ui.cs and src/ui.xaml implement the C#/WPF desktop window. src/logo.ico is the app icon.
- tools/ contains the unpacked yt-dlp, Deno, FFmpeg and ffprobe executables used by this build.
- Cargo.toml supports building the Rust worker separately with cargo build --release.

## Build the desktop app
On Windows x64 with rustc on PATH, Windows tar.exe, and the .NET Framework 4.x desktop compiler and WPF assemblies installed, run .\build.ps1 in PowerShell. The script compiles the worker, packs tools/, and embeds the components in build/ytmp.exe. The root ytmp.exe is the ready-to-run final build.

## GitHub
Commit the source, manifest, build script, README, ignore file and tools/LICENSE.txt. The ignore file excludes large executables and build output. Attach ytmp.exe and the media tool binaries as release assets. For a fresh clone, put deno.exe, ffmpeg.exe, ffprobe.exe and yt-dlp.exe in tools/ before building.
