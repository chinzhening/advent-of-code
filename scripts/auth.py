"""Fetch session cookie"""

import argparse
import getpass
import shutil
import sqlite3
import tempfile
from pathlib import Path

from common import COOKIE_FILE, die, save_cookie

FIREFOX_ROOTS = [
    ".mozilla/firefox",
    ".config/mozilla/firefox",
    "snap/firefox/common/.mozilla/firefox",
    ".var/app/org.mozilla.firefox/.mozilla/firefox",
    "Library/Application Support/Firefox/Profiles",
    "AppData/Roaming/Mozilla/Firefox/Profiles",
]
FIREFOX_QUERY = (
    "SELECT value FROM moz_cookies "
    "WHERE host = '.adventofcode.com' AND name = 'session'"
)


def from_firefox() -> str | None:
    """Return the cookie from the most recently used profile that has one."""
    databases = [
        path
        for root in FIREFOX_ROOTS
        for path in (Path.home() / root).glob("*/cookies.sqlite")
    ]
    for database in sorted(databases, key=lambda p: p.stat().st_mtime, reverse=True):
        # Work on a copy: Firefox may lock the file, and new data may be in the WAL
        with tempfile.TemporaryDirectory() as folder:
            for suffix in ("", "-wal"):
                source = Path(f"{database}{suffix}")
                if source.exists():
                    shutil.copy(source, Path(folder) / source.name)
            connection = sqlite3.connect(Path(folder) / database.name)
            try:
                row = connection.execute(FIREFOX_QUERY).fetchone()
            finally:
                connection.close()
        if row:
            return row[0]
    return None


def from_chromium() -> str | None:
    # TODO: read Chromium-based browsers (Chromium, Chrome, Brave, Edge).
    # Their cookie values are encrypted, so this needs per-OS decryption.
    die("chromium is not supported yet; use --paste")


def from_safari() -> str | None:
    # TODO: read Safari's binary cookie file (macOS only).
    die("safari is not supported yet; use --paste")


# Each reader returns the cookie value, or None if it finds none
BROWSERS = {
    "firefox": from_firefox,
    "chromium": from_chromium,
    "safari": from_safari,
}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--browser", choices=BROWSERS, default="firefox")
    source.add_argument("--paste", action="store_true", help="enter it by hand")
    args = parser.parse_args()

    value = None if args.paste else BROWSERS[args.browser]()
    if not value:
        if not args.paste:
            print(f"No cookie found in {args.browser}.")
        value = getpass.getpass("Paste your session cookie: ")
    if not value.strip():
        die("empty cookie")
    save_cookie(value)
    print(f"Saved to {COOKIE_FILE}")


if __name__ == "__main__":
    main()