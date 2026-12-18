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
   compiled `preview.metal` shader it loads. Run it from its own folder as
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

## `upstream-docs.sha256`

The SHA-256 values upstream publishes in its `SHA256SUMS.txt` at the same
commit for `WHITEOUT.md`, `BENCHMARK.md` and `LICENSE`. `docs/upstream/` must
hold the first two word for word, and the root `LICENSE` is upstream's complete
MIT license.
