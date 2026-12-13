# La Passion CLI

Command-line interface for **La Passion Audio Studio** — author game audio JSON manifests, sync chapters/NPCs/SFX, upload portraits and speaker references, dispatch GPU voice & sound-effect synthesis jobs, calibrate SFX dB loudness, and export game-ready audio packs.

## Install

### Prebuilt Binary (no clone needed)

```sh
curl -fsSL https://raw.githubusercontent.com/lapassion-dev/lapassion-cli/main/scripts/install.sh | bash
```

### Build & Install From Source

```sh
./scripts/install.sh
# or via cargo directly:
cargo install --path . --locked
```

## Authentication

Use a personal `lp_...` API key created in **La Passion Audio Studio → Settings** (recommended for agents & CI), or log in with username & password:

```sh
lapassion auth --server https://lapassion.dev --key lp_...
# or:
lapassion login --server https://lapassion.dev
lapassion whoami
lapassion logout
```

## Commands

### Schema & Validation
- `lapassion schema show` — print full JSON schema for coding agents
- `lapassion schema example` — print canonical multi-chapter game example JSON
- `lapassion validate <FILE> [--kind game|character]` — validate JSON against server validator

### Games & Chapters
- `lapassion game list` — list game studios with chapter/NPC/voiced/SFX counts
- `lapassion game create <NAME> [--slug SLUG] [--format ogg|wav|mp3|flac]`
- `lapassion game show <GAME>` — dump complete game workspace JSON
- `lapassion game sync <FILE>` — upsert entire game manifest (chapters, NPCs, global & chapter SFX)
- `lapassion game generate <GAME> [--scope all|npcs|sounds|global_sounds|chapter] [--only-missing]`
- `lapassion game cancel <GAME> [--scope all|npcs|sounds|global_sounds|chapter]`
- `lapassion game delete <GAME>`
- `lapassion chapter list|create|delete`

### NPCs & Voices
- `lapassion npc list|show|upsert|delete`
- `lapassion npc portrait --game <G> --chapter <C> --npc <K> <IMAGE>`
- `lapassion npc voice-ref --game <G> --chapter <C> --npc <K> <AUDIO>`
- `lapassion npc upload-audio --game <G> --chapter <C> --npc <K> --line <ID> <AUDIO>`
- `lapassion npc generate --game <G> --chapter <C> --npc <K> [--line ID] [--only-missing] [--engine ENGINE]`
- `lapassion npc cancel --game <G> --chapter <C> --npc <K>`

### Sound Effects (SFX)
- `lapassion sfx list --game <G> [--chapter global|SLUG]`
- `lapassion sfx upsert --game <G> --name <NAME> [--category CAT] [--prompt P] [--duration SECS] [--volume-db DB] [--loopable]`
- `lapassion sfx set-volume --game <G> --sound <KEY> --volume-db <DB>`
- `lapassion sfx upload-audio --game <G> --sound <KEY> <AUDIO>`
- `lapassion sfx video-ref --game <G> --sound <KEY> (<VIDEO> | --url <URL> [--start S] [--duration S])`
- `lapassion sfx generate|cancel|delete`

### Export & Maintenance
- `lapassion export --game <G> [--format ogg|wav|mp3|flac] [--sample-rate 44100] [--channels mono|stereo] -o <DIR>`
- `lapassion completions <zsh|bash|fish|powershell|elvish> [--install]`
- `lapassion uninstall [--yes] [--keep-config]`

## Server & Auth Resolution

- Server: `--server URL` → `LAPASSION_POOL_URL` / `POOL_URL` → saved server → `https://lapassion.dev`
- Auth: `--api-key KEY` → `LAPASSION_API_KEY` → saved API key → saved CLI session
