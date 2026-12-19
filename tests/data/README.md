# Test data

## `starter-guide-192x108.png`

The reference frames for the Starter guide pass: all 96 frames of the film,
downscaled to 192 x 108 and tiled into one image, 8 frames per row and 12 rows,
left to right and top to bottom, so frame `n` is at column `n % 8`, row `n / 8`.

They were recorded from the pinned upstream C++ Metal renderer, upstream commit
`59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d` of
<https://github.com/cth9191/cpp-motion-guide>, built in a scratch folder
outside this repository on an Apple M5 Max (Apple clang 21.0.0). No upstream
code is kept here; only these pictures.

How they were recorded:

1. Build upstream's `starter` film for Metal with upstream's own launcher
   (`mac_guide.build("starter", "metal")`, cache redirected to the scratch
   folder). It returns a hashed executable inside that cache, next to the
   copy of upstream's `preview.metal` source that the executable reads and
   compiles with Metal at start-up. Run it from its own folder as
   `starter-<hash> 0 96 0 0`, which writes 96 packed RGB24 1920 x 1080 frames
   to stdout.
2. Encode them as the exporter does, with a plain FFmpeg command:
   `-vf scale=out_color_matrix=bt709:flags=lanczos,format=yuv420p -c:v libx264
   -preset fast -crf 14` with BT.709 tags, so the references carry the same
   compression as the files under test (FFmpeg 6.0, libx264).
3. Decode that MP4 to 192 x 108 RGB with
   `-vf scale=192:108:flags=area+accurate_rnd+full_chroma_int:in_color_matrix=bt709`
   (the downscale `tests/common/parity.rs` applies to the exports), then
   tile the frames with `-vf tile=8x12` into a lossless PNG.

Record of the capture, bound to the committed picture by a test
(`tests/parity_gate.rs`): the helper reported `Hardware adapter: Metal / Apple
M5 Max`; the film executable's SHA-256 was
`ab0261ce979ae9b186718f05f9b6591f716ea9335b531947b9fe6f39aef188c3` and the
engine object's `ea734e178b8d4e0f7e29e868b454c30a409f28b28df4362b0a3cb21a097d6053`.
The SHA-256 of the committed picture is
`a2ee88f135bdf64b92b1eabbf8e60fc37940a605c62ced929d3c579af4f71d7d`. A picture drawn by the Rust renderer would not
carry this record, and changing the picture without updating it fails that test.

## `toolkit-guide-192x108.png`

Three guide frames of the scene in `tests/toolkit_journey.rs`, tiled left to
right: shadows on, shadows off, and an empty scene. They were captured from
upstream commit `59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d` using its Metal
renderer on an Apple M5 Max. The scratch film used the same camera,
geometry, groups and colors as the Rust test scene; its source SHA-256 was
`fa26ddb558757e6a328cd53850793a599a7a156af2c1473520f3ba2c020fbc24`.
The upstream executable SHA-256 was
`c47250fb9a652829a3acfd781a2809798884af74d1fb0a35ce69e0d04ada523a`;
the renderer object was
`ea734e178b8d4e0f7e29e868b454c30a409f28b28df4362b0a3cb21a097d6053`.

The executable ran with `0 2 0 0` and `2 1 0 1`, producing three RGB24
1920 x 1080 frames. FFmpeg 6.0 downscaled them directly to 192 x 108 with
`scale=192:108:flags=area+accurate_rnd+full_chroma_int` and tiled them 3 x 1.
The resulting PNG SHA-256 is
`96f14eb5504cbdb296adced9bb7b0b3b652c59b2715ae91383bc08b427536761`.
The scratch upstream source and renderer are not part of this repository.

## `upstream-sha256sums.txt`

Upstream's own `SHA256SUMS.txt` at the same commit, byte for byte: the
SHA-256 of each of its files. `docs/upstream/` must hold `WHITEOUT.md` and
`BENCHMARK.md` word for word, and the root `LICENSE` is upstream's complete MIT
license; `docs/UPSTREAM.md` must have a row for every file listed.
