"""Build a C++ motion guide on macOS using Metal or the portable CPU renderer."""
import argparse
from functools import partial
import hashlib
import platform
import shutil
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path

import guide

# Clang accepts the existing Windows DLL declarations with -fdeclspec.
# Those attributes have no effect when both objects link into one Mac program.
FLAGS = ["-std=c++17", "-O3", "-fdeclspec", "-Wno-ignored-attributes",
         "-pthread", "-I", guide.engine]


def compiler():
    if sys.platform != "darwin":
        raise RuntimeError("Use this launcher on macOS. On Windows, use python guide.py starter.")
    if sys.version_info < (3, 9):
        raise RuntimeError("Use Python 3.9 or newer.")
    try:
        command = ["xcrun", "--sdk", "macosx", "clang++"]
        version = sp.check_output([*command, "--version"], text=True).strip()
    except (OSError, sp.CalledProcessError) as error:
        raise RuntimeError("Install the Apple command line tools with xcode-select --install.") from error
    return command, version


def check_sources(backend):
    if backend == "metal":
        for part in ("metal.mm", "preview.metal"):
            if not (guide.engine / part).is_file():
                raise RuntimeError("Metal unavailable: missing engine/" + part + ". Extract the full ZIP.")


def check(backend):
    clang, version = compiler()
    check_sources(backend)
    print("macOS", platform.mac_ver()[0], platform.machine())
    print("Python", platform.python_version())
    print(version.splitlines()[0])
    # A command line tools installation may exist while its SDK is unavailable.
    src = guide.engine / ("metal.mm" if backend == "metal" else "cpu.cpp")
    try:
        sp.run([*clang, *FLAGS, "-fsyntax-only", *obj_flags(backend), src], check=True)
    except sp.CalledProcessError as error:
        if backend == "metal":
            raise RuntimeError("Metal unavailable: compiler could not use the Metal SDK.") from error
        raise
    sp.run([*clang, *FLAGS, "-fsyntax-only", guide.films / "starter" / "film.cpp"], check=True)
    for program in ("ffmpeg", "ffprobe"):
        if not shutil.which(program):
            raise RuntimeError("Cannot find " + program + ". See the Mac setup in README.md.")
        print(sp.check_output([program, "-version"], text=True).splitlines()[0])
    encoders = sp.check_output(["ffmpeg", "-hide_banner", "-encoders"], text=True)
    if not any(" libx264 " in line for line in encoders.splitlines()):
        raise RuntimeError("Install an FFmpeg build with the libx264 encoder.")
    print("Tools ready for", backend + ". Render the starter to verify the device.")


def obj_flags(backend):
    return ["-fobjc-arc"] if backend == "metal" else []


def build(name, backend):
    folder = guide.namecheck(name)
    source = folder / "film.cpp"
    if not source.is_file():
        raise ValueError("Unknown film. Try python3 mac_guide.py --list")
    clang, version = compiler()
    check_sources(backend)
    metal = backend == "metal"
    engine_src = guide.engine / ("metal.mm" if metal else "cpu.cpp")
    libraries = ["-framework", "CoreGraphics", "-framework", "Foundation",
                 "-framework", "Metal"] if metal else []
    shader = guide.engine / "preview.metal"
    inputs = [engine_src, guide.engine / "api.hpp", Path(__file__).resolve()]
    engine_hash = guide.key(inputs + ([shader] if metal else []))
    tool_id = version + platform.machine() + platform.mac_ver()[0] + engine_hash
    cache = guide.cache / "mac" / hashlib.sha256(tool_id.encode()).hexdigest()[:16]
    cache.mkdir(parents=True, exist_ok=True)
    if metal:
        # Load the exact shader whose hash selected this build directory.
        cached = cache / shader.name
        if not cached.is_file() or guide.digest(cached) != guide.digest(shader):
            with tempfile.TemporaryDirectory(dir=cache) as temp:
                tmp = Path(temp) / shader.name
                shutil.copyfile(shader, tmp)
                tmp.replace(cached)
    sources = [p for p in folder.rglob("*") if p.is_file()
               and p.suffix.lower() in (".cpp", ".h", ".hpp", ".inc", ".inl", ".hxx")]
    film_hash = guide.key([*sources, guide.engine / "scene.hpp", guide.engine / "film.hpp"])
    obj = cache / (backend + ".o")
    target = cache / (name + "-" + film_hash[:16])
    record = dict(renderer=backend, engine_source=engine_hash, film_source=film_hash,
                  engine_rebuilt=False, film_rebuilt=False,
                  architecture=platform.machine(), compiler=version.splitlines()[0])
    for kind, output, args in [("engine", obj, [*obj_flags(backend), "-c", engine_src]),
                               ("film", target, [source, obj, *libraries])]:
        if (output.is_file() and output.stat().st_size and
                (kind == "engine" or not record["engine_rebuilt"])):
            print("Reusing", kind, flush=True)
            continue
        print("Building", backend, kind, flush=True)
        start = time.perf_counter()
        # Never reuse a partially written executable after an interrupted build.
        with tempfile.TemporaryDirectory(dir=cache) as temp:
            tmp = Path(temp) / output.name
            try:
                sp.run([*clang, *FLAGS, *args, "-o", tmp], check=True)
            except sp.CalledProcessError as error:
                if metal and kind == "engine":
                    raise RuntimeError("Metal unavailable: could not compile the Metal engine.") from error
                raise
            tmp.replace(output)
        record[kind + "_seconds"] = round(time.perf_counter() - start, 4)
        record[kind + "_rebuilt"] = True

    lines = sp.check_output([target], cwd=cache, text=True).splitlines()
    fps = int(lines.pop(0))
    first, shots = 0, []
    for index, line in enumerate(lines, 1):
        size, title = line.split("\t", 1)
        shots.append(dict(shot=index, name=title, first=first, frames=int(size),
                          seconds=round(first / fps, 5)))
        first += int(size)
    return target, dict(film=name, fps=fps, film_frames=first, shots=shots,
                        renderer_sha256=guide.digest(obj), film_exe_sha256=guide.digest(target),
                        **record)


def main():
    parser = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
    parser.add_argument("--renderer", choices=("auto", "metal", "cpu"), default="auto")
    parser.add_argument("--check", action="store_true")
    options, rest = parser.parse_known_args()
    if options.check and rest:
        parser.error("Use --check by itself or with --renderer")
    if "--nv" in rest:
        raise ValueError("Omit --nv on a Mac. FFmpeg encodes the MP4 with libx264.")
    sys.argv[1:] = rest
    guide.__doc__ = (__doc__ + " Use --check to verify the tools. "
                     "--renderer auto (default) tries Metal, then CPU if unavailable. "
                     "--renderer metal requires Metal. --renderer cpu forces CPU.")

    def run(backend):
        if options.check:
            return check(backend)
        # Preserve the Windows source. Share its scene selection, timing, encoder
        # and file validation. Only the compiler and renderer change on a Mac.
        guide.build = partial(build, backend=backend)
        guide.main()

    if options.renderer != "auto":
        return run(options.renderer)
    try:
        return run("metal")
    except RuntimeError as error:
        # Only retry an explicit GPU failure. Scene, range, disk and encoder
        # errors are actionable. The shared exporter discards incomplete files.
        if "Metal unavailable:" not in str(error):
            raise
        print(str(error).strip(), file=sys.stderr)
        print("Retrying on the CPU.", file=sys.stderr)
        return run("cpu")


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, ValueError, sp.CalledProcessError) as error:
        sys.exit(str(error))
