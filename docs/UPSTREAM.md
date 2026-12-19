# What came from upstream

[README](../README.md) · [Notice](../NOTICE.md) · [Command reference](CLI.md)

This project ports [cpp-motion-guide](https://github.com/cth9191/cpp-motion-guide) by Chase AI, pinned at commit [`59217c6`](https://github.com/cth9191/cpp-motion-guide/tree/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d). The table lists every file in upstream at that commit, what became of it here, and a link to the original. [`tests/data/upstream-sha256sums.txt`](../tests/data/upstream-sha256sums.txt) is upstream's own checksum list, and a test checks that every file in it has a row here.

| Status | Meaning |
| --- | --- |
| kept word for word | The same bytes, checked against upstream's published SHA-256 |
| adapted | Rewritten for the Rust port, credited in [`NOTICE.md`](../NOTICE.md) |
| replaced | Its job is done by Rust code or a command |
| ported | Rewritten in Rust and held to upstream's output by tests |
| not carried | Left out because the Rust port needs nothing like it |
| not ported yet | Planned, not built |
| kept as test data | Used by the tests only |

| Upstream file | Status | Here |
| --- | --- | --- |
| [`.gitattributes`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/.gitattributes) | replaced | [`.gitattributes`](../.gitattributes): keeps the two upstream guides byte for byte |
| [`.gitignore`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/.gitignore) | replaced | [`.gitignore`](../.gitignore): Rust build output and renders |
| [`BENCHMARK.md`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/BENCHMARK.md) | kept word for word | [`docs/upstream/BENCHMARK.md`](upstream/BENCHMARK.md): upstream's Windows C++ measurement |
| [`LICENSE`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/LICENSE) | kept word for word | [`LICENSE`](../LICENSE) |
| [`PROMPT.txt`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/PROMPT.txt) | adapted | [`PROMPT.txt`](../PROMPT.txt): same prompt, Rust commands and JSON output |
| [`README.md`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/README.md) | adapted | [`README.md`](../README.md): rewritten for the Rust port |
| [`Run Starter.cmd`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/Run%20Starter.cmd) | not carried | Windows launcher; `target/release/motion-guide render` replaces it |
| [`SHA256SUMS.txt`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/SHA256SUMS.txt) | kept as test data | [`tests/data/upstream-sha256sums.txt`](../tests/data/upstream-sha256sums.txt): the checksum list, used by the tests |
| [`WHITEOUT.md`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/WHITEOUT.md) | kept word for word | [`docs/upstream/WHITEOUT.md`](upstream/WHITEOUT.md) |
| [`WORKFLOW.md`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/WORKFLOW.md) | adapted | [`docs/WORKFLOW.md`](WORKFLOW.md): commands changed, advice kept |
| [`docs/DIRECTING.md`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/docs/DIRECTING.md) | adapted | [`docs/DIRECTING.md`](DIRECTING.md): rewritten for Rust film files |
| [`docs/SETUP.md`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/docs/SETUP.md) | adapted | [`docs/SETUP.md`](SETUP.md): Apple Silicon only, Rust and FFmpeg |
| [`docs/assets/alpine.webp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/docs/assets/alpine.webp) | not carried | Picture of the Alpine film, which is not ported yet |
| [`doctor.py`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/doctor.py) | replaced | `motion-guide doctor`, in [`src/doctor.rs`](../src/doctor.rs) |
| [`engine/api.hpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/api.hpp) | not carried | C++ interface between the launcher and the renderer; the Rust renderer needs none |
| [`engine/compile.cmd`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/compile.cmd) | not carried | Windows C++ build script; `cargo` builds the Rust program |
| [`engine/cpu.cpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/cpu.cpp) | not carried | Portable C++ software renderer; the Rust port draws on the GPU only |
| [`engine/film.hpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/film.hpp) | replaced | Shot timing in [`src/timing.rs`](../src/timing.rs) |
| [`engine/metal.mm`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/metal.mm) | replaced | Metal drawing in [`src/native/gpu.rs`](../src/native/gpu.rs), through wgpu |
| [`engine/preview.hlsl`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/preview.hlsl) | not carried | Direct3D shader for Windows |
| [`engine/preview.metal`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/preview.metal) | replaced | [`src/native/shader.wgsl`](../src/native/shader.wgsl), a WGSL port of the shader |
| [`engine/renderer.cpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/renderer.cpp) | replaced | Frame loop and export in [`src/native/mod.rs`](../src/native/mod.rs) and [`src/export.rs`](../src/export.rs) |
| [`engine/scene.hpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/engine/scene.hpp) | replaced | The scene toolkit in [`src/native/scene.rs`](../src/native/scene.rs) |
| [`films/alpine/film.cpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/films/alpine/film.cpp) | not ported yet | The Alpine film; the toolkit it needs is built, the film is not |
| [`films/starter/film.cpp`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/films/starter/film.cpp) | ported | [`src/native/starter.rs`](../src/native/starter.rs), held to upstream's frames by the parity gate |
| [`guide.py`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/guide.py) | replaced | The `motion-guide` command line, in [`src/cli.rs`](../src/cli.rs) and [`src/app.rs`](../src/app.rs) |
| [`mac_guide.py`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/mac_guide.py) | replaced | The same command line |
| [`tests/starter.py`](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/tests/starter.py) | replaced | Rust tests in [`tests/`](../tests/), described in [`AGENTS.md`](../AGENTS.md) |

## Command line equivalents

| Upstream command | Here |
| --- | --- |
| `python3 mac_guide.py --check`, `python doctor.py` | `target/release/motion-guide doctor` |
| `python guide.py --list` | `target/release/motion-guide list` |
| `python guide.py FILM --info` | `target/release/motion-guide info FILM` |
| `python guide.py --new NAME` | `target/release/motion-guide new NAME` |
| `python guide.py FILM --shot N` | `target/release/motion-guide render FILM --shot N` |
| `python guide.py FILM --start F --frames N` | `target/release/motion-guide render FILM --start F --frames N` |
| `python guide.py FILM --pass wire` | Not drawn yet |
| `python tests/starter.py` | `cargo test` |

Two behaviours differ on purpose. Upstream replaces a default output when you render the same selection again; here the next render is named `-take2`, so no take is lost. And `beat.shot` counts shots from 1 here, where upstream's `t.shot` counts from 0.
