# Command reference

[README](../README.md) · [Setup](SETUP.md) · [Direct a film](DIRECTING.md) · [Agents](../AGENTS.md)

Everything `motion-guide` does is one of seven commands. People run them as `cargo run --release -- COMMAND`, which rebuilds first so an edited film is included. Scripts and agents that read `--json` build once with `cargo build --release`, build again after every `new` or edit of a film, and run `target/release/motion-guide COMMAND` (or `motion-guide COMMAND` when the binary is on your `PATH`), because Cargo's build messages share stderr with the JSON error a failed command prints there. The text in each block below is exactly what `motion-guide help COMMAND` and `motion-guide COMMAND --help` print; a test keeps them equal.

## Commands

### Overview

<!-- help:overview -->
```text
motion-guide: export a film as a verified silent 1080p MP4 on an Apple Silicon Mac.

Usage: motion-guide <command> [options]

Commands:
  doctor    Check FFmpeg, ffprobe and Metal
  list      List the films
  info      Show a film's shots, frames and cuts
  new       Start a film of your own from the Starter template
  render    Export a film, or part of it, as a verified MP4
  stills    Write PNG frames from an exported MP4 to check shots and cuts
  help      Show help for a command, or `help errors` for every error code

Options:
  -h, --help     Show help; `COMMAND --help` shows a command's own
  -V, --version  Print the version and the upstream pin
  --json         Print one JSON object on stdout; errors go to stderr as JSON

Exit status: 0 success, 2 usage, 3 setup, 4 scene, 5 render or verify, 6 refused.
```

### doctor

<!-- help:doctor -->
```text
Usage: motion-guide doctor [--json]

Check everything an export needs: FFmpeg with libx264, ffprobe, a test encode
that must come back tagged BT.709, and a Metal device that draws one frame.
The report of every check is printed on stdout, even when one fails. The exit
status is that of the first failing check: 3 for a missing tool, an FFmpeg
that does not tag BT.709 or no Metal device, 5 if the test encode itself
fails. Each failure names the fix. When ffmpeg or ffprobe fails, the test
encode is skipped, not failed.
```

### list

<!-- help:list -->
```text
Usage: motion-guide list [--json]

List the films: Starter, and each file in films/ that this build includes,
with frame rate, frames, seconds and shots. A file in films/ that this build
does not include yet is marked not built.
```

### info

<!-- help:info -->
```text
Usage: motion-guide info [FILM] [--json]

Show a film's frame rate, total frames, seconds and shot table, and the frames
where each cut falls. FILM defaults to starter.
```

### new

<!-- help:new -->
```text
Usage: motion-guide new NAME [--json]

Copy the Starter film to films/NAME.rs. NAME is lowercase letters, digits and
hyphens, starting with a letter. Edit the file, then run `cargo build --release`
so the program includes the film.
An existing film is never overwritten.
```

### render

<!-- help:render -->
```text
Usage: motion-guide render [FILM] [options]

Export a film, or part of it, as an MP4 plus a .json record, both verified.
FILM defaults to starter.

Options:
  --shot N               One shot, counting from 1
  --start F --frames N   Frames F..F+N, counting from 0 (either may be omitted)
  --pass NAME            guide (default); clean, wire, depth and ids are not drawn yet
  --out FILE.mp4         Destination; an existing file is refused.
                         Default renders/FILM/FILM-guide[-suffix][-takeN].mp4,
                         taking the next free take
  --json                 Print one JSON object on stdout when the export is done
```

### stills

<!-- help:stills -->
```text
Usage: motion-guide stills FILE.mp4 [--out DIR] [--json]

Verify an MP4 that `render` wrote, then write PNGs of each shot's first, middle
and last frame and of both sides of each cut, decoded from the MP4 itself.
FILE.json must sit beside it. Default DIR is FILE-stills, taking the next free
-takeN; an existing --out folder is refused.
```

## Conventions

- Options take their value as `--shot 2` or `--shot=2`.
- A misspelt command, option or film name gets `Did you mean ...?` and a next step that names the right one.
- `--version` prints the version and the upstream commit this project ports.
- Shots count from 1. Frames count from 0. A range is half open: `--start 45 --frames 5` is frames 45 to 49.
- An export writes `NAME.mp4` and `NAME.json` together, or neither.
- Output names without `--out` are `renders/FILM/FILM-guide[-shotNN | -fFIRST-LAST][-takeN].mp4`.

## JSON output

With `--json`, a command prints exactly one JSON object on stdout when it succeeds. Each has a `schema` string that changes only when a field is removed or changes meaning; new fields may be added. Errors never go to stdout.

| Command | `schema` | Fields |
| --- | --- | --- |
| `doctor` | `motion-guide.doctor.v1` | `ok`; `checks`: a list of `{name, ok, detail}`, `{name, ok, error}` where `error` is the error object below, or `{name, ok: false, skipped: true, detail}` for the test encode when ffmpeg or ffprobe failed. Printed on stdout even when `ok` is false; the exit status is the first failing check's class (usually 3) |
| `list` | `motion-guide.list.v1` | `films`: `{name, source, built, fps, frames, seconds, shots}`; a film not built yet has only `name`, `source` and `built: false` |
| `info` | `motion-guide.info.v1` | `film`, `fps`, `frames`, `seconds`, `cuts` (the first frame after each cut), `shots`: `{shot, name, first, last, frames, seconds}` |
| `new` | `motion-guide.new.v1` | `name`, `file`, `template`, `next` (commands to run next) |
| `render` | `motion-guide.render.v1` | `mp4`, `record` (the `.json` path), `export`: the whole `motion-guide.export.v1` record |
| `stills` | `motion-guide.stills.v1` | `source`, `folder`, `stills`: `{file, frame, shot}` |
| `help` | `motion-guide.help.v1` | `topic`, `text` |
| `--version` | `motion-guide.version.v1` | `name`, `version`, `upstream`: `{repository, commit}` |

### The export record

`NAME.json` beside each MP4 is `motion-guide.export.v1`: the upstream pin, the renderer's provenance, the film's shot table, the exported frame range with its first and last moments, the encoder settings, ffprobe's reading of the file and the MP4's SHA-256. `stills` uses it to check the MP4 before it decodes anything.

### The error object

With `--json`, a failure prints this on **stderr** and nothing on stdout, except `doctor`, which also prints its full report with `"ok": false` on stdout, then the first failing check's error on stderr:

```json
{"schema":"motion-guide.error.v1","code":"scene.invalid-camera","class":"scene","exit":4,"message":"...","hint":"...","frame":50,"shot":2}
```

`frame` and `shot` appear on scene errors only. Without `--json`, stderr holds `error[CODE]: message` and a `next:` line.

## Error codes

Every failure has one code. Commands in its `next:` line are written `motion-guide COMMAND`; run them with your launcher, as above. The table is what `motion-guide help errors` prints; a test keeps them equal.

<!-- help:errors -->
```text
Every error code, with its exit status and next step.
A command in a `next:` line is written `motion-guide COMMAND`. Run it as
`cargo run --release -- COMMAND`, or as `target/release/motion-guide COMMAND`
after `cargo build --release`.

Exit status by class: usage 2, setup 3, scene 4, render 5, refused 6.

usage (exit 2)
  usage.unknown-command
    The command is not one motion-guide has.
    next: Run `motion-guide help` to list the commands.
  usage.unknown-option
    The command does not take that option.
    next: Run `motion-guide help COMMAND` to list its options.
  usage.missing-value
    An option that needs a value was given none.
    next: Write the value after the option, as in `--shot 2` or `--shot=2`.
  usage.bad-number
    An option that needs a whole number got something else.
    next: Give a whole number such as 2 or 45.
  usage.repeated-option
    An option was given more than once.
    next: Keep one copy of the option.
  usage.removed-option
    The option belonged to the removed C++ renderer.
    next: Drop the option; the Rust renderer is the only one.
  usage.bad-pass
    The pass name is not guide, clean, wire, depth or ids.
    next: Use `--pass guide`.
  usage.bad-range
    The shot or frame range is outside the film or mixes --shot with a range.
    next: Run `motion-guide info` for the shot table, then pick a shot or frames inside it.
  usage.bad-name
    A film name must be lowercase letters, digits and hyphens, starting with a letter.
    next: Choose a name such as `my-film`.
  usage.missing-argument
    A required argument is missing.
    next: Run `motion-guide help COMMAND` for the arguments it needs.
  usage.unexpected-argument
    The command was given an argument it does not take.
    next: Run `motion-guide help COMMAND` for the arguments it takes.

setup (exit 3)
  setup.ffmpeg-missing
    ffmpeg was not found on PATH.
    next: Install FFmpeg with libx264 (`brew install ffmpeg`), open a new terminal and run `motion-guide doctor`.
  setup.ffprobe-missing
    ffprobe was not found on PATH.
    next: Install an FFmpeg build that includes ffprobe, open a new terminal and run `motion-guide doctor`.
  setup.libx264-missing
    This FFmpeg build has no libx264 encoder.
    next: Install an FFmpeg build with libx264 (`brew install ffmpeg`).
  setup.ffmpeg-colour-untagged
    A test encode did not come back tagged BT.709, so exports would fail verification.
    next: Switch to another FFmpeg build (docs/SETUP.md names a known case), then run `motion-guide doctor`.
  setup.metal-unavailable
    No Metal device could draw a frame.
    next: Run on an Apple Silicon Mac in a desktop session, not a virtual machine without a GPU.
  setup.film-unknown
    No film has that name.
    next: Run `motion-guide list` for the film names.
  setup.film-not-built
    The film file exists but this build does not include it yet.
    next: Run `cargo build --release`, then run the command again.
  setup.project-not-found
    The current folder is not inside a motion-guide checkout.
    next: Run `cd` into the motion-guide folder, then try again.

scene (exit 4)
  scene.invalid-camera
    A frame's camera, lens or sun cannot be drawn.
    next: Fix the camera in the film at the frame and shot named; keep the camera apart from its target and not straight above or below it.
  scene.too-large
    A frame has more triangles than the GPU can hold in one buffer.
    next: Remove or simplify objects in the shot named, then render again.

render (exit 5)
  render.renderer-failed
    The renderer stopped before it finished the frames.
    next: Read the renderer log in the message, run `motion-guide doctor`, then try again.
  render.encoder-failed
    FFmpeg could not encode the frames.
    next: Read the FFmpeg log in the message and run `motion-guide doctor`.
  render.verify-failed
    The finished MP4 does not match what was requested.
    next: Nothing was kept. Run `motion-guide doctor`, then render again.
  render.sidecar-missing
    No export record sits beside the MP4, so its frames cannot be checked.
    next: Use an MP4 that `motion-guide render` wrote, with its .json file beside it.
  render.hard-links-unsupported
    The destination volume cannot hold hard links.
    next: Write to an APFS volume, for example with `--out renders/NAME.mp4`.

refused (exit 6)
  refused.output-exists
    The output already exists and is never overwritten.
    next: Choose another `--out`, or leave `--out` off to get the next free take.
  refused.pass-unavailable
    The clean, wire, depth and ids passes are not drawn yet.
    next: Use the guide pass, which is the default.
  refused.film-exists
    A film with that name exists, or the name belongs to Starter.
    next: Choose another name, or edit the existing film file.
```

## Exit status

| Status | Class | Meaning |
| --- | --- | --- |
| 0 | | Success |
| 2 | usage | The command line was wrong |
| 3 | setup | A tool, device or folder is missing or unusable |
| 4 | scene | A film's scene cannot be drawn; the error names the frame and shot |
| 5 | render | Rendering, encoding or verification failed; nothing was kept |
| 6 | refused | A valid request was declined, usually to protect a file |
| 130 | | Interrupted with Ctrl-C; nothing was kept |

[Setup and troubleshooting](SETUP.md#troubleshooting)
