"""Create files and fetch puzzle input."""

import argparse

from common import check_puzzle, config, day_dir, request
from languages import LANGUAGES, scaffold


def fetch_input(year: int, day: int) -> None:
    path = day_dir(year, day) / "input.txt"
    if path.exists():
        print(f"From cache: {path}")
        return
    text = request("GET", f"/{year}/day/{day}/input")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    print(f"Downloaded: {path}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("year", type=int)
    parser.add_argument("day", type=int)
    parser.add_argument(
        "--lang", nargs="+", choices=LANGUAGES, default=[config()["language"]]
    )
    args = parser.parse_args()

    check_puzzle(args.year, args.day)
    fetch_input(args.year, args.day)
    for language in args.lang:
        print(f"Solution: {scaffold(language, args.year, args.day)}")
    for filename in ("example.txt", "expected.txt"):
        (day_dir(args.year, args.day) / filename).touch()


if __name__ == "__main__":
    main()