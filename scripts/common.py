"""Config, paths, cookie and HTTP helpers"""

import os
import sys
import time
import tomllib
from datetime import datetime, timedelta, timezone
from pathlib import Path

import httpx

ROOT = Path(__file__).resolve().parent.parent
CACHE = ROOT / ".cache"
COOKIE_FILE = Path.home() / ".config" / "aoc" / "session"
BASE_URL = "https://adventofcode.com"
EASTERN = timezone(timedelta(hours=-5))  # AoC unlock time zone in December
MIN_INTERVAL = 5  # seconds between requests


def die(message: str) -> None:
    sys.exit(f"error: {message}")


def config() -> dict:
    with open(ROOT / "aoc.toml", "rb") as file:
        return tomllib.load(file)


def check_puzzle(year: int, day: int) -> None:
    last = 12 if year >= 2025 else 25
    if year < 2015 or not 1 <= day <= last:
        die(f"no puzzle for {year} day {day} (days are 1-{last})")
    if datetime.now(EASTERN) < datetime(year, 12, day, tzinfo=EASTERN):
        die(f"{year} day {day} is still locked")


def day_dir(year: int, day: int) -> Path:
    return ROOT / "solutions" / str(year) / f"day{day:02}"


def save_cookie(value: str) -> None:
    COOKIE_FILE.parent.mkdir(parents=True, exist_ok=True)
    COOKIE_FILE.touch(mode=0o600)
    COOKIE_FILE.chmod(0o600)
    COOKIE_FILE.write_text(value.strip().removeprefix("session="))


def load_cookie() -> str:
    value = os.environ.get("AOC_SESSION")
    if not value and COOKIE_FILE.exists():
        value = COOKIE_FILE.read_text()
    if not value:
        die("missing session cookie; run: uv run poe auth")
    return value.strip()


def throttle() -> None:
    stamp = CACHE / "last_request"
    if stamp.exists():
        wait = MIN_INTERVAL - (time.time() - stamp.stat().st_mtime)
        if wait > 0:
            time.sleep(wait)
    CACHE.mkdir(exist_ok=True)
    stamp.touch()


def request(method: str, path: str, **kwargs) -> str:
    user_agent = config()["user_agent"]
    if "<" in user_agent:
        die("set user_agent in aoc.toml first")
    session = load_cookie()
    throttle()
    try:
        response = httpx.request(
            method,
            BASE_URL + path,
            headers={"User-Agent": user_agent, "Cookie": f"session={session}"},
            timeout=30,
            **kwargs,
        )
    except httpx.HTTPError as error:
        die(f"request failed: {error}")
    if response.status_code != 200:
        die(f"HTTP {response.status_code}; check your cookie and the puzzle date")
    return response.text