# Notice

The Rust renderer in this project is a port of the code of **cpp-motion-guide**
by Chase AI, used under the MIT License.

- Source: <https://github.com/cth9191/cpp-motion-guide>
- Ported from commit: `59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d`
- License: MIT, Copyright (c) 2026 Chase AI. The complete notice is in
  [`LICENSE`](LICENSE).

The renderer (`src/native/`) ports upstream's scene primitives, Starter and
its Metal guide, wire, depth and ids shader passes (`engine/preview.metal`)
to Rust and WGSL. The Alpine film is ported in `films/alpine.rs`. These ports
fall under that license and notice. Upstream's source is no longer included in
this repository.

Two upstream documents are kept word for word in
[`docs/upstream/`](docs/upstream/): `WHITEOUT.md` and `BENCHMARK.md`. Their
SHA-256 values match those upstream publishes in its `SHA256SUMS.txt` at the
commit above, and a test checks them.

## Adapted guides

These guides are adapted from upstream's, by Chase AI under the MIT License,
for the Rust port. Each names its original at the top or, for `PROMPT.txt`, in
its second line.

| Here | Adapted from |
| --- | --- |
| [`README.md`](README.md) | upstream `README.md` |
| [`docs/SETUP.md`](docs/SETUP.md) | upstream `docs/SETUP.md` |
| [`docs/DIRECTING.md`](docs/DIRECTING.md) | upstream `docs/DIRECTING.md` |
| [`docs/WORKFLOW.md`](docs/WORKFLOW.md) | upstream `WORKFLOW.md` |
| [`PROMPT.txt`](PROMPT.txt) | upstream `PROMPT.txt` |

[`docs/UPSTREAM.md`](docs/UPSTREAM.md) lists every upstream file, what became
of it, and a link to the original at the commit above.

`tests/data/starter-guide-192x108.png` holds 96 small pictures of Starter's
guide pass, recorded from a build of upstream's renderer at that commit. They
are test data; `tests/data/README.md` says how they were recorded. The toolkit
reference picture and five Alpine pass reference sheets in the same folder were
likewise recorded from upstream.

The renderer draws with the `wgpu` crate, pinned in `Cargo.toml`. FFmpeg and
ffprobe are used as separate programs found on `PATH`. They are not bundled or
redistributed here.
