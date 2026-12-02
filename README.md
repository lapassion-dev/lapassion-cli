# La Passion CLI

Upload and index local projects with [La Passion](https://lapassion.dev).

## Install

Linux / macOS (prebuilt binary):

```sh
curl -fsSL https://raw.githubusercontent.com/lapassion-dev/lapassion-cli/main/scripts/install.sh | sh
```

Windows: download `lapassion-x86_64-pc-windows-msvc.zip` from GitHub Releases.

Or build from source:

```sh
cargo install --path .
```

## Commands

- `lapassion login` — log in and save session
- `lapassion project create [NAME]` — create project bound to current folder
- `lapassion project delete` — delete project from pool
- `lapassion project cancel` — cancel queued or active indexing
- `lapassion index [--reprepare]` — upload folder and queue indexing
- `lapassion help` — show help

## Pool URL

Default URL is `https://lapassion.dev`. Override via `--server URL`, `LAPASSION_POOL_URL` (or `POOL_URL`) in your environment or `.env`.
