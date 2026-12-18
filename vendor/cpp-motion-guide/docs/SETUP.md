# Install C++ Motion Guide

[Back to the starter](../README.md) · [Download the ZIP](https://github.com/cth9191/cpp-motion-guide/archive/refs/heads/main.zip) · [Mac](#mac) · [Windows](#windows) · [Troubleshooting](#troubleshooting)

Extract the whole ZIP into a folder you can write to. Keep the `engine` and `films` folders beside the launchers. Review the source before running it. Both platforms build locally. The first run compiles the renderer and the scene. Later edits to a scene reuse the renderer.

## Mac

Use this path for **Apple Silicon and Intel**. Metal support is built in. You do not need to port the code.

### 1. Install the tools

- **Compiler** · Open Terminal and run `xcode-select --install` if you need [Apple's Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/). Let the installer finish.
- **Python** · Check `python3 --version`. Install [Python for macOS](https://www.python.org/downloads/macos/) if needed. Use Python 3.9 or newer.
- **Video** · Use [FFmpeg](https://ffmpeg.org/download.html#build-mac) with `libx264` and `ffprobe`. If you already have them, skip to step 2.

**Apple Silicon** · With [Homebrew](https://brew.sh/) installed, run the following in Terminal.

```sh
brew install ffmpeg
```

<details>
<summary><strong>Intel Mac? Install the tested FFmpeg build</strong></summary>

Check Apple menu → About This Mac to identify your chip. With [micromamba](https://mamba.readthedocs.io/en/latest/installation/micromamba-installation.html) installed and initialized, install the [conda-forge FFmpeg build](https://anaconda.org/conda-forge/ffmpeg).

```sh
micromamba create -n movie-tools -c conda-forge 'ffmpeg=9=gpl_*'
micromamba activate movie-tools
```

Activate the environment again when you start a new Terminal session.

</details>

### 2. Render the flyby

In Terminal, type `cd` followed by a space. Drag the extracted folder containing `mac_guide.py` into Terminal, then press Return.

```sh
python3 mac_guide.py --check
python3 mac_guide.py alpine
open renders/alpine/alpine-guide.mp4
```

You should see a five-second flight over the mountains. For the original bouncing ball scene, replace `alpine` with `starter` and open `renders/starter/starter-guide.mp4`.

### 3. Confirm the GPU

The tool check verifies your compiler and video tools. The **render** confirms the device. Look for `Metal /` followed by a device name in the output, or check `renderer` and `adapter` in the JSON file beside the MP4.

| Option | What happens |
| --- | --- |
| `--renderer auto` | Default. Tries Metal first, then reports the reason if it has to render on the CPU. |
| `--renderer metal` | Requires a working Metal device. Stops if it cannot use one. |
| `--renderer cpu` | Uses the portable C++ software renderer. |

To compare both, run each command with a new output name. FFmpeg encodes the MP4 on the CPU in both modes.

```sh
python3 mac_guide.py alpine --renderer metal --out renders/alpine-metal.mp4
python3 mac_guide.py alpine --renderer cpu --out renders/alpine-cpu.mp4
```

The [Mac checks](https://github.com/cth9191/cpp-motion-guide/actions/runs/49210920524) covered macOS 15 and 26 on Apple Silicon and Intel. These hosted Macs used virtual GPUs. The CPU sometimes finished short clips first. For your own comparison, warm up each mode, run it several times with fresh filenames and compare `export_seconds` in the JSON files.

## Windows

Use Windows x64 with a GPU that supports **Direct3D feature level 11.0** or higher.

### 1. Install the tools

- **Compiler** · Download [Build Tools for Visual Studio](https://visualstudio.microsoft.com/downloads/#download_build_tools). In the installer, select **Desktop development with C++**. Include MSVC for x64 and a Windows SDK. The full Visual Studio editor is optional.
- **Python** · Install [64-bit Python 3.9 or newer](https://www.python.org/downloads/windows/). Make sure `python --version` works in a new terminal. If you normally use `py -3`, substitute that for `python` below.
- **Video** · Install a [Windows build of FFmpeg](https://ffmpeg.org/download.html#build-windows) with `libx264`. Add the folder containing `ffmpeg.exe` and `ffprobe.exe` to PATH. Check `ffmpeg -version` and `ffprobe -version` in a new terminal.

### 2. Render the flyby

Open the extracted folder containing `guide.py`. Right-click inside it and choose **Open in Terminal**.

```powershell
python doctor.py
python guide.py alpine
```

Open **`renders\alpine\alpine-guide.mp4`**. Look for the five-second flyby. The GPU draws the scene. FFmpeg normally encodes on the CPU. The optional `--nv` flag selects the NVIDIA encoder on supported Windows machines.

**Prefer the original ball test?** Double-click **Run Starter.cmd**. It checks the tools and runs `python guide.py starter`. Open `renders\starter\starter-guide.mp4`. The wide shot cuts to a close tracking shot at two seconds.

## Updating an older copy

Extract the [latest starter](https://github.com/cth9191/cpp-motion-guide/archive/refs/heads/main.zip) into a **fresh folder**. Copy your own film directories into `films/`, keeping the new engine and launchers together. Keep your original folder until you have checked the new export.

The [Windows v1.0.0 archive](https://github.com/cth9191/cpp-motion-guide/releases/download/v1.0.0/cpp-motion-guide.zip) preserves the setup used for the [original benchmark](../BENCHMARK.md). Anyone using a Mac can switch straight to the current download.

## Troubleshooting

| Symptom | First check |
| --- | --- |
| The terminal cannot find the launcher | Check the folder you opened. `guide.py`, `mac_guide.py` and `films/` should all be visible together. |
| A command is missing | Reopen the terminal after installation. Run `python3 mac_guide.py --check` on Mac or `python doctor.py` on Windows. |
| Apple Clang or the SDK is missing | Run `xcrun --sdk macosx clang++ --version`. If it fails, finish installing Apple's developer tools. |
| The Mac uses the CPU | Read the error above the retry message. Check that `engine/metal.mm` and `engine/preview.metal` exist. Test one frame with `python3 mac_guide.py alpine --renderer metal --frames 1`. |
| The Windows compiler fails | Check the C++ workload and SDK. Try an **x64 Native Tools Command Prompt**. After a compiler update, rename `.build` to let the next run rebuild it. Keep `films` intact. |
| Direct3D fails | Check the adapter and driver. Remote sessions and virtual machines can expose different hardware. |
| FFmpeg fails | Run `ffmpeg -hide_banner -encoders` and look for `libx264`. Check `ffprobe -version` in that same terminal. Try the default encoder. |
| Your scene fails | Run `--list`, check your film name, then run the film with `--info`. Use whole positive shot lengths. Keep each camera separate from its target and avoid looking straight up or down. |

[Create your own scene](DIRECTING.md) · [Five-step workflow](../WORKFLOW.md) · [Report a problem](https://github.com/cth9191/cpp-motion-guide/issues)
