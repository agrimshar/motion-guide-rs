# AGENTS.md

Instructions for coding agents working in or with this repository. People should start with [README.md](README.md).

`motion-guide` is a Rust port of [cpp-motion-guide](https://github.com/cth9191/cpp-motion-guide) at commit `59217c6`. It draws films made of simple shapes with wgpu on Metal and exports verified silent 1080p MP4s. It runs on **Apple Silicon Macs only**. If you are not on one, stop and tell the user. No C++, Python or API key is needed or allowed in this codebase.

## Run it

Build once with `cargo build --release`, and build again after every `new` or edit of a film. Then run commands from the repository root as `target/release/motion-guide COMMAND`. Do not use `cargo run` for these calls: its build progress goes to stderr and mixes with the JSON error a failed command prints there. People at a terminal can use `cargo run --release -- COMMAND`, which rebuilds first; the guides for people show that form. Add `--json` and read stdout as one JSON object; on failure stderr is one JSON error and stdout is empty, except for `doctor`, which also prints its full report (`"ok": false`) on stdout, then the first failing check's error on stderr, and exits with the class of the first failing check (usually 3). The full reference, with every option and JSON field, is [docs/CLI.md](docs/CLI.md).

```sh
cargo build --release
target/release/motion-guide doctor --json
target/release/motion-guide list --json
target/release/motion-guide new my-film --json
cargo build --release
target/release/motion-guide info my-film --json
target/release/motion-guide render my-film --shot 1 --json
target/release/motion-guide stills FILE.mp4 --json
target/release/motion-guide render my-film --json
```

Pass `stills` the `mp4` path that `render --json` printed; a repeated render is a new `-takeN` file, so never assume the first name. `new` refuses a name that exists (`refused.film-exists`): pick another and run it again.

## Handle failures

Every failure exits non-zero, prints a stable code and a next step, and with `--json` prints one JSON object on **stderr** with `code`, `class`, `exit`, `message` and `hint`. Do what the hint says, then retry the same command. Do not change the code to get around a failure.

| Exit | Class | What you do |
| --- | --- | --- |
| 2 | usage | Fix the command line; the hint names the right command or option |
| 3 | setup | A tool, GPU or folder is missing. Ask the user before installing anything; the hint names the install step |
| 4 | scene | A film cannot be drawn. The error has `frame` and `shot`; fix the camera in that film at that frame |
| 5 | render | Rendering, encoding or verification failed. Nothing was kept. Run `doctor`, then retry |
| 6 | refused | The request was declined to protect a file. Pick another name |

`target/release/motion-guide help errors` prints the whole table. Commands in a `next:` hint are written `motion-guide COMMAND`; run them as `target/release/motion-guide COMMAND`.

## Rules that save retries

- Shots count from 1. Frames count from 0. Use `--shot N` or a `--start`/`--frames` range, not both.
- Default output names take the next free `-takeN`, so repeating a render never fails and never overwrites. Give `--out` only when you need a fixed name; an existing `--out` is refused.
- Edit only your own `films/NAME.rs`. Never edit `src/native/starter.rs` or `films/alpine.rs`: both are pinned to upstream by parity gates. `new` copies Starter for you.
- Use `--pass NAME` with `clean`, `wire`, `depth` or `ids` to inspect a film; the default is `guide`.
- Check a render by running `stills FILE.mp4` and looking at the PNGs it writes. Only a verified MP4 is accepted.
- Stop before any cloud or paid video-generation step and ask the user.

## Change this repository

Read [docs/UPSTREAM.md](docs/UPSTREAM.md) first: it says which files are upstream's and must stay word for word. `docs/upstream/WHITEOUT.md` and `docs/upstream/BENCHMARK.md` are checked against upstream's checksums.

The gate, which must pass before a change is done:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

It needs FFmpeg 6 or later on `PATH` (run `doctor`) and a Metal Mac, and fails rather than skips without them. The groups in `tests/`:

| Test file | Covers |
| --- | --- |
| `starter_journey.rs`, `parity_gate.rs` | Starter against references recorded from upstream's renderer |
| `toolkit_journey.rs` | The scene toolkit against upstream references |
| `alpine_journey.rs` | Alpine and all passes against upstream references, plus Starter pass selection |
| `export_pipeline.rs`, `native_export.rs` | Forced failures, cleanup and refusals |
| `docs.rs` | Documented commands parse, help equals docs/CLI.md, error codes match, links resolve, upstream coverage |
| `journeys.rs` | A person's and an agent's journey from `doctor` to a verified export, in a temporary copy |
| `forced_failures.rs` | Forced failures (FFmpeg missing or untagged, bad camera, existing output, film not built, no Metal, bad shot) whose hints then succeed |
| `upstream_docs.rs` | The kept upstream guides match upstream's checksums |

When you change a command's help text, an option, an error code or a JSON object, update [docs/CLI.md](docs/CLI.md) in the same change; `tests/docs.rs` fails until they agree.
