# La Passion CLI

Git-like command-line interface for **La Passion** — schema-first repositories with commits, unified diffs, branches, tags, blame, multi-layer architecture boards, and auto-generated Kanban tasks.

## Install

### Prebuilt Binary (no clone needed)

```sh
curl -fsSL https://raw.githubusercontent.com/lapassion-dev/lapassion-cli/main/scripts/install.sh | bash
```

### Build & Install From Source (cloned repo)

```sh
./scripts/install.sh
# or via cargo directly:
cargo install --path . --locked
```

> `./scripts/install.sh` automatically builds from source when run inside a cloned repo and downloads the latest GitHub Release when piped from `curl`. Pass `--release` to force a prebuilt download or set `LAPASSION_INSTALL_DIR` to change the install path (defaults to `~/.local/bin`).

## Authentication

Use a personal API key created in **La Passion → Settings** (recommended for agents & CI), or log in with username/password:

```sh
lapassion auth --server https://lapassion.dev --key lp_...
# or:
lapassion login --server https://lapassion.dev
lapassion whoami
lapassion logout
```

> Public repositories can be cloned, pulled, and inspected (`log`, `diff`, `show`, `blame`, `scheme show`, `tasks list`) anonymously.

## Quick Start

### Clone an existing repo

```sh
lapassion clone https://lapassion.dev/<owner>/<repo>
```

### Attach an existing local folder (like `git init` + `git remote add origin`)

```sh
cd your-project
lapassion init
lapassion remote add origin https://lapassion.dev/<owner>/<repo>
lapassion push -m "Initial commit"
```

## Commands

### Git-like Workflow (Commits, Diffs, Branches, Tags, Blame)
- `lapassion init [DIR]` — initialize `.lapassion/` in a folder
- `lapassion remote [add|set-url|get-url|remove]` — manage remotes
- `lapassion clone <URL> [DIR] [-b BRANCH]` — clone a repository
- `lapassion status [-s] [-r]` — show working-tree status (respects `.gitignore` & `.lapassionignore`)
- `lapassion diff` — local working-tree unified diff
- `lapassion diff <BASE> [HEAD]` — compare any two branches, tags, or SHAs
- `lapassion commit -m "msg" [-p]` — record commit message (add `-p` to push immediately)
- `lapassion push [-m "msg"] [-b BRANCH]` — push atomic commit (adds, edits, and deletes)
- `lapassion pull [-b BRANCH] [--force]` — pull remote changes
- `lapassion log [--oneline] [-n 20] [--ref REF] [--path FILE]` — commit history
- `lapassion show <SHA>` — commit metadata + unified diff
- `lapassion branch [list|create <NAME>|delete <NAME>]` — manage branches
- `lapassion checkout <BRANCH> [-b]` — switch branch (or create with `-b`) and sync working tree
- `lapassion tag [list|create <NAME> [-m MSG]|delete <NAME>]` — manage tags
- `lapassion blame <FILE> [--ref REF]` — line-by-line commit attribution

### Schema & Kanban
- `lapassion scheme schema | example | validate <FILE>` — inspect & validate scheme JSON
- `lapassion scheme show [REPO]` — print current repository scheme
- `lapassion scheme image [REPO] [--layer ID] -o board.svg` — download rendered SVG diagram
- `lapassion scheme sync <FILE> [REPO]` — upload scheme & sync auto-generated Kanban tasks
- `lapassion tasks list | create | move | delete` — manage Kanban tasks

### Repositories & Collaborators
- `lapassion repo list | create <NAME> --public|--private | show | delete`
- `lapassion collaborators list | invite <USER> --role editor|admin|viewer | remove <USER>`
- `lapassion invitations list | accept <ID> | decline <ID>`

## Shell Completions & Uninstall

```sh
lapassion completions zsh --install   # or bash / fish / powershell / elvish
lapassion uninstall                   # pass --yes or --keep-config
```

## Server & Auth Resolution

- Server: `--server URL` → `LAPASSION_POOL_URL` / `POOL_URL` → saved server → `https://lapassion.dev`
- Auth: `--api-key KEY` → `LAPASSION_API_KEY` → saved API key → saved CLI session
