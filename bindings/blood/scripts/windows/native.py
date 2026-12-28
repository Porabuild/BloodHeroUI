#!/usr/bin/env python3
"""Build a Windows allocation-diagnostic executable from the emitted benchmark IR."""

import sys
from argparse import ArgumentParser
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from native_ir import compile_executable

if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument(
        "--ir",
        type=Path,
        required=True,
        help="Directory from blood build benchmarks.main --emit ir",
    )
    parser.add_argument("-o", "--out", type=Path, required=True)
    args = parser.parse_args()
    compile_executable(args.ir, args.out, instrument_heap=True)
