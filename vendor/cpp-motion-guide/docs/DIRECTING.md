# Direct a scene

[Starter](../README.md) · [Installation](SETUP.md) · [Shot list](../WORKFLOW.md#1-write-the-shot-list) · [WHITEOUT prompts](../WHITEOUT.md)

A film is a folder inside `films/` with a `film.cpp` file. A shot says how many frames it lasts and which C++ function sets up the scene. The renderer calls that function for every frame.

## Change one lens

Use the launcher for your platform throughout this page. Examples below use Windows syntax.

| Platform | Launcher | Create a new film |
| --- | --- | --- |
| Mac | `python3 mac_guide.py` | `python3 mac_guide.py --new my-film` |
| Windows | `python guide.py` | `python guide.py --new my-film` |

The new folder contains a copy of [the two-shot ball scene](../films/starter/film.cpp). Choose a different lowercase name if `my-film` exists.

1. Run the first shot once and save a baseline. On Mac, use `python3 mac_guide.py my-film --shot 1 --out renders/wide.mp4`. On Windows, use `python guide.py my-film --shot 1 --out renders/wide.mp4`.
2. Open `films/my-film/film.cpp`. Find the camera line ending in `34);` and change the lens to `50`.
3. Preview the same shot again with a fresh name, such as `renders/closer.mp4`. The ball should fill more of the screen from the same camera position.

To direct the flight instead, copy the [Alpine source](../films/alpine/film.cpp) into a fresh film folder. Try `32` for the lens in `fly()` to show more of the mountains. Adjust the bank angle independently of the lens.

## Render just what changed

On Mac, replace `python guide.py` with `python3 mac_guide.py`.

```sh
python guide.py --list
python guide.py my-film --info
python guide.py my-film --shot 2
python guide.py my-film --start 45 --frames 5
python guide.py my-film
```

Shots start at **1**. Frames start at **0**. The five-frame preview above includes frames 45–49, crossing the cut at frame 48. Use either a shot number or a frame range per command.

The full render lands at `renders/my-film/my-film-guide.mp4`. Rendering the same selection again replaces its default output. Use a new `--out` filename to keep a take. The JSON beside each MP4 records the cuts, frame count, device, export time and checksums.

## Inspect the passes

| Option | What to look for |
| --- | --- |
| `--pass guide` | The default shaded view. Can you follow the action with the sound off? |
| `--pass wire` | Triangle edges. Check overlaps and clipped shapes. |
| `--pass clean` | The set without subjects. Your scene decides what to hide when `s.empty` is true. |
| `--pass depth` | Near and far surfaces. Check whether your subject separates from the background. |
| `--pass ids` | Flat colors by object group. Check where each silhouette lands. |

To recreate the two renders in the README banner, run `alpine` once and then `alpine --pass wire` with your launcher. The five-second source has 120 frames at 24 fps. The README adds the title and wipe for comparison. Your exports contain the scene alone.

## Read the C++

| Inside `film.cpp` | Meaning |
| --- | --- |
| `t.frame`, `t.seconds` | Current frame and time in the full film |
| `t.shot`, `t.local`, `t.time` | Zero-based shot index, frame and seconds since the cut |
| `t.u` | Progress from 0 to 1 within a multi-frame shot |
| `s.camera` | Position, target, focal length in millimeters on a 36 mm gate, optional roll in radians |
| `s.box`, `s.tube`, `s.ball` | Shapes in meters with Y pointing up |
| `s.group` | Object group for the ID pass |

See [scene.hpp](../engine/scene.hpp) for shapes and [film.hpp](../engine/film.hpp) for timing. Several frames can be processed at once. Calculate each pose from the current time so the result is independent of processing order.

## Check a build

The [starter test](../tests/starter.py) works in a temporary folder. It checks timing, framing, individual shots, alternate passes, build reuse, edits, invalid input and a short preview across a cut.

- Mac with a Metal GPU · `python3 tests/starter.py --compare-metal --long`
- Mac with CPU fallback · `python3 tests/starter.py --long`
- Windows · `python tests/starter.py --long`

The long test also renders a synthetic 12-shot, 25-second film. The Metal comparison checks both renderers and simulates a shader failure inside the temporary project.

[Next, create the appearance references](../WORKFLOW.md#3-create-the-look-independently)
