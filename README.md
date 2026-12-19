# motion-guide

Test camera moves and cuts before you spend AI video credits. `motion-guide`
draws a scene made of simple shapes and exports a **silent 1080p MP4** you can
hand to a video model as a timing and framing guide. It is a Rust port of
[cpp-motion-guide](https://github.com/cth9191/cpp-motion-guide) by Chase AI
(see [`NOTICE.md`](NOTICE.md)). It runs locally on an **Apple Silicon Mac**:
no API key, no account and no credits.

Every export is checked after it is written: the MP4 must have the exact
frame count, duration, size and BT.709 colour tags, or nothing is kept.

## Quick start

You need a Mac with Apple silicon, [Rust](https://rustup.rs) and FFmpeg
(`brew install ffmpeg`). [docs/SETUP.md](docs/SETUP.md) has the details.

Open Terminal in this folder (type `cd `, drag the folder in, press Return) and run:

```sh
cargo run --release -- doctor
cargo run --release -- render
```

Open the MP4 path that `render` printed. The first run writes `renders/starter/starter-guide.mp4`; a later run writes a `-takeN` file next to it, so open the path it printed, not that first name.

`doctor` checks FFmpeg, ffprobe and your GPU and tells you the fix for
anything missing. `render` exports the four-second Starter film: a ball
crosses a row of posts, with a wide shot that cuts to a close tracking shot at
two seconds.

Agents and scripts that read `--json` build once and run the binary instead; see [AGENTS.md](AGENTS.md).

## Sample films

| Film | Scene |
| --- | --- |
| `starter` | A ball crosses a row of posts in two shots. |
| `alpine` | An air racer banks over a mountain valley in one five-second shot. |

Render Alpine with `cargo run --release -- render alpine`. The `--pass` option selects guide, clean, wire, depth or ids.

## Make your own film

```sh
cargo run --release -- new my-film
cargo run --release -- info my-film
cargo run --release -- render my-film --shot 1
cargo run --release -- stills FILE.mp4
```

`new` copies Starter to `films/my-film.rs`. Edit that file's `stage` function,
then render one shot at a time; `cargo run` rebuilds the program with your change first. `render` prints the MP4 it wrote (`mp4` in JSON); give
that path to `stills` in place of `FILE.mp4`. If `my-film` already exists, pick
another name. [docs/DIRECTING.md](docs/DIRECTING.md) walks
through changing a lens; [docs/WORKFLOW.md](docs/WORKFLOW.md) takes a film from
an idea to a finished video.

## Use it with a coding assistant

Open this folder in Claude Code, Codex or a similar assistant and paste
[`PROMPT.txt`](PROMPT.txt) with your idea. The assistant reads
[`AGENTS.md`](AGENTS.md), which says how to run each command, read its
`--json` output and recover from each error. Every error prints a stable code
and a next step, and exits by class, so an assistant can fix a failure without
guessing.

## Guides

| Guide | What it covers |
| --- | --- |
| [Setup and troubleshooting](docs/SETUP.md) | Install the tools, check the GPU, fix each setup error |
| [Direct a film](docs/DIRECTING.md) | Make a film, change a lens, preview one shot, read the scene code |
| [Five-step workflow](docs/WORKFLOW.md) | From a shot list to references, a video prompt and the final cut |
| [Command reference](docs/CLI.md) | Every command, option, JSON object, error code and exit status |
| [What came from upstream](docs/UPSTREAM.md) | Every upstream file, its status here, and a link to the original |
| [WHITEOUT prompt library](docs/upstream/WHITEOUT.md) | Upstream's prompts for its sample film, unchanged |
| [C++ vs. Three.js vs. Blender](docs/upstream/BENCHMARK.md) | Upstream's Windows C++ measurement, unchanged |

## What is not here yet

Windows and Intel Macs are not supported.

## Checks

GitHub Actions runs formatting, Clippy with warnings denied, and the test suite on a hosted Apple Silicon Mac for every push and pull request. It checks for a usable wgpu Metal adapter before choosing the test suite. When the runner accepts Metal, it runs `cargo test`; otherwise it runs the GPU-independent tests and leaves the Metal-dependent journeys for a local Apple Silicon Mac.

Run the complete gate locally with FFmpeg on an Apple Silicon Mac:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

The test groups and their coverage are listed in [`AGENTS.md`](AGENTS.md).

Adapted from [upstream's README](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/README.md) (MIT, Chase AI).

[MIT license](LICENSE) · [Notice](NOTICE.md)
