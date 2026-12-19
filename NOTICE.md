# Notice

The Rust renderer in this project is a port of the code of **cpp-motion-guide**
by Chase AI, used under the MIT License.

- Source: <https://github.com/cth9191/cpp-motion-guide>
- Ported from commit: `59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d`
- License: MIT, Copyright (c) 2026 Chase AI. The complete notice is in
  [`LICENSE`](LICENSE).

The renderer (`src/native/`) ports upstream's scene primitives, its Starter
film and its Metal guide shader (`engine/preview.metal`) to Rust and WGSL, so
it falls under that license and notice. Upstream's source is no longer
included in this repository.

Two upstream documents are kept word for word in
[`docs/upstream/`](docs/upstream/): `WHITEOUT.md` and `BENCHMARK.md`. Their
SHA-256 values match those upstream publishes in its `SHA256SUMS.txt` at the
commit above, and a test checks them.

`tests/data/starter-guide-192x108.png` holds 96 small pictures of Starter's
guide pass, recorded from a build of upstream's renderer at that commit. They
are test data; the project's README says how they were recorded. The toolkit
reference picture in the same folder was likewise recorded from upstream.

The renderer draws with the `wgpu` crate, pinned in `Cargo.toml`. FFmpeg and
ffprobe are used as separate programs found on `PATH`. They are not bundled or
redistributed here.
