# La Passion CLI

Unified command-line interface for **La Passion Pool** — covering both **Code Refactor / Indexing Projects** and **Game Audio Studio** (NPC voice acting, SFX generation, loudness calibration, and asset export).

## Install

Build and install from source:

```sh
cargo install --path .
```

## Shell Completions

Enable Tab completion for `zsh`, `bash`, or `fish`:

```sh
lapassion completions zsh --install
# or bash / fish:
lapassion completions bash --install
lapassion completions fish --install
```

## Uninstall

Remove the installed CLI binary and saved configuration:

```sh
lapassion uninstall
```

Pass `--yes` to skip confirmation or `--keep-config` to preserve saved credentials.

## Authentication

Use a personal API key created in **La Passion Pool → Settings** (works for both projects and audio studio), or log in with username/password:

```sh
lapassion auth --server https://lapassion.dev --key lp_...
# or:
lapassion login
lapassion whoami
```

## Commands

### Code Projects
- `lapassion project create [NAME]` — create project bound to current folder
- `lapassion project index` — upload folder and queue indexing
- `lapassion project cancel` — cancel queued or active indexing

### Game Audio Studio
- `lapassion audio schema <show|example>` — print JSON schema & canonical example
- `lapassion audio validate <FILE> [--kind game|character]` — validate JSON manifest
- `lapassion audio game <list|create|show|sync|generate|cancel|delete>` — manage games & batch generation
- `lapassion audio chapter <list|create|delete>` — manage game chapters
- `lapassion audio npc <list|show|upsert|portrait|voice-ref|upload-audio|generate|cancel|delete>` — manage NPCs & voice lines
- `lapassion audio sfx <list|upsert|set-volume|upload-audio|video-ref|generate|cancel|delete>` — manage SFX, reference videos, and per-sound dB volume
- `lapassion audio export --game <SLUG> --format ogg --out ./audio` — export `voice-map.json` + transcoded audio

## Pool URL & API Key

- Server resolution: `--server URL` → `LAPASSION_POOL_URL` / `POOL_URL` → saved server → `https://lapassion.dev`
- Auth resolution: `--api-key KEY` → `LAPASSION_API_KEY` → saved API key → saved login session
