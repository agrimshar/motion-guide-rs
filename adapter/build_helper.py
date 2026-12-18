"""Build-only bridge to the pinned C++ Starter renderer.

Usage: python3 -B build_helper.py VENDOR_DIR CACHE_DIR FILM
Builds the Metal executable with upstream's own mac_guide.build, redirected to
CACHE_DIR, and prints one JSON object on stdout: the executable's path and the
build record. Everything else, including upstream's progress lines, goes to
stderr. It renders nothing; Rust launches the executable itself.
"""
import contextlib
import json
import sys
from pathlib import Path


def main():
    vendor, cache, film = sys.argv[1:4]
    if sys.version_info < (3, 9):
        raise RuntimeError("Use Python 3.9 or newer.")
    sys.dont_write_bytecode = True
    sys.path.insert(0, vendor)
    import guide
    import mac_guide

    # Upstream runs the built executable from inside the cache, so the path
    # must not depend on the working directory.
    guide.cache = Path(cache).resolve()
    with contextlib.redirect_stdout(sys.stderr):
        target, record = mac_guide.build(film, "metal")
    print(json.dumps({"executable": str(target), "record": record}))


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        sys.exit(str(error))
