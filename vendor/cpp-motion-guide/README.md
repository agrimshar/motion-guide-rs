[![C++ Motion Guide by Chase AI. An orange plane banks over the Alps as the preview moves between the shaded and wireframe renders.](docs/assets/alpine.webp)](films/alpine/film.cpp)

<p align="center">
  <strong><a href="https://github.com/cth9191/cpp-motion-guide/archive/refs/heads/main.zip">Download ZIP</a></strong> &nbsp;·&nbsp;
  <a href="https://www.youtube.com/watch?v=ezoixH2YtUQ">Tutorial</a> &nbsp;·&nbsp;
  <a href="WHITEOUT.md">Prompts</a>
</p>

**C++ Motion Guide** lets you test camera moves and cuts before spending AI video credits. Write a scene with a coding assistant and render a silent **1080p MP4** on [Mac](#mac-quick-start) or [Windows](#windows-quick-start).

Give the video model your MP4 for timing and stills for the look. [Watch WHITEOUT · 25s](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=821s).

## Quick start with AI

Open an empty folder or the unzipped project in **Codex** or **Claude Code**. Paste the prompt for your computer into chat. You'll get a five-second MP4 of the flight in the banner.

**Mac**

```text
On my Mac, download https://github.com/cth9191/cpp-motion-guide if needed. Run python3 mac_guide.py --check, then python3 mac_guide.py alpine. Ask before installing tools. Open the MP4 and tell me whether it rendered on Metal or CPU.
```

**Windows**

```text
On Windows, download https://github.com/cth9191/cpp-motion-guide if needed. Run python doctor.py, then python guide.py alpine. Ask before installing tools. Open the MP4 and tell me which GPU rendered it.
```

Already have a shot list? [Skip to the prompt for your own film](#direct-your-own-film).

<a name="run-your-first-scene"></a>

## Run the demo from a terminal

[Download the ZIP](https://github.com/cth9191/cpp-motion-guide/archive/refs/heads/main.zip), extract it and open the folder containing `guide.py`. Both examples run locally with **no API key, subscription or credits**.

<a name="mac-conversion-prompt"></a>

### Mac quick start

**Apple Silicon and Intel** · [Install tools](docs/SETUP.md#mac)

In Terminal, type `cd` followed by a space, drag the extracted folder in and press Return. Run both lines.

```sh
python3 mac_guide.py --check
python3 mac_guide.py alpine
```

Metal runs by default. Look for `Metal /` and your GPU name in Terminal. If Metal is unavailable, the launcher explains why and retries on the CPU. No conversion prompt is needed.

<a name="play-your-first-four-seconds-on-windows"></a>

### Windows quick start

**Windows x64** · [Install tools](docs/SETUP.md#windows)

Right-click inside the extracted folder, choose **Open in Terminal** and run both lines.

```powershell
python doctor.py
python guide.py alpine
```

Windows draws the frames on a Direct3D 11 GPU. For the original four-second ball test, you can also double-click **Run Starter.cmd**.

### Play the result

Open **`renders/alpine/alpine-guide.mp4`**. The plane banks above the mountains for five seconds. Add `--pass wire` to the render command to see the geometry. The banner combines those two exports with a title and a moving divider.

| Scene | What to try |
| --- | --- |
| [`alpine`](films/alpine/film.cpp) · 5 seconds | Follow the plane in one continuous shot. In a [copy](docs/DIRECTING.md#change-one-lens), change `lens` in `fly()` from `38` to `32` to show more of the valley. |
| [`starter`](films/starter/film.cpp) · 4 seconds | Replace `alpine` with `starter` in the command. Watch the ball cut from a wide shot to a close tracking shot at two seconds. |

<a name="direct-a-scene"></a>
<a name="mac-prompt-for-your-own-film"></a>

## Direct your own film

Open the extracted folder in Codex or another coding assistant that can edit files and run commands. Start with a [shot list](WORKFLOW.md#1-write-the-shot-list). Paste the prompt below with your list.

<details>
<summary><strong>Copy the starter prompt</strong></summary>

```text
Turn my shot list into a silent 1080p motion guide using this repository.

Read README.md, films/starter/film.cpp and engine/scene.hpp. Detect my OS.
On Mac, check the tools with python3 mac_guide.py --check and use
python3 mac_guide.py for the commands below. Let it select Metal or CPU.
On Windows, run python doctor.py and use python guide.py.
If a tool is missing, tell me which one and link its setup step.

Use --new with a unique lowercase name. Edit only that new film folder.
Block the action with simple shapes and clear silhouettes. Set each camera
position, lens and move. Keep scale and screen direction consistent.
Use whole frames and check that the shots add up to the requested length.

Run the launcher with the film name and --info. Preview the hardest shot
with --shot N,
then render the full film. Inspect the start, middle and end of each shot
and both sides of every cut in the MP4. Fix unclear action and render again.

Return the MP4 path, shot timings, renderer, export time and replay command.
Keep authoring time separate from export time. Stop before any cloud job.

My idea, duration and shot list go here.
```

[Open as plain text](PROMPT.txt)

</details>

<a name="work-on-one-shot-at-a-time"></a>

Prefer writing the scene yourself? [Create a film, change the camera and export one shot](docs/DIRECTING.md).

<a name="what-the-download-includes"></a>
<a name="if-something-goes-wrong"></a>

## How I made WHITEOUT

A soldier looks into a blizzard. The first draft showed the creature too soon. I kept the soldier and wreck still, made a short replacement shot where the snow clears, then cut it into the film. [Watch the fix](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=630s).

| Guide | What's inside |
| --- | --- |
| [Five-step workflow](WORKFLOW.md) | Go from a shot list to reference images, a video prompt and the final cut. |
| [WHITEOUT prompt library](WHITEOUT.md) | Copy the templates or open the actual prompts for the film, including the eye reveal and ending. |
| [C++ vs. Three.js vs. Blender](BENCHMARK.md) | Review time, estimated API cost and what was already built for the Windows test. |
| [Setup and troubleshooting](docs/SETUP.md) | Install dependencies, check GPU access and update an older copy. |

The download includes both example scenes, source code and prompts. The production files for WHITEOUT stay separate. Any paid video generation happens in your chosen video tool.

[Chase AI](https://www.youtube.com/@Chase-H-AI) · [MIT license](LICENSE) · [Mac test results](https://github.com/cth9191/cpp-motion-guide/actions/runs/49210920524)
