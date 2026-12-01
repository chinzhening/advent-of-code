"""Run solution on puzzle input."""

import argparse
import time

from common import day_dir
from languages import LANGUAGES, build, execute, pick


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("year", type=int)
    parser.add_argument("day", type=int)
    parser.add_argument("--lang", choices=LANGUAGES)
    args = parser.parse_args()

    language = pick(args.lang, args.year, args.day)
    command = build(language, args.year, args.day)
    start = time.perf_counter()
    output = execute(command, day_dir(args.year, args.day) / "input.txt")
    elapsed = time.perf_counter() - start
    print(output, end="")
    print(f"({language}, {elapsed:.3f}s)")


if __name__ == "__main__":
    main()