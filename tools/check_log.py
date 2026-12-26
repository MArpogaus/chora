#!/usr/bin/env python3
"""Check that NOW.md fits into what a context reset loads, and that PLAN.md and RULES.md stay short enough to read."""
import sys
from pathlib import Path

MAX_BYTES = {"NOW.md": 1900, "RULES.md": 9000, "PLAN.md": 9000}
root = Path(__file__).resolve().parent.parent
red = [f"{name} has {size} bytes, at most {most}" for name, most in MAX_BYTES.items() if (size := (root / name).stat().st_size) > most]
print("\n".join(red))
sys.exit(bool(red))
