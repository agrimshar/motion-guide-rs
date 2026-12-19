# Set up motion-guide

[Back to the README](../README.md) · [Direct a film](DIRECTING.md) · [Command reference](CLI.md) · [Troubleshooting](#troubleshooting)

Adapted from [upstream's SETUP.md](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/docs/SETUP.md) (MIT, Chase AI) for the Rust port. This page covers **Apple Silicon Macs** only. Review the source before you run it. Everything runs locally.

## 1. Install the tools

You need four things. Check each with the command shown; skip any you already have.

| Tool | Why | Check | Install |
| --- | --- | --- | --- |
| Apple's command line tools | Rust needs Apple's linker and SDK for a first build | `xcode-select -p` | `xcode-select --install`, then wait for the installer to finish |
| Rust | Builds and runs the program | `cargo --version` | [rustup](https://rustup.rs). The exact version is pinned in `rust-toolchain.toml`; rustup fetches it the first time you build |
| FFmpeg with `libx264`, and `ffprobe` | Encodes and verifies the MP4 | `ffmpeg -version` and `ffprobe -version` | With [Homebrew](https://brew.sh): `brew install ffmpeg` |
| A Metal GPU | Draws the frames | Every Apple Silicon Mac has one | Use a desktop session; a virtual machine without a GPU will not work |

Open a new terminal after installing, so the tools are on `PATH`. Nothing here needs Python, a C++ compiler or an API key.

### FFmpeg builds

Any FFmpeg that has `libx264`, includes `ffprobe` and tags its output BT.709 works. `cargo run --release -- doctor` encodes a two-frame test clip and checks it with the same rules an export uses, so it tells you before a long render whether your build passes. The static arm64 FFmpeg 6.0 from [martin-riedl.de](https://ffmpeg.martin-riedl.de/) was tested and passes.

<a name="ffmpeg-91-omits-bt709-tags"></a>

**Known issue in tested FFmpeg 9.1 builds.** Homebrew's arm64 Sequoia FFmpeg `9.1_1` bottle and the static arm64 FFmpeg **9.1** from martin-riedl.de (build `1795207104_9.1`) omitted colour primaries and transfer from encoded MP4s unless the filter supplied them. Before the frame-metadata fix, `doctor` and exports failed with `setup.ffmpeg-colour-untagged`; current exports set BT.709 frame metadata and still require tagged output. Other versions and builds may differ, so use `doctor` to check yours.

## 2. Check the setup

From the project folder:

```sh
cargo run --release -- doctor
```

The first run builds the program, which takes a few minutes the first time and needs Apple's command line tools for the linker; later runs are quick. You should see four `ok` lines: `ffmpeg`, `ffprobe`, `encode` and `Metal`. The Metal line names your GPU, for example `Metal / Apple M5 Max`. Each `FAIL` line ends with a `next:` step. If `ffmpeg` or `ffprobe` fails, `encode` shows `SKIP` because it cannot run yet; fix the failed line first. [Troubleshooting](#troubleshooting) explains each.

## 3. Render the first film

```sh
cargo run --release -- render
```

Open the MP4 path that `render` printed. The first run writes `renders/starter/starter-guide.mp4`; a later run writes a `-takeN` file next to it, so open the path it printed, not that first name.

You should see a four-second shot of an orange ball crossing a row of posts. The wide shot cuts to a close tracking shot at two seconds. Next to the MP4 is a `.json` record of the cuts, frame count, GPU, export time and checksum. Rendering again writes a new `-takeN` file, such as `starter-guide-take2.mp4`, instead of replacing the first; the command prints the path it wrote.

## Updating

Pull or copy the new version into a fresh folder, then copy your `films/` folder into it. Run `cargo run --release -- doctor`, which rebuilds the program with your films, and render one shot before you retire the old copy.

## Troubleshooting

Every failure prints `error[CODE]: what happened` and `next: what to do`, and the exit status says which kind it was. [The reference lists every code](CLI.md#error-codes).

| Code | Likely cause | Fix |
| --- | --- | --- |
| `setup.ffmpeg-missing` | FFmpeg is not on `PATH`, or this terminal was opened before you installed it | `brew install ffmpeg`, open a new terminal, run `cargo run --release -- doctor` |
| `setup.ffprobe-missing` | The FFmpeg you installed has no `ffprobe` | Install a build that includes it, such as Homebrew's |
| `setup.libx264-missing` | Your FFmpeg lacks the H.264 encoder | Check `ffmpeg -hide_banner -encoders` for `libx264`; install a full build |
| `setup.ffmpeg-colour-untagged` | Your FFmpeg output lacks BT.709 colour tags; two tested 9.1 builds omitted them before the frame-metadata fix ([details](#ffmpeg-91-omits-bt709-tags)) | Run `cargo run --release -- doctor`; if it still fails, use another FFmpeg build and check again |
| `setup.metal-unavailable` | No Metal device drew a frame: a virtual machine, a remote session or a Mac without a GPU | Run in a desktop session on an Apple Silicon Mac |
| `setup.project-not-found` | `new` ran outside the project folder (`list` and `info` work anywhere, and show only built-in films there) | `cd` into the folder that holds `Cargo.toml` |
| `setup.film-unknown` | No film has that name; the message names the nearest one | `cargo run --release -- list` |
| `setup.film-not-built` | `films/NAME.rs` exists but this build was made before it | Run `cargo build --release`, then the command again |
| `render.hard-links-unsupported` | The destination is on a volume without hard links, such as exFAT | Write to an APFS volume |
| `render.verify-failed` | The MP4 did not match the request | Nothing is kept. Run `cargo run --release -- doctor`, then render again |
| A linker error from `cargo` | Apple's command line tools are missing or out of date | `xcode-select --install` |

If `cargo build` itself fails, read its first error line; the usual cause is the last row above.

[Create a film](DIRECTING.md) · [Five-step workflow](WORKFLOW.md)
