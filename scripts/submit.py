"""Submit an answer, track wrong guesses and submit cooldowns."""

import argparse
import json
import re
import time

from bs4 import BeautifulSoup

from common import CACHE, check_puzzle, day_dir, die, request
from languages import LANGUAGES, answers, build, execute, pick

STATE_FILE = CACHE / "submissions.json"


def classify(message: str) -> tuple[str, int]:
    """Return (result, seconds to wait) for the text of an AoC reply."""
    if "That's the right answer" in message:
        return "correct", 0
    if "answer too recently" in message:
        left = re.search(r"You have (?:(\d+)m )?(\d+)s left", message)
        if left:
            return "cooldown", int(left[1] or 0) * 60 + int(left[2])
        return "cooldown", 60
    if "not the right answer" in message:
        wait = re.search(r"wait (one|\d+) minutes?", message)
        minutes = 1 if not wait or wait[1] == "one" else int(wait[1])
        return "wrong", minutes * 60
    if "solving the right level" in message:
        return "wrong-level", 0
    return "unknown", 0


def load_state() -> dict:
    return json.loads(STATE_FILE.read_text()) if STATE_FILE.exists() else {}


def save_state(state: dict) -> None:
    CACHE.mkdir(exist_ok=True)
    STATE_FILE.write_text(json.dumps(state, indent=2))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("year", type=int)
    parser.add_argument("day", type=int)
    parser.add_argument("--part", type=int, choices=(1, 2))
    parser.add_argument("--lang", choices=LANGUAGES)
    parser.add_argument("--yes", action="store_true", help="skip confirmation")
    args = parser.parse_args()
    check_puzzle(args.year, args.day)

    state = load_state()
    puzzle = state.setdefault(
        f"{args.year}-{args.day}", {"solved": [], "wrong": {}, "retry_at": 0}
    )
    part = args.part or (2 if 1 in puzzle["solved"] else 1)
    if part in puzzle["solved"]:
        die(f"part {part} is already solved")
    wait = puzzle["retry_at"] - time.time()
    if wait > 0:
        die(f"cooldown: wait {int(wait) + 1}s")

    language = pick(args.lang, args.year, args.day)
    command = build(language, args.year, args.day)
    output = execute(command, day_dir(args.year, args.day) / "input.txt")
    answer = answers(output).get(part, "")
    if answer in ("", "TODO"):
        die(f"no answer for part {part}")
    wrong = puzzle["wrong"].setdefault(str(part), [])
    if answer in wrong:
        die(f"{answer} was already rejected")
    if not args.yes and input(f"Submit '{answer}' for part {part}? [y/N] ").lower() != "y":
        die("cancelled")

    html = request(
        "POST",
        f"/{args.year}/day/{args.day}/answer",
        data={"level": part, "answer": answer},
    )
    article = BeautifulSoup(html, "html.parser").find("article")
    if article is None:
        die("unexpected response; check the puzzle page in your browser")
    message = " ".join(article.get_text().split())
    result, seconds = classify(message)

    if result == "correct":
        puzzle["solved"].append(part)
    elif result == "wrong":
        wrong.append(answer)
    puzzle["retry_at"] = time.time() + seconds
    save_state(state)
    print(f"{result.upper()}: {message}")
    if result == "wrong-level":
        print("If you solved part 1 elsewhere, retry with --part 2.")
    raise SystemExit(0 if result == "correct" else 1)


if __name__ == "__main__":
    main()