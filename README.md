# motion-guide

A Rust command-line exporter for the **Starter** film of
[cpp-motion-guide](https://github.com/cth9191/cpp-motion-guide) (see
[`NOTICE.md`](NOTICE.md)). Rust owns timing, range selection, encoding,
verification and metadata, and since Stage 2 it also draws the frames: the
default renderer is written in Rust and runs on the GPU through wgpu, Metal
and a WGSL shader. The pinned C++ renderer remains available with
`--renderer cpp` as the comparison the native one is checked against. Mac
(Apple Silicon) only, local only.

## What you need

Rust (pinned in `rust-toolchain.toml`) with Apple's command line tools, which
supply the SDK and linker that building any Rust program on a Mac needs; a
Metal-capable Mac; and `ffmpeg` (with `libx264`) and `ffprobe` found on `PATH`.
Any such FFmpeg build works, whether from a package manager or a static
download; this repository does not bundle or install them. Once built, the
native renderer needs no Python or C++ compiler at run time. The C++
comparison (`--renderer cpp`, and the C++ parity tests in `cargo test`) also
needs Python 3.9 or newer and Apple Clang from the same command line tools.
`motion-guide doctor` checks the native path and draws one frame;
`motion-guide doctor --renderer cpp` checks the C++ path and builds its renderer.

## Use

```sh
cargo run --release -- doctor
cargo run --release -- info                       # frame rate and shot table
cargo run --release -- render                     # whole film, renders/starter/starter-guide.mp4
cargo run --release -- render --shot 2            # shot 2 alone (shots count from 1)
cargo run --release -- render --start 45 --frames 5   # frames 45..50 (frames count from 0)
cargo run --release -- render --renderer cpp --out renders/starter/starter-guide-cpp.mp4   # the same film from the C++ renderer
cargo run --release -- render --pass wire --out renders/starter/wire.mp4   # C++ only
```

The native renderer draws the guide pass only. The clean, wire, depth and ids
passes, and the `--helper` and `--cache-dir` options, belong to the C++
renderer and select it when no `--renderer` is given; combining them with
`--renderer native` is an error. Exports never overwrite, so give the C++
comparison its own `--out`, as above.

Each export writes `NAME.mp4` and `NAME.json` together, publishing them with hard
links, so the destination folder must be on a volume that supports them (APFS or
HFS+, not exFAT or FAT). Nothing is overwritten:
an existing MP4 or JSON stops the export. Output is staged and checked first,
so an invalid range, a failed renderer or encoder, or Ctrl-C before publication
leaves no files. Publication itself is the last step: a Ctrl-C that arrives
during it waits until both files exist (and then exits, keeping the finished
pair) or the first link is rolled back.

The MP4 is H.264 `yuv420p`, BT.709, 1920 × 1080, silent, with the exact frame
count and duration for the range. After encoding, `ffprobe` decodes the file and
the export fails if any of that is off. The JSON (`motion-guide.export.v1`)
records the upstream pin, renderer provenance (for the native renderer, its own
digest, the shader's digest and the wgpu version), the shot table, the half-open
frame range with its first and last moments (shot, local frame, seconds,
progress), encoder settings, the probe result and the MP4's SHA-256.

For the C++ renderer, `--helper EXE` uses an already built helper and
`--cache-dir DIR` moves the helper build (default `.build`).

## Making your own video guide

The native Starter scene is the Rust function `stage` in `src/native/starter.rs`,
a close twin of upstream's `films/starter/film.cpp`. Edit it, rebuild and
preview one shot at a time. For example, give the Track shot a longer lens:
change `41.0` to `50.0` in the `else` branch of `stage`'s `scene.camera(...)`
call, then preview only that shot under a new name:

```sh
cargo run --release -- render --shot 2 --out renders/starter/track-50mm.mp4
```

The 48 frames of shot 2 export in a few seconds, and the ball fills more of the
frame than in `starter-guide.mp4`. Run the same command with a different
`--out` after each tweak, since exports never overwrite. The shot lengths and
names are `SHOTS` in the same file; a new film is not yet loadable without
editing and rebuilding this crate.

To author a film with upstream's own workflow instead, work in a separate copy
of the upstream project
(`vendor/cpp-motion-guide/` is the pinned source; copy it elsewhere rather than
editing it here). Open that copy in a coding assistant such as Codex or Claude
Code, as upstream's README describes. Give it your shot list and the prompt in
[`PROMPT.txt`](vendor/cpp-motion-guide/PROMPT.txt), and follow
[`docs/DIRECTING.md`](vendor/cpp-motion-guide/docs/DIRECTING.md) and
[`WORKFLOW.md`](vendor/cpp-motion-guide/WORKFLOW.md) for the shot list, camera
and edit workflow. You record your own footage and sound; the silent guide
exports here are for timing and framing only.

## Tests

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

`tests/export_pipeline.rs` forces failures with stand-in helpers, and
`tests/native_export.rs` checks the same refusals through the default native
renderer, including Metal excluded through `WGPU_BACKEND` on a working Mac
(not a Mac that truly lacks a usable adapter).
`tests/starter_journey.rs` runs both real renderers through the shared parity
gate in `tests/common/parity.rs`: framing anchors at frames 0, 47, 48 and 95,
more than 4 times the ball area at the cut, a mean difference under 2/255 per
downscaled frame against the C++ renderer, and one silent 1080p BT.709 stream.
The tests need FFmpeg and a Metal Mac and fail, not skip, without them.

Not here yet: Alpine, the clean, wire, depth and ids passes natively, Windows or
Intel.
