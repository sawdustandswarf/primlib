#!/usr/bin/env bash
# Run one of primlib's FreeCAD scripts by its path, with any arguments after it:
#     tools/run.sh make_docs.py
#     tools/run.sh tools/fcstd_check.py panel
#
# freecadcmd loads a script by its module name, and the add-on folders come
# first on its path: if another installed add-on has a make_docs.py,
# `freecadcmd make_docs.py` runs that one, whatever the path given. runpy runs this file.
set -euo pipefail
script="$(realpath "$1")"
shift
args=""
for a in "$@"; do args+="$(printf '%s' "$a" | python3 -c 'import sys; print(repr(sys.stdin.read()))'), "; done
exec freecadcmd -c "import runpy, sys; sys.argv = ['$script', $args]; runpy.run_path('$script', run_name='__main__')"
