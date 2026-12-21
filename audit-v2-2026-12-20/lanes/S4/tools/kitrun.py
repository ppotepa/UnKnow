"""Runs a kit script as __main__ under `python -I -B` semantics but with the kit folder on sys.path, because `-I` drops the
script's own folder and kit/check.py does `from inventory import validate` (finding F1 of A1-REPORT).
Usage: python -I -B kitrun.py <script path> [args...]   (script's argv[0] stays the script path)"""
import sys, runpy
from pathlib import Path
s = Path(sys.argv[1]).resolve()
sys.path.insert(0, str(s.parent))
sys.argv = [str(s)] + sys.argv[2:]
runpy.run_path(str(s), run_name="__main__")
