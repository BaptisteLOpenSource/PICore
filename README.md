<div align="center">

```
  (o>   PICore
  //\   Project Intelligence Core
  V_/_
```

**A local index of your git projects and worktrees: health checks, safe cleanup,
and condensed context for AI agents over MCP.**

![Status](https://img.shields.io/badge/status-pre--alpha-%23F5A623.svg?style=for-the-badge)
![License](https://img.shields.io/badge/license-MIT-%23007ACC.svg?style=for-the-badge)
![Linux](https://img.shields.io/badge/linux-%23FCC624.svg?style=for-the-badge&logo=linux&logoColor=black)

</div>

---

## Why

You juggle dozens of repositories, and AI agents keep spawning worktrees all over your disk.
PICore answers, in one command:

- **Which projects do I have, and where are their worktrees?** Even the ones an agent created in `/tmp`.
- **Does my git and GitHub access actually work?** Checked with *your* `git`, `ssh-agent` and `gh`.
- **What can I clean up safely?** Only merged, clean worktrees. Never your uncommitted work.
- **What should an agent know about this project?** A small, whitelisted context instead of a full tree crawl.

PICore guides your AI sessions. It does not run them.

PICore has no telemetry. It sends nothing to its authors.

## Stack <img src="https://media2.giphy.com/media/QssGEmpkyEOhBCb7e1/giphy.gif?cid=ecf05e47a0n3gi1bfqntqmob8g9aid1oyj2wr3ds3mg700bl&rid=giphy.gif" height="30">

**Core (MVP)**

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Clap](https://img.shields.io/badge/clap-%23CE422B.svg?style=for-the-badge&logo=rust&logoColor=white)
![SQLite](https://img.shields.io/badge/sqlite-%2307405e.svg?style=for-the-badge&logo=sqlite&logoColor=white)
![Git](https://img.shields.io/badge/git-%23F05033.svg?style=for-the-badge&logo=git&logoColor=white)
![GitHub CLI](https://img.shields.io/badge/github%20cli-%23121011.svg?style=for-the-badge&logo=github&logoColor=white)
![MCP](https://img.shields.io/badge/MCP-%23191919.svg?style=for-the-badge&logo=modelcontextprotocol&logoColor=white)

**Desktop and IDE (V1)**

![Tauri](https://img.shields.io/badge/tauri-%2324C8DB.svg?style=for-the-badge&logo=tauri&logoColor=%23FFFFFF)
![SolidJS](https://img.shields.io/badge/solidjs-%232c4f7c.svg?style=for-the-badge&logo=solid&logoColor=white)
![UnoCSS](https://img.shields.io/badge/unocss-%23333333.svg?style=for-the-badge&logo=unocss&logoColor=white)
![TypeScript](https://img.shields.io/badge/typescript-%23007ACC.svg?style=for-the-badge&logo=typescript&logoColor=white)
![pnpm](https://img.shields.io/badge/pnpm-%234a4a4a.svg?style=for-the-badge&logo=pnpm&logoColor=f69220)
![VS Code](https://img.shields.io/badge/VS%20Code-0078d7.svg?style=for-the-badge&logo=visual-studio-code&logoColor=white)

## Components

| Component | What | Milestone |
|---|---|---|
| `picore-core` | Index, discovery, health, context (library) | MVP |
| `picore` | CLI | MVP |
| `picore mcp` | Read-only MCP server (stdio), part of the CLI | MVP |
| GUI | Desktop dashboard (Tauri + SolidJS) | V1 |
| VS Code extension | Show / hide root config files | V1 |
| Website | Docs and landing page | V2 |

## Install

Requires `git` >= 2.38, and optionally `gh`. From a release (Linux, macOS arm64):

```sh
curl -LsSf https://github.com/GetPicore/PICore/releases/latest/download/picore-installer.sh | sh
picore update    # later: fetch the latest release, no-op if up to date
```

`picore update` only updates a `picore` installed by this installer. The GUI is not updated by
it: install the `.deb`, `.rpm` or `.AppImage` bundle from the
[latest release](https://github.com/GetPicore/PICore/releases/latest) again.

From a clone of this repository, with a Rust toolchain (pinned in `rust-toolchain.toml`):

```sh
cargo install --path crates/picore-cli    # binary: picore, update by rerunning it
```

Shell completions (bash, zsh, fish) and a man page are written to stdout:

```sh
picore completions zsh > ~/.zfunc/_picore
picore man > picore.1
```

`picore path <query>` prints a Project or Worktree directory. `pcd` wraps it in `cd`:

```sh
picore init fish | source        # fish; zsh/bash: eval "$(picore init zsh)"
pcd room-booking/backend && claude
```

`picore wt-name <issue> [project]` prints the canonical branch (`<issue>-<slug>`) and Worktree
path (`<project>.worktrees/<issue>-<slug>`) from the issue title, fetched with `gh` inside the
Project. It creates nothing; the project defaults to the current directory.

Config and Index live in XDG paths: `~/.config/picore/config.toml` and
`~/.local/share/picore/picore-v<schema>.db` (one file per schema version). Set `PICORE_CONFIG_DIR` and `PICORE_DATA_DIR` to override.

## Usage

Declare where your projects live, then index them. Output below is trimmed, `~` stands for
the home directory.

```sh
picore root add ~/Documents/Git
# ~/Documents/Git
picore index
# indexed 9 projects: 9 updated, 0 removed
picore list
# NAME             PRODUCT  BRANCH         WT  TECHS  REPO                  PATH
# PICore           -        dev            14  -      BaptisteLeDev/PICore  ~/Documents/Git/Config/PICore
# (Projects grouped under a `<product>` line, ungrouped last)
picore info PICore
# name        PICore
# path        ~/Documents/Git/Config/PICore
# repo        BaptisteLeDev/PICore
# tags        v0.3.0, v0.2.0
# stars       3   (GitHub fields via gh; `github` is null with a reason if gh fails)
picore status
# git: Ok git version 2.56.0
# ssh-agent: Ok agent has keys
# PICore ~/Documents/Git/Config/PICore: dirty 0 ahead 0 behind 0
# PICore ~/Documents/Git/Config/PICore.worktrees/76-health: dirty 2 no upstream
picore worktrees PICore
# PICore  ~/Documents/Git/Config/PICore  Kept(Main)
# PICore  ~/Documents/Git/Config/PICore.worktrees/10-name-resolution  Kept(NotMerged)
picore prune
# dry run: nothing removed (use --yes)
# ...one line per Prunable Worktree, omitted
```

Commands that take a Project name also accept `name@<issue>` (the Worktree on branch
`<issue>-...`) and a path (`/`, `~`, `.`) inside a Project or Worktree. `picore open api@80` opens that Worktree.

Every command refreshes the Index first and re-runs discovery, so a repository cloned under a
Scan Root shows up without `picore index`. `picore index` is still what drops Projects whose
Scan Root was removed.

`picore gui` launches the `picore-gui` binary from the GUI bundle, detached, and returns at once.

`picore prune --yes` removes only Prunable Worktrees: clean, and whose branch content is already in
`origin/<default>` or `origin/dev` (merged or squash-merged; fetch first). Ignored files are removed
with it; only `.env*` and a nested git repo block. `--ignored` (on `worktrees` and `prune`) lists
them, dirs collapsed; the GUI shows them per Worktree. A Fresh Worktree (no commit since it was added) is kept. A kept Worktree (unmerged,
local changes) is removed only when you name it by path and pass `--force`. Main and locked
Worktrees are never removed. An empty `<Project>.worktrees/` dir left behind is removed too.

Scanning runs git inside your repositories. PICore neutralizes fsmonitor, a repo-local `core.sshCommand` and the
`ext` protocol, but a `filter.*.clean` driver declared through `.gitattributes` and your git config
can still run during `status`. Only scan repositories you trust.

## Exit codes

Stable from `v0.1.0`: a change to a code below is a breaking change.

| Code | Meaning | Example |
|---|---|---|
| `0` | Success | `picore list` |
| `1` | Error: git failure, no scan root, refused action, editor failed, or any failed row in `status`, `worktrees`, `prune` (the full report is still printed) | `picore status` with a deleted Worktree dir |
| `2` | Usage error | `picore --bogus` |
| `3` | Ambiguous name, candidates listed | `picore open api` with two `api` Projects |
| `4` | Not found | `picore open zzz-none` |

`--json` prints the same error as `{"schema":1,"error":{"code","message","candidates"}}` on stdout.
`code` is one of `git`, `gh`, `config`, `not_found`, `ambiguous`, `io`, `no_roots`, `refused`.

## JSON output

Success is `{"schema":1,"data":...}`. `null` always means unknown, never zero or false.

- `list`: `[{"id","name","product","branch","repo","techs","worktrees"}]`. `id` is the Project path
  (work tree, else git dir) and is accepted back by every command and MCP tool. `name` is
  `<parent>/<name>` when two Projects share a name. `worktrees` counts all Worktrees, main included.
  MCP `list_projects` and the GUI use this same shape.
- `status`: `{"machine":[Check],"projects":[{"name","path","worktrees":[Row],"remote":Check|null}]}`.
  A Row is `{"path","branch","dirty","ahead","behind","upstream","error"}`: `ahead`/`behind` are
  `null` without an upstream; when git fails or the directory is gone, `error` says why and the
  counts are `null`.
- `worktrees`: `[{"project","path","branch","verdict","reason","merge","stale"}]`, plus
  `"ignored":[...]` with `--ignored` when not empty.
  `merge` (null on main or missing): `merged` (in `origin/<default>` or `origin/dev`),
  `merged_local` (only in local `<default>`/`dev`, not pushed), `unmerged`, `conflicts` (would
  conflict with dev). Computed even when another reason keeps the Worktree. `prune` wraps the same
  rows, plus `"removed"` and `"error"`, in `{"dry_run","pruned":[...],"containers":[...]}` (empty
  `<Project>.worktrees` dirs).

| `verdict` | `reason` |
|---|---|
| `prunable` | `missing`, `merged` |
| `kept` | `main`, `detached`, `locked`, `changes`, `env_file`, `nested_repo`, `not_merged`, `fresh`, `no_default_branch` |
| `unknown` | the git error; never removed, exit code `1` |

## MCP

`picore mcp` is a read-only MCP server over stdio. Register it in Claude Code:

```sh
claude mcp add picore -- picore mcp
```

Or in any MCP client config:

```json
{ "mcpServers": { "picore": { "command": "picore", "args": ["mcp"] } } }
```

Upgrading from `picore-mcp`: the binary is gone. Replace the command with `picore` and the args with `["mcp"]`.

Tools: `list_projects`, `find_project`, `get_project_context`, `get_project_section`,
`list_worktrees`, `get_health`, `worktree_name` (`project`, `issue`), `get_repo_info` (`query`).
`find_project`, `get_repo_info` and `worktree_name.project` take a query: a name, `parent/name`,
`name@<issue>` (the Worktree on branch `<issue>-...`) or a path inside a Project or Worktree.
Project context is read from `README.md`, `CLAUDE.md` and `AGENTS.md` only.
`get_project_context`, `get_project_section`, `list_worktrees` and `get_health` take the `id` returned
by `list_projects` or `find_project`. Tool results use the JSON shapes above. A failed call returns
`{"code","message","candidates"}` with the CLI codes. The config is re-read on every call: a broken
`config.toml` hides products but never stops the server.

## Documentation

- [Architecture](ARCHITECTURE.md)
- [Glossary](GLOSSARY.md)
- [Decisions](docs/decisions/)

## License

[MIT](LICENSE) © 2026 Baptiste Dechamp
