# Direct a film

[README](../README.md) · [Setup](SETUP.md) · [Shot list](WORKFLOW.md#1-write-the-shot-list) · [Command reference](CLI.md)

Adapted from [upstream's DIRECTING.md](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/docs/DIRECTING.md) (MIT, Chase AI) for the Rust port.

A film is one Rust file in `films/`. It lists the shots and how many frames each lasts, and a function called `stage` that places the camera and the shapes for one frame. The renderer calls `stage` for every frame.

Run every command below as `cargo run --release -- COMMAND` from this folder. Cargo rebuilds the program first, so a film you just made or edited is included. Scripts and agents that read `--json` build once and run `target/release/motion-guide` instead, as [AGENTS.md](../AGENTS.md) explains.

## Change one lens

1. Make a film. The new file is a copy of [Starter](../src/native/starter.rs), the two-shot ball scene. Starter itself stays as it is, so it always matches upstream. Pick another lowercase name if `my-film` exists.

   ```sh
   cargo run --release -- new my-film
   ```

2. Render shot 1 once and keep it as a baseline.

   ```sh
   cargo run --release -- render my-film --shot 1
   ```

3. Open `films/my-film.rs`. Find the first `scene.camera(` call. Its last argument, `34.0`, is the lens in millimetres. Change it to `50.0`.

4. Render the same shot again. The new file ends in `-take2` (the next free take), so the baseline stays; `render` prints the path. The ball should fill more of the frame from the same camera position.

   ```sh
   cargo run --release -- render my-film --shot 1
   ```

Check the result with `stills`, which writes PNGs of what matters:

```sh
cargo run --release -- stills FILE.mp4
```

Replace `FILE.mp4` with the path `render` printed.

## Render just what changed

```sh
cargo run --release -- list
cargo run --release -- info my-film
cargo run --release -- render my-film --shot 2
cargo run --release -- render my-film --start 45 --frames 5
cargo run --release -- render my-film
```

Shots start at **1**. Frames start at **0**. The five-frame preview above covers frames 45 to 49, which crosses the cut at frame 48. Use either a shot number or a frame range in one command, not both.

`info` prints the total frames, the seconds and the frame where each cut falls. The full render lands in `renders/my-film/my-film-guide.mp4`. Rendering the same selection again keeps the old file and writes `-take2`, `-take3` and so on. An explicit `--out FILE.mp4` that already exists is refused.

## Check the shots and cuts

`stills FILE.mp4` first verifies the MP4 against the `.json` record beside it, then decodes PNGs from the MP4 itself: the first, middle and last frame of each shot, and both sides of each cut. They are the frames to look at before you spend any credits. Can you follow the action with the sound off? Does the subject keep its screen direction across the cut?

## Passes

Use `--pass NAME` on `render` to select a view. Every film can use each pass.

| Pass | What it shows | What to look for |
| --- | --- | --- |
| `guide` | The shaded scene, including eligible shadows. | Can you follow the action with the sound off? |
| `clean` | The shaded scene without subjects the film hides when `scene.empty` is true. | Check what the film hides. |
| `wire` | Triangle edges, with actor groups colored. | Check overlaps and clipped shapes. |
| `depth` | Distance from the camera as grayscale. | Check whether the subject separates from the background. |
| `ids` | Object groups in distinct colors. | Check where each silhouette lands. |

For example, `cargo run --release -- render alpine --pass wire` exports the wire view.

## Read the Rust

Each film file has `FPS`, `SHOTS` and `stage(scene, beat)`.

| In `stage` | Meaning |
| --- | --- |
| `beat.frame`, `beat.seconds` | Current frame and time in the whole film |
| `beat.shot` | The shot number, counting from **1** (upstream's `t.shot` counts from 0) |
| `beat.local`, `beat.local_seconds` | Frame and seconds since the cut |
| `beat.progress` | 0 on a shot's first frame, 1 on its last |
| `scene.camera(position, target, lens)` | Lens in millimetres on a 36 mm gate. `camera_with_roll` adds a roll in radians |
| `scene.cuboid`, `scene.ball`, `scene.tube`, `scene.beam`, `scene.box_with` | Shapes, in metres with Y pointing up |
| `scene.group = LEAD` | The object group each shape belongs to |
| `scene.empty` | True for the empty set; return before the subjects when it is set |

The shapes and helpers are in [`src/native/scene.rs`](../src/native/scene.rs); upstream's `engine/scene.hpp` is the original. Calculate each pose from the current time so the result does not depend on the order frames are drawn in.

Keep each camera apart from its target and not straight above or below it. A frame that cannot be drawn fails with `scene.invalid-camera` and names the frame and the shot, so you know which line to fix.

## Check a build

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

The tests include journeys that copy this project to a temporary folder and run the commands on this page. [AGENTS.md](../AGENTS.md) lists them.

[Next: create the appearance references](WORKFLOW.md#3-create-the-look-independently)
