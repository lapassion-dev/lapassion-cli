# La Passion CLI Guide

Git-like CLI for schema-first repositories, commits, unified diffs, branches, tags, blame, and Kanban boards.

## Authentication
  lapassion auth --server https://lapassion.dev --key lp_...
  lapassion login --server https://lapassion.dev
  lapassion whoami
  lapassion logout

Note: Public repositories can be cloned, inspected (`log`, `diff`, `show`, `blame`, `scheme show`, `tasks list`), and pulled anonymously.

## Git-like Workflow (Commits, Diffs, Branches, Tags, Blame)
  lapassion clone https://lapassion.dev/<owner>/<repo> [dir] [-b branch]
  lapassion status [-s] [-r]
  lapassion diff                                # Local working-tree unified diff
  lapassion diff <base> [head]                  # Compare two refs / branches / SHAs
  lapassion commit -m "Implement mail worker"   # Record commit message (add -p to push immediately)
  lapassion push [-m "Commit msg"] [-b branch]  # Push atomic commit to remote
  lapassion pull [-b branch] [--force]
  lapassion log [--oneline] [-n 20] [--path file]
  lapassion show <commit-sha>                   # Commit metadata & unified diff
  lapassion blame <file> [--ref branch|sha]
  lapassion branch [list | create <name> | delete <name>]
  lapassion checkout <branch> [-b]
  lapassion tag [list | create <name> [-m msg] | delete <name>]

## Schema-Driven Development (Primary Source of Truth)
  lapassion scheme schema | example | validate <file.json>
  lapassion scheme show [repo]
  lapassion scheme image [repo] [--layer id] -o board.svg
  lapassion scheme sync <file.json> [repo]

## Kanban Tasks & Repositories
  lapassion tasks list | create | move | delete
  lapassion repo list | create <name> --public|--private | show | delete
  lapassion collaborators list | invite | remove
  lapassion invitations list | accept | decline
