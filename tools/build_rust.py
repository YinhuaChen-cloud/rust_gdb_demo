#!/usr/bin/env python3
from __future__ import annotations

import os
import pathlib
import subprocess
import sys


def main() -> int:
    build_dir = pathlib.Path.cwd()
    output_abs = (build_dir / "rust_gdb_demo").resolve()
    output_abs.parent.mkdir(parents=True, exist_ok=True)

    repo_root = pathlib.Path(__file__).resolve().parents[1]
    main_rs = repo_root / "src" / "main.rs"

    cmd = [
        "rustc",
        "--edition=2021",
        str(main_rs),
        "-o",
        str(output_abs),
        "-C",
        "debuginfo=2",
        "-C",
        "opt-level=0",
    ]

    print("running:", " ".join(cmd))
    subprocess.check_call(cmd)
    print(f"built: {output_abs}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
