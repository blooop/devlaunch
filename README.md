# devlaunch

One command opens a devcontainer for any repo and branch, and drops you into a shell inside it.

```bash
dl blooop/devlaunch@fix/123
```

No clone step, no `devcontainer.json` to write, no build command. `dl` clones the repo if it has
to, builds or starts the devcontainer, and leaves you at a prompt in the checkout. Every
`repo@branch` gets a container of its own, so switching branches is switching containers.

It drives [devpod](https://devpod.sh), which does the container work. devlaunch is the front end:
one argument instead of a clone, a config file and a build command.

[![Ci](https://github.com/blooop/devlaunch/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/blooop/devlaunch/actions/workflows/ci.yml?query=branch%3Amain)
[![Codecov](https://codecov.io/gh/blooop/devlaunch/branch/main/graph/badge.svg?token=Y212GW1PG6)](https://codecov.io/gh/blooop/devlaunch)
[![GitHub issues](https://img.shields.io/github/issues/blooop/devlaunch.svg)](https://GitHub.com/blooop/devlaunch/issues/)
[![GitHub pull-requests merged](https://badgen.net/github/merged-prs/blooop/devlaunch)](https://github.com/blooop/devlaunch/pulls?q=is%3Amerged)
[![GitHub release](https://img.shields.io/github/release/blooop/devlaunch.svg)](https://GitHub.com/blooop/devlaunch/releases/)
[![PyPI](https://img.shields.io/pypi/v/devlaunch)](https://pypi.org/project/devlaunch/)
[![Conda](https://img.shields.io/badge/conda-v0.66.0-brightgreen?logo=anaconda)](https://prefix.dev/channels/blooop/packages/devlaunch)
[![License](https://img.shields.io/github/license/blooop/devlaunch)](https://opensource.org/license/mit/)
[![Platform](https://img.shields.io/badge/platform-linux--64-blue)](https://github.com/blooop/devlaunch/releases)
[![Pixi Badge](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/prefix-dev/pixi/main/assets/badge/v0.json)](https://pixi.sh)

## Contents

[Quickstart](#quickstart) · [Install](#install) · [Usage](#usage) · [Commands](#commands) ·
[dla](#dla-an-agent-instead-of-a-shell) · [herdr](#herdr) · [What every workspace gets](#what-every-workspace-gets) ·
[Cleaning up](#cleaning-up) · [Environment variables](#environment-variables) ·
[Docs](#docs) · [Development](#development)

## Quickstart

Needs [Docker](https://docs.docker.com/engine/install/) on the machine, usable without `sudo`.

```bash
pixi global install --channel conda-forge --channel https://prefix.dev/blooop devlaunch
dl --install && source ~/.bashrc
```

### 1. Name a repo, land in a shell inside it

![Launching a workspace](docs/demo/1-launch.gif)

```bash
dl blooop/devlaunch
```

The first run of a repo builds an image and takes minutes. Every run after that attaches to the
container that is already there, in about a second. The line that created the workspace is the
line that gets you back to it tomorrow.

Exit the shell and the container keeps running. Nothing is lost between visits.

### 2. A branch is a container, not a checkout

![Two branches, two containers](docs/demo/2-branches.gif)

```bash
dl blooop/devlaunch@feature/json-flag
```

That is a second container for the same repo, on that branch, running beside the first. The
branch does not have to exist yet; `dl` creates it from the default branch if it cannot find it.

Two branches never share a working tree, an installed dependency set or a running service. A
half-finished experiment on one cannot break a review on another, and you never stash to switch.

Run `dl` with no arguments to pick from everything you have:

```bash
dl
```

The selector is built in. No `fzf` to install, no plugin. Type to filter, Enter to attach.

### 3. An agent instead of a shell

![Starting a coding agent](docs/demo/3-agent.gif)

```bash
dla blooop/devlaunch@fix/flaky-test
```

`dla` is `dl` with a coding agent started for you, in the same container `dl` would have given
you. Name the repo and it asks for the prompt while the container boots, so the two minutes are
the same minute. Or put the prompt on the line and skip the question:

```bash
dla blooop/devlaunch@feature/json-flag add a --json flag
```

### 4. Clear them out

![Deleting workspaces from the selector](docs/demo/4-cleanup.gif)

```bash
dl rm
```

Workspaces pile up. A verb with no workspace opens the same selector, TAB marks several rows, and
`dl rm` clears them in one pass.

## Install

### Docker, first

`dl` drives [devpod](https://devpod.sh), and devpod builds and runs the containers on a Docker
daemon on your machine. Nothing devlaunch installs provides one, so a host without Docker gets as
far as `devpod up` and no further. Install it from
[Docker's own guide](https://docs.docker.com/engine/install/), and follow their
[post-install steps](https://docs.docker.com/engine/install/linux-postinstall/) so that `dl` can
reach the daemon without `sudo`. `docker run hello-world` is the check.

devpod itself starts with no provider registered, which is a second thing a fresh machine is
missing. `dl` handles that one: the first launch on a devpod that has no provider at all registers
`docker`, and says on the terminal that it did. A devpod you have already configured is left
alone, whichever provider you configured it with.

An ssh-agent is optional. With one running and `SSH_AUTH_SOCK` exported, workspaces can push over
SSH with your key; without one they cannot, and `dl` says so once when it brings a workspace up.
GitHub still works from inside either way, over HTTPS with the `gh` token `dl` forwards.

### pixi (recommended)

```bash
pixi global install --channel conda-forge --channel https://prefix.dev/blooop devlaunch
```

That is the minimal install, and it is deliberately minimal: `dl`, `dla`, and the `devpod` they
drive. Everything else `dl` touches it resolves from your PATH, so it finds the `git`, `ssh` and
`gh` you already use rather than a second copy of its own.

`dl` and `dla` go on your PATH; `devpod` stays inside the environment, where `dl` can reach it and
you cannot. Run `pixi global expose add --environment devlaunch devpod` if you want to type
`devpod` yourself.

### The full install: add `gh`

```bash
pixi global add --environment devlaunch gh --expose gh
gh auth login
```

`gh` is optional and buys exactly two things. It is how `dl` reads the token it forwards into every
workspace as `GH_TOKEN`, so without it every workspace opens with no GitHub login and `dl` says so.
And `dl <user/repo>@<pr-link>` asks `gh` which branch a pull request is on, so without it that one
form refuses and tells you to name the branch. Nothing else needs it.

Installed into devlaunch's own environment like this, `dl` finds it without it shadowing any `gh`
you already have; `--expose gh` is only so that you can run `gh auth login` yourself. A `gh` already
on your PATH does just as well, and the two share `~/.config/gh`, so logging in once covers both.

Workspaces get their own `gh` regardless: `dl` installs one inside every container it opens. This
is only about the host, and only because the token has to be read here to be forwarded.

### pip

```bash
pip install devlaunch
```

The wheel is linux-64 and needs glibc 2.28 or newer (Ubuntu 20.04, RHEL 8). `dl` and `dla` are
compiled binaries, so once installed they need no Python at all. Install
[devpod](https://devpod.sh/docs/getting-started/install) yourself; pip does not.

The conda package has no glibc floor, so prefer it on an older distribution.

### Shell completions

```bash
dl --install
source ~/.bashrc
```

Completion covers workspace names, GitHub owners and repos you have used, paths, and the flags and
verbs below. It answers from a cache in about 3ms, against roughly 700ms without one. The cache
rebuilds in the background at most once an hour, and after any command that changes your
workspaces. `dl --refresh` rebuilds it now.

## Usage

```bash
dl                               # pick a workspace interactively
dl <user/repo>                   # open it, on its default branch
dl <user/repo>@<branch>          # open it, on that branch
dl <user/repo>@<pr-link>         # open the branch a GitHub pull request is on
dl <branch-link>                 # github.com/<user>/<repo>/tree/<branch>, the same as <user/repo>@<branch>
dl ./my-project                  # open a local folder
dl <user/repo> <verb>            # apply a verb (stop, code, rm, ...)
dl <verb> <user/repo>            # the same, verb first
dl <verb>                        # the verb, on a workspace you pick
dl <user/repo> -- <command>      # run one command inside the workspace
```

`owner/repo` expands to `github.com/owner/repo`. A name that is not `owner/repo`, a URL or a path
is looked up among the workspaces you have. Owner and repo match case-insensitively, the way
GitHub treats them. Branch names are case-sensitive, because git refs are.

**A pull request link goes where a branch name goes.** `dl blooop/devlaunch@https://github.com/blooop/devlaunch/pull/579`
opens the branch that request is on. The link on its own works too, and so does the short
`owner/repo@#579`. `dl` asks `gh` which branch it is, says which one it found, and from there the
workspace is the ordinary one for that branch: launch it by its link today and by its branch name
tomorrow and you get the same workspace back. A request from a fork opens the fork, because that is
where the branch is. This is the one thing `dl` needs the GitHub CLI for, so a host without `gh`
gets a refusal that says to name the branch instead.

`dl <ws> -- <command>` gets a terminal whenever `dl` has one, so `htop`, `git rebase -i`, a REPL
or a coding agent all work. Redirect the output and the terminal goes away, so
`dl <ws> -- ls > files.txt` stays free of escape sequences.

### The selector

It is a table of `owner | repo | branch`:

```
Select workspaces (type to filter, TAB to mark several):
OWNER           | REPO       | BRANCH
blooop          | devlaunch  | main
blooop          | devlaunch  | picker-columns
kinisi-robotics | kinisi_ros | ags-devcontainer-tooling-support
-               | myproject
```

The search bar is the top line and the matches read downward from it, so the first match is the
row nearest what you are typing. Every cell is padded to its column, so a column starts in the
same place on every row, and the headings sit above them in the picker's header rather than among
the rows. A workspace `dl` did not clone has no owner or repo to read, so it keeps devpod's name
for it in the repo column and takes a dash where the owner would go. The branch is the one
checked out in the clone right now, spelled in full. Pick the row rather than copying it; the row
carries the real id underneath. Where two rows would read alike, both gain a fourth column
holding their whole id, so that picking one cannot delete the other.

For the verbs that finish on their own (`up`, `stop`, `kill`, `rm`, `rme`, `code`, `dotfiles`) TAB marks any
number of rows and Enter applies the verb to each, and the line above the matches says so. The
forms that end in a session (`dl`, `-- <command>`, `restart`, `recreate`, `reset`) take exactly
one.

A reserved verb wins over a workspace of the same name: `dl stop` opens the selector to stop
something rather than looking for a workspace called `stop`.

The selector needs a terminal. Redirect `dl`'s input away from one and it declines to open a
selector rather than hanging or picking for you, so a script never blocks on a prompt nobody is
there to answer. [docs/cli.md](docs/cli.md) has the rest.

## Commands

### Workspace commands

| Command | What it does |
|---|---|
| `dl <ws>` | Open a shell in it |
| `dl <ws> up` | Start it without attaching, to prewarm a container |
| `dl <ws> stop` | Stop it. Frees memory, keeps disk |
| `dl <ws> kill` | Kill whatever is holding a workspace that will not answer, then delete it |
| `dl <ws> rm` | Delete it. Refuses if the clone holds work that is nowhere else |
| `dl <ws> rme` | The same delete, and then the shell: it closes the terminal it was typed in |
| `dl rmt` | In a [herdr](https://herdr.dev) tab: delete the workspace the tab is named after, then close the tab as `rme` does. No selector |
| `dl <ws> code` | Open it in VS Code |
| `dl <ws> restart` | Stop and start, no rebuild |
| `dl <ws> recreate` | Recreate the container |
| `dl <ws> reset` | Recreate the container and its volumes from scratch (not the checkout) |
| `dl <ws> dotfiles` | Refresh dotfiles (`chezmoi update`) |
| `dl <ws> -- <cmd>` | Run one command inside it |
| `dl <ws> --rm` | Open it, and delete it when the session ends |

Every verb also takes the workspace second (`dl stop <ws>`), and with no workspace at all it
opens the selector.

`rm` and `--rm` are docker's two commands rather than two spellings of one. `dl <ws> rm` deletes
now; `dl <ws> --rm` deletes once the session ends, the way `docker run --rm` does. Both stop at
work that exists nowhere else: a clone with uncommitted or unpushed changes is kept and named,
and `dl <ws> rm --force` is how you override that.

`rmt` is for the herdr tab a session ran in. A launch names the tab after its workspace
(`devlaunch@main`), and the name stays after the session closes. Type `dl rmt` in that tab and
it deletes that workspace and then closes the tab, as `rme` does, with the same guard and the
same `--force`. It prints the workspace id before it deletes anything, and it refuses a tab
name that no workspace or two workspaces carry. See [docs/cli.md](docs/cli.md#rmt-the-workspace-this-herdr-tab-is-named-after).

`rme` is neither of those. It deletes the workspace now, as `rm` does, and then hangs up the
shell that asked, so the terminal tab you opened for that one workspace closes on its own
instead of waiting out the delete and then wanting an `exit`. A delete that refused leaves the
shell standing with the reason on screen. Which process it actually hangs up, what `--force`
changes about that, and why `nohup` is refused are in [docs/cli.md](docs/cli.md).

`kill` is the one to reach for when a workspace stops responding and `stop` hangs with it. It
sweeps the host instead of asking devpod: it kills the host processes still holding the
workspace whose own parent has died, clears devpod's stale busy marker once nothing is left
building, kills any container the workspace still has running, and prints every one of them. It
never touches the lock file itself, and nothing it does waits on devpod without a deadline,
which is the point of having it.

Then it deletes the workspace. Clearing the lock is what lets `devpod delete` through, so the
two halves were never independently useful. That delete does not stop for work that exists
nowhere else: it names it and destroys it, which is why there is no `dl <ws> kill --force` to
type. It only stands down for a holder it could not clear, a live build or a process that
outlived SIGKILL, and it says which.

`rm` is the happy path and keeps its guard and its `--force`: use it whenever the workspace
might still be wanted, and `kill` when it is stuck and finished with. An `rm` that devpod cannot
get the workspace's lock for now says so while it waits, then clears every holder that nothing
is waiting on and carries on. So does a launch: `dl <ws>`, `up`, `restart`, `recreate`, `reset`,
`code` and `dotfiles` all sweep the lock while their `devpod up` sits behind it. Only a holder
somebody is still waiting on is left, and the line says what is left to do. See
[docs/cli.md](docs/cli.md) for the details.

[docs/cli.md](docs/cli.md) has the rest: what the delete asks of devpod, what stands it down,
and why `kill` is the one command in dl with a deadline on it.

`--stop` and the `prune` verb are retired. Both are still recognised and print what to use
instead. [docs/cli.md](docs/cli.md) has the full `--rm` contract, including which exits fire it.

### Global commands

| Command | What it does |
|---|---|
| `dl --ls` | List every workspace |
| `dl --ls --json` | The same, machine-readable, with what each workspace would lose if deleted |
| `dl --ls --size` | Add what deleting each one would free. Opt-in: it walks every file |
| `dl --prune` | Remove the clone directories no workspace opens any more, the agent git worktrees inside the clones it keeps, and the volumes and launch locks of workspaces devpod has forgotten |
| `dl --reconcile` | Re-point workspaces whose recorded source folder went missing. Deletes nothing |
| `dl --purge` | Remove devlaunch's own workspaces and caches |
| `dl --refresh-stale` | Recreate each workspace that runs an older image than its reference, when its agents are idle and nothing builds in it. Starts the agents again and skips the rest, saying why. See [docs/cli.md](docs/cli.md) |
| `dl --install` | Install shell completions, and the `dl-herdr-shell` name a herdr pane opens through |
| `dl --herdr-setup` | Set up Herdr for devlaunch on this machine: the pane shell, a merged Herdr config, the agent-queue plugin, the status segment, Claude Code's tab-title hook and herdr skill, and kitty's F-key fix. Safe to re-run |
| `dl --herdr-setup --dry-run` | Print every change setup would make, and write nothing. `--no-claude` and `--no-kitty` leave those two alone |
| `dl --herdr-env set KEY=VALUE` | Save a variable for new host shells in this Herdr workspace |
| `dl --herdr-env profile NAME` | Choose an existing Claude login for new panes |
| `dl --herdr-env show` | Show saved overrides; `unset KEY` removes an inherited variable and `clear` resets overrides |
| `--herdr-workspace ID` | Target a workspace when using `--herdr-env` |
| `dl --refresh` | Rebuild the completion cache now |
| `dl --claude-profiles` | List the Claude logins `--claude-profile` can name, and the account each is signed in as |
| `dl --claude-profiles --json` | The same, machine-readable, for a caller (such as corral) asking this host what it actually has rather than trusting its own copy of the list |
| `dl --version` | Print the version |
| `dl --herdr-shell` | The shell a new [herdr](https://herdr.dev) pane opens: inside the workspace its tab holds, or on this host |
| `dl --help`, `-h` | Print help |

`--herdr-shell` is not a command to type. It is what herdr's `[terminal] default_shell` points at,
so that splitting a pane in a `dla` tab opens a terminal in that workspace's container instead of
on this host. `dl --herdr-setup` writes the script and points Herdr's config at it, along with the
rest of the Herdr kit. `dl --install` writes the script and prints the config line for a manual
setup. [docs/workspace-tools.md](docs/workspace-tools.md) has the rest, including what setup
changes and what it never touches.

`--prune`, `--reconcile` and `--purge` print their plan and ask first. `-y` skips the question,
and for `--prune` and `rm`, `--force` goes ahead despite work that is nowhere else.
`--force-worktrees` is the separate answer for the agent git worktrees `--prune` finds inside a
clone, and [docs/cleanup.md](docs/cleanup.md) says what it carries one past and why it is not
`--force`.

```bash
$ dl --version
dl 0.66.0
```

`--devcontainer <variant|path>` picks a non-default `devcontainer.json`. A bare name means
`.devcontainer/<name>/devcontainer.json`. It is stored with the workspace, so pass it once.
Projects with several variants, compose sidecars, or a host-side `initializeCommand` are covered
in [docs/devcontainer-projects.md](docs/devcontainer-projects.md).

`--claude-profile <name>` binds a Claude configuration directory into the container. For a named
profile that replaces forwarding your host's login, for workspaces where you want a different
account than the one `claude` on your host is signed in to:

```bash
dl blooop/devlaunch --claude-profile work
```

Profiles live in `~/.claude-profiles/<name>/`, or wherever `CLAUDE_PROFILES_DIR` points, each
holding the `.credentials.json` that a `claude` login writes. Each is a `CLAUDE_CONFIG_DIR` of its
own, which is what makes the logins independent. `dl` reads that layout rather than inventing one,
so profiles you already have work with no re-login, and it never writes there: creating and
deleting them stays with whatever made the directory. By hand it is
`CLAUDE_CONFIG_DIR=~/.claude-profiles/work claude`, then log in. `dl --claude-profiles --json`
answers the same question machine-readably, so a tool that names a profile can check this host
actually has it before asking for it. Each authed row also carries `usageSnapshot`: the exact
bytes of a `usage-snapshot.json` sitting beside the credential, or `null` when there is none, so a
gateway can read a profile's usage over the same round trip instead of a second one. The key is
always present, even when its value is `null`, because a missing key and a `null` value mean
different things: missing says this `dl` predates the field, `null` says it looked and found
nothing.

The whole directory is bound in, not just the credential: any `CLAUDE.md`, agents, skills or
hooks living beside it reach the container too, and a token refresh in there lands back in
the profile on disk. A bind lands only when the container is created, so switching profiles on a
workspace that already exists needs a `recreate`; a plain `restart` keeps whichever profile the
container was created with. A later launch without `--claude-profile` keeps the bind too, and
says which profile is still bound.

`--claude-profile default` means the login you would get anyway, so a recalled line has a way to
say "not the profile I used last time". It binds nothing: your host's own Claude configuration
directory (`$CLAUDE_CONFIG_DIR`, or `~/.claude`) never goes into a container, and the login is
forwarded as before. `dl` can pick `default` without you typing it (a Herdr workspace, an
inherited pane, the picker's first row), so binding it would hand the host's live configuration
to containers nobody asked to trust.

**What a bound profile hands the container.** The bind is read-write. The container can read the
profile's refresh token, which does not expire the way a forwarded access token does. It can also
write the profile's `settings.json`, hooks and `CLAUDE.md`, and the host runs those the next time
you use that profile there. Bind a profile only into a container you trust with that account.

Unlike `--devcontainer` the flag is **not** stored with the workspace. But a bind is part of the
container: once a launch creates the container with a profile bound, every later launch of that
workspace keeps the bind, with or without the flag, and says nothing about it. Only a `recreate`
takes it out. A named profile that holds
no credential stops the launch and says so rather than falling back to your default login, which is
the whole point of naming one. [docs/workspace-tools.md](docs/workspace-tools.md) has the
precedence order and what a profile does not change.

`--from <branch>` cuts a new branch from that branch instead of from the repository's default branch:

```bash
dl blooop/devlaunch@fix/123 --from develop
```

The base must be a branch on the remote: `dl` fetches it fresh first, and refuses, cutting nothing, when that
fetch fails or the remote has no such branch. A tag or a commit hash is refused the same way.
It only means something when the branch does not exist yet. Given a branch that is already there,
`dl` refuses rather than ignoring the flag, since silently opening the existing branch would look
like the base had been honoured. Like `--claude-profile`, and unlike `--devcontainer`, it is per
launch and is **not** stored with the workspace: a base names a one-time event, not something
every later launch should redo.

`dl --help` is the complete reference and is kept in step with the binary by a test.

## dla: an agent instead of a shell

```bash
dla <user/repo>[@branch|@<pr-link>] [prompt...]
dla resume [<workspace>]
```

`dla` is a shortcut, not a second launcher. It rewrites its command line into a `dl` one, so

```bash
dla blooop/devlaunch@fix/42 fix the flaky test
```

is exactly

```bash
dl blooop/devlaunch@fix/42 -- IS_SANDBOX=1 claude --dangerously-skip-permissions --remote-control=devlaunch-fix-42-eshv --session-id <new uuid> 'fix the flaky test'
```

Same clone, same workspace, same container. Everything after the workspace is the prompt, flags
included, so it never needs quoting. The Remote Control session is named after the workspace id
(`devlaunch-fix-42-eshv`, what `dl --ls` prints), because another agent's `SendMessage` refuses
an address with a `/` in it.

A pull request link works here too, in the same three spellings, and `dla` resolves it before it
does anything else. So the prompt banner, the terminal tab, the background boot and the agent's
Remote Control session name all follow the branch rather than the link, and the request is looked up
once for the whole run:

```bash
dla https://github.com/blooop/devlaunch/pull/579 address the review comments
```

With no workspace on the line, `dla` on a terminal lets you pick one of your workspaces, as `dl`
does. With no prompt on the line, `dla` starts the container booting and asks for the prompt while it
does. Type it free of shell quoting, with no escaping and no history expansion eating a `!`. A
paste keeps its line breaks and can be any length, Alt-Enter or Ctrl-J adds a line, and an empty
Enter starts the agent's plain session. A bare `dla`, which picks its workspace, also asks before
the prompt for the agent (one row per Claude login, then `codex` and `gemini`), the model and the
effort, each in a picker that lists your recent choices first, so one Enter repeats the last
launch. A flag on the line skips its picker, and Esc stops the boot. `dla <workspace>` asks for
none of them and goes straight to the prompt. See [docs/cli.md](docs/cli.md#the-pickers-ahead-of-the-prompt). Piping
stdin or setting `DEVLAUNCH_NO_TTY=1` skips the question and launches one-shot, so scripts behave
as they always have.

| Option | What it does |
|---|---|
| `--claude`, `--codex`, `--gemini` | Pick the agent. Default `claude` |
| `--rm` | Delete the workspace when the agent is done. Appendable to a recalled line |
| `--model <model>` | The model the agent runs, in that agent's own spelling. Passed on as typed and not checked. See [docs/cli.md](docs/cli.md#model-and-effort-in-each-agents-spelling) |
| `--effort <level>` | How hard the agent thinks: claude's `--effort`, codex's `model_reasoning_effort`. gemini has none, so beside `--gemini` it stops |
| `--no-remote-control`, `--no-remote` | Start a plain local session. Remote Control is on by default for `claude`: the session is named after the workspace and can be read and steered from claude.ai/code or the Claude app. It needs a claude.ai login in the container |
| `--remote-control`, `--remote` | Ask for Remote Control by name. `claude` has it already; beside `--codex` or `--gemini` this says they have not got it and stops |
| `--devcontainer <variant\|path>` | Passed through to `dl` |
| `--claude-profile <name>` | Passed through to `dl`: which host Claude login to forward. Not the claude.ai account the container's `claude` is paired to for Remote Control |

**The trade, stated plainly.** Every agent starts in full auto, because it is already inside a
disposable container holding only this repo and the per-tool prompts would stall an unattended
run. Each CLI spells that its own way, and
[docs/cli.md](docs/cli.md#full-auto-every-agent-every-launch) has the flag per agent. `claude`'s
is `--dangerously-skip-permissions`, with `IS_SANDBOX=1` beside it because it otherwise refuses
that flag under `uid 0` and devcontainers that run as root are ordinary. That variable is scoped
to the agent process and is not exported into your shell.

The agent cannot reach your host, but it can rewrite the checkout it is in. Review a `dla`
workspace before pushing rather than treating it as a sandbox that will stop the agent for you.
Because the agent runs with permissions skipped and Remote Control is on by default, the
session is also drivable from the claude.ai account signed in inside the container.
`DEVLAUNCH_AID_REMOTE_CONTROL=0` turns that off for every launch;
[docs/cli.md](docs/cli.md) has the rest.

This applies to agents `dla` starts, and nothing else. `dl <ws> -- claude` runs exactly what you
typed.

The agent's CLI has to be in the container already. `dla` runs it; it does not install it.

After a restart, `dla resume` is the way back into an agent session in one command. It
opens `dl`'s picker, starts the workspace you pick, and starts the agent with its own
resume picker, Remote Control and full auto included. `dla resume <workspace>` skips the
first picker. [docs/cli.md](docs/cli.md#dla-resume-back-into-a-session-after-a-restart)
has the words per agent. In a [herdr](https://herdr.dev) pane you need neither: `dla` tells
herdr how to reopen the session, and a herdr restart or a reboot brings the pane back into
its own conversation. See
[docs/workspace-tools.md](docs/workspace-tools.md#coming-back-after-herdr-restarts).

## herdr

In a [herdr](https://herdr.dev) pane, `dl` and `dla` name the tab after the workspace, tell
herdr which agent runs, and let a herdr restart bring a `dla` session back. Install the pane
shell once with `dl --herdr-setup`, so a split in a devlaunch tab opens in its container. When
you are finished, `dl rmt` in the tab deletes its workspace (see the `rmt` paragraph under
[Workspace commands](#workspace-commands)).

```bash
dla blooop/devlaunch@fix/42   # the tab becomes devlaunch@fix/42
# ... the agent finishes, you exit it ...
dl rmt                        # deletes that workspace, hangs up the shell
```

[docs/herdr.md](docs/herdr.md) lists every herdr feature, what each one needs, and links to the
detail.

## What every workspace gets

`dl` launches arbitrary repos, so none of this can depend on the image, and no repo has to add
anything to its `devcontainer.json`.

- **Your GitHub login.** `gh` is authenticated inside the container. The token comes from
  `GH_TOKEN`, `GITHUB_TOKEN` or `gh auth token`, whichever answers first, and is passed through a
  private file rather than a command line. Everything in the container can read it, including a
  `postCreateCommand` from a repo you did not write, so `DEVLAUNCH_NO_GH_TOKEN=1` skips it.
- **Your Claude login.** `claude` starts in the container without asking you to log in again. The
  host's access token is forwarded as `CLAUDE_CODE_OAUTH_TOKEN`, only into the sessions `dl` itself
  opens, so a `postCreateCommand` from a repo you did not write never sees it. Nothing is written
  to the container's disk. The token is read from `$CLAUDE_CONFIG_DIR` when your host sets one and
  from `~/.claude` otherwise, which is the order Claude Code itself reads them in. A repo whose own
  devcontainer bind-mounts `~/.claude` is detected and left alone. `DEVLAUNCH_NO_CLAUDE_TOKEN=1` skips it. A workspace that existed before this feature
  needs one `dl <workspace> up` before it picks the login up, and so does a workspace rebuilt by
  a `devpod up` devlaunch did not run; workspaces created since do not.
- **`gh` and `claude` on `PATH`.** If the image has them, nothing happens. If not, `dl` streams
  its own copies in over the ssh channel it already holds, with no download. A failed install
  costs the workspace its tools, never its launch.
- **[zellij](https://zellij.dev) on `PATH` when you ask for it**, so an agent can open a second
  terminal beside itself in the same container, and you can attach to it from anywhere.
  `DEVLAUNCH_ZELLIJ=1` is the ask, once in a shell profile or per launch; it costs 2.2s to 3.5s
  of a cold launch, which is why it waits to be asked.
- **A terminal named after the workspace.** In zellij, tmux, or a plain terminal window
  the pane takes the workspace read for a person: the hashed suffix off and the branch
  spelled the way you typed it, so `devlaunch-feat-abc-123-ktsk` reads
  `devlaunch@feat/ABC_123`. An id has to be a DNS label and a tab does not.
  A workspace you name by its id reads the same, because the triple is looked up rather
  than parsed back out. [The three renderings side by side](docs/workspaces.md#workspace-ids).
- **A shared pixi package cache**, bound in from the host, so dotfiles that provision tools with
  `pixi global sync` download each package once per machine instead of once per container. On one
  measured profile that is 18s to 28s instead of 62s to 113s and 1.2 GB.

How each of those is delivered, and what it costs, is in
[docs/workspace-tools.md](docs/workspace-tools.md).

## Cleaning up

One workspace per branch means workspaces and clones accumulate. Three commands, and they do
different jobs:

| Command | Takes | Leaves |
|---|---|---|
| `dl --prune` | Clone directories no workspace opens, collectable agent git worktrees inside the ones it keeps, and the volumes and launch locks of workspaces devpod no longer lists | Every workspace, container and image |
| `dl --purge` | The workspaces devlaunch created, and its caches | Workspaces it did not create, each named with its source before it asks |
| `dl --reconcile` | Nothing | Repairs records that stopped matching the disk |

Two promises worth knowing. **Nothing deletes work that exists nowhere else:** a clone with
uncommitted or unpushed changes, or one git cannot read to find out, is kept and named, and
`--force` is what overrides that. An agent harness working inside a workspace makes its own git
worktrees under the clone, and nothing used to collect them. `dl --ls --size` says how much of a
clone is worktrees, and `--prune` reaches inside the clones it keeps to reclaim the ones that are
finished. [docs/cleanup.md](docs/cleanup.md) has the rules, the measurements, and what each
refusal is asserting. And **`dl` does not decide which workspaces are finished**,
because that is a fact about a ticket or somebody's intent. It reports what exists and what each
one holds, via `dl --ls --json`, and leaves the choosing to you or to a tool that knows.

Deleting a workspace takes its clone and the named Docker volumes its devcontainer created.
Images are yours: `docker system df` is what shows those.

[docs/cleanup.md](docs/cleanup.md) has all three in full, plus the disk accounting behind
`dl --ls --size` and the JSON a cleanup tool reads.

## Environment variables

| Variable | Effect |
|---|---|
| `DEVLAUNCH_NO_GH_TOKEN=1` | Do not forward the host's GitHub login into workspaces |
| `DEVLAUNCH_NO_CLAUDE_TOKEN=1` | Do not forward the host's Claude login into workspaces |
| `DEVLAUNCH_NO_TOOLS=1` | Do not install `gh` or `claude`. The setup pass still names the container |
| `DEVLAUNCH_ZELLIJ=1` | Install zellij, and create the session a command can open panes into. Off by default |
| `DEVLAUNCH_NO_TITLE=1` | Do not name the terminal after the workspace |
| `DEVLAUNCH_DOTFILES_ON_ATTACH=1` | Refresh dotfiles before every interactive attach. Off by default |
| `DEVLAUNCH_NO_TTY=1` | Never give a workspace command a terminal |
| `DEVLAUNCH_AID_AGENT=<agent>` | Change `dla`'s default agent |
| `DEVLAUNCH_AID_REMOTE_CONTROL=0` | Start `dla` sessions without Claude Code's Remote Control, which is otherwise on |
| `DEVLAUNCH_HERDR=1` | Let an agent started *inside* a workspace report to the [herdr](https://herdr.dev) pane you launched from. Off by default: it lends herdr into the container and opens a second ssh connection. See [docs/workspace-tools.md](docs/workspace-tools.md) |
| `NVIM_SPLIT=1` | In Herdr, open `$VISUAL`, then `$EDITOR`, or `nvim` in a vertical split beside an agent launched with `dla` or `dl`. Off by default. The agent pane keeps focus. Requires the pane shell installed by `dl --herdr-setup`. See [docs/workspace-tools.md](docs/workspace-tools.md) |
| `HERDR_AGENT=<agent>` | Written, not read: a `dla` launch that starts an agent, or a `dl <ws> -- <agent>` whose command is one, names it here so a session manager can see it. See [docs/workspace-tools.md](docs/workspace-tools.md) |
| `DEVLAUNCH_TIMING=1\|json` | Write a timing summary to stderr. See [docs/performance.md](docs/performance.md) |
| `DEVLAUNCH_EVENTS=0` | Do not append to the event log, `$XDG_STATE_HOME/devlaunch/events.jsonl` (`~/.local/state` without it). On by default: one JSON line per launch, stop, kill, remove and prune. See [docs/performance.md](docs/performance.md#the-event-log) |
| `DEVPOD_SSH_CONFIG=<path>` | devpod's own, honoured rather than set: it is where `devpod up` publishes host aliases, so it is where `dl` looks for them. See [docs/cli.md](docs/cli.md) |
| `CLAUDE_CONFIG_DIR=<path>` | Claude Code's own, honoured rather than set: it is where the host keeps its Claude configuration, so it is where `dl` reads the login to forward. It replaces `~/.claude` rather than being tried before it, exactly as Claude Code treats it. See [docs/workspace-tools.md](docs/workspace-tools.md) |
| `DEVLAUNCH_CLAUDE_PROFILES_DIR=<path>` | Where `--claude-profile` looks, and it wins over the row below. For scoping a scratch run away from real credentials |
| `CLAUDE_PROFILES_DIR=<path>` | Honoured rather than set: the profile directory `claude-as` manages. Defaults to `~/.claude-profiles`. Nothing `dl` deletes reaches it |

Every switch here reads the same values: anything but empty, `0`, `false` or `no` counts as
set. On a "no" variable that means turn it off; on an opt-in one it means turn it on. Nine
rows are not switches and do not follow it: `DEVLAUNCH_EVENTS` is on unless it is `0`,
`false`, `no` or `off`, so an empty value keeps the log on, `DEVLAUNCH_AID_AGENT`, `DEVPOD_SSH_CONFIG`,
`CLAUDE_CONFIG_DIR`, `DEVLAUNCH_CLAUDE_PROFILES_DIR` and `CLAUDE_PROFILES_DIR` take a value, `DEVLAUNCH_TIMING` counts only empty and `0` as off, so `false` and `no`
turn it on, `DEVLAUNCH_AID_REMOTE_CONTROL` takes `1`/`true`/`on`/`yes` or
`0`/`false`/`off`/`no` and refuses anything else rather than guessing, and `HERDR_AGENT` is
the one written rather than read, so a value of your own survives only a line that starts
no agent: a `dla` launch names the agent it picked, and `dl` names one whose command is an
agent by name.

Changes to what a container gets land on `devpod up`, so a workspace that is already running
keeps what it was given. `dl <ws> restart` is what re-decides it, and `dl <ws> recreate` is what
re-decides a mount.

## Docs

| Page | What is in it |
|---|---|
| [docs/cli.md](docs/cli.md) | The selector, which commands get a terminal, the `--rm` contract, `dla`'s Remote Control default, retired spellings, devpod exit codes |
| [docs/workspaces.md](docs/workspaces.md) | How workspace ids are derived, and how fresh a launch is |
| [docs/herdr.md](docs/herdr.md) | What `dl` and `dla` do in a herdr pane: the tab name, the pane shell, restores, `dl rmt` |
| [docs/workspace-tools.md](docs/workspace-tools.md) | GitHub auth, `gh` and `claude`, zellij, terminal titles, the pixi cache |
| [docs/cleanup.md](docs/cleanup.md) | `--prune`, `--purge`, `--reconcile`, and what a workspace costs on disk |
| [docs/performance.md](docs/performance.md) | Where a launch's seconds go, and the trend on `main` |
| [docs/devcontainer-projects.md](docs/devcontainer-projects.md) | Projects with demanding devcontainers |
| [docs/dl-ready-repos.md](docs/dl-ready-repos.md) | Converting a repository so `dl` opens it fast and clean: the target devcontainer shape, tips, known blockers |
| [docs/agents-using-dl.md](docs/agents-using-dl.md) | Running `dl` from a script or an agent: the subprocess contract, `--ls --json`, and what one branch per agent buys |
| [docs/development.md](docs/development.md) | Building, testing, CI guards, the prebuilt image |

## Development

`dl` and `dla` are Rust. `rust/` is what ships: one cargo workspace, and where the tests of
`dl`'s own behaviour live.

```bash
cd rust
cargo build --release     # target/release/{dl,dla}
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Inside this repository's devcontainer the toolchain is already there, so `pixi run cargo test
--workspace` works the moment a container comes up. The Python that remains is an acceptance
harness that judges the shipped binaries from outside:

```bash
pixi run test              # unit and integration
pixi run test-e2e          # real devpod, real containers
pixi run ci                # lint, types, and the harness under coverage
```

[docs/development.md](docs/development.md) covers the CI guards, the public-API snapshots,
coverage, the prebuilt dev container image, and what a branch workspace costs on disk.
[AGENTS.md](AGENTS.md) is the working-tree build (`dl-next`) and how it differs from the released
`dl` on your PATH.

## License

MIT. See [LICENSE](LICENSE).
