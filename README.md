# Advent of Code

## 2026

Setup tooling to automate boilerplate code and data fetching daily.

1.  `uv sync`
2.  Set `user_agent` in `aoc.toml`.
3.  `uv run poe auth`

usage:

```bash
uv run poe new 2026 1 --lang rust python cpp
uv run poe run 2026 1 --lang rust
uv run poe submit 2026 1 --lang rust
```
