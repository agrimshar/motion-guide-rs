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

Rust (pinned in `rust-toolchain.toml`), a Metal-capable Mac, and `ffmpeg` (with
`libx264`) and `ffprobe` found on `PATH`. Any such build works, whether from a
package manager or a static download; this repository does not bundle or
install them. The native renderer needs no Python or C++ toolchain. For
`--renderer cpp` you also need Python 3.9 or newer and Apple command line
tools. `motion-guide doctor` checks the native path and draws one frame;
`doctor --renderer cpp` checks the C++ path and builds its renderer.

## Use

```sh
cargo run --release -- doctor
cargo run --release -- info                       # frame rate and shot table
cargo run --release -- render                     # whole film, renders/starter/starter-guide.mp4
cargo run --release -- render --shot 2            # shot 2 alone (shots count from 1)
cargo run --release -- render --start 45 --frames 5   # frames 45..50 (frames count from 0)
cargo run --release -- render --renderer cpp      # the same film from the C++ renderer
cargo run --release -- render --renderer cpp --pass wire --out renders/starter/wire.mp4
```

The native renderer draws the guide pass only; the clean, wire, depth and ids
passes need `--renderer cpp`.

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

`--renderer cpp` also accepts `--helper EXE` to use an already built helper and
`--cache-dir DIR` to move the helper build (default `.build`).

## Making your own video guide

This port exports the Starter film only. The native Starter scene lives in
`src/native/starter.rs`, a short Rust function you can read beside upstream's
`films/starter/film.cpp`, but there is not yet a way to load a film of your own
without editing and rebuilding this crate. To author a different film, work in
a separate copy of the upstream project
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

`tests/export_pipeline.rs` forces failures with stand-in helpers.
`tests/starter_journey.rs` runs both real renderers through the shared parity
gate in `tests/common/parity.rs`: framing anchors at frames 0, 47, 48 and 95,
more than 4 times the ball area at the cut, a mean difference under 2/255 per
downscaled frame against the C++ renderer, and one silent 1080p BT.709 stream.
The tests need FFmpeg and a Metal Mac and fail, not skip, without them.

Not here yet: Alpine, the clean, wire, depth and ids passes natively, Windows or
Intel.
