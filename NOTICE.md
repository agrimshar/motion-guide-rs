# Notice

This project builds on **cpp-motion-guide** by Chase AI, used under the MIT
License.

- Source: <https://github.com/cth9191/cpp-motion-guide>
- Pinned commit: `59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d`
- License: MIT, Copyright (c) 2026 Chase AI. The complete notice is in
  [`LICENSE`](LICENSE) and again, unchanged, in
  [`vendor/cpp-motion-guide/LICENSE`](vendor/cpp-motion-guide/LICENSE).

`vendor/cpp-motion-guide/` is the upstream tree at that commit, byte for byte,
except for one omitted file: `docs/assets/alpine.webp`, a demo picture for the
Alpine film that this port does not use. `motion-guide doctor --renderer cpp`
and every build of the C++ helper verify the copied files against upstream's
own `SHA256SUMS.txt`; the native renderer does not read them.

The native renderer (`src/native/`) is a Rust port of upstream's scene
primitives, its Starter film and its Metal guide shader (`engine/preview.metal`),
and so also falls under that MIT License and notice. It draws with the `wgpu`
crate, pinned in `Cargo.toml`.

FFmpeg and ffprobe are used as separate programs found on `PATH`. They are not
bundled or redistributed here.
