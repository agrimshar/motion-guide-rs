# What we timed

[Starter](README.md) · [Watch the comparison](https://www.youtube.com/watch?v=ezoixH2YtUQ) · [Read the exact brief and revision](WHITEOUT.md#2-motion-guide)

## WHITEOUT, same model and three tools

One PC, one 25-second brief, 12 shots at 24 fps and one matching edit. Each workflow started in a separate session with GPT-6.3 Astra in Codex, High reasoning and Fast requested. The output was a silent 600-frame, 1920 × 1080 motion guide. The final creative edit later used 11 shots.

| Workflow | Build with review | Revision | Total elapsed | Model requests | Estimated Fast API cost |
| --- | ---: | ---: | ---: | ---: | ---: |
| C++ with this installed renderer | 7m 50s | 2m 26s | 10m 16s | 51 | $6.07 |
| Three.js with HyperFrames | 10m 53s | 3m 35s | 14m 27s | 71 | $9.45 |
| Blender with EEVEE | 11m 26s | 5m 04s | 16m 30s | 92 | $12.86 |

With the renderer ready, C++ took **29% less time** and had **36% lower estimated cost** than Three.js. Against Blender those figures were **38%** and **53%**. Totals and differences use unrounded figures. Individual rows can differ by a second after rounding.

### What was already built

We had already developed a Windows renderer for an earlier project. Adapting it into a reusable starter took about eight minutes from the first reusable source file to the tested ZIP, based on file timestamps. Earlier development overlapped with making that first film. We have no separate from-scratch time for the entire renderer.

The C++ run started with a compiled shared library, a build helper and a two-shot ball sample. The [original Windows ZIP](https://github.com/cth9191/cpp-motion-guide/releases/download/v1.0.0/cpp-motion-guide.zip) supplies the same eight source files. On a fresh PC, the first run builds the library.

The current starter adds Mac support and corrects MP4 timing for clips that end between milliseconds. The original 25-second Windows export keeps its settings. These timings cover Windows only.

Each workflow had its tools installed and started without a finished scene. Three.js and Blender used their own toolchains. We did not test an equally customized Three.js starter. The results apply to these setups.

### What the clock covered

- The model read the brief, wrote and rendered the new scene, inspected it, made corrections and answered. The same session then received one revision asking for tighter framing and clearer aircraft silhouettes.
- For all three workflows the clock ran from launch to each final answer. We chose this rule after idle Three.js helpers delayed command exit by about 217 seconds. The totals using command exit were 10m 19s for C++, 18m 05s for Three.js and 16m 31s for Blender.
- The clock excluded installing tools, creating the engine, planning the brief, outside review between calls, reference images, paid video jobs and editing the finished film.
- These are estimates of API-equivalent usage on a subscription. They reflect input, cached context and output at the rates used during the test. They are separate from video credits, subscription fees and PC costs. Rates can change.

### Why the difference extends beyond export speed

We also timed three exports per tool from finished scene source without an AI agent. The medians were **14.8 seconds** for C++, **23.8 seconds** for Three.js and **109.0 seconds** for Blender. That is an advantage of about nine seconds over Three.js on a single export. The whole C++ job took about four minutes less. It also required fewer model requests and processed fewer tokens. These runs cannot isolate how much each factor affected elapsed time.

The PC ran Windows 11 on an Intel Core i7-14700K with an RTX 5090. Jobs ran sequentially on a working PC. Background activity, caching, model decisions, scene detail, rendering settings and hardware will affect your results. The hardware describes the test machine. You can run the starter on other supported graphics hardware.

## Rise, same C++ tool and two coding assistants

We separately repeated the original 24.5-second Rise assignment and edit with the same C++ starter. This comparison used command launch to command exit for both agents.

| Workflow | Build and revision | Estimated API cost |
| --- | ---: | ---: |
| GPT-6.3 Astra in Codex, Fast requested | 11m 42s | $7.75 |
| Claude Opus 5.5 in Claude Code | 60m 34s | $14.33 |

Astra used about 81% less time and 46% less estimated API cost for this assignment. These were single runs on different days, with different clients and caching. We did not run a separate Standard-speed control. This test is separate from the original video's Blender and Three.js results.

## Choosing a tool

Use this starter if you want to revisit the same Windows camera workflow on multiple projects. Three.js makes sense when you need a browser and cross-platform access. Blender gives an artist an editable scene and direct control of the animation. Compare your own output and include setup time when deciding what works for you.
