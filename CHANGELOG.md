# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **`--from <branch>` cuts a new branch from a base you name**, instead of from
  the repository's default branch: `dl owner/repo@fix/123 --from develop`. The
  base is fetched fresh first. When that fetch fails, or the remote has no such
  branch, `dl` refuses and cuts nothing: unlike a launch with no flag, it does not
  fall back to the cached copy, because a branch cut from a stale base cannot be
  told apart later. Given a branch that already exists (on the remote, in the
  cache, or as a workspace), `dl` refuses rather than ignore the flag, and
  `--from` with no workspace spec is refused before the picker opens. The base is not stored with the workspace. Taken over from
  #649 by JSmithRobotics.

- **A `devpod up` that has gone quiet says so, every 30 seconds, with the number
  going up.** A cold launch spends minutes on a single `postCreateCommand` step
  and said nothing while it did. Measured on one host: two consecutive lines
  **5m01s apart**, with nothing in between to say the launch was alive, which
  step it was on, or how long that step had been running (#576).

  ```
  11:42:52  Pixi task (ui-install-locked): npm --prefix frontend ci
  Still working: devpod has printed nothing for 30s.
  Still working: devpod has printed nothing for 1m00s.
  ...
  11:47:53  added 585 packages in 5m
  ```

  **The measurement restarts at every line devpod writes, on either stream**, so
  it is the age of the step devpod is on and not the age of the launch. Its
  restarting is what tells a long step from a wedged one. devpod logs its
  progress at `info`, which goes to stdout, so a timer on stderr alone would never
  restart; the launch already reads both streams for the lock line (#600), and the
  timer sits on that read. The five minutes above are the repository's own
  `postCreateCommand`, not devlaunch's work.

  Written as whole lines rather than one refreshed in place, because `dl` echoes
  devpod's output but does not compose it, and a whole line also survives stderr
  being a file (CI, and the log `dla`'s background boot replays).

  `devlaunch_runner::Runner` gains a defaulted method, `watched_for_silence`, and
  the type it reports through, `Heard`. A `Runner` written out of tree needs no
  change: the default hands every line over and never reports a silence.

- **`dl --herdr-setup` sets up a whole machine for Herdr, with no dotfiles.** Besides the
  pane shell, it now installs a CPU, memory and disk segment for the tab bar and the
  agent-queue plugin (linked, with its startup hook run once), merges devlaunch's keymap,
  theme and sidebar into Herdr's config, installs herdr's Claude Code integration when it
  is missing or outdated, adds a Stop hook that names a one-pane tab after Claude's
  session title, writes herdr's skill, writes kitty's F-key fix, and links
  `~/.local/bin/herdr` to `~/.pixi/bin/herdr`. Every file is compiled into `dl`, so the
  conda package and the wheel carry it. Each step prints `changed`, `current`, `skipped`
  or `failed`, and a second run writes nothing. `--dry-run` prints the plan and writes
  nothing; `--no-claude` and `--no-kitty` leave those two alone.

### Changed

- **The Herdr config is merged, not only pointed at the pane shell.** A key you set is
  never changed. Four keys that point at files setup installs are kept current:
  `terminal.default_shell`, the `prefix+a` agent-queue binding, the `status.sh` tab-bar
  segment, and the ` · herdr` end of `ui.window_title`. A missing or empty config gets
  devlaunch's packaged config.
- **A Herdr config that chezmoi manages no longer stops `dl --herdr-setup`.** The config
  step is skipped with the source file named, and the other steps run. A chezmoi that
  cannot answer still fails the command.

### Fixed

- Remote Herdr panes can find `dl` when the server starts without Pixi on
  `PATH`. The pane launcher now tries the Pixi global trampoline. If you
  installed devlaunch 0.43.0 with `pixi global`, its `dl --install`
  predates the launcher change in 26433d7. After updating to a release with
  this fix, rerun `dl --install` to refresh the installed launcher (#610).

- **`dl <path>` opens a folder whose name has capitals, `_`, `.` or other characters
  devpod does not take in an id.** `dl ./FIC_Interface` sent `--id FIC_Interface`, and
  devpod refused it at once (`workspace name can only include lower case letters, numbers
  or dashes`). dl now sends the id devpod itself gives that folder when no `--id` is
  passed (its `ToID` rule): lowercased, `.` and other characters turned into dashes, `_`
  dropped, cut to 48 characters. `FIC_Interface` is `ficinterface` and `My_Proj.v2` is
  `myproj-v2`. A folder name devpod already accepted keeps the same id, except that a
  leading or trailing dash is now dropped (`-odd` is `odd`), as devpod drops it. A folder
  whose name leaves no letter or digit, such as `___`, is refused before devpod runs.

- **A failed `up` of a workspace whose id contains `arm` names the agent binary
  devpod picked.** devpod chooses which agent to inject by globbing `uname -a` for
  `arm`, and `uname -a` carries the container's hostname, so a workspace whose
  branch contains `alarm`, `warm`, `charm`, `swarm`, `harm` or `armature` gets the
  arm64 agent on an x86 host and a launch that dies saying only `exit status 126`,
  which means "not executable" and names neither the architecture nor the word that
  chose it. `dl` writes the workspace id into that hostname itself, so it is one of
  the ways the name gets there.

  **The line is a conditional, and deliberately.** `devpod up` runs with `dl`'s own
  terminal, because an image build's progress belongs on your screen rather than
  through a pipe, so `dl` never reads devpod's message: what it holds when the
  build fails is an exit code and a name. That is enough to know the trap is set
  and not enough to know it fired, so the sentence says what to look for in
  devpod's own output above it instead of asserting what happened. An `up` that
  failed on an image pull for a workspace called `alarm-clock` gets one sentence it
  can ignore, and a host whose own architecture is ARM gets none, because there
  devpod's guess is the right one.

  `docs/cli.md` carries the whole diagnosis: the one-line check for any running
  container, the `docker cp` that unblocks one already in that state, and why a
  recreate undoes it. The match itself is devpod's, upstream, and is not fixed
  here
  ([#562](https://github.com/blooop/devlaunch/pull/562)).

## [0.66.0] - 2026-12-09

### Added

- **`dl --claude-profiles --json` prints the profiles as JSON.** Each profile has its
  `name`, whether it is the `default`, its `state` (`authed` or `not-logged-in`), its
  `account`, the profiles it `sharesAccountWith`, and its `usageSnapshot`, so a tool can
  read what a machine has without parsing the table
  ([#650](https://github.com/blooop/devlaunch/pull/650)).

### Fixed

- **The placeholder agent socket gets a directory of its own.** On a host with no ssh
  agent, `dl` put the placeholder `SSH_AUTH_SOCK` straight in its cache root, and
  devpod chowns the whole directory of that socket after each `up`. An entry in the
  cache that the container user could not chown failed the launch. The placeholder
  now sits in a private directory that holds only the socket
  ([#648](https://github.com/blooop/devlaunch/pull/648)).
- **The check for unpushed work no longer asks git once per branch and remote ref.**
  The check for unpushed work compared each local branch with each remote ref in a
  separate `git rev-list`, so its cost grew with the square of the branches. It now
  asks once per branch, with the same answer. On a kinisi_ros clone with 36 branches
  that check fell from 146 `git` spawns and 20 s to 8 spawns and 0.5 s
  ([#720](https://github.com/blooop/devlaunch/pull/720)).
- **The squash rule no longer merges pairs that cannot pass.** It merged every
  point of a branch into every remote ref it compares with, and on a kinisi_ros clone
  one `dl --ls` row made 824 merges, none of which could pass. One `git rev-parse` of
  the merge bases and one `git diff-tree` of the changed paths now rule those pairs out
  first, and any failure of either merges every pair as before. On that clone the rule
  fell from 18–20 s to 4–6 s, with the same answer
  ([#721](https://github.com/blooop/devlaunch/pull/721)).

## [0.65.0] - 2026-11-21

### Added

- **`dl` and `dla` keep an event log.** Each launch, session end, `stop`, `kill`, `rm`
  and `prune` appends one JSON line to `$XDG_STATE_HOME/devlaunch/events.jsonl`
  (`~/.local/state/devlaunch/events.jsonl` by default), with the start's seconds,
  whether it was cold, and its stages. `dla` adds `aid_start` and `aid_end` lines.
  `DEVLAUNCH_EVENTS=0` turns it off. A line that cannot be written never fails the
  command. See [The event log](docs/performance.md#the-event-log)
  ([#723](https://github.com/blooop/devlaunch/pull/723)).

## [0.64.3] - 2026-11-18

### Fixed

- **`rm` and `kill` remove a workspace's compose volumes when its containers are gone.**
  A workspace whose containers were already gone (`NotFound` in `dl --ls`) left its
  `<uid>_bazel-output` and every other compose volume behind. `kill` now finds a compose
  workspace's running containers by devpod's uid instead of by the workspace id. See
  [Every other volume only the workspace used](docs/cleanup.md#every-other-volume-only-the-workspace-used)
  for which volumes go. A volume that only the workspace id names now stays unless a
  container of the current uid mounts it
  ([#719](https://github.com/blooop/devlaunch/pull/719)).

## [0.64.2] - 2026-10-31

### Fixed

- **Ctrl-C works at the shell again after a session that ends without cleaning up.**
  Claude Code switches on xterm `modifyOtherKeys` and focus reports in the container.
  When the session ended without its own reset reaching the terminal, both stayed on:
  Ctrl-C reached bash as `ESC[27;5;99~`, so it typed `;5;99~` into the line instead of
  cancelling it, and focus changes printed `^[[I` and `^[[O`. The restore `dl` writes
  after every session now also turns off both modes
  ([#718](https://github.com/blooop/devlaunch/pull/718)).

## [0.64.1] - 2026-10-30

### Added

- **`docs/herdr.md` lists what `dl` and `dla` do in a herdr pane.** One page names each
  herdr feature (the tab name, the pane shell, the editor split, restores, the in-container
  report, `dl rmt`), what each one needs, and links to the detail in `docs/cli.md` and
  `docs/workspace-tools.md`. The README gains a short herdr section that points at it
  ([#717](https://github.com/blooop/devlaunch/pull/717)).

### Fixed

- **`dl --help` names `dl rmt`.** The help showed `rme` and never `rmt`. It now has a
  `dl rmt` line in its examples and a paragraph that says what `rmt` does and when it
  refuses ([#717](https://github.com/blooop/devlaunch/pull/717)).

## [0.64.0] - 2026-10-25

### Added

- **`docs/dl-ready-repos.md` says how to convert a repository so `dl` opens it fast and
  clean.** The target devcontainer shape, the tips and the blockers from the October 2026
  sweep across blooop's repositories, with links to the dl fixes for the blockers dl had.

### Changed

- **The dev container image is Ubuntu 26.04 with pixi 0.83.0.** It builds `FROM
  mcr.microsoft.com/devcontainers/base:3-ubuntu26.04` (was `ubuntu-24.04`, a tag Microsoft
  stopped rebuilding in 2025) and pins pixi v0.83.0 (was v0.77.0), the pixi that now writes
  `pixi.lock`. Five lifecycle tests that need a stale `origin/*` ref now set it themselves:
  git 2.56, which the 26.04 image ships, moves the tracking ref on a push to the URL
  `origin` names, and git 2.51 did not.

### Fixed

- **dl names a devpod record that devpod cannot load, once, instead of letting devpod
  repeat its warning on every call.** An empty or garbled `workspace.json` under
  devpod's home made devpod print `could not load workspace: workspace=<id>, ...` up to
  four times on each `dl` call, and dl never said which record it was or how to clear
  it. dl now prints one line on stderr that names the workspace and gives the
  `rm -r <dir>` that clears it (`devpod delete --force` cannot: devpod answers that the
  workspace is not found). It then drops devpod's matching lines from the `up`, the
  `delete` and the session it forwards. The line shows on `--ls`, the picker and every
  workspace verb (#705).

  `devlaunch_runner::SpawnSpec` gains a public field, `quiet_lines`: lines a
  `Runner::watched` run hands to its callback but does not echo. An out-of-tree
  `Runner` that builds a `SpawnSpec` by struct literal must now name it, or end the
  literal with `..Default::default()`; one built with `SpawnSpec::new` or `From`
  needs nothing. One row of `devlaunch-runner/public-api.txt` moves.

- **`dl rm` no longer counts the files devpod writes into a clone as work.** A
  repository with no devcontainer config gets devpod's fallback saved as an untracked
  `.devcontainer.json`, and an interrupted build of a config with features leaves
  devpod's build files under `.devpod-internal/` in its build context (`.devcontainer/`
  by default, the clone root for `"context": ".."`, the config's own folder for a
  config in a subfolder). Either one made `rm` refuse the workspace without `--force`,
  and `--ls --json` reported it as `wouldLose`. Both are now left out
  of the check, the `.devcontainer.json` only while it holds devpod's one `image` key,
  and `.devpod-internal` only as a folder at the clone root, in `.devcontainer/` or in
  `.devcontainer/<name>/`, where devpod writes it. A `.devpod-internal` anywhere else
  is still work ([#707](https://github.com/blooop/devlaunch/issues/707)).

- **`[worktree] fallback_image` reaches devpod, and defaults to the shared image.** The
  key in `config.toml` was parsed and read by nothing, so a repository with no
  devcontainer config always opened on devpod's own `mcr.microsoft.com/devcontainers/base:ubuntu`.
  A create now passes `devpod up --fallback-image`, with
  `ghcr.io/blooop/python_template/devcontainer:latest` when the file sets nothing
  ([#706](https://github.com/blooop/devlaunch/issues/706)).

- **The dev container builds again on Ubuntu 26.04.** The docker-in-docker feature now sets
  `"moby": false` and installs Docker CE from Docker's apt repo. Its default, Microsoft's
  moby packages, has no `resolute` builds, and the feature stopped every build with
  "The 'moby' option is not supported on ubuntu 'resolute'".

- **A hostname that cannot be set no longer reads as a failed launch step.** `sudo
  hostname` needs CAP_SYS_ADMIN, which Docker drops by default, so on most cold launches
  dl printed `<id>: the hostname setup stage exited 1.`, as loud as a real stage failure.
  dl now says `<id>: did not set the hostname (exit 1; setting it usually needs
  CAP_SYS_ADMIN, which Docker drops by default), so the prompt keeps the container's own
  hostname. Nothing else is affected.` A failure of the session-name or title stage, the
  other two info-level stages, now also says that nothing else is affected (#704).

- **The devcontainer image no longer trusts the compromised emSign ECC Root CA - G3.**
  The base image's `ca-certificates` (20260601 on 26.04) still trusts the root whose
  intermediates had their private keys cracked in October 2026 (CVE-2026-111943). The
  image now upgrades `ca-certificates`, and the build fails if G3 is still there.

## [0.63.2] - 2026-10-23

### Fixed

- **A delete keeps a volume that compose marks `external`.** Since 0.63.1, `rm`, `rme`,
  `kill` and `--rm` removed a mounted volume whose name holds the workspace id or devpod's
  uid as a whole part. A volume a compose file marks `external: true` (or
  `external: { name: }`) has no compose label, so a shared external volume such as
  `<id>-cache` went too. dl now reads the compose files that the containers name in their
  `com.docker.compose.project.config_files` label, and the files they `include:`, and keeps
  each external volume. If one of those files cannot be read or parsed, or names an
  external volume or an included path with a `$VAR` or `${...}` variable, the delete
  removes none of the volumes it read off the containers and says why.

## [0.63.1] - 2026-10-22

### Fixed

- **A new workspace is trusted by Claude Code when the container has no `python3`.**
  The trust stage merged `projects[<workspace>].hasTrustDialogAccepted` into the
  `.claude.json` with `python3` inside the container, and the default image
  (`ghcr.io/blooop/python_template/devcontainer`) has none, so every new workspace asked
  "Do you trust the files in this folder?". The stage now only reports the workspace path
  and its config directory, and `dl` does the merge on the host with `serde_json`. It
  merges only where `docker inspect` shows that directory is your `$CLAUDE_CONFIG_DIR` or
  `~/.claude` bind-mounted read-write, and only for the workspace folder devpod recorded,
  which must be the clone's mount point or a folder under it, never your home directory,
  a folder in it or above it, or `/`. The merge
  keeps key order, indentation and file mode, writes a scratch file and renames it, and
  follows a link only to another `.claude.json` inside the same directory. See docs/workspace-tools.md, "The trust
  prompt, which is keyed on a path".
- **A delete removes every named volume only that workspace used.** `rm`, `rme`, `kill` and
  `--rm` used to remove two volumes named from fixed templates (`<basename>-pixi` and the
  docker-in-docker one), so any other per-workspace volume, such as a compose named volume
  over a build cache, outlived the workspace. Before `devpod delete`, dl now reads the named
  volumes every container of the workspace mounts (the dev container and its compose
  sidecars). After the delete it removes each one that no remaining container uses and that
  is the workspace's own: compose made it for the workspace's project under compose's default
  `<project>_<volume>` name, or its name holds the workspace id or devpod's uid as a whole
  part. A name the devcontainer config spells literally (`team-tracker-pixi`) is shared and
  stays, and so does a volume compose made under an explicit `name:`. A volume compose did
  not make (`external: true`, or one created before compose ran) has no compose label, so
  it stays only when its name holds neither the id nor the uid. Each removed volume is named;
  one docker will not remove is a line, never a failed delete. A `kill` whose delete times
  out removes no volume. `stop`, `up`, `recreate` and
  `--refresh-stale` keep every volume.

## [0.63.0] - 2026-10-22

### Removed

- **`aid` is gone, and `dla` is its only name** (#689). `dla` arrived in 0.60.0 as a second name for
  `aid` (#679). It is now the program itself: the crate is `rust/dla`, `dla --version` answers
  `dla <version>`, and every message, usage line and help text says `dla`. The wheel, the conda
  package and `./dev.sh` (as `dla-next`) no longer ship an `aid` or an `aid-next`, and bash
  completion no longer completes `aid`. A script that runs `aid` must run `dla` instead. The
  two settings keep their names, `DEVLAUNCH_AID_AGENT` and `DEVLAUNCH_AID_REMOTE_CONTROL`, so a
  shell that sets them needs no change, and so does the file of recent picks,
  `<cache>/aid-recent.tsv`, so the pickers keep their recent choices. `./dev.sh` removes an
  `aid-next` that an earlier run of it installed.

## [0.62.1] - 2026-10-19

### Fixed

- **`rm`, `kill` and a launch remove the containers a forgotten workspace left running** (#682).
  `devpod delete` finds a container only by the uid of the record it deletes, so a forced
  delete whose `compose down` failed, or a record made again under a new uid, left the old
  compose project up with nothing that owned it. Its fixed `container_name`s then failed every
  later `up` of that workspace with `Conflict. The container name ... is already in use`.
  Once devpod holds no record of the workspace, dl now removes every container whose compose
  labels name devpod's directory for that id or the clone dl made, and names each one. A
  workspace devpod still holds (or whose record dl cannot read), a local folder's own compose
  projects, and any container that names another workspace's devpod directory or a folder
  devpod holds as another workspace's source, are left alone.

## [0.62.0] - 2026-10-16

### Added

- **`dl rmt` deletes the workspace a herdr tab is named after** (#685). A launch names its herdr tab
  `repo@branch`, and the name stays after the session closes. Typed in that tab, `dl rmt` reads
  the name with `herdr tab get`, finds the one workspace devpod lists with that name, prints its
  id, deletes it with the guard `rm` has (`--force` as for `rm`), and then closes the tab by
  hanging up its shell, as `rme` does. No workspace name and no selector. A tab name that
  matches no workspace, or two, is refused, and the tab stays open.

## [0.61.0] - 2026-10-16

### Added

- **`dl --ls` says which workspaces run an older image than their reference names** (#673).
  A pull moves an image reference and leaves every running container on the image it was
  created from, so long-lived workspaces drifted days behind and nothing said so. `dl --ls`
  now prints one line under the table for each such workspace, naming the reference and
  `dl <ws> recreate`, and `dl --ls --json` appends a `staleImage` key to its row. The check
  reads devpod's `workspace_result.json` and asks docker for the container's image and the
  reference's current one; where devpod built a derived image on top of the declared one,
  it compares layers. Every doubt reads as current.
- **`dl <ws> recreate` starts the agents it ends again, in the panes they held** (#673).
  A recreate ended every agent session in the container, which is why a stale workspace
  was left alone. In a herdr pane, the recreate now reads which panes hold a live agent in
  the workspace and the line herdr saved to start each one again
  (`dl <ws> -- ... claude ... --resume <uuid>`). Once the new container is up, it types
  each line back into its pane with `herdr pane run`, and then attaches. For a pane that
  will not take its line, it prints the line to run by hand. Outside herdr there is no
  line to print, so it says that the recreate ends the agents and that `claude --resume`
  in the new container picks a conversation up again. No failure here refuses the
  recreate. See docs/cli.md, "A recreate starts the agents it ends again".
- **`dl --refresh-stale` recreates the stale workspaces that are idle** (#673). It runs
  the recreate above, with no attach, on each workspace `dl --ls` calls stale, so it can
  run after the daily pull. It skips a workspace, and says why, when another `dl` is
  launching it, a build runs in it, an agent (`claude`, `codex` or `gemini`) runs a
  command in it or is not idle, or it holds an agent session `dl` cannot start again
  (outside herdr, any agent session). It prints its plan first and a count last, checks
  each workspace again just before its recreate, and exits 1 when a recreate failed.
  See docs/cli.md, "`--refresh-stale`: recreate the stale workspaces that are
  idle".

## [0.60.1] - 2026-10-16

### Changed

- **A cold launch's setup pass starts one shell, not one per stage** (#678). Each stage (session
  name, zellij, codex, title, onboarding, trust) ran in a nested `bash -c`, and every new
  bash reads the image's `$BASH_ENV`. An image that points it at a heavy shell profile
  (for example a ROS environment) can pay about 1.1s a read inside `devpod ssh`, so the
  trip took about 11s. The stages now run in subshells of the pass
  (`( eval '<script>' )`), which keep each stage's `exit`, `set -u` and parse errors to
  itself as the nested bash did. Measured over six cold launches of such an image, the
  setup trip went from 10.9s to 11.1s down to 6.7s to 6.9s.

## [0.60.0] - 2026-10-16

### Added

- **`dla` is a second name for `aid`** (#679). It is easier to type: `dl` and one letter. It is the
  same program, built from the same source, so it takes the same flags, prints the same
  messages and answers `dla --version` as `aid <version>`. The wheel, the conda package and
  `./dev.sh` (as `dla-next`) ship it, and bash completion treats it as `aid`. An existing
  install gets `dla` completion after it runs `dl --install` again.

## [0.59.4] - 2026-10-05

### Fixed

- **`rm` and `--ls --json` can tell that a dead Claude agent's worktree lock is stale** (#670). A
  workspace refused `rm` on 2026-10-05 with "git is holding it locked (claude agent ... (pid
  8621 start 329153))", although the agent's pid was in no process table and the worktree
  was clean and pushed. Claude Code's own agent lock names the process that holds it. The
  lock no longer stands the clone when every pid namespace that could have written it (this
  machine when the recorded path resolves here, and each container whose mounts put the
  path on the worktree) says no process has that pid and start time, and the machine's whole
  process table does too. A stopped container counts as gone. `dl` run inside a pid
  namespace of its own cannot read that table and proves nothing gone. Every other lock, a live agent, and every failure to tell (no docker, a
  timeout, a line that does not parse) still refuse, and now say why. `--prune`'s worktree
  sweep keeps every lock a claim. A worktree on NFS, SMB, 9p, FUSE or another shared
  filesystem is "could not tell", because its agent may run on another machine.
- **`?? .claude/worktrees/` no longer counts as an uncommitted change by itself** (#670). When
  every entry under it is an agent worktree the clone weighs, each worktree answers for
  itself, so a clone whose only "change" was that line reads as nothing to lose.
- **An agent worktree's line in `rm` and `--ls --json` applies the clone line's rules** (#669).
  A worktree line counted every commit under its HEAD that no remote ref reached, so a pure
  merge of two pushed branches was counted in each of 6 worktree lines while the clone line
  cleared it by the merge rule (#653), and a worktree with only that merge refused `rm`. A
  worktree line now takes out every commit the merge, copy, squash and revert rules clear
  from the clone line, so the lines agree about each commit. A commit the clone line still
  counts stays in each worktree line that reaches it.

## [0.59.3] - 2026-10-02

### Fixed

- **A `devpod up` no longer outlives the `dl` or `aid` that started it** (#668). Two `devpod up`
  processes were found on a host reparented to init after their `aid --boot-up` parent died,
  holding devpod's workspace lock for four hours, and every later `dl <ws>`, `rm` and
  `devpod delete` waited on them with no end. On Linux each `devpod up` now takes a SIGKILL
  from the kernel when its `dl` dies, however it dies (`PR_SET_PDEATHSIG`), and `aid`'s
  background boot takes a SIGINT when `aid` dies, so it cancels as a Ctrl-C would. The
  interrupt handler also gives the `devpod up` group two seconds to act on its SIGTERM and
  then SIGKILLs it, where it used to send the SIGTERM and exit at once.
- **`rm`, `rme` and `--rm` clear an orphan holding devpod's lock, as a launch does** (#668). A
  delete blocked on the lock used to print advice to run `dl <ws> kill` in another
  terminal and then wait. It now runs the launch's sweep: orphans holding the workspace are
  signalled, a holder somebody is still waiting on is spared, and the line says what was
  found. Both a launch and a delete also sweep again about once a minute while the wait
  goes on, because a holder spared once can lose its parent later.

## [0.59.2] - 2026-10-01

### Fixed

- **`aid <workspace>` goes straight to the prompt editor again** (#666). 0.59.0 asked for the
  agent, the model and the effort on every promptless launch on a terminal. Only a line
  with no workspace, such as a bare `aid` or `aid --codex`, is asked now. A line that
  names its workspace starts the agent on its defaults and the line's flags, as 0.58.0 did.
  The fix merged after 0.59.1 was published, so 0.59.1 did not include it.

## [0.59.1] - 2026-10-01

### Fixed

- **`rm` no longer counts a commit and the commit that reverts it** (#664). Neither has a
  copy on a remote, and a branch that changes nothing proves nothing to the squash rule,
  so after #653 and #659 `rm` and `dl --ls --json` still counted both. Now a counted
  commit whose tree is the tree under the counted commit it sits on drops out with that
  commit, when both have one parent and the lower one changes something. A commit is in
  one pair at most and the pairs are taken from the bottom, so a revert of a revert
  still counts. A ref or a worktree's HEAD on the reverted commit holds the pair back,
  and so does a second commit that grew from it, such as a branch or the stash. A merge,
  a root commit, an empty commit and a revert of a commit that another rule cleared
  still count, and so does an earlier draft of a commit that was edited later.

## [0.59.0] - 2026-09-30

### Added

- **`aid --model` and `aid --effort`** (#662). Each agent is told them in its own spelling:
  `claude --model/--effort`, `codex --model` and `-c model_reasoning_effort=`, and
  `gemini --model`. The values are passed on as typed, since the agents add models
  faster than `aid` is released. `--effort` beside `--gemini` is refused, as gemini has
  no such setting. Both work with `aid resume` too.
- **`aid` asks for the agent, the model and the effort before the prompt** (#662). Each is a
  picker that lists the recent choices first, so one Enter repeats the last launch. The
  agent picker has one row per Claude login that `dl --claude-profiles` lists, then
  `codex` and `gemini`. A name that is not listed can be typed. A flag on the line
  skips its picker, and Esc stops the background boot.
- **A bare `aid` picks a workspace** (#662), as a bare `dl` does. So does a line of flags with
  no workspace, such as `aid --codex`.

### Fixed

- **A pasted prompt arrives whole** (#662). The prompt editor read the terminal in line mode,
  which cut a paste off at 4096 bytes, submitted at its first line break, and left
  lines that arrived late for the agent to read as keystrokes. It is now a raw-mode
  editor with bracketed paste: a paste keeps its line breaks, Alt-Enter or Ctrl-J adds
  a line, and Enter submits.
- **The agent, model and effort pickers no longer panic** (#662) on a terminal with a size of
  zero, and take the workspace picker's `TERM` fallback. With no terminal they can draw
  on, they are skipped, and the prompt editor still opens.

## [0.58.0] - 2026-09-30

### Added

- **An `aid` agent comes back by itself after herdr restarts** (#657). In a herdr pane, `aid`
  now names a fresh claude session (`--session-id`) and `dl` tells herdr the line that
  reopens it: `dl <workspace id> -- <the same agent line> --resume <id>`, with no prompt.
  With herdr's `resume_agents_on_restore` on, a server restart or a reboot brings every
  such pane back into its own conversation, with no `aid resume` and no pickers. `aid
  resume` hands herdr claude's `--continue`, codex gets `resume --last` and gemini
  `--resume`. With `DEVLAUNCH_HERDR=1` the container hook also sends the new session id
  on every `SessionStart`, so a restore after `/clear` or an in-agent `/resume` reopens
  the session you were in. herdr older than 0.9.2, or any refusal, costs the restore and
  never the launch.

## [0.57.2] - 2026-09-30

### Fixed

- **`rm` no longer refuses over a branch squashed into `main` as one commit** (#659). A squash of
  several commits matches none of them, so after #653 `rm` and `dl --ls --json` still
  counted each one as unpushed. Now a branch whose whole change a remote ref already
  holds is not counted: `git merge-tree` merges the branch into the remote refs the
  copy rule compares with (its upstream, every other local branch's upstream, the
  same-named remote branch and `origin/HEAD`), and the merge must be clean and give that
  ref's tree exactly. Work added after the squash still counts, and so does a squash the
  remote reverted, a squash the remote then edited on the same lines, a commit that
  reached the branch only through a merge's second parent, and a commit that the stash,
  a local tag, a detached HEAD or a branch that does not pass still reaches.
  This merge and the copy rule's replay both run with merge attributes switched off, so
  a `merge=union` or a custom merge driver cannot make a merge clean that drops the
  branch's side, and a clone whose `info/attributes` file holds anything clears nothing.
  The merges run in one `git merge-tree --stdin` per branch, at most 4,096 in a clone, so
  a clone with many branches of local work pays about one git spawn per branch for them.

## [0.57.1] - 2026-09-29

### Fixed

- **`rm` no longer refuses over commits the remote holds as new commits** (#653). After a
  rebase, a cherry-pick or a squash merge, the old commits are on no remote ref, so
  `rm` and `dl --ls --json` counted them as unpushed although nothing in them was
  lost. A commit whose exact change a local branch's upstream, the same-named remote
  branch or `origin/HEAD` already holds as a commit of its own is no longer counted:
  git replays the commit on that copy's parent and must get the copy's tree. Nor is
  a merge that adds nothing to its parents. A merge with a conflict resolved by hand,
  the stash, and every commit with no copy still count.

- **The picker no longer panics when `TERM` names no usable terminal** (#647). With `TERM` unset,
  or naming a terminfo entry the machine does not have, `dl`'s workspace picker (and
  `aid resume`'s) aborted with a panic before it drew a row. A name like `xterm-kitty`
  with no entry behind it did not panic but drew a garbled picker, because the entry it
  got could not move the cursor. Now any `TERM` whose entry cannot move the cursor is
  drawn as `xterm-256color`, the picker says so once it closes, and the session it opens
  gets your own `TERM` back. When `xterm-256color` cannot move the cursor here either,
  the picker is not started, and the command says why and how to name the workspace
  instead.

## [0.57.0] - 2026-09-28

### Added

- **`aid resume` reopens an agent session in one command.** After a restart, `aid resume`
  opens the workspace picker, starts the workspace, and starts the agent with its own
  resume words: `claude --resume` and `codex resume` open their session pickers, and
  `gemini --resume` reopens the latest session. The agent is started as a fresh `aid`
  launch starts it, so full auto, Remote Control named after the workspace id, `--rm`
  and `--no-remote` all still apply. `aid resume <workspace>` skips the workspace picker.

## [0.56.0] - 2026-09-28

### Added

- **A GitHub branch link is a spec.** `dl https://github.com/owner/repo/tree/feature/x`
  opens `owner/repo@feature/x`, the same workspace with the same id. It used to go to
  devpod as a clone URL, and GitHub refused it as "not a valid repository name". The
  scheme and `www.` are optional, and a trailing slash, query or fragment is ignored.
  Every segment after `tree/` is the branch, because a link cannot say where a branch
  with a slash in it stops. Only `github.com` links are read this way. `aid` takes the
  link too, and names its Remote Control session after the workspace id.

## [0.55.1] - 2026-09-28

### Fixed

- **`rm` no longer refuses over a `git filter-branch` backup** (#642). The
  unpushed-commit probe asked `git log --all --not --remotes`, and `--all` reaches
  `refs/original/`, where filter-branch keeps the old tip of each ref it rewrote.
  After a rewrite that was pushed, every pre-rewrite commit read as unpushed: a
  kinisi_ros workspace refused `rm` over "5 unpushed commit(s)", and all five were on
  the remote in their rewritten form. The probe now excludes `refs/original/*` beside
  `refs/tags/*`. The query that names commits only a local tag reaches uses the same
  exclusions, so a backup ref no longer hides a tagged commit from that attribution
  either. A rewrite that was not pushed still refuses, because the rewritten branch is
  a local branch like any other.

## [0.55.0] - 2026-09-28

### Fixed

- **An agent `aid` started can be messaged by other agents** (#640). `aid` named each
  Remote Control session after the spec as typed, `--remote-control=blooop/bencher@msg-b`,
  and Claude Code's `SendMessage` refuses any address with a `/` in it: "to must be a
  bare teammate name - there is only one team per session". Every `aid` session was in
  every other agent's `ListAgents` and none of them could send it a word. The session
  is now named after the workspace id, `bencher-msg-b-r49i`, which is the name
  `dl --ls`, devpod and the hostname stage already use, so there is no new name to
  learn. `aid` asks dl for it the way `dl <ws> kill` does, through a new
  `dl::workspace_id_of`: a bare id costs nothing, and a triple costs one `devpod status`
  with a five second limit before the derived id is used. Only a line with Remote
  Control on asks.
- **A `claude --remote-control` you start yourself is named after the workspace
  too.** Claude Code names such a session after the hostname, and the hostname stage
  cannot set one in most containers, so the session was named after the container
  (`76e99b699a40-tender-snowflake`). A new `session-name` setup stage writes
  `export CLAUDE_REMOTE_CONTROL_SESSION_NAME_PREFIX=<workspace id>` to the login
  profile, on every launch and whatever `DEVLAUNCH_NO_TITLE` says, so the name starts
  with the workspace id. Claude Code still replaces it with a title from the
  conversation after the first message, since dl does not add flags to your command.

## [0.54.0] - 2026-09-25

### Fixed

- **`dl <ws> rm` asks the remote before it refuses over unpushed commits**
  (#638). A workspace clone's `refs/remotes/origin/*` moves only when something
  in the workspace fetches or pushes through `origin`, so commits pushed to the
  URL instead (what an agent falls back to when SSH fails in the container) left
  the clone reading `ahead 4` and `rm` refusing over work the forge already had.
  The only ways past were a manual fetch in the clone or `--force`, which skips
  the guard entirely.

  When unpushed commits are the only thing standing, `rm` now runs one
  `git fetch --no-tags --no-prune origin` in the clone under a 30 second deadline
  and asks again. Commits the remote has drop out of the count; the rest still
  refuse. A clean clone, a dirty tree, `kill` and `rm --force` never fetch. The
  fetch never prunes, whatever the host's `fetch.prune` says, so a merged and
  deleted branch keeps counting as pushed. A fetch that fails, times out or cannot
  authenticate keeps the refusal and says the remote could not be reached.

  `RemovalRefused` in `devlaunch_core::api` gained a `remote: RemoteCheck` field
  saying whether the remote was asked, and `LifecycleNotice` a `CheckingRemote`
  arm said before the fetch.

## [0.53.0] - 2026-09-18

### Changed

- **A tab is a name for the workspace, not a rendering of the id it was addressed
  by.** `dl blooop/devlaunch@herdr_title2` named the herdr tab
  `devlaunch@herdr_title2`, and opening a second pane in that tab put
  `devlaunch-herdr-title2-tg2z` back over it: no `@`, the branch slugged, and the
  four-character suffix on the end. The pane herdr spawns asks the pane beside it
  what it is running and re-enters as `dl <workspace_id>`, which was the one arm
  that resolved no triple, so the tab got the id because the id was all the launch
  had. It is also the arm that renames the tab last, which is why an arm that reads
  as an edge case is the one somebody actually looks at.

  A branch still cannot be read back out of an id, and it no longer has to be:
  `metadata.json` has stored the triple beside the id derived from it since dl made
  the workspace, so the id is looked up rather than parsed. Every launch that
  reaches a workspace by its bare id now names the tab from that record's triple,
  which is the herdr pane and `dl devlaunch-main-3j1t` typed by hand alike, and a
  workspace reached both ways installs one profile line instead of two. A workspace
  dl holds no record of still shows its id, and so do a path and a source URL,
  which never had a branch for an `@` to precede.

  **The record is the authority on what the workspace is**, because it is the file
  dl wrote when it made the workspace rather than a guess about which one this is.
  So a workspace made under an older id scheme, addressed by the id its record
  stores rather than by the one its triple derives today, now reads `devlaunch@main`
  on the tab while its `dl --ls` row still reads `devlaunch-main-legacy`. That is
  the intended answer and not a slip: the tab says what the workspace is, the row
  says what it is called, and nothing addresses a workspace by its tab. The one
  triple still checked against the id is the selector's, because its branch comes
  from a live `HEAD` that a `git switch` inside the container moves, and a stale one
  now falls through to the records rather than to the id.

  `aid <spec>` with no prompt on the line names the tab in front of the boot, and
  says what the launch will say. It opens the prompt editor and boots the workspace
  behind it, so `aid devlaunch-herdr-title2-tg2z` used to hold that bare id on the
  tab for the whole editor window and the whole of a cold `devpod up`, and the
  launch corrected it at the end, which is the one moment nobody is waiting. That
  row is read out of the same records through the same function, so the name in
  front of a launch and the name the launch gives cannot disagree.

  The lookup reads the records and brings no clone manager, `config.toml` or cache
  migration up, so a warm attach costs what it did before.
  ([#632](https://github.com/blooop/devlaunch/issues/632))

## [0.52.0] - 2026-09-17

### Changed

- **The name dl puts on a tab spells the branch as you typed it.** `dl
  blooop/devlaunch@feat/ABC_123` titles the terminal, the herdr tab and the
  container's prompt `devlaunch@feat/ABC_123`, where all three read
  `devlaunch@feat-abc-123` before. 0.50.0 did this for the `/` and stopped there,
  which left the case, the `_` and the `.` still flattened on no principle that
  told them apart from the slash: all four come off a branch because the workspace
  *id* has to be a DNS label, and a tab is neither a DNS label nor a devpod name.
  Each of them is inert in all three places a title lands, the OSC 2 escape ends at
  a BEL, `herdr tab rename` takes the title as argv with no shell, and the profile
  line is re-expanded rather than re-parsed, so only `$`, a backtick and a
  backslash would ever act and a branch name cannot hold one.

  What the tab still shares with the id is its structure: one derivation decides
  which branch segments survive and what budget they are cut to, so a long branch is
  cut and a middle segment the id dropped is missing from the tab too. What it gives
  up is matching the id character for character, which is the price the decision was
  made at: the cut can land on a different character in each, and slugging the tab's
  branch half answers the id's readable half only while neither was cut. The repo half stays slugged, because owner and repo are matched
  case-insensitively and so "as typed" names no particular spelling of them.

  Nothing about an id, a clone directory or a devpod workspace moves. The
  renderings table in [docs/workspaces.md](docs/workspaces.md#workspace-ids) is
  where the tab's spelling is written down.

## [0.51.0] - 2026-09-17

### Added

- **A Herdr workspace can carry its own environment and Claude login across
  every new tab and split.** `dl --herdr-setup` installs the pane launcher, and
  `dl --herdr-env` saves ordinary overrides or selects an existing Claude profile
  for one workspace, with `set`, `unset`, `show`, `clear` and `profile`.
  `--herdr-workspace` targets another workspace on the same server. Settings are
  scoped by Herdr server socket and workspace ID, so two workspaces on one server
  keep separate environments, and a named profile is resolved again each time a
  pane opens, which is what stops a retargeted profile leaving host and container
  panes on different accounts.

  Setup preserves the comments and symlinks in an existing Herdr config, and
  refuses rather than overwriting when chezmoi owns the file, naming the source
  it found. A selector it cannot use costs the overrides and never the pane: the
  shell still opens, inheriting the server's environment.

- **Herdr agent launches can open an editor beside the agent.** Set
  `NVIM_SPLIT=1` to opt in. An `aid` launch or a
  direct `dl <workspace> -- claude`, `codex`, or `gemini` launch waits until Herdr
  sees the agent, then opens the editor in a vertical split inside the same
  devlaunch workspace. It uses `$VISUAL`, then `$EDITOR`, and falls back to
  `nvim`. The agent pane keeps focus. Tabs that already have a split keep their
  existing layout.

## [0.50.0] - 2026-09-17

### Changed

- **The name dl puts on a tab spells the branch's slashes.** `dl
  blooop/devlaunch@feature/auth` titles the terminal, the herdr tab and the
  container's prompt `devlaunch@feature/auth`, where all three read
  `devlaunch@feature-auth` before. The flattening was the workspace *id*'s to do,
  because an id is a devpod workspace name and a DNS label and can hold no slash;
  a tab is neither, and it was paying a cost that was never its own. What it cost
  was the one thing a tab is for: `feature/auth` and the different branch
  `feature-auth` are two workspaces with two ids, and both tabs said
  `devlaunch@feature-auth`.

  The label is still a rendering of the id rather than a second reading of the
  spec, which is what keeps a tab matchable by eye against a `dl --ls` row: the
  same slugs, the same middle segments dropped, the same cut, one character per
  separator either way. So `dependabot/github_actions/codecov/codecov-action-6`
  reads as `devlaunch@dependabot/codecov-action-6` beside the id
  `devlaunch-dependabot-codecov-action-6-amlt`.

  The slash lands where the branch had one and nowhere else: it comes from the
  segment split, not from a pass over the finished id, so a dash `slug` made
  inside a segment stays a dash (`github_actions` reads as `github-actions`, never
  `github/actions`). Nothing about a workspace id, a clone directory, a hostname
  or a devpod name moves, and the golden id vectors are untouched.

## [0.49.0] - 2026-09-14

### Fixed

- **A cold `dl <ws> -- <command>` no longer writes devpod's build log to stdout.**
  `docs/agents-using-dl.md` promises a caller that stdout is the command's output
  and nothing else, which is what makes `output=$(dl ws -- cat some.json)` safe to
  parse. devpod's logger sends `info` to stdout and only `error` and `fatal` to
  stderr; the launch watches its `devpod up` and echoed every line back to the
  stream it arrived on; so a call against a *stopped* workspace put the whole
  start transcript on stdout in front of the command's own output. Measured at
  26KB against a prebuilt image, ahead of an 18-byte answer.

  Every test of that clause asked a **warm** workspace, which runs no `up` at all,
  so the page and its guard agreed with each other and not with the binary. The
  new `test_stdout_is_still_the_commands_when_the_workspace_was_cold` stops the
  workspace first, which is the entire difference and costs one start.

  The launch's `up` now says that its output is progress
  (`Call::whose_output_is_progress`, reaching `SpawnSpec::stdout_is_log`) and both
  of devpod's streams leave on stderr. Per call rather than for every watched
  child, because the other one is `dl <ws> rm`, whose stdout is devpod's own
  "Successfully deleted workspace" report and is pinned as such by
  `dl/tests/grammar.rs`. Nothing is lost by moving the launch's: both streams
  reach a terminal either way, so a person watching a build sees exactly what they
  saw before.

- **A command's stderr now comes back as the command wrote it.** `dl <ws> -- <cmd>`
  reaches the container through `devpod ssh --command`, which asks for no pty, and
  without a pty the container's stderr is folded into devpod's own -- through
  devpod's stream logger, which reformats every line it carries. Measured against
  devpod 0.26.1, `dl ws -- sh -c 'echo ERR >&2'` gave back a timestamp, a coloured
  `info` tag, the text, and `stream_logger.go:492`. stdout was already clean and
  had been for as long as anyone had looked, so a caller could parse a command's
  JSON and not its compiler's diagnostics, and `docs/agents-using-dl.md` carried a
  whole section saying so beside a `2>&1` workaround. That section is gone; stderr
  is the fifth clause of the published contract now, and
  `test_stderr_is_the_commands_output_verbatim` has stopped being a strict xfail.

  The fix is devpod's own `--log-output json`, on the `devpod ssh` invocation and
  nowhere else. Its neighbour `raw` is the obvious choice and is a trap worth
  naming, because taking it would have broken the *first* clause of the same
  contract while fixing the last. devpod means to pass a remote exit status
  through and cannot: its top-level handler type-asserts on `*ssh.ExitError` after
  wrapping it three times with `%w`, so every nonzero remote exit lands on the
  generic failure path and exits 1 with the real status buried in a `fatal` line.
  dl recovers the number by reading that line, and it anchors on the word `fatal`
  to be sure the sentence is devpod's report and not a remote program printing the
  same words. Under `raw` the report is `tunnel to container: run in container:
  ssh session: Process exited with status 42` with no tag at all, the recovery
  returns nothing, and `dl ws -- 'exit 42'` quietly stops exiting 42. `--silent`
  fails the other way and swallows the command's stderr outright.

  json keeps the level as a field. So the fatal is now read off `"level":"fatal"`
  rather than off a coloured tag in the text, which is both a stronger anchor and
  one a remote program cannot forge: devpod wraps whatever the container writes in
  a record of its own at `info`, escaping it, so a container printing an entire
  fatal record verbatim arrives as that record's `message` and is forwarded as the
  text it is. Everything else is forwarded as the bare `message`, which for the
  command's stderr is the command's bytes. A line that is not a record at all --
  an older devpod, the plain log of the attach route, anything on the stream that
  is not a log line -- falls through to the predicates that were already there, so
  nothing about a devpod that does not know the flag changes.

  Deliberately not passed on a bare `dl <ws>` attach. That route gets a pty, and
  under one the container's stderr never touches this stream: the only thing json
  would change is the look of devpod's own warnings to the person sitting in front
  of them, trading a coloured `warn` tag for nothing. So an interactive session
  logs exactly as it did, and the flag goes only where there is something to
  unwrap.

  Two things the clause does not promise, both now written on the page. Lines are
  still read one at a time, so a command's unterminated last line arrives with a
  newline it did not write; and devpod's logger strips ANSI escapes from what it
  carries, so a tool that colours its errors arrives uncoloured -- which, since
  the command is looking at a pipe rather than a terminal, most tools would have
  done for themselves.

## [0.48.0] - 2026-09-13

### Fixed

- **A herdr upgraded in place no longer takes the tab names down with it.**
  `HERDR_BIN_PATH` is herdr's own export and herdr computes it from
  `/proc/self/exe` -- once, at start, and never again. `pixi global update herdr`
  relinks the environment rather than editing the file in place, so a server that
  was already running holds an unlinked inode from then on, and the kernel spells
  that `readlink` target `<path> (deleted)`. Those eleven bytes are `readlink`
  narrating, not a path, and every pane the server goes on to spawn carries them.

  All three readers of the variable then fail, and all three fail quietly. The
  tab rename spawns a program that is not there and ignores the 127, because a
  tab label is decoration and may not cost a launch anything -- so the tab keeps
  herdr's fallback label, which is its *number*, and the launch says nothing about
  why. The lend refuses with `HERDR_BIN_PATH names X, which this host cannot read`
  about a binary sitting unharmed at a path eleven bytes shorter, and an agent
  inside that container is never seen again. Worst of the three, a new pane opened
  in a workspace's tab asks that binary which panes the tab holds, gets no answer,
  and cannot tell that from a tab whose session has exited -- so it drops the user
  on a host shell while the workspace is up and running.

  The suffix is taken back off now, and only on evidence: the stripped path is
  used when the raw one will not run and the stripped one will. A file genuinely
  named `foo (deleted)` keeps its name, and an unrunnable path this cannot explain
  is handed on unchanged so the lend still refuses it *by name*. Falling back to a
  bare `PATH` lookup is deliberately not the repair -- `HERDR_BIN_PATH` exists
  because a per-environment herdr need not be the `herdr` on `PATH`, or on `PATH`
  at all, and the stripped path is that same environment's.

## [0.47.0] - 2026-09-13

### Changed

- **The command `dl --prune` prints beside a reclaimable environment is now one
  that runs.** It said `pixi install -e <name>`, and that is not what any of the
  measurements behind the feature were taken with. Plain `pixi install` compares
  the lockfile's hash to the manifest and re-solves when they disagree, which is
  network, and a *stale* lock is precisely the case this reclaims: the pointer
  somebody reads after the bytes are gone would have gone to the network the
  plan's own footer promises it will not need. It now prints
  `pixi install --frozen -e <name>`, which restores 5507 of 5507 files in 0.52 s
  with every proxy variable pointed at a dead port.

  A lockfile no pixi project owns is no longer read as a recipe at all, for the
  same reason: the environment stands and is named with its bytes instead of
  being offered a command nobody can carry out. The question asked is pixi's own
  rather than a file name. `pixi install` in a directory holding a lockfile alone
  exits with `could not find pixi.toml or pyproject.toml with tool.pixi`, and
  beside a `pyproject.toml` carrying no `[tool.pixi]` table it exits with `found
  pyproject.toml without tool.pixi section` -- the shape a repository leaves
  behind when it migrates off pixi, which is exactly the abandoned environment
  this path goes looking for. Whether that table is *there* is the whole of what
  is read out of the manifest, so a stale manifest changes nothing: derivability
  is still the lock's answer.

### Fixed

- **A withheld derivative no longer reports a cache tag as gone when it is
  sitting on disk.** The acting pass decided *the tag is gone* from the absence of
  a classification, and a site that goes collectable between the plan and the `y`
  produces exactly that absence without anything having been removed: the weighing
  hands its subtree back as one removable unit and weighs no derivative inside it.
  The report then told somebody a directory had been deleted that was still there.
  The gate is put to the path a second time now, so *the tag is gone* is a
  measurement, and *this run no longer weighs these bytes on their own account* is
  an arm of its own.

## [0.46.0] - 2026-09-13

### Added

- **A new workspace no longer asks whether you trust it.** Claude Code keys "Do
  you trust the files in this folder?" on an absolute path, in `projects{}` in
  `.claude.json`, and dl mints one clone per workspace: every workspace is a path
  it has never been told about, so every first launch asked again. Trusting
  `/workspaces` once does not help, because the walk up the tree is floored at the
  git root and a workspace *is* a clone, so the walk starts and ends in the
  workspace directory. The setup pass now records the entry itself (#617).

  Two writes, because the config file has two shapes. Where there is no
  `.claude.json` at all the existing onboarding seed writes both keys at once,
  which needs no JSON parser because there is nothing to merge with. Where one is
  already there, which is what a container sharing the host's config directory
  has, a new `trust` stage merges the single key with `python3` and leaves every
  other byte alone. A textual insert has no sound spelling: after the opening
  brace it loses to the original on last-key-wins, before the closing brace it
  wins and takes every project the user had with it.

  The path recorded is the pass's own working directory, resolved, never one
  composed from the workspace id: `devpod ssh` given no `--workdir` lands in the
  `workspaceFolder` from devcontainer.json, which is where a session starts, and a
  repo that sets `workspaceFolder` puts that somewhere `/workspaces/<id>` does not
  name. A path holding a quote or a backslash is left unrecorded rather than
  escaped.

  A container with no `python3` gets nothing from the merge and says nothing about
  it, so where a `.claude.json` is already there the prompt appears as it did
  before. Installing an interpreter on every cold launch to spare one keypress is
  the wrong trade, and a stage that failed would warn on every launch of an image
  that is working correctly. The seed needs no interpreter, so a virgin config
  directory is recorded either way.

  This records a decision rather than only fixing a nuisance: **the container is
  the trust boundary.** A fresh clone of somebody else's repo is trusted because
  dl put it in a container, not because anyone read it, which is the boundary the
  rest of dl already draws when a stranger's `postCreateCommand` runs unread on
  every cold launch. `CLAUDE_CODE_SANDBOXED=1` would close the same prompt and is
  blunter: it also opens project-scoped permission grants, so a repo's checked-in
  `.claude/settings.json` could grant itself `allow` rules and
  `additionalDirectories` merely because you opened it. Seeding the path keeps the
  grant to workspaces dl created and leaves that gate shut.

## [0.45.0] - 2026-09-12

### Added

- **When a devcontainer asks this machine for something it does not have, dl says
  so.** Two failures stop a create before any container exists, and devpod's own
  words for them arrive in the middle of a build log naming no remedy: `bind mount
  source path does not exist /home/dev/.config/gh`, and docker's `invalid mount
  config for type "bind": field Source must not be empty`. Both read as dl having
  broken. What has happened is that the repo's `devcontainer.json` asked for a
  host path that is not there, or for a `${localEnv:X}` this host does not set,
  which becomes an empty source because devcontainer manifests have no
  conditional mounts. dl now names the path where devpod named one, and says
  where to look where docker named nothing (#614).

  It creates nothing, and that is the decision rather than an omission. A repo's
  devcontainer.json is the repo's to satisfy, and `$HOME` is not dl's to write
  into on behalf of a third-party repo somebody happened to open. There is also
  no way to tell from a manifest whether a mount source should be a file or a
  directory, and guessing wrong is worse than failing. What was missing was never
  the `mkdir`; it was the sentence saying which `mkdir`.

  Worth knowing how ordinary this is. devlaunch's own devcontainer had exactly
  this bug until 0.44.0, and a survey of other repos found the same shape solved
  inconsistently or not at all: one inlines a `mkdir` in its manifest, one
  delegates to a copied `init-host.sh` with a hole in it and is still broken on a
  fresh machine, one has nothing to go wrong. Every repo answers this separately.
  dl is the one place that sees all of them, which is why the message belongs
  here even though the fix does not.

## [0.44.0] - 2026-09-12

### Fixed

- **A fresh machine can open a workspace.** Installing devlaunch on a bare
  Xubuntu 26.04 and following the README and nothing else hit three refusals in a
  row, each of which stopped the launch outright and the first two before any
  container existed, which reads as a broken tool rather than as a machine
  missing a thing (#611).

  devpod ships with no provider registered and devlaunch's install adds none, so
  `devpod up` exited 1 with `no default provider found` -- devpod's words, naming
  a concept the reader has not met and no command to fix it. `dl` now registers
  one on the first launch that finds devpod with **no provider at all**, and says
  on the terminal that it did. Only on empty, which is the point: `devpod
  provider add` also makes what it adds the default, so a guard keyed on "is
  docker registered" would answer no on a machine deliberately driving kubernetes
  and silently move every future `up` onto docker. A devpod anyone has configured
  is left exactly as they configured it. The guard runs immediately before
  `devpod up`, so it costs a `devpod provider list` only on the path already
  spending seconds to minutes in a build, and nothing on the fast-attach arm. It
  cannot fail a launch: a list it cannot read is a warning and the `up` runs
  anyway.

  This repo's own devcontainer mounts `~/.config/gh`, and nothing created it, so
  a host that had never run `gh auth login` got `bind mount source path does not
  exist`. `init-host.sh` exists precisely to create the host paths the manifest
  mounts; the guard over it filtered the mount list to `~/.ssh/` and so proved
  nothing about a mounted host path anywhere else. It now reads the whole list,
  and removing the new `mkdir` fails it.

  The agent socket mount had no source on a host with no agent. Binding
  `${localEnv:SSH_AUTH_SOCK}` expands to nothing when the variable is unset -- a fresh desktop
  before any dotfiles have run -- and docker refuses the whole run with `field
  Source must not be empty`; binding `~/.ssh/agent.sock` as a bare assumption
  refused a gpg-agent host instead. Both made "no agent" mean "no container". The
  manifest now binds a path `init-host.sh` maintains: a symlink to the agent the
  host has, an untouched socket something already bound there, or an empty
  placeholder when there is none. The hook starts no agent, because a container
  launcher's pre-create hook is the wrong owner for a daemon that outlives it and
  holds the user's keys.

- **A workspace says when it has no SSH key, instead of letting you find out.**
  A host with no agent gives every workspace a container that cannot push over
  SSH, and nothing said so: the first sign was `git push` failing with
  `Permission denied (publickey)` in a workspace that came up looking fine. An
  `up` now reports it, names the variable the answer came from, and says that
  GitHub still works over HTTPS with the forwarded token (#612).

- **Every repo that forwards an ssh-agent can be opened without one.** #611 fixed
  devlaunch's own manifest by editing it; any other repo binding `${localEnv:SSH_AUTH_SOCK}` --
  the ordinary way to forward an agent -- still refused the create. devcontainer
  manifests have no conditional mounts, so the environment `dl` hands `devpod up`
  is the only place it can be answered for every repo at once. When the variable
  is unset or names something that is not a socket, the `up` now runs with it
  pointing at a placeholder socket dl maintains (#612).

  Measured against devpod 0.26.1 rather than assumed, because devpod does not
  simply pass the variable through: a live agent is replaced by devpod's own
  relay, a socket nothing listens on is passed through as the source, and an
  unset variable is the empty source that refuses the create. So the placeholder
  is a real unix socket, bound and immediately dropped -- ssh inside the
  container is refused by `connect()` the way it is by any agent that has gone
  away, rather than failing on the file type. A host that has an agent is left
  completely alone.

## [0.43.0] - 2026-09-10

### Added

- **`aid --codex` works in a workspace that has never seen codex.** `aid` has
  offered `--codex` since it offered `--claude`, but the provisioner only knew
  about one of them: a fresh workspace had no `codex` binary, nothing forwarded a
  Codex credential, and the launch died on `bash: line 1: codex: command not
  found`. It exited 127, with the cause rendered as a devpod `info` line in the
  middle of its own log. `aid --codex` worked only in a workspace where codex had
  been installed by some other means (#605).

  A launch that runs codex now provisions it. The binary arrives through the same
  `pixi global install` rung that delivers `gh` and `claude`, as a stage of the
  setup pass, and only on a launch that asked for codex. It is deliberately not
  lent from the host, because the host's `claude` is a 21KB shim and `codex` is
  244MB, which is not a thing to stream over the ssh channel on every cold
  provision. Workspaces that never run codex are unchanged and pay nothing. A
  workspace provisioned before, without codex, pays one pass on its first codex
  launch and says so.

  The login arrives separately, on the session rather than the `up`. Codex has no
  environment variable to authenticate from and `codex login --with-access-token`
  refuses an OAuth access token, so `dl` writes `$CODEX_HOME/auth.json` itself: the
  host's `id_token`, `access_token`, `account_id` and `last_refresh`, with
  `refresh_token` blanked. The host's file is never copied. The refresh token stays
  on the host because a container that refreshed it could rotate the host's own
  ChatGPT login away, which is the same trade the Claude token already makes.
  Nothing is persisted in devpod's workspace environment, so a repo's
  `postCreateCommand` still never sees either login.

  That blank refresh token is also the mark of who wrote the file, so a `codex
  login` made inside a workspace is never overwritten. The cost of not shipping a
  refreshable credential is that a workspace outliving its access token reports a
  refresh failure rather than prompting; another launch replaces it.

  `DEVLAUNCH_NO_CODEX_TOKEN=1` opts out. `$CODEX_HOME` is honoured on both sides the
  way `$CLAUDE_CONFIG_DIR` is, and replaces the default rather than preceding it, so
  a host with two logins cannot silently forward the wrong one. A host that never
  ran `codex login` forwards nothing and the workspace opens anyway; a host signed
  in with an API key has no OAuth tokens to forward and is told so once, naming the
  file and never its contents.

  `aid --gemini` is untouched and still gets neither half: `gemini-cli` is not on
  conda-forge, so there is nothing for the pixi rung to install.

## [0.42.0] - 2026-09-10

### Added

- **A page for the other kind of agent, and a line in `--help` that finds it.**
  `AGENTS.md` is for an agent working *on* devlaunch. Nothing was written for a
  script or an agent harness driving `dl` as a tool, so the contract it depends on
  was real but unstated: `dl <ws> -- <cmd>` returns the command's exit status,
  gives it stdout and stdin, and needs no terminal. A contract nothing states is
  one a refactor cannot see it is breaking. `docs/agents-using-dl.md` states it,
  along with the one thing an orchestrator most needs to know (a workspace is one
  branch, so two agents on one branch share one clone and collide inside it),
  what `--ls --json` guarantees (an array, and the five shapes `unsaved` can
  arrive in, two of which mean "do not delete this"), and which of the three
  deletions to reach for.
  `dl --help` now ends with a four-line pointer to it, spelled as a URL because
  an agent handed the binary out of a pixi environment has no repository to
  resolve a relative path against.
- **The subprocess contract is now pinned by tests.**
  `test/e2e/test_agent_subprocess_contract.py` asks each clause of it of a real
  workspace over pipes, which is a different transport from the pty that
  `test_interactive_session.py` already covers, and `test_agent_contract_doc.py`
  holds the page and the `--help` pointer to still saying what those tests prove.

### Fixed

- **A launch blocked on devpod's workspace lock now clears the orphan holding it
  and connects.** #601 gave that launch a voice: it printed, once, that devpod
  was waiting for another process to let go of the workspace and that `dl <ws>
  kill` in another terminal would clear it. The advice was right and the launch
  still waited for as long as the holder lived, which for a `devpod up`
  reparented to init is until the machine reboots — so the person who read the
  line had to go and act on it by hand, from under fifty-odd devpod log lines
  arriving every five seconds (#602).

  Everything that line told them to do, dl now does. On devpod's lock line the
  launch reaches the same sweep `dl <ws> kill` runs, kills whatever holds the
  workspace that nothing is waiting on, and says what it killed by pid and
  command line. The `up` is neither restarted nor abandoned: devpod's acquire
  polls behind that five-second line, so the *blocked* `up` takes the freed flock
  itself and goes on to build. Measured on a host, it does so within one second.

  What it will not do is as much of the fix as what it will:

  - **A holder somebody is waiting on is never signalled.** The distinction is
    `kill`'s own — a `devpod up` with a live `dl` behind it is somebody's build,
    and taking their workspace to get on with yours is not a repair. Behind one
    of those the launch keeps #601's notice and #601's wait, which are right for
    it.
  - **Nothing is deleted.** `dl <ws> kill` deletes the workspace, because
    somebody typing it has finished with it; somebody typing a launch is asking
    for it. A fully built workspace wedged behind an orphaned `devpod`
    subcommand needs its lock back and nothing else, and deleting it would throw
    away a container and its volumes to fix a lock.
  - **The flock is never unlinked**, devpod's busy marker is never touched, and
    no container is killed. The kernel drops the lock when the holder dies, which
    is why the sweep kills the holder; the marker and the containers belong to
    the build this launch is itself running.

  The notice it used to print has been rewritten, since it now describes work in
  progress rather than homework: it says devpod is waiting and that the wait has
  no deadline, and the line after it says what the sweep found. There are four
  things that line can say, and they are read off both halves of the result
  rather than off "did anything let go" alone: everything cleared, some cleared
  and something still holding, nothing cleared, or nothing on this host holding
  it at all. The third and fourth are findings rather than failures — one names a
  holder to go and deal with, the other says the wait is out of dl's reach.

  Wherever the sweep leaves a holder standing, the line also says what is left to
  do, because those are the cases where dl looked and chose not to act. Behind
  somebody's build that is `dl <ws> kill`, named with what it costs, since it
  deletes the workspace under the build. Behind an orphan that sat through
  SIGKILL it is nobody's command to type: `kill` would fail there for the reason
  the sweep did, that the process is almost certainly another user's, so the line
  says only that user or root can end it. The two kinds are kept apart rather
  than folded together, so a workspace held by one of each is not reported as
  though both were somebody's live work.

  The launch's own `devpod up` is not counted among the holders. It names the
  workspace in its own argv and has a live `dl` behind it, so the sweep's reading
  finds it; it is the process *waiting* for the lock rather than one holding it,
  and counting it made the report name the reader's own launch as the thing it
  was waiting for.

  **Not done here:** `ContainerState::Busy` is still dead data. devpod's status
  parses the word, nothing reads it, so "another process is holding this
  workspace right now" and "it is stopped" still reach a launch as the same
  answer. Acting on it would let a launch heal a round trip earlier, before the
  `up` is attempted. It is its own change and is not in this one.

### Known issues

- **A command killed by a signal comes back as 255, whichever signal it was.**
  `dl <ws> -- <cmd>` passes through the status devpod's ssh server reports, and
  that server reports a signalled remote process as `Process exited with status
  255` without naming the signal. So a caller can tell a signalled command from
  one that exited 42, and cannot tell SIGINT from SIGKILL, or either from a
  command that genuinely exited 255. Measured on a container across SIGINT,
  SIGTERM and SIGKILL; the page says so and says to have the command report its
  own status when the distinction matters.
- **A command's stderr still comes back reformatted by devpod's stream logger**,
  timestamped and ANSI-coloured with a Go source location appended, which is
  what a caller reading a compiler or a test runner cannot parse. The documented
  workaround is to merge inside the container (`dl <ws> -- sh -c 'cmd 2>&1'`).
  `test_stderr_is_the_commands_output_verbatim` is a strict `xfail` of the
  behaviour we want, so fixing the transport turns the suite red and the
  workaround section gets removed in the same change.

## [0.41.0] - 2026-09-10

### Fixed

- **A launch parked on devpod's workspace lock now says so while it waits, and
  names the `kill` that clears it.** devpod's lock acquire is a blocking `flock`
  with no deadline: it logs `Trying to lock workspace …` every five seconds for as
  long as the holder lives, and the usual holder is a `devpod up` that outlived
  the `dl` that started it. `dl <ws> rm` has watched for that line since #484
  and said what it means. A launch ran its `devpod up` as a plain passthrough and
  read nothing, so the same wedge left `dl <ws>`, `up`, `restart`, `recreate`,
  `reset`, `code` and `dotfiles` sitting silent behind devpod's own log (#600).

  The launch now watches the `up`'s output and says, once, that devpod is
  waiting for another process to let go of the workspace and will wait for as
  long as that takes, that `dl <ws> kill` in another terminal clears whatever is
  holding it, and that `kill` deletes the workspace so the launch is typed again
  after it. Every line devpod prints is still forwarded, each to the stream it
  came from, so nothing about the build's output changes.

  Two things underneath moved with it. devpod's logger splits by level, `info`
  to stdout and only `error` and `fatal` to stderr, and the lock line is an
  `info`: the watch `rm` has used since #484 read stderr alone, so it never saw
  the line on a real devpod, and this change's first cut inherited that and
  said nothing against the very orphan the ticket reports. The runner gained a
  spawn that reads both streams, and both `rm` and the launch watch through it.
  And `devpod up` is spawned in a group of its own so a Ctrl-C tears the build
  down with `dl` (#304); the new spawn keeps that group, where the
  stderr-reading one it replaced had been dropping it for every child.

## [0.40.0] - 2026-09-09

### Added

- **A GitHub pull request link goes where a branch name goes.**
  `dl blooop/devlaunch@https://github.com/blooop/devlaunch/pull/579` opens the
  branch that request is on. The link on its own is accepted too, and so is the
  short `owner/repo@#579`. A review request arrives as a link rather than as a
  branch name, and turning one into the other meant opening the page and copying
  a string out of it.

  It resolves to a spec and then stops being a pull request. `dl` asks `gh` which
  branch the head is, rewrites the target into `owner/repo@branch`, prints the
  line saying so, and hands that on; everything downstream is the ordinary branch
  launch, with the same derived id, clone directory, metadata record and `dl --ls`
  row. Launch a branch by its link today and by its name tomorrow and it is one
  workspace, because there is one spec left by the time anything looks. The
  rewrite happens once, in `dispatch`, before any use of the target word, which is
  what stops `dl <pr-link> --rm` resolving differently on the way in and on the
  way out.

  A request from a fork opens the fork, because that is where the branch is:
  checking that branch out of the base repository would find nothing, or find an
  unrelated branch of the same name. The line `dl` prints names the repository it
  picked.

  Three things are refused before anything launches, each for the same reason,
  that the alternative is a wrong workspace rather than an error. A spec naming
  two different repositories (`a/b@https://github.com/c/d/pull/5`) is refused
  rather than resolved either way. A reference with no usable number
  (`.../pull/abc`) is refused as a malformed reference rather than passed on as a
  URL for devpod to fail to clone, which is what made the old failure obscure. And
  a spec `dl` cannot open is refused before anything is cloned. That is two checks
  rather than one character class: the rewritten spec has to read back as the
  triple it was built from, since one that re-reads as a different spec opens the
  wrong workspace instead of failing, and `dl` has to be willing to name a
  workspace after it, which is the stricter of the two. `%` is legal in a git ref
  and legal in `spec`'s branch pattern, so `fix%20thing` passes the round trip and
  is still turned down by `WorkspaceId::new`.

  Two spellings deliberately do not work. A bare `owner/repo@579` stays a branch
  name, because `579` is a legal branch name and someone has one. A GitHub
  Enterprise URL is not recognised, because guessing that an unfamiliar host
  speaks GitHub's API is worse than not matching.

  `gh` is required for this and for nothing else in `dl`. A host without it gets a
  refusal that says to name the branch instead, which is the remedy that needs
  nothing installed. A merged or closed request still resolves, and `dl` says so
  before the checkout, because GitHub deletes the head branch of most merged
  requests and "couldn't find branch" is a confusing way to be told that something
  landed.

  `domain::pull_request` is the pure classification, `clients::gh::pull_request_head`
  the one round trip, and `flows::pull_request` the join, whose whole output is
  another spec.

  `aid` accepts the same three spellings and resolves the reference itself, once,
  before anything else. It has to: it holds the spec in three places `dl` never
  sees, and one of them is a second `dl` run. The banner names the spec, the early
  terminal tab is named after it, and the interactive flow's background boot is
  `dl <spec> up` in a process of its own. Leaving the reference in place looked it
  up twice, and two lookups can answer differently, so a boot could warm one
  workspace while the launch attached to another. `dl::pull_request_spec` is the
  entry point aid reaches that through, and dl's own rewrite then sees an ordinary
  spec and does nothing. It also means the agent's Remote Control session is named
  after the branch rather than after the link somebody pasted.

## [0.39.0] - 2026-09-09

### Fixed

- **A launch cut short between `devpod up` and the end of dl's setup pass left a
  workspace that never got provisioned, and no later launch ever noticed.** The
  `up` finishes, devpod writes its create result, and what runs next is dl's own
  `devpod ssh --command`: the hostname, the terminal title, the onboarding memo,
  `gh` and `claude`. Ctrl-C there and the container is left running with none of
  it. Nothing about that container says so. `devpod status` answers `Running` and
  devpod's create record is complete, which is exactly what the fast attach asks,
  so `dl <workspace>` attaches in one round trip and provisions nothing, and does
  the same on every launch after that. The workspace is permanently half built and
  the recovery is knowing to type `dl <workspace> up`, which nothing says either.
  That is the "sometimes it works" of it: whether you get a whole workspace
  depends on which second the Ctrl-C landed in.

  A pass now writes down that it is running, before its first trip, in
  `${XDG_CACHE_HOME:-~/.cache}/devlaunch/tool-verdicts/<workspace>.pass`, and
  removes it after its last. dl's signal handler `_exit`s without unwinding, so a
  record left standing is the one thing on the host that says a pass was cut
  short, and a launch that finds one runs the pass before it hands over a shell.
  The record carries the same `workspace_result.json` mtime the verdict marker
  does, so one left by a container that has since been rebuilt describes nothing
  standing and is ignored.

  **After the last trip and not the first**, which is most of the fix rather than
  a detail of it. A pass is up to three trips and the probe is the ~1.7s one; the
  lend streams the host's binaries and the install fetches a `claude` of a few
  hundred megabytes. A record closed when the probe answered would be open for the
  window nobody interrupts and shut for the window everybody does. The one outcome
  that leaves it standing is a trip the OS would not make at all, because nothing
  was learned about the container and nothing was done to it.

  It is positive evidence, never the absence of it. A workspace brought up by VS
  Code, by a hand-typed `devpod up`, or by a build older than the record has no
  record either, and those go on attaching in one round trip as before.

## [0.38.0] - 2026-09-09

### Changed

- **`LaunchVerb::Attach` carries a `RemoteCommand` rather than an
  `Option<String>`, and the change is a break for anyone driving
  `devlaunch-core` directly.** The field meant two opposite things depending on
  who filled it: `dl <ws> -- <command>` put words in it whose quoting the host's
  shell had already stripped, and the dotfiles pass put a script in it that it
  had composed itself, `&&` and `$(...)` included. Nothing in the type could tell
  those apart, so the join that turns the first into a command line lived in `dl`
  and the second survived only by nobody joining it. That is the shape 0.37.0
  fixed one instance of.

  `RemoteCommand::Argv(NonEmpty<String>)` and `RemoteCommand::Script(String)` are
  the two senses, and `RemoteCommand::line` is now the only place either becomes a
  command line. A caller passing argv writes `Argv` and a caller passing a script
  writes `Script`; there is no longer a reading to get wrong.

  Two things follow from holding words instead of a line. The program a session
  manager is told about is now exact for argv, where it had to be guessed at by
  splitting on whitespace. And `UnquotableCommand` carries the composed line, so
  the refusal of a command holding a NUL names `echo '<NUL>hi'` where it used to
  name `echo <NUL>hi`: there is no single string the caller gave any more, and the
  line is the thing that could not be made into a shell word. The refusal itself
  is unchanged.

  Nothing about what reaches a workspace changes. Every payload assertion in the
  suite is untouched.

- **A version that is already published is refused before it can be merged.**
  Two branches bumped to the same number and git merged it without a conflict,
  because the same version line on both sides is one edit; the second merge then
  published nothing and said so in the words an ordinary push gets.
  `scripts/version_untaken.py` runs on the pull request, where the two versions
  still differ, and `publish.yml` now separates a re-run over the commit it
  published from a push moving the version onto somebody else's tag.

## [0.37.0] - 2026-09-09

### Fixed

- **`dl <ws> -- <command>` no longer re-splits a quoted argument, and no longer
  runs one as shell.** The words after `--` were rejoined with plain spaces and
  handed to `bash -lc` as a command line, so every space the host's shell had
  already consumed became a separator again. `dl <ws> -- claude 'fix the bug'`
  arrived as four arguments where one was meant. Each word is quoted now
  (`shell::join`), so the remote argv is the argv that was typed.

  Two consequences beyond the splitting, both of them silent. A word holding `#`
  commented out the rest of the line: a supervisor sending
  `claude 'Address the open review on PR #10848 (...)'` reached the agent as the
  single word `Address`, and everything after the `#` -- the whole prompt,
  including every rule it carried -- was discarded by the remote shell before
  `claude` ran. And a word holding `$(...)` or a backtick was *executed*, in a
  workspace that has the forwarded `GH_TOKEN`, which made any text flowing into
  a `dl --` command line (a PR title, a review body) shell code.

  `aid` composed its own line and passed it as one word, which survived only
  because the rejoin was an identity on a single argument. It hands dl argv now
  and quotes nothing itself. The composed payload is byte for byte what it was:
  a bare `NAME=value` needs no quoting, so the assignment-prefix spelling the
  README documents still reaches the shell as one.

  A shell snippet is still asked for by naming a shell -- `dl <ws> -- bash -lc
  'a && b'` -- and that spelling was broken before this too, running `bash -lc a`
  and then `b`. Passing a snippet as a single word no longer works, because a
  single word is now a program name: `dl <ws> -- 'exit 7'` looks for a program
  called `exit 7` and exits 127 where it used to exit 7. The e2e probes were the
  only callers in the tree spelling it that way, and they name `bash -lc` now.
  `dl <ws> -- ""` went from exit 0 to 127 for the same reason.

## [0.36.0] - 2026-09-09

### Fixed

- **A flag before the workspace spec no longer stops tab completion.**
  `aid --codex owner/repo<TAB>` offered nothing at all, and neither did
  `aid --claude`, `aid --gemini` or `dl --devcontainer robot owner/repo<TAB>`.
  The completion script found the spec by counting words from the command, word
  two for the spec and word three for a verb, and neither grammar works that
  way: `parse_aid_args` reads aid's leading flags and calls the first word that
  is not one the spec, and dl is clap, which puts options anywhere among the
  positional words.

  The script now scans the words before the cursor and counts the positional
  ones, stepping over a value option with its value and stopping at `--`, so
  the spec is wherever it actually lands. `dl --rm my-ws<TAB>` completes a
  workspace, `dl --rm my-ws <TAB>` completes a verb, and `aid --codex my-ws`
  completes exactly what `aid my-ws` does, trailing space included.

  That needs a distinction the old guard could not make, since it ended
  completion on any leading `--`: a flag a spec may follow against one that
  ends the line. The table lists the first, three flags for dl and nine for
  aid, and every other flag ends the line. That direction is deliberate and it
  is where the first attempt went wrong: listing the endings instead put ten
  flags in the wrong arm, because the ones nobody thinks to list are all on
  that side. `dl --repos my-workspace` answers "--repos takes no workspace",
  `dl --json my-workspace` is a clap error about the missing `--ls`, and
  `dl --force my-workspace` answers "Unknown workspace '--force'" because a
  leading `--force` is the workspace slot itself. Completing a name onto any of
  those is worse than completing nothing, so the default arm is the refusal.

  Both tables are derived rather than hand-judged, and
  `rust/dl/tests/completion_tables.rs` diffs them: dl's is every flag the
  grammar declares minus clap's `what` group, minus the hidden ones, minus the
  five that need something already on the line, and aid's is the three tables
  `parse_aid_args` reads past.

- **Editing prose under `.devcontainer/` no longer throws away the prebuilt
  container.** Opening this repository with `dl` pulls a published image instead
  of building one, and it had gone back to building. The prebuild tag is a hash
  of the build context, and with a Dockerfile that `COPY`s nothing devpod hashes
  the *whole* context directory -- so the feature's `README.md`, its
  `TROUBLESHOOTING.md`, the host-side `initializeCommand`, and this manifest's
  own comments were all hashed into a tag that is supposed to move only when the
  image would differ. None of the four can reach the image.

  Measured on devpod 0.26.1, amd64, at `4db3427`: one comment line appended to
  `claude-code/README.md` and one to `claude-code/init-host.sh` moved the tag
  from `devpod-5bf7be3e3e7e1b3f4fbb01a9b3ab88e7`, which CI had published and
  every launch pulled, to `devpod-90e9641b9d3661f681e640eeedb3a410`, which
  nothing had ever built. The cost was several minutes per launch, on every
  branch carrying the edit, and the only symptom was that opening a container
  was slow again -- devpod treats an unmatched tag as a cache miss and builds
  locally without complaint.

  `.devcontainer/.dockerignore` is the fix, and the narrowing is checked in both
  directions rather than only the useful one. Prose, the host hook and
  `devcontainer.json` stop moving the tag; the Dockerfile,
  `claude-code/install.sh`, `claude-code/devcontainer-feature.json` and the
  build inputs the manifest declares still do -- `build.cacheFrom` and an added
  feature were both confirmed to move it, since devpod hashes those from the
  parsed config rather than from the file. An exclusion too wide would be the
  worse bug: a launch pulling an image built from a Dockerfile the branch no
  longer has, coming up fine and being the wrong container.

  **One rebuild is still owed.** The `.dockerignore` is itself part of the
  context, so this commit moves the tag once; launches build locally until
  `devcontainer-prebuild.yml` republishes on `main`.

## [0.35.0] - 2026-09-09

### Added

- The local container feature shares `~/.agents/skills` with Codex and mounts
  `~/.claude/shared-skills` read-only. Relative links between the shared roots
  now resolve across host and container usernames, and writes through those
  links cannot modify the host's shared skill bodies. Existing containers need
  recreation to receive the mounts.

### Fixed

- **The feature's own troubleshooting page no longer claims protection it does
  not provide.** `What's Protected (Read-Only)` listed `CLAUDE.md` and
  `settings.json`, both of which are writable from the container and reach the
  host, and a write to `settings.json` is host command execution because it can
  name a hook command inline. The README's equivalent section had been
  corrected; this copy was missed.
- **The documented way to unblock a refused container create now creates every
  directory the create needs.** `bind mount source path does not exist` told the
  reader to make three of the seven mounted directories, so following it left
  the create refused, and to run `echo '{}' > ~/.claude/settings.json`, which
  truncates the settings file of anyone who already had one.

## [0.34.0] - 2026-09-09

### Fixed

- **A forwarded Claude login no longer loses to an empty credentials file.**
  `dl --claude-profile bear <ws>` resolved the profile, forwarded the token as
  `CLAUDE_CODE_OAUTH_TOKEN`, and `claude` asked the operator to log in anyway.
  The devcontainer feature seeded `{}` into `.credentials.json` when the file was
  missing, and Claude Code reads that file before it reads the environment: an
  empty one is not a placeholder, it is a logged-out session, and it wins.

  The stub was invisible for as long as the feature mounted the host's real
  credentials file *over* it, so the bug could only ever appear where the
  forwarded token was the container's only login -- which is the one
  configuration those mounts rule out, since `forwarded_claude` declines to
  forward into a config directory it does not own. It surfaced the moment a
  workspace had its Claude mounts removed, which is what wanting a profile
  requires.

  `.claude.json` went with it, and that half fixed something else. The
  provisioner seeds `{"hasCompletedOnboarding":true}` there and exits early when
  the file exists, so the stub had been suppressing devlaunch's own onboarding
  seed: every container built from this feature met its operator with the trust
  prompt. Claude Code creates the credentials file itself on first use, so
  neither stub had anything to replace it.

- **The ssh agent socket is bound from `$SSH_AUTH_SOCK` rather than from a guess
  at where it lives.** The mount source was `${localEnv:HOME}/.ssh/agent.sock`,
  which is not a path any agent picks by itself: gpg-agent listens on
  `$XDG_RUNTIME_DIR/gnupg/S.gpg-agent.ssh` and `ssh-agent` on a `/tmp/ssh-XXXX`
  mktemp path. On such a host `devpod up` refused the create outright with
  `bind mount source path does not exist`, before the container existed, which
  reads as a broken tool rather than as a manifest naming a path the host never
  had. `init-host.sh` cannot paper over this the way it does for `known_hosts`:
  that one is touched into existence, and there is no touching a socket into
  being an agent.

## [0.33.0] - 2026-09-07

### Fixed

- **`aid --codex` and `aid --gemini` now start in full auto, which only
  `aid --claude` ever did.** The other two ran their CLIs bare, so codex stopped at
  its first approval prompt and gemini at its first tool call: an
  `aid owner/repo fix the bug` opened a workspace, printed a question and waited for
  somebody who had already walked away. The reason for claude's
  `--dangerously-skip-permissions` was never claude-specific. It is that the agent
  is already inside a disposable container holding only this repo, so the per-tool
  prompts buy nothing and stall the run, and that is true of every agent `aid`
  starts.

  One rule, three spellings, because each CLI has its own:

  | Agent | Full-auto flag |
  | --- | --- |
  | `claude` | `--dangerously-skip-permissions`, with `IS_SANDBOX=1` beside it |
  | `codex` | `--dangerously-bypass-approvals-and-sandbox` |
  | `gemini` | `--yolo` |

  **codex gets the bypass and not its `--full-auto`**, which is the trap in this
  change, for two reasons of which the first is the one that matters: `--full-auto`
  still escalates to a person. It is an approval policy plus a sandbox rather than an
  absence of approvals, so an unattended run stops and asks, which is the whole of
  the failure being fixed here. Only `--dangerously-bypass-approvals-and-sandbox`
  sets the policy to never ask. The second reason is the sandbox `--full-auto` keeps:
  workspace-write with the network off, so `gh`, `cargo fetch` and `pip install`
  would fail inside a container that has a network and a checkout the agent is meant
  to be able to push from. The container is already the sandbox; nesting a second one
  inside it subtracts exactly the capabilities `dl` went to the trouble of
  provisioning.

  Held as a rule rather than as three assertions. `every_agent_starts_in_full_auto`
  diffs the *names* it expects against the agent table's keys, so an agent added
  later without a flag breaks a test instead of stopping somebody's unattended run.
  The full-auto table now in `docs/cli.md` is a second hand-maintained copy of that
  fact, so `the_full_auto_section_names_the_flags_each_agent_is_actually_started_with`
  diffs the page against the command devpod receives. Both compare flags as whole
  argv words: every truncation of a flag is a substring of it, and so is every flag
  that merely starts with one, so `--yolo-dry-run` satisfied a substring test while
  asking gemini for the opposite of what the page promised.

  Unchanged: a command you typed yourself. `dl <ws> -- codex` runs codex, exactly as
  written, with nothing added.

## [0.32.0] - 2026-09-04

### Added

- **A launch that attaches to a workspace devpod already has now says how far
  behind its checkout is.** `dl owner/repo@branch` against a running workspace
  runs no git and never has -- that is the decision that makes a hot attach hot --
  so the checkout inside the container is whatever you left there, and nothing
  said so at the moment you were about to conclude something from it. One session
  went the whole way to "this devcontainer boots correctly" against a container
  built before the repository had a `.devcontainer/` at all.

  The line is computed from `dl`'s own clone and reaches no network:

  ```
  Workspace devlaunch-main-3j1t: its checkout is 37 commits behind origin/main as this
  workspace last fetched it, and a launch of a workspace devpod already has fetches
  nothing. Run 'git fetch' inside it, or 'dl <workspace> rm' and launch again, if you
  meant to run against the branch as it is now.
  ```

  **A fetch on attach was the other candidate and would have been the wrong
  trade.** The claim here is deliberately narrow: how the checkout stands against
  the `origin/<branch>` in that clone, of whatever age the last fetch left it. It
  is one `rev-list` against a local repository, single-digit milliseconds beside
  the 0.43s to 0.74s one `devpod status` already costs on the same path, and it
  cannot be wrong about a remote it never asked. Being behind a week-old ref is
  already the whole of what points you at `git fetch` or `rm`.

  Commits of your own are named as yours rather than counted as staleness, and
  four shapes stay silent: a checkout that agrees with its ref, one that is only
  ahead, a workspace whose clone is gone, and `dl <workspace-id>` by bare name,
  which carries no branch to be behind.

- **Every `devpod up` says whether it forwarded dotfiles**, naming the repository
  and script it passed or saying that devpod's context options name none. `dl`
  reads `DOTFILES_URL` from `devpod context options` and from nowhere else -- not
  from the process environment, and not from `~/.devpod/config.yaml`, which it only
  ever stats -- and it used to forward or omit the flags in silence either way.
  That silence is what turned one report of "the dotfiles never landed" into a
  fortnight of three plausible causes and no observation to cut between them. An
  attach that runs no `up` prints neither line, because it asked devpod for
  nothing.

- **`docs/cli.md` now names the cause of `inject agent … exit status 126`.** devpod
  picks its agent binary by globbing `uname -a` for `arm`, and `uname -a` carries
  the container's hostname, so a workspace whose branch contains `alarm`, `warm`,
  `charm`, `swarm`, `harm` or `armature` gets the arm64 agent on an x86 host and a
  launch that dies saying only "not executable". `dl` writes the workspace id into
  that hostname itself, so it is one of the ways the name gets there. The entry
  carries the one-line check, the way to unblock a container that is already in
  that state, and the reason a recreate undoes it. The match itself is devpod's and
  is not fixed here.

### Changed

- **`dl <ws> reset` stopped describing itself as a clean slate.** Its help line and
  the README table said "Clean slate: remove everything, recreate", which reads as
  a promise about the checkout that `reset` does not keep: it passes devpod's
  `--reset`, and the source removal that flag additionally performs applies only to
  a workspace devpod cloned itself, where `dl` hands devpod a local folder. Both
  now say what it does -- recreate the container and its volumes -- and
  `docs/cli.md` and `docs/workspaces.md` gained the sentence that `rm` is the only
  verb which refreshes git state.

### Fixed

- **`dl --prune` reclaims the per-workspace launch locks**, which nothing short
  of `--purge` removing the whole cache directory had ever reached. Two `dl` runs
  launching one workspace serialize on an empty file under
  `<cache>/devlaunch/launch-locks/<workspace-id>.lock`; every workspace ever
  launched left one and no removal path took it away. Measured on one host: 18 of
  26 entries named no workspace `devpod list` still returns, against 8 live
  workspaces, the oldest three weeks old.

  Zero bytes of disk, and still the thing worth fixing. A directory that only
  ever grows is one nobody can read as a description of anything, and "nothing
  devlaunch causes to exist accumulates unreclaimed" is the rule the rest of the
  cleanup contract is written to.

  The precondition is the volumes' precondition, asked of the same listing: no
  workspace `devpod list` returns carries that id, re-asked under the acting
  pass's own second listing so the approved set can shrink between the plan and
  the act and can never grow.

- **Unlinking a lock file is safe now, which it was not before.** Removing an
  `flock`'d file is the self-defeating move: a process holding the old inode
  excludes nobody, while new arrivals lock a fresh file at the same path and walk
  past it, and two `devpod up`s of one workspace run against each other. The rule
  used to be that no lock file is ever deleted, which is what made the leak
  above permanent.

  What replaced the rule is one question asked after every `flock`, on both
  sides: is the path still naming the inode I just locked? An acquisition that
  has lost its file queues again against the live one rather than believing
  itself alone, and a sweep that has lost its file re-opens rather than unlinking
  whatever the path names by then. Both halves are needed. A sweep that only took
  the lock would still have unlinked a live launch's file, because an inode
  somebody else already unlinked has no holders and locking one always succeeds.

  The unlink is then performed while holding the lock, and never queues for it: a
  lock a launch is holding is left standing, reported as held, and reclaimed by
  the next prune. That is not counted as a failure and does not change the exit
  code, because it is the guard working.

  **`--purge` is not the only other unlinker, it is the other unlinker that holds
  no lock.** It removes the cache directory entire, launch locks with it, which is
  what makes "somebody replaced this path" an ordinary event here rather than a
  devlaunch bug, and why the question above is asked every time rather than as a
  belt over a brace.

- **devpod's own per-workspace lock is left alone, deliberately**, and the
  cleanup contract now says so in a table row rather than by omission. The same
  measurement found 70 of 78 stale entries under
  `~/.devpod/contexts/default/locks`. They stay: it is another program's lock,
  taken by processes devlaunch does not run, and the revalidation above is a
  promise devlaunch can only make about a file only devlaunch opens. It is the
  same file `dl <ws> kill` has always been careful never to unlink.

## [0.31.0] - 2026-09-04

### Added

- **`dl --claude-profile <name>` forwards a named Claude login instead of the
  default one**, for the case one credential cannot serve: two accounts on one
  machine, and a workspace that wants the one your host is not signed in to. Profiles
  are directories under `~/.claude-profiles/`, or wherever `CLAUDE_PROFILES_DIR` points,
  each holding the `.credentials.json` a `claude` login writes and each a
  `CLAUDE_CONFIG_DIR` of its own, which is what makes the logins independent.

  **That layout and that variable belong to the tool managing the profiles, and `dl`
  only reads them.** The first version of this invented a devlaunch-shaped root under
  the config directory, which was a third location for one concept and would have asked
  anyone with working profiles to log every account in again somewhere new. There is no
  writer here: creating, seeding and deleting a profile stay with whatever made the
  directory. `DEVLAUNCH_CLAUDE_PROFILES_DIR` still wins over `CLAUDE_PROFILES_DIR`, so a
  scratch run reads its own profiles rather than the real credentials.

  `--claude-profile default` resolves the login you would get anyway and never consults
  a `default/` directory, so a picker has something to select and a recalled line has a
  way to say "not the profile I used last time".

- **`dl --claude-profiles` lists those logins with the account behind each one**, because
  a profile's name is chosen by a person and verified by nothing. A profile called `work`
  holding a personal login reads as correct right up until work is pushed from the wrong
  identity, which is the failure profiles exist to prevent; the name is what you type and
  the account column is what you get. Read from the three fields of `.claude.json` worth
  showing (email, organisation, seat tier), and it distinguishes a profile with no
  credential from one whose state file says nothing.

  **Two names for one directory are one login, not a spare copy of one.** The
  redundancy footnote says "all but one are spare", so a group has to mean separate
  directories you could delete one of. `CLAUDE_CONFIG_DIR=~/.claude-profiles/work`
  makes the `default` row and the `work` row the same directory, the same state file
  and the same account id, and grouping on the id alone named the only login on the
  host; a symlinked profile directory got there the same way, since the walk follows
  symlinks. A directory is now counted once, so both rows are still listed with the
  same account against each and no deletion is advised. `path` is not in the listing,
  which is why nothing on screen let a reader catch this.

  **A profiles directory that cannot be read says so** instead of listing as a host
  with no profiles. Only `NotFound` is silent, because a root nothing has created yet
  is the ordinary state of most hosts; a root that is unreadable, or a plain file where
  the directory should be, told a host with five profiles that it had none.

  **No token is read to build it.** The `authed` column is the credential file's
  existence and never its contents, so a listing has not touched a secret. It is also
  the way to find a profile created and never logged in to, since a launch naming one of
  those refuses.

  It also names the profiles that are **two names for one account**, which is the other
  thing a name cannot tell you: two profiles of one account render identically to two
  colleagues who share an organisation, so the redundant one is invisible exactly where
  you are choosing between them. Grouped on the account's own id and never on a display
  field, since a shared organisation is two people; a profile naming no account joins no
  group, because two blanks are not the same account. Said once per group as a footnote
  rather than per row as a column, because it is a fact about a pair.

  A profile name beginning with a dot is now refused as well as unlisted. A `<root>/*/`
  glob matches no dot-directory, so neither the listing nor the completion would ever
  show one, and a profile you can launch but never see is a trap. That is marginally
  stricter than the `^[A-Za-z0-9._-]+$` the managing tool validates with, and it makes
  the resolver, the listing and the completion agree.

  **A named profile that holds no credential stops the launch, and that refusal is the
  feature.** It does not fall back to the default login. Two accounts on one machine is
  what profiles are for, so a typo that silently forwarded the other one would be worse
  than a launch that fails: the launch you see, and the wrong account you find out about
  later and somewhere else. The name is checked at the boundary as a single directory
  component, so `--claude-profile ../../etc` is refused by the rule rather than becoming
  a traversal that fails later on a read. A leading `.` is refused along with a leading
  `-`, which subsumes `.` and `..` and makes the one sentence a refusal prints true of
  every name it refuses: `.work` was accepted and read from `<root>/.work/` while the
  message said a name "cannot begin with '.' or '-'".

  Read above an exported `CLAUDE_CODE_OAUTH_TOKEN`, unlike `$CLAUDE_CONFIG_DIR`, because
  a profile was typed on this command line for this launch and nothing ambient should
  beat an explicit argument. `DEVLAUNCH_NO_CLAUDE_TOKEN` still comes first: a machine
  that has opted out has no account to choose.

  **Not stored with the workspace**, unlike `--devcontainer`, so no workspace can
  quietly forward an account chosen weeks ago. Profiles live outside everything devlaunch owns
  so `--purge` and `--prune`, which walk devlaunch's cache, were never in reach of a
  login. Completion offers the profiles that exist plus `default`, read off the disk
  rather than the completion cache, because a profile made a minute ago has to complete
  now.

  It is not the claude.ai account a container's `claude` is paired to for Remote
  Control, and it does not weaken the check that leaves a repo's own mounted Claude
  config alone: `Foreign` forwards nothing, profile or no profile. **It does say so,
  though.** That check sits above the profile arm on purpose, and it is reached with a
  profile named on three ordinary paths: a repo whose devcontainer mounts its own Claude
  config, a workspace older than the provisioning record, and `DEVLAUNCH_NO_TOOLS` or a
  probe report that would not parse. A launch that ignored an explicit
  `--claude-profile` in silence there was the same wrong-account-found-out-later outcome
  the refusal exists to prevent, so it warns once and forwards nothing. A launch that
  named no profile stays quiet, since a host that does not use Claude has earned no
  warning. `aid` passes the flag through. A verb that forwards no login says it is
  ignoring it, as `--devcontainer` does; a global command refuses it.

- **A pane's row in [herdr](https://herdr.dev) says which account the agent in it is
  running as**, reported as the display label `profile=<name>`. A profile is chosen per
  launch and forwarded per session, so two tabs side by side can be two different
  accounts with nothing on screen to tell them apart, and the failure that matters here
  is not noticing: work pushed from the wrong identity is found out about later and
  somewhere else. Reported under devlaunch's own source name, so it sits beside herdr's
  labels rather than overwriting one, and cleared rather than left stale when a launch
  forwards the default login. The label is reported before anything that can go wrong
  with the manager's socket, because a launch whose forward never starts still opens a
  session: reporting it last would have cleared a stale label on one path out of five
  and left `profile=work` standing over a session on another account on the other four.

  **A pane opened beside an agent inherits the profile that agent started with.** The
  pane shell already opens in the workspace its tab holds; a workspace is not an account,
  so it read the default login while the agent one pane over ran as another. It is read
  from the agent's own argv rather than from a note kept anywhere, for the reason the
  pane shell keeps nothing: the argv is what is true, and a record would be a second copy
  of it that can go stale. An exact element match, and it stops at a bare `--`, so a
  prompt that contains the words `--claude-profile work` is a prompt.

  **Nothing is inherited across a boundary.** A pane in a tab holding no agent has no
  account to inherit and gets the default login, and the environment of an agent already
  running is fixed at exec, so switching profile reaches the next session and never the
  one on screen.

### Fixed

- **`$CLAUDE_CONFIG_DIR` is now honoured on the host, so a host that has moved its
  Claude configuration forwards its login instead of reporting itself as not logged
  in.** Claude Code reads that variable before `~/.claude`, and the probe `dl` runs
  inside a container has always read it too, because a devcontainer feature may set
  it. Only the host side did not, and the symptom was silent: `claude` in every
  workspace asked for a login while the host was authenticated, with nothing to say
  why, because "no credential file at `~/.claude`" is also the ordinary macOS state
  and so is deliberately not warned about.

  The variable **replaces** `~/.claude` rather than being tried ahead of it, which
  is how Claude Code treats it. Falling back would forward a credential out of a
  directory Claude Code is not reading, and that is the same defect one level down:
  invisible until the host has two logins, at which point it forwards the wrong one.
  An empty value counts as unset, and the value is read as bytes rather than as
  text, so a configuration directory whose name is not valid UTF-8 is opened as
  named instead of being mangled into one that cannot be found. An exported
  `CLAUDE_CODE_OAUTH_TOKEN` still wins over both, so a `dl` inside a workspace keeps
  passing its own token further down, and `DEVLAUNCH_NO_CLAUDE_TOKEN` still beats
  everything.

## [0.29.0] - 2026-09-02

### Added

- **A new pane in a devlaunch tab opens a shell in the same container.** Splitting
  a pane in an `aid` tab used to give you a shell on the host, several namespaces
  away from the container the tab is about; the container was always reachable with
  `dl <ws>`, but nothing told the new pane which workspace. Point
  [herdr](https://herdr.dev)'s `[terminal] default_shell` at the `dl-herdr-shell`
  name `dl --install` now links, and every pane created from then on -- by key, by
  mouse, by `herdr pane split` -- opens in the workspace its tab holds and opens
  your ordinary shell when its tab holds none.

  **Nothing is remembered.** The pane shell reads `HERDR_TAB_ID` out of its own
  environment, asks herdr which panes that tab holds and what each is running, and
  reads the workspace out of `dl`'s own transport argv (`devpod ssh <id>` for a bare
  attach, `ssh <id>.devpod` for a command, which is every `aid`). A note kept
  against a tab id would be smaller and wrong without a floor: a tab whose session
  has exited would go on naming a workspace nobody is in, and every pane opened
  there would land in the wrong container.

  A second name rather than a flag because `default_shell` takes an **executable**,
  not a command string: measured on herdr 0.8.2, a two-word value fails the spawn
  with `ENOENT` naming the whole string as one path, and it fails when a pane is
  created rather than at config load, where `herdr config check` still says
  `config: ok`. The name is a two-line script in `~/.local/bin` that runs
  `dl --herdr-shell`, and it resolves `dl` through `PATH` rather than by absolute
  path -- an absolute path is what `pixi global update` invalidates, and a
  `default_shell` that has gone stale is a pane that will not open at all. The
  script falls through to a shell itself if `dl` cannot be found, for the same
  reason.

  Every failure opens the shell you would have got anyway -- no herdr, no tab, a
  socket that will not answer, an answer that is not JSON, a timeout -- because this
  sits in front of every pane on the machine. A pane with no `HERDR_TAB_ID` spawns
  no herdr and asks nothing. `dl --install` prints the config line and does not
  write it: `~/.config/herdr/config.toml` belongs to herdr.

- **`dl <ws> -- <agent>` now names the agent to a session manager too.** 0.27 gave
  that to `aid` alone, and the docs told you to prefix the variable yourself on a
  plain `dl` line. Now `dl` reads the command it was handed: when the program is an
  agent devlaunch knows by name, the child that carries the session carries
  `HERDR_AGENT=<agent>`, and [herdr](https://herdr.dev) reports the workspace agent
  as idle, working and blocked exactly as it does for `aid`. Both transports carry
  it, which matters because the launch picks the transport: a command goes over
  OpenSSH where devpod has published an alias and as `devpod ssh --command` where
  it has not.

  Reading the command is not the guess 0.27's docs said it would be, with one
  restriction that is the whole design: only a name on the list `dl` and `aid`
  share is written. `dl <ws> -- make test` could as easily export
  `HERDR_AGENT=make`, and that is worse than silence, because a manager would then
  look for detection rules under a label it has never heard of and find none. The
  reading itself steps over leading `NAME=value` assignments, compares the program
  by its last path component, and ignores everything after it.

  Measured against herdr 0.8.2 rather than argued: `dl <ws> -- claude` in a herdr
  pane with nothing exported went from no agent at all to `claude`, idle, and then
  working while the agent worked. The same run confirmed the mechanism 0.27 rests
  on, which no test in either tree can reach: `dl`'s own row carries nothing
  because a `setenv` after start does not rewrite `/proc/<pid>/environ`, and the
  `ssh` child it spawns carries the name. herdr reads a descendant's environment,
  which is what makes the child enough.

  An agent started *inside* the workspace is not covered by this half, and no
  host-side variable could cover it. That case is the next entry.

- **`DEVLAUNCH_HERDR=1` makes an agent started inside a workspace visible too.**
  This is the case that could not be fixed from the host: `dl <ws>` opens a shell,
  the `claude` you type at it is a process in the container, and herdr's own
  documentation says the agent hint "cannot see it if you set it only inside a VM
  or container". So the container reports for itself, over herdr's documented
  socket protocol, and the pane tracks it as idle, working, blocked and released.

  Four things have to be true inside, and the launch arranges all four. The
  manager's socket is forwarded with `ssh -R` over a connection of its own, which
  is what makes it work on a container that has been running for a week and what
  keeps the forward out of the multiplexed master, where devlaunch#549 measured
  that forwards accumulate and are inherited by a later launch that asked for
  none. The herdr binary is lent in, because a general container has no python3,
  no jq, no socat and no nc, which is also why herdr's own Claude Code hook can
  never fire in one: its first act is `command -v python3`. The coordinates travel
  with the socket and binary paths rewritten to the container's. And the hook is
  installed at `/etc/claude-code/managed-settings.json`, which is chosen rather
  than incidental: this repo's devcontainer bind-mounts the host's `~/.claude`, so
  a hook written to `~/.claude/settings.json` from inside would be an edit to the
  user's own machine. A workspace that already holds managed settings `dl` did not
  write keeps them and loses the reporting instead: that file is Claude Code's
  highest-precedence configuration, and whatever policy an image put there is
  worth more than a status indicator.

  Off by default, and the lend plus install happen at most once per workspace per
  version of herdr. A launch with the variable unset spends nothing; a launch with
  it set spends one round trip asking the container what it already has, rather
  than trusting a host-side note about a container that `dl <ws> recreate` may
  have replaced since.

  Every failure costs the reporting and never the session. A locked-down sudo, a
  workspace with no published ssh alias, a forward that cannot bind: each prints
  one line saying agents here will not be visible, and then opens the shell.

  The mechanism is `pane report-agent` and not `pane report-agent-session`, which
  was measured: the second reports a session id for a pane that already has an
  agent and does not establish one, so a container sending only those stays
  invisible. Verified end to end against herdr 0.8.2 -- a pane went from no agent
  at all to `claude` because a `claude -p` run inside the container reported
  through the forwarded socket, with nothing on `dl`'s command line naming an
  agent.

### Fixed

- **`claude` in a workspace no longer opens the first-run wizard in front of a
  working token.** The setup pass now seeds `hasCompletedOnboarding` into a Claude
  config directory that has no `.claude.json` in it at all.

  The forwarded `CLAUDE_CODE_OAUTH_TOKEN` was arriving and was valid the whole
  time. What nobody had measured is that Claude Code asks two questions and only
  one of them is about a credential: before it consults a credential of any kind
  the interactive TUI asks whether first-time setup has been done in this config
  directory, and the only thing it asks is that flag in `.claude.json`. A container
  whose config directory nothing has ever written answers no, so it showed the
  theme picker and then `Select login method` while holding a token that already
  worked.

  **What made it hard to see is that print mode never asks.** In the same
  workspace, in the same second, `dl <ws> -- claude -p "say OK"` answered `OK` and
  the interactive `claude` asked for a login, so "the token is not arriving" and
  "the token is arriving and a wizard is standing in front of it" looked identical
  from the outside and have opposite fixes. Measured against Claude Code 2.1.258 on
  `blooop/rocker`, a repo with no `.devcontainer/` of its own: devpod's fallback
  image gives it a virgin config directory, where a repo whose devcontainer mounts
  `~/.claude` was reading an answer the host had given months ago. That is why this
  looked like it only happened to some repos.

  **Where that file is is not where the config directory is,** and the first
  version of this got it wrong in the way that reports success and changes nothing.
  Claude Code resolves the two halves of its configuration differently, and only one
  defaults into `~/.claude`:

  ```text
  globalConfig: join(CLAUDE_CONFIG_DIR || homedir(), ".claude.json")
  userSettings: join(CLAUDE_CONFIG_DIR || join(homedir(), ".claude"), "settings.json")
  ```

  So the seed goes to `$CLAUDE_CONFIG_DIR/.claude.json` where that is set and
  `$HOME/.claude.json` where it is not, beside the config directory rather than
  inside it. Seeding the directory either way was measured doing nothing at all in a
  container with the variable unset, over a stage reporting `ok`.

  **Only where the file is absent,** which is the whole of the condition and is what
  lets it sit in front of the probe that decides who owns the directory. Merging a
  key into a file that is already there would need JSON in a POSIX shell and would
  be a write over the host's real config, on precisely the mounts the Claude client
  declines to forward over. It records one boolean and carries no secret. There is
  no environment variable that turns the gate off.

  Nothing is ever overwritten, and that is the promise rather than the stronger one.
  A host that points `CLAUDE_CONFIG_DIR` at `~/.claude` has a `.claude.json` in
  there already and it is left alone. A host that does not keeps its config at
  `~/.claude.json`, so its `~/.claude/` holds none, and a container that mounts that
  directory and pins `CLAUDE_CONFIG_DIR` to it gains one, which appears on the host
  too. That is the one boolean, it is what makes `claude` in that container start,
  and the host's own `claude` does not read it.

  A dangling `.claude.json` symlink is not followed: `[ -e ]` resolves the link, so
  a dangling one reads as absent and the redirection behind it creates the target.
  Measured writing the seed outside the directory it was given, at exit 0. The guard
  asks `-L` as well, and the write is create-exclusive so the guard cannot be raced
  by a `postCreate` or a dotfiles apply running beside it.

  Neither opt-out reaches it, and both would be the wrong owner.
  `DEVLAUNCH_NO_TOOLS=1` is about installing tools and this installs none;
  `DEVLAUNCH_NO_CLAUDE_TOKEN=1` says do not put a credential in this container,
  which is a different sentence from "make me answer the theme picker".

- **`aid` no longer leaves the herdr tab unnamed for as long as you take to type
  the prompt.** Naming happens on the launch, and `aid` with no prompt on the line
  does not launch straight away: it boots the workspace in the background and asks
  for the prompt while it does, which is the point of that mode. The tab kept
  whatever it showed before for that whole window, which is exactly the window a
  person is scanning the tab strip to find the pane they are typing into.

  Measured on live herdr 0.8.2, with `dl` and `aid` built from one commit:

  | launch | tab label |
  |---|---|
  | `dl blooop/rocker@nb1` | `rocker@nb1` within 6s |
  | `aid --claude blooop/rocker@nb1 'prompt'` | `rocker@nb1` within 6s |
  | `aid blooop/rocker@nb1` | unchanged for the whole editor window, 40s in |
  | the same tab, after the prompt was submitted | `rocker@nb1` within 6s |

  So `aid` was not broken, it was late, and only in the one mode that waits. It
  names both halves itself now, after the boot spawns and before the banner. The
  boot child cannot do it: its stdout and stderr are a log file, so `naming_gate`
  refuses it a name, and rightly, because an OSC escape written into a log is not a
  title.

  **The name is what the spec says rather than what it resolves to.** The launch's
  title is a fact about the spec that resolved, which costs a record lookup and,
  for an `owner/repo` with no ref, a `git ls-remote` for the default branch; an
  editor may not wait behind either. So `owner/repo@ref` is named `repo@ref` and
  agrees with the launch, `owner/repo` is named `repo` and the launch appends the
  branch, an existing workspace name is its own name, and a path or a source URL is
  not named at all because nothing in the spec text says what it will be called.
  A tab reading `rocker` while you type and `rocker@main` afterwards beats one
  reading `7`.

  The tab and the pane are still never given different answers. `names_for` returns
  both halves, so there is no way to ask a host for half of its answer. It does not
  make the pair unforgeable, and does not need to: both enums are `pub` because the
  sink matches on them, and the only two producers are that function and the launch
  path above it.

  The name is derived through `plan`, which is the parse boundary rather than a
  second reading of one, so a spec `dl` will refuse is not named either. Deriving it
  from `spec::parse` alone named `..` and `-weird` on a tab for a launch that then
  failed with `UnsafeName`, and herdr persists `custom_name`.

## [0.28.0] - 2026-09-02

### Added

- **A `dl` launch inside herdr now names the herdr *tab* after the workspace, not
  just the pane.** Naming the terminal has been one OSC 2 escape since it arrived,
  deliberately: the escape reaches every multiplexer at once where a command reaches
  one, so `dl` writes it and lets whoever owns the pty parse it. herdr parses it and
  keeps it — measured on herdr 0.8.2, `dl rocker@nb1` leaves that pane's
  `terminal_title` reading `rocker@nb1`, unmangled, with claude in the container
  correctly suppressed — and then shows something else. A herdr tab label is a field
  of its own, `custom_name` in herdr's `session.json`, it falls back to the tab
  *number* when unset, and `herdr tab rename` is the only thing that writes it.
  herdr publishes no option that would derive one from a pane title. So the name was
  arriving, being stored, and never displayed.

  **The symptom was a tab that read `4`,** and the reason it took measuring to find
  is that every layer was working. `herdr pane list` had the right name in it the
  whole time.

  **What makes this different from `zellij action rename-tab`,** which the same
  module still declines to call: detection. That argument is that finding out
  whether zellij is there costs a probe, and a probe per launch is not worth a tab
  label. herdr exports `HERDR_TAB_ID` into every pane it spawns, so this costs one
  environment lookup that usually finds nothing and then does nothing.
  `HERDR_BIN_PATH`, exported beside it, is the herdr asked, since the rename lands on
  the socket of the server that owns the pane; a `PATH` lookup for `herdr` is the
  fallback for a herdr too old to export one. The escape is still written and still
  reaches herdr. This is a second target rather than a second mechanism.

  **Stacking is what turned a nicety into a bug.** The escape goes to whichever
  multiplexer owns the pty, and that is the innermost. Under `kitty -> zellij` it
  reached zellij, which took it as the pane title and published
  `<session> | <pane title>` upward, so the workspace name landed in the outer
  terminal — which is what `docs/workspace-tools.md` has always promised. Put herdr
  inside that zellij and the same escape stops one layer further in, and the layers
  that used to display it never see it. Nothing in `dl` changed; a layer was added.
  That is why this reads as a regression on a machine that gained herdr and as
  nothing at all on a machine without it.

  **It is the same feature, so it is the same switch.** `DEVLAUNCH_NO_TITLE=1` turns
  the rename off with the escape and the container's `PS1` line, and a run whose
  stderr is not a terminal renames nothing for the same reason it writes no escape.
  All three go through one gate and one filter, so the tab and the pane cannot be
  given different names and cannot disagree about whether to have one. Best-effort
  throughout: the rename is spawned, never waited on and never reported, because a
  stale tab id, an exited herdr server or a moved binary must not be able to cost
  anyone a workspace, and a herdr that accepts a connection and never answers must
  not be able to hold one hostage. Unlike the escape it sticks, since herdr persists
  `custom_name`.

  `HERDR_TAB_ID` and `HERDR_BIN_PATH` are the second and third herdr-specific words
  in these binaries, after the `HERDR_AGENT` that 0.27.0 added, and they point the
  other way: that one is a name `aid` writes for herdr to read, these are names herdr
  exports for `dl` to read.

## [0.27.0] - 2026-09-01

### Added

- **`aid` now tells a session manager which agent it started.** Every `aid` launch
  that starts an agent exports `HERDR_AGENT=<agent>` for the session, naming
  whichever agent it picked, so [herdr](https://herdr.dev) reports it as idle,
  working or blocked instead of showing nothing at all.

  The gap was narrower than it looked, which is why the fix is this small. A
  manager first decides *which* agent a pane holds, usually from the pane's
  foreground process, and only then matches that agent's rules against the pane's
  screen. Under `aid` the foreground processes are `aid`, `ssh` and two `devpod`s
  with no `claude` anywhere, so the first step failed and took the second with it.
  The second step was never broken: `dl <ws> -- <agent>` pipes the agent's own TUI
  through the pane, so the pane holds the real screen. Only the name was missing.

  Measured on hardware before it was built and again after (blooop/devlaunch#549).
  The variable reaches a manager through the **ssh child**, not through `aid`
  itself: a `setenv` after start does not rewrite `/proc/<pid>/environ`, which the
  kernel fixes at exec, so `aid`'s own row carries nothing and the `ssh` it spawns
  carries `HERDR_AGENT=claude`. herdr walks the pane's foreground processes, which
  is what makes the child enough. The plausible-looking version of this change is
  a silent no-op, so it was checked that way round rather than reasoned about.

  Written on every launch that starts an agent, over whatever the environment
  already held, and without checking whether a manager is running. `aid` is what
  *decides* which agent starts, so a `HERDR_AGENT=codex` left in a profile is
  wrong the moment `aid --claude` runs, and detecting herdr first would be a second
  thing to be wrong about that fails silently. A line that starts no agent, a
  retired spelling `dl` is about to refuse included, writes nothing. Plain `dl`
  writes nothing either: `dl <ws> -- claude` typed by hand is your command, and
  reading an agent back out of a command tail would be a guess.

  `HERDR_AGENT` is herdr's name and the one manager-specific word in either
  binary. Nothing is forwarded into the container: the variable is set on the host,
  for the host process a manager inspects.

## [0.26.0] - 2026-09-01

### Added

- **CI now refuses a pull request that files a new entry inside an already
  released section of this file.** `## [Unreleased]` is a stable heading that a
  release cut renames: it becomes `## [0.25.0] - 2026-08-28`, and a fresh empty
  `[Unreleased]` is inserted above it. A branch cut before that release carries
  its entry anchored by context under the old heading, which is now the release.
  Git sees lines added below a heading that still exists, resolves the merge with
  no conflict, and the pull request reports mergeable with every check green while
  a shipped version quietly grows bullets describing fixes it never contained.

  It is not a lapse of attention. Over one afternoon it happened four times
  independently to three people who did not know of each other, and twice inside a
  single build. Every instance was caught by someone reading the diff, because
  until now there was nothing else that could catch it.

  The rule is that a version section already present on the base branch must be
  byte identical on the branch. Phrased that way it permits the one commit that
  legitimately rewrites this file: a release cut adds a heading that was not there
  and modifies none that was. The tempting phrasing, that the released portion of
  the file is unchanged, is wrong on its own terms rather than merely
  inconvenient, since it fails every release and so would be switched off before
  it ever caught anything.

- **`dl --prune` now reclaims the Docker volumes of workspaces devpod has already
  forgotten.** Deleting a workspace through `dl` has removed its two named volumes
  since devlaunch#325, and the names come from devpod's own record of what it
  substituted, read at delete time and never guessed from a pattern. That leaves
  one hole, and it is the one that was measured: a workspace deleted by a bare
  `devpod delete` outside `dl`, which removes devpod's record and leaves the
  volumes. After that there is nothing on the machine that names them.

  So `dl` keeps its own copy. At the tail of every `up` that completed, it reads
  the same two fields out of the same `workspace_result.json` and writes them to a
  small per workspace file under its cache, beside the tool verdict markers. A
  prune reclaims from those copies, and the whole of what it asks per copy is
  whether any workspace `devpod list` returns carries that id. Where none does,
  the workspace is gone and its volumes are leftovers.

  Nothing is invented at either read, which is the point: every name that reaches
  `docker volume rm` still came out of a substitution devpod performed and wrote
  down. Matching `<basename>-pixi` and `dind-var-lib-docker-<id>` against `docker
  volume ls` stays refused, because the `docker-in-docker` feature writes that
  second name in every devcontainer tool that runs it, so the candidates `dl`
  cannot attribute are exactly the ones belonging to somebody else.

  A copy can still be wrong, in exactly two ways, and neither is answered by
  believing the file. It can name a volume that is already gone, which `docker
  volume rm --force` treats as a success. It can name one something else now
  holds, which Docker refuses with `volume is in use`, reported, nothing removed,
  and the copy kept so the retry is still there. A copy is dropped once, when a
  removal came back removed for a workspace devpod does not list.

  Two things follow. A run pointed at a scratch `XDG_CACHE_HOME` finds no copies,
  so it names no volume and removes none, which is what makes the scratch
  convention safe here by construction. And the 39 orphaned volumes holding 37.28
  GB measured on the reference host are **out of scope and stay**: their records
  died before any of this existed, and no route reaches them that is not the
  pattern above. `docs/cleanup.md` carries the whole of it.

- **`dl --ls` now tells you when the background cache sweep hit trouble.** The
  hourly sweep that keeps your bare clones fresh runs as a detached child with
  nothing attached to its output, so everything it ever had to complain about went
  straight to `/dev/null`: a fetch that could not reach the remote, a clone deleted
  underneath its record, a `git pack-refs` refused by a permissions problem. The
  sweep now writes what happened into `metadata.json` beside that repository's
  freshness stamp, and `dl --ls` prints it under the table:

  ```
  Last cache sweep of blooop/devlaunch: could not pack the refs it fetched: fatal: unable to create 'packed-refs.lock': Permission denied
  ```

  One note per repository, overwritten on every pass that acts on it, so nothing
  accumulates and there is no log to rotate. A pass that goes cleanly clears the
  note, so a machine you have fixed stops complaining on its own; a pass that
  attempted nothing, because the interval had not elapsed or another `dl` run held
  the lock, leaves the last note where it was rather than claiming a sweep it never
  ran. `dl --ls --json` carries the same thing as a `lastSweep` object on the rows
  whose repository has one, added alongside the existing fields and absent
  entirely when there is nothing outstanding. Nothing new is printed on the launch
  path, and a `metadata.json` written by an older `dl` reads exactly as it did.
  [docs/cleanup.md](docs/cleanup.md) has the detail.

- **`dl --prune` reclaims the agent git worktrees stranded inside the clones it
  keeps, and `--force-worktrees` is the one flag that carries one past a
  refusal.** An agent harness working inside a workspace makes its own git
  worktrees under `<clone>/.claude/worktrees/<name>/`, one per task, and nothing
  ever collected them: 72 of them on the reference host, 104.5 GB, about 82% of
  everything under `repos/`. Every one sat inside a clone belonging to a live
  workspace, so the orphan rule not only missed them, it must never fire there.

  The unit is a **site and everything nested inside it**, decided bottom-up and
  conjunctively, so a worktree nested inside one being removed cannot be lost
  with it: the collectable arm of a verdict is reachable only when every nested
  site handed one back. What decides it is a verdict rather than a boolean,
  `Collectable(Proof) | Stands(NonEmpty<Reason>)`, where the proof is a witness
  only a probe that answered can mint and reasons accumulate up the subtree, so
  a site that is both dirty and locked reports both and a parent's line names
  the child that caused it. Dirt is asked per working tree and reachability per
  repository, which closes the clone-level guard's blindness to nested worktrees.

  The metadata operation is `git worktree remove <the path git printed>`, per
  registration, by name, and the clone-wide `git worktree prune` is deleted
  rather than gated: its domain is a directory read at act time, so a
  registration created after the plan was printed was inside its blast radius and
  no plan could name it. Every name the sweep forgets came out of a listing it
  read, the acting pass acts only on units whose registrations the plan named,
  and the forget only ever follows a directory removal that completed.

  **`api::RemovalRefused` changes shape, and it is a break.** It was two arms
  that each named one thing -- `WouldLose` or `CouldNotTell` -- and a clone can
  be both at once: a dirty tree beside a reachability probe that was refused, or
  a nested agent worktree's loss beside the clone's own. Picking one to report
  was telling half the truth. It is now a `workspace_id` and a
  `RemovalGrounds`, which has an arm for each and a third for both.

  `RemovalGrounds` is made of `String`. The standing that decides it stays
  inside `flows` and is rendered at the seam, the way the `--ls --json` payload
  is rendered for the wire, because a promised type carrying
  `agent_worktrees::Standing` would name a type the promise does not include --
  and promising it honestly would pull most of that module's vocabulary into the
  one tier whose worth is being small and stable.

  Gitignored content is deliberately **not** weighed, at either scope. An
  installed `.pixi/envs/default` is ignored content and is what makes these
  directories worth reclaiming at all, so weighing it would have put the whole of
  the reclaim behind `--force-worktrees` -- the flag that also carries past a
  lock and past another repository's worktree. A clone's own ignored bytes have
  never counted either, and one conjunction wants one definition of dirty.
  `docs/cleanup.md` carries the limit with its reason.

  A worktree of a *different* repository nested inside one of ours now stands, is
  reported and is never probed: ownership is a join against this clone's own
  listing, not a reading of the directory's gitfile tail. Before this it was
  offered for removal unopposed, and the reason printed for it was false.

  `dl --ls --size` and `--ls --json`'s `disk` object also name the worktree share
  of a clone's figure, as a part of it and never an addition.

- **`dl --prune` now reclaims the regenerable subtrees inside the agent worktrees
  it is leaving standing.** Most of a full cache is in worktrees that have to
  stay: 18 of the 72 measured on the reference host carried a whole
  `.pixi/envs/default`, about 94.5 GB of the 104.5, and a site that is dirty,
  unpushed or unprovable keeps every byte of it.

  What makes reaching inside one legitimate is what the standing verdict is a
  statement *about*. Every reason a site stands, except a claimant's, is an answer
  about git's account of that site's content, and nothing under `.pixi/envs/` has
  ever been in that account: pixi writes a `.pixi/.gitignore` of `*` and
  `!config.toml`, which puts it outside every index, every status and every commit
  in every clone. The two sets of bytes are disjoint, and a file the installer
  wrote is what separates them. Refusing would have meant a report that says "this
  holds work that exists nowhere else, 0 bytes" and declines to give back 5 GB in
  the same breath.

  The gate is a declaration and not a directory name. It is the Cache Directory
  Tagging Specification's published 43 byte signature at the front of a
  `CACHEDIR.TAG`, written by the program that made the directory. Measured:
  rattler, cargo, uv and pytest write one; `python -m venv` writes none and npm
  writes none anywhere beneath `node_modules`. So a `.venv` is taken or left
  depending on which program made it, and `.pixi` appears nowhere in the
  predicate.

  A tag says regenerable and not by what, so one reader has to answer with the
  thing that re-derives it: pixi's own `conda-meta/pixi` for the environment name,
  then a `pixi.lock` found by walking up inside the worktree whose `environments:`
  map names it. A lock that names the environment restores 5507 of 5507 files in
  0.52 s with every proxy pointed at a dead port, and a stale one restores what
  was there. A lock that is absent, one that no longer names the environment, and
  a tag no reader recognises all stand, are named with their bytes, and the middle
  one gets `pixi clean -e <name>` as its pointer.

  A claim reaches the subtree and an account of content does not. A
  `git worktree lock`, or a repository lock `dl` could not take, pins it; dirty,
  unpushed and unprovable do not, because they were never about these bytes.

  **No new flag.** It rides `--prune`'s own plan and its own `y/N`, which names
  each directory and its size before the question, and the acting pass reads the
  tag, the record and the lockfile again under the lock. Hanging it on
  `--force-worktrees` would have made one flag carry two consents, since that flag
  also carries past a lock and past another repository's worktree. What goes is
  the tagged directory alone, never `.pixi`, which holds `config.toml`.

  `dl --ls` does not cost these, deliberately: weighing one is a full walk of a
  worktree plus a walk of a 12000 file environment, and a derivative is never a
  reason a site stands. `docs/cleanup.md` carries the whole of it.

### Changed

- **`dl --ls --json` asks its `devpod status` round trips together, and `Runner`
  now requires `Sync`.** The `--json` is the whole of which command this is about:
  the human table `dl --ls` prints has no state column and costs one `devpod list`
  and nothing per row. The document is the surface carrying a `state` for every
  workspace, and `devpod list` does not answer that, so the document asks devpod
  about every workspace in it, including the ones devlaunch did not make. Those
  trips are required and none has been removed. What the document no longer does
  is wait for each answer before asking the next question: nothing devpod says
  about one workspace changes what is asked about another. They go out in batches
  of eight, so a forty workspace
  machine pays five batches rather than forty trips end to end. The number of
  trips is unchanged, which is why the test that pins that cost reads exactly as
  before.

  Measured against real devpod on one docker host: ten workspaces went from 5.13s
  to 1.40s. That is about 3.7x rather than the 8x the width suggests, because a
  trip costs about 38% more when eight of them are in flight (0.465s alone against
  0.641s in a batch). `docs/performance.md` carries the per-chunk figures.

  **The seam change is the part with consequences beyond this repository.**
  `devlaunch_runner::Runner` gains `Sync` as a supertrait, which is what lets one
  `&dyn Runner` be handed to several threads. Any out-of-tree implementation
  holding a `RefCell`, `Rc` or `Cell` no longer compiles. In tree it cost
  nothing: `ProcessRunner` is a unit struct, and three test wrappers took the
  change from `RefCell` to `Mutex` that a shared recorder wants anyway. The
  alternative, a `Sync` bound written at each call site that needs one, was
  rejected because it puts the requirement in the callers rather than in the
  contract and so permits an implementation that satisfies some callers and not
  others. One row of `devlaunch-runner/public-api.txt` moves.

  `devlaunch-core/public-api.api.txt` does not move at all, and that is the part
  to read twice rather than the reassurance it looks like. The promised tier hands
  out `CommandContext::new(&'r dyn Runner)`, `ColdPath::new`, `Refresh::ask` and
  `Provision::provision_tools`, and every one of them names a `dyn Runner` that
  has just narrowed to `dyn Runner + Sync`. They render exactly as before, so the
  promised contract tightened without a single row changing. The snapshot guards
  compare rendered rows and cannot see a supertrait reach the promised surface
  through a `dyn` it names, which is why this paragraph is the migration note and
  the diff is not.

  A timing document for `dl --ls --json` reports smaller `devpod-up` **stage**
  seconds as a result, since that stage is now the wall time of the batch loop
  rather than the sum of the per-row status times. The spans themselves, and their
  count, are unchanged, so the stage now reports less than the spans inside it add
  up to.

- **A workspace id is derived once, and the three signatures that had a triple in
  hand stopped flattening it into loose strings.** `WorkspaceId::value()` ran the
  whole derivation on every call — a SHA-256 over the triple, three slug passes
  and the truncation budget — and a single launch asks for it several times, at
  every layer it hands the id down through. The derivation now runs at the parse,
  where the triple is validated, and `value()` lends out what it already has. It
  answers `&str` rather than `String` for that reason, which is the one row that
  moves in the `cargo public-api` snapshots.

  What that buys is not the arithmetic. `clone_dir`, `WorktreeInfo::new` and
  `lifecycle::resolve_known_workspace` each took a triple and its derived id as
  three or four separate strings, and each of them permitted a disagreement that
  nothing checked: a clone directory filed under one repository whose leaf is
  another repository's id, a `metadata.json` record whose stored triple and stored
  id are about two different workspaces, and a notice reading "addressing
  `<recorded>` instead of `<derived>` for `<owner>/<repo>@<branch>`" in which the
  derived id is not one that triple derives. All three take the parsed
  `WorkspaceId` now, so the disagreement is not expressible and an unvalidated
  string does not satisfy them.

  The record whose halves disagree is real, though — the derivation moved once and
  `metadata.json` still holds records written under the old one, which is the
  state the collision guard and the recorded-id fallback both exist to handle — so
  there is a test-only constructor named for exactly that, and production reads
  such a record off disk or not at all.

  Deliberately no `Deref<Target = str>` on the type. It would let a validated
  triple be spent as a plain string by coercion at every call site that takes one,
  which is the erasure this change is undoing.

- **`flows::lifecycle` is thirteen modules instead of one 9,000-line file.** It
  held five unrelated commands — stop, delete, purge, prune, reconcile — plus the
  refresh latch, the fetch sweep and the on-disk placement rules that serve the
  launch path rather than any of them, and it carried thirteen banner comments
  marking exactly where the modules were. None of them had ever been made into
  one. The cut follows those banners, and the file that remains is a table of
  contents: documentation, the module declarations, and the re-exports that keep
  every `flows::lifecycle::Thing` path where callers already had it.

  Nothing else moved, and the evidence is that nothing else moved. All three
  `cargo public-api` snapshots are byte identical across the split, because the
  members are private modules and the re-exports are what is public, so there is
  still exactly one path to each of these types. Every hunk in a reassembly of the
  new modules against the old file is a `pub(super)` keyword or the line rewrap
  that keyword caused: `pub(super)` is the visibility these items already had,
  since the module they were private to was the whole family.

  A guard keeps the shape. It fails if the root grows a body of its own, which is
  the only road back to one file, and if any one member grows past a third of the
  family, which is the same file under a longer name.

- **A workspace gets one reusable OpenSSH connection instead of a new one per
  run.** `dl <ws> -- <cmd>` typed at a terminal has gone into the container over
  OpenSSH since M3, through the host alias `devpod up` publishes. It just opened a
  fresh connection every time, and connection setup is nearly the whole cost of
  that trip. It now carries `ControlMaster=auto`, a derived `ControlPath` and
  `ControlPersist=60`: the first trip into a live workspace opens a master, every
  trip for the next minute joins it, and nothing pre-warms anything, so `dl` starts
  no process it did not start before.

  Two savings, and one caveat that belongs on both numbers. Measured on a loaded
  host (load average 21 throughout, so the absolute seconds sit two to three times
  above a quiet machine and only the ratio travels): a fresh `ssh -t` cost 2590ms
  to 3140ms against a reused 16ms to 28ms, about 100x. That is most of two seconds
  off every repeat command into a workspace that is already up, and nothing at all
  off a first launch into a cold one. The second saving is the one that is not a
  stopwatch reading: trips that are not multiplexed serialize on a per workspace
  lock, so eight commands fired at one workspace at once used to finish over a 9.9s
  to 23.9s staircase, where eight over one master all finished at 8.02s. A fleet of
  agents attaching to one workspace is this repository's own daily shape.

  The socket path is derived, and its digest covers the host alias, the `SendEnv`
  permit list and `$SSH_AUTH_SOCK`. That is load bearing rather than tidy: a master
  filters `SendEnv` against **its own** permit list, in silence, at exit 0, so
  without it a master opened by a run with no GitHub token would hand the next run
  an empty `GH_TOKEN` and an unauthenticated `gh` with nothing anywhere to say so.
  A run whose permit list differs from the master's cannot find that master, so the
  mismatch has nowhere to happen. The sockets live under `ssh-control` in `dl`'s
  own cache directory, in a directory this user alone can read, and `dl --purge`
  takes them with everything else. A socket path too long for a unix socket, or a
  directory `dl` cannot create, means the session runs unmultiplexed rather than
  failing. [docs/performance.md](docs/performance.md) has the rest.

- **`dl --purge` names where each surviving workspace came from.** The list of
  workspaces a purge is leaving standing printed ids and nothing else, and an id
  is the one thing you cannot decide on: `pythontemplate` reads exactly the same
  whether it is a `dl <git-url>` of yours, a `dl ./project` whose checkout you
  care about, or something another tool made. Each line now carries the source
  beside the id, the same string `dl --ls` shows in its `SOURCE` column.

  The block also says what removing the cache costs the workspaces that stay.
  They keep working, but a clone an older `dl` placed outside the cache, under the
  retired `worktree.repos_dir` key, is named only by a record inside the cache
  that is about to go: after the purge, `dl <workspace> rm` deletes the workspace
  and leaves that directory standing with nothing on the machine pointing at it.
  Removing such a workspace first is what takes its clone with it. The copy of
  their volume names goes the same way, so a survivor deleted with a bare `devpod
  delete` after a purge leaves volumes nothing can reclaim, where `dl --prune`
  would have. `--purge` also reports a `config.toml` that still sets that key now,
  which is the only mention a stranded tree gets when no workspace opens it any
  more.

- **A removal on the promised surface cannot skip the unsaved-work guard, because
  there is nothing left to skip it with.** `devlaunch_core::api` promised
  `workspace_delete`, which is the delete *without* the guard, and the probe and the
  guard that make it safe were two further exported functions the caller had to run
  first, in the right order, with the right arguments. The sequence lived in the `dl`
  binary, so nothing outside `dl` could reuse it and nothing held `dl` to it: a second
  consumer following the promise exactly would delete a clone holding the only copy of
  somebody's afternoon.

  The three are one `lifecycle::workspace_remove` now — probe, guard, name the
  volumes, delete, remove the clone, in that order — and `guard_removal`,
  `unsaved_work_in` and the raw delete are `pub(crate)`. `api::workspace_delete` is
  gone rather than kept beside the new call, which is a breaking change to the frozen
  surface (#251 §7) and the right weight: an unguarded delete is unrepresentable
  instead of documented. `api` also gained what a caller needs to *call* the removal
  and read its answer, and `DeleteOutcome` is `RemoveOutcome`, with a `Refused` arm
  beside the two it had. Which of the three removals is being asked for — `rm`,
  `rm --force`, `kill` — travels as one `Removal` value rather than four flags a
  caller assembles; it lived in the binary before. No change to what `dl` prints or
  when.

- **`devlaunch_core::api` can now build a launcher, not just name one.** The two
  implementations that decide whether a launch can go cold at all lived in the `dl`
  binary: the one that opens devlaunch's records (config, `metadata.json`, the cache
  migration, the clone manager) and the one that lends the host's tools into a
  container. Both are core types plumbed together, and both are now in core, as
  `flows::launch::ColdPath` and `flows::launch::ToolProvisioning`. What kept them in
  the binary was where their events were *printed*, so each now takes an event sink
  as a constructor argument and `dl` supplies the printer and the words. The records
  themselves moved with them, to a new `flows::records`.

  `api` re-exports every one of `Launch::new`'s parameter types as a result. Five of
  the seven used to live outside it, so a second consumer could name the launcher and
  had nothing to hand it. No behaviour changes: the same notices are said, in the same
  order, in the same words.

- **`ColdRefused` is a sum over the reasons rather than a rendered sentence.** It
  carried `reason: String`, which was the one place `dl`'s own prose travelled back
  *through* core, and the move above made that untenable: core would have had to write
  the words. It is now `Startup(StartupError)` or `NoColdPath`, and `dl` renders each
  arm. `domain::config::ConfigError` became clonable and comparable for the same
  reason, its OS side spelled as `OsFailure` the way `MetadataError`'s already was.
  The sentences a user sees are unchanged, and are held to that rather than inspected:
  every arm is asserted against the exact line it used to arrive already rendered
  with, and a real run whose records will not open is judged from outside the binary.

- **One writer spells `dl --ls --json` and `metadata.json` now, not two.** Both
  are `json.dumps(..., indent=2)` documents that have to agree with the Python
  build byte for byte, and each was produced by a hundred-line formatter of its
  own: the same nine layout methods forwarded to `serde_json`'s pretty printer,
  and the same `ensure_ascii` loop, in two files that had to stay
  character-for-character equal without anything holding them there. What that
  cost is on the record directly above this entry, since the escaping gate was
  wrong about DEL in both copies and closing it meant closing it twice. `dl` now
  calls core's, and the tree has one indented spelling.

  Nothing about either document moves. The pins on `--ls --json` are the same
  assertions against the same call they were written against, with the formatter
  behind them deleted rather than edited: the shaped listing, the empty document,
  an emoji as its surrogate pair, DEL, and the whole of ASCII against the line
  `json.dumps` printed for it. `wf` parses that document, so the bar was
  byte-identity and not equivalence.

- **The frozen-API snapshot now covers the promised types' behaviour, not just their
  names (#352).** `cargo public-api` renders inherent methods and trait impls at a
  type's canonical path only, never at the path it is re-exported under, so
  `api::Launch::run` was rendered `flows::launch::Launch::run` and a filter matching
  the `api` path could not see it. `public-api.api.txt` held 182 rows and not one
  `::new(` or `::run(`, which means renaming `Launch::run` left the file that exists
  to catch exactly that byte-identical. Measured, not inferred: the rename was done
  and the file did not move.

  The classifier now reads the `api` module's own re-exports, resolves each back to
  the path it names, and claims that item's rows too. 631 rows moved from
  `public-api.rest.txt` to `public-api.api.txt`, none appeared from nowhere, and the
  same rename now diffs the promise file. Two things follow for a reader of these
  files. Most of the promise file is written at `flows::` and `domain::` paths now,
  and that is the promise rather than strays. And moving a promised type between
  modules churns it, which is the price of the guard working at all.

  What the widened classifier still does not reach is written down as a number
  rather than as an example, because the example was doing the work of the number.
  Every place describing the promise file named `flows::launch::Launched` and
  stopped, which reads as one type; the residual is 39 types owning over six
  hundred rows in `public-api.rest.txt`, and one of them is
  `DevcontainerRefError`, the error type of `api::resolve_devcontainer_ref`,
  whose own row is in the promise file at the `api` path. Rename a variant of it
  and every consumer matching on it breaks while the only diff is in the file the
  docs call freely regenerated. `scripts/public-api-snapshots.sh
  --print-residual` lists them from the checked-in snapshots with no toolchain,
  and `test/test_public_api_snapshots_doc.py` holds the count in all three
  descriptions to what it prints, so the sentence goes red rather than stale.

### Fixed

- **A captured command no longer pays the drain grace twice.** When a command
  exits while a descendant it forked still holds the pipes open, `dl` waits a
  short grace for the last of the output rather than waiting for an end of file
  that is never coming. That grace was charged per pipe and the two pipes were
  drained one after the other, so a single stuck descendant, which holds stdout
  and stderr together, cost 1s of dead waiting on a 500ms grace. It is now one
  deadline shared by both drains, so the grace bounds the drain. Nothing is given
  up by sharing it: both drains start before the wait for the command does, so
  both have had the same grace to finish in. The shape used to be an occasional
  `git fetch` over ssh; with a connection master now open on `dl`'s own hottest
  path it is the common one.

- **A commit that only an unpushed local tag reaches is no longer read as nothing
  to lose.** The delete guard asks what a clone holds that exists nowhere else,
  and it excluded `refs/tags/*` from the question outright, because a tag your
  remote carries on a branch it no longer has would otherwise read as hundreds of
  unpushed commits on every clone of that repository, forever. That exclusion was
  right about the case it was written for and silently wrong about its neighbour:
  tag before a rewrite, move the branch off the tag, and the commit under
  `backup-before-rebase` exists in exactly one place on earth while `dl rm`
  deletes the clone without asking and `dl --prune` without printing.

  Nothing inside a clone can tell those two apart, because no remote-tracking ref
  carries a tag: `refs/tags/` holds no mark saying which name arrived in a fetch.
  What knows is the bare mirror `dl` keeps under `repos/<owner>/<repo>/.bare`,
  which fetches tags forced and pruned and is what every workspace clone is made
  from. So the guard compares the two. A tag the mirror holds at the same object
  came off the remote and still costs nothing; a tag it has not got, or holds at
  another object, was typed here, and the commits only that tag reaches are
  counted like any other unpushed work. A local tag pointing at a commit the
  remote already has is asked about and counts for nothing, which is the whole
  point of asking rather than counting.

  No network, one extra local `for-each-ref` per clone, and none at all for a
  repository with no tags. Where there is no mirror to ask, every tag counts,
  which keeps the clone: a clone kept costs disk, and the other direction costs
  the only copy of somebody's work. [docs/cleanup.md](docs/cleanup.md) has the
  table.

  **And where a tag is the reason, the refusal now names it**, because "push or
  commit it" is advice you have already taken for a commit that is under a tag:
  `holds 1 unpushed commit(s), 1 reachable only from local tag(s)
  (backup-before-rebase)`. Both counts, since the smaller one is how much of the
  refusal pushing cannot clear. It matters in the case where the mirror is merely
  *behind* the remote, which is otherwise baffling: a release you did push, on a
  branch that has since gone, reads as unpushed until the next sweep, and now the
  name in the message is the thing that tells you so. A commit on a branch is not
  blamed on a tag, and a tag reaching nothing a branch does not reach is named
  nowhere.

- **Sixty-six citations that pointed at nothing now point at something, and a
  guard keeps it that way.** Comments across `rust/` name the test that pins the
  behaviour they describe, which is most of what makes them worth reading.
  Retiring the Python implementation (#267) deleted about forty of the files
  those names referred to, in one commit, and the names stayed. A pointer into
  nothing is worse than no pointer: it still reads as evidence, so the reader
  goes looking and cannot tell whether the guard moved, was renamed, or never
  existed.

  Every one of them now names a suite that retired rather than a file to open,
  and says so, in the form the surviving comments had already settled on. Two
  were not merely stale but false. The bench workflow told a reader that a named
  Python spawn-count guard "keeps the gating role" in `ci.yml`, when the counts
  it meant have been argv assertions in the cargo suite since the port; and the
  divergence table's row 30 claimed two pins it no longer has, an allowance in
  the parity harness's case list and a set of `suffix_verb` tests, the first
  retired with the harness and the second deleted with the behaviour itself. That
  row is superseded, so nothing pins it, and it now says so.

  `test/test_citations_resolve.py` is what stops it happening again: a token
  spelled the way a Python test file is spelled has to resolve to a file, a path
  as written and a bare name against the test tree. `CHANGELOG.md` and
  `docs/rust-port-scope.md` are out of scope, being records of what was true when
  they were written.

- **Eight tests that CI was not running.** The Rust job names its test suites one
  step at a time, which buys real things: a per-suite timeout, so a wedged binary
  fails its own short step instead of holding the runner until it loses contact,
  and a step title that names the culprit even when the runner dies before it can
  upload logs. What it costs is that the list, rather than the workspace, decides
  what runs. A test binary nobody wrote a step for is compiled by the build step
  and run by nothing, and no tick anywhere goes red to say so.

  That had happened twice. `devlaunch-test-support` came off the list once and was
  put back with a note about it; `dl`'s `picker` and `terminal` suites were still
  off it, eight tests, one of them the test written to prove the terminal-restore
  fix in this same release. The one test standing behind that repair had never run
  in CI.

  So the job now runs `cargo test --workspace` after the named steps. The list
  stays, because the list is what triage reads; the workspace is what decides. It
  costs 72 seconds, taking the job from 2:13 to 3:19 against a bound of thirty
  minutes. A guard in the test suite holds both halves in place, and a second one
  holds every job in the workflow to a timeout: three had none, among them the job
  that polls a remote API in a sleep loop.

- **The JSON writers now escape DEL, as CPython does.** `metadata.json`,
  `completions.json` and `dl --ls --json` are all written to agree byte for byte
  with what the Python build wrote, and one character disagreed: `U+007F`. The
  escaper's gate was `is_ascii()` where CPython's is `' '` through `'~'`, so DEL
  went out as a raw byte where `json.dumps` writes the six characters `\u007f`.
  It is the only non-printable ASCII character serde hands to the escaper instead
  of escaping itself, which is how it stayed wrong through three copies of the
  loop.
  No branch name can carry a DEL (git rejects control characters in ref names),
  so nothing in the wild hit it going out. Coming back in did: the metadata loader
  parses and re-encodes, so a `metadata.json` written by the Python build with an
  escaped DEL in it re-saved as a raw byte, quietly breaking the round-trip the
  file's own contract asserts. That load-and-re-save is now pinned on a real file,
  and each of the three writers is pinned against the line `json.dumps` printed
  for every ASCII character at once, which says the same thing in the other
  direction too: nothing in `' '..'~'` is escaped that Python leaves bare.

- **`--force`'s placement rule is now held over the whole argument space rather
  than over the lines somebody thought to list.** The grammar decides whether a
  `--force` is the modifier or a word in the workspace slot by counting its
  position, and that reading was covered by hand-written examples that between
  them never once named `rm` or `rme`, which are the only two verbs a misplaced
  `--force` could actually destroy something with. A single test now walks every ordering
  of every subset of `{workspace, rm, rme, --force, --rm}` through the grammar and
  checks each one against the rule as Python stated it, so an ordering nobody
  thought of is covered by construction.
  **The slot is now counted over the words of the line rather than over its
  tokens**, which is the one behaviour change and closes the leading half of the
  same defect. A flag clap has consumed is gone from the words and still sitting in
  argv, so counting tokens shifted every slot up by one: `dl <flag> ws --force rm`
  read the verb-slot `--force` as trailing and force-deleted `ws`, where
  `dl ws --force rm` refuses. No spelling of `<flag>` existed, but only because five
  unrelated rules each happened to refuse or strip one first, and `aid` hands `dl`
  every leading `-` word it is given without knowing what any of them mean. A slot
  is a place a word goes, so it is words that are counted. Every line anybody can
  type today reads exactly as it did.
  It turned up one thing that was believed and is not true: clap's two-word cap on
  the positionals holds only while the words are contiguous. `dl a b c` is refused,
  but `dl a b --force c` opens a second occurrence and hands the grammar three
  words. Nothing forced escapes through it, because the third word is refused
  first, but it is that refusal doing the work and not the cap.

- **The devpod conformance corpus can no longer lose a row quietly.** The corpus
  is the one place the two fake devpods' expectations live, and its guard checked
  that certain flag *names* appeared somewhere across all rows. That let a row be
  deleted with every suite green, the regression row for the `delete
  --ignore-not-found` drift included, because a sibling row still mentioned the
  flag. Rows now carry a stable id and both drivers hold the roll call of ids they
  expect, so a missing row fails by name on both sides. Two more holes closed
  with it: the check that every row says how it was verified ran on the Rust side
  alone, so a corpus edited from the Python side could drop a provenance line
  unnoticed, and the tables saying which devpod flags take a value were written
  out once per fake with nothing comparing them. Those tables are one shared file
  now, the way the corpus is, so the two fakes cannot hold different ones at all,
  and each driver checks the fake it drives against it. Seven of the eight rows
  that read `unverified` are measured, against a workspace provisioned to run
  them; the eighth says plainly which half of it was measured and which was not.

- **Two branches that derive the same workspace id are no longer quietly given
  the same workspace.** A workspace id is `<repo-slug>-<ref-slug>-<suffix>`, and
  only the four-character suffix makes it unique: the owner is not in the readable
  half at all, `feature/auth` and `feature-auth` slug to one string, and a long ref
  loses its tail to the 47-character cap. Two branches whose ids do land on the
  same string share one clone directory and one devpod workspace, because devpod
  names workspaces globally rather than per repository.

  What that looked like: the second one attached to the first one's container and
  said nothing. You got somebody else's checkout, from a command that had no
  reason to look wrong, and a later `dl <ws> rm` on either of them deleted a clone
  the other still claimed. Rare, roughly one in thirty-seven thousand across ten
  near-identical branches in one repository, and the kind of rare that costs a day
  when it happens.

  `dl` now checks before it asks devpod anything, and refuses:

  ```
  Workspace id 'devlaunch-release-999999999999999999999911-dq8q' is already held by
  'blooop/devlaunch@release/999999999999999999999911630'. Launching
  'blooop/devlaunch@release/999999999999999999999911783' under it would put both
  in one clone directory and one container, so each would open the other's
  checkout and 'dl <ws> rm' on either would delete work the other still owns.
  Rename one of the two branches and launch it again.
  ```

  Two spellings of one repository are not a collision: `NVIDIA/cuda-samples` and
  `nvidia/cuda-samples` derive one id on purpose, and the check compares triples by
  the same rule the id is derived under, so the second spelling still opens the
  workspace you already have. Refs stay case-sensitive, because `Main` and `main`
  really are two branches.

  The check reads the records `dl` already keeps, so it needs no round trip and
  nothing new on disk, and it fails open in every direction: a record whose branch
  is not a legal ref is skipped, a `metadata.json` that cannot be read means "no
  collision" rather than an error, and a launch that matches its own record
  attaches exactly as it did before. Reading the records on the warm attach path
  takes no lock, runs no migration and writes nothing, so the attach costs what it
  cost before.

  The same hole in the schema 2 to 3 migration is closed with it: two records that
  derived one destination both ended up owning it, because the guard against
  adopting another record's clone only knew the paths records pointed at before
  the run started.

## [0.25.0] - 2026-08-28

### Fixed

- **A cache whose default branch was deleted upstream no longer records the dead
  name.** A bare clone remembers the default branch it was cloned with, in its
  `HEAD` symref, and nothing repoints it afterwards: `dl` has never written a
  bare's `HEAD`. So a repository that renamed `master` to `main` leaves the cache
  pointing at `refs/heads/master` long after the prune that deleted the ref, and
  `git symbolic-ref HEAD` keeps answering `master`, exit 0, because a symbolic ref
  is a name rather than a branch.

  The reading now checks that the name is a ref the clone really has, and treats a
  name that is not as it treats a refusal: ask the next probe. The cost is one
  local `show-ref` per clone or adopt, and what it buys is that no default branch
  `dl` records was read off a ref that is not there. It bit hardest on the adopt
  path, which rebuilds a record by reading the clone: delete `metadata.json` and
  the dead branch was written straight back, with every fallback that would have
  answered correctly sitting unreachable behind it.

- **A session that dies badly no longer takes your terminal with it.** A terminal
  is not only a stream: a full screen program switches modes on in the emulator for
  its own use, the kitty keyboard protocol, bracketed paste, mouse reporting, the
  alternate screen, and undoes them on the way out. One that is *killed* never
  gets to, and those modes live in the emulator rather than in the connection, so
  nothing between the program and the glass undoes them.

  That is what you were seeing when a container went away underneath a live
  session. devpod says `error tunneling to container: exit status 137`, the agent
  inside dies unceremoniously, and what is left behind is baffling rather than
  obviously broken: ssh restores the tty settings on its way out, so the shell
  still echoes and still edits lines, and yet Ctrl-C does nothing and ordinary keys
  print things like `9;133u` at the prompt. Those are kitty keyboard protocol key
  reports, still switched on. Ctrl-C is one of them, arriving as an escape sequence
  instead of as the byte that raises SIGINT.

  `dl` is the last process holding that terminal, so `dl` now repairs it. Every
  session ends with a short restore written to the terminal, over either transport,
  and the interrupt handler writes the same thing before it exits. It goes out
  after a clean session too, because ssh's exit status does not say whether the far
  end cleaned up after itself, and that costs nothing: every sequence in it is
  chosen for doing nothing when the mode it names is already off. Nothing is
  written when `dl`'s own output is not a terminal, so `dl <ws> -- ls > files.txt`
  keeps its output free of escape sequences.
  [docs/cli.md](docs/cli.md) has the detail, including the one sequence that is
  deliberately not in the set.

## [0.24.0] - 2026-08-28

### Changed

- **`dl <ws> kill` deletes the workspace it just unwedged.** The sweep and the
  `rm` typed after it were never independently useful: clearing the lock is
  precisely what lets a `devpod delete` through, and a workspace wedged badly
  enough to need the hammer is one you are throwing away. So `kill` now ends in the
  `rm` verb's delete.

  **And that delete neither refuses nor waits, which is what the word is for.**
  There is no `dl <ws> kill --force`, because the guard would refuse in exactly the
  case the verb exists for: a wedged workspace's clone is dirty almost by
  construction, since whatever wedged it interrupted the work going on in it. So
  the guard still runs and its finding is *reported* rather than acted on, and the
  line naming what is about to be destroyed is printed before the delete rather
  than after it. `rm` is untouched and remains the happy path, guard, `--force` and
  all. Alongside that, `kill`'s call passes devpod's own `--force`, so a workspace
  whose container devpod can no longer reach is deleted rather than refused, and it
  is the one delete in dl that carries a deadline, so a holder arriving between the
  sweep and the delete cannot put the verb back into the lock loop it was typed to
  escape. If that deadline fires, dl says the workspace and its clone are still
  there and that running `kill` again picks up where it stopped.

  **What withholds the delete is a holder the sweep could not clear**, which is a
  question about the host rather than about what the sweep managed to signal. A
  live `devpod up` is one: the sweep spares somebody's build on purpose, along with
  its containers and its busy marker, and a delete over it would undo all three.
  A process with nothing waiting on it is the other, whether it sat through SIGKILL
  or lost its parent while the sweep was running. Both hold the flock, and devpod's
  acquire has no deadline behind it, so a delete attempted anyway would answer a
  hang with a hang.

  A session is neither, and that is the reported failure: an attended `devpod ssh`
  takes the flock and gives it straight back, which is why `dl <ws> rm` deletes a
  workspace somebody is sitting in without ever noticing them. One live ssh session
  was enough to make `kill` do nothing at all, and the `rm` typed next deleted the
  workspace unaided. The report now names every holder left standing and which of
  the three it is, and sends you back to `kill` once they are gone.

  The exit code is now the delete's rather than the sweep's, which is the stronger
  reading of the same thing: a `dl <ws> kill && ...` that used to mean "the
  workspace is free" now means "the workspace is gone". `dl kill` from the picker
  deletes every row marked with TAB, the way `dl rm` over the same rows does.

- **An `rm` that meets the wedge points at `kill`**, in both of the ways it can
  meet one.

  A delete devpod *refuses* cannot, from outside, tell a devcontainer.json that
  moved from a workspace something on this host is still holding, so the sentence
  now offers both ways out instead of the first one alone. A `kill` whose own
  delete is refused prints no such line: the sweep it would be asking for is
  already on screen above it.

  A delete devpod cannot get the lock for is the harder half, and the one the
  report that prompted this actually hit. It never refuses. devpod waits on that
  lock with no deadline, logging `Trying to lock workspace` every five seconds for
  as long as the holder lives, so there is no exit code for anything downstream to
  read and the run has to be Ctrl-C'd. dl now reads devpod's stderr as it arrives
  and answers the first of those lines while the command is still blocked, naming
  the `dl <ws> kill` to run in another terminal. Once, however many times devpod
  says it.

## [0.23.0] - 2026-08-28

### Added

- **`claude` in a workspace starts logged in.** A workspace whose image carries no
  Claude credential of its own used to open on a login prompt, every time, and the
  login it asked for was one the host already had. `dl` now forwards the host's
  access token as `CLAUDE_CODE_OAUTH_TOKEN`, read from `~/.claude/.credentials.json`
  or from an inherited variable of the same name.

  What it forwards and where is deliberately narrower than the `GH_TOKEN` flow
  beside it. The refresh token stays on the host, so what travels is short-lived
  and cannot be renewed from inside. It rides `--send-env` on the two session
  transports `dl` itself opens, so only the variable's name ever reaches a command
  line, nothing is written to the container's disk or to devpod's persisted
  workspace config, and a `postCreateCommand` from a repo you did not write never
  sees it.

  It also declines rather than guesses. A probe reads `/proc/self/mountinfo` for
  mounts at, under or above the container's Claude config directory, honouring
  `CLAUDE_CONFIG_DIR`, and the token is forwarded only when that comes back an
  affirmative "nothing of anyone else's is mounted here". A devcontainer that binds
  its own `~/.claude` in, as this repo's does, is left alone, because Claude Code
  prefers the variable to the file and forwarding would shadow a refreshable
  credential with an expiring one. Every reading that is not affirmative, including
  every way the probe can fail to tell, forwards nothing: the failure direction is
  a login prompt, never a leaked or clobbered credential.

  The answer is memoized per workspace and anchored to the container's result-file
  mtime, so a rebuild re-asks. A workspace that predates this needs one
  `dl <ws> up` before it picks the login up. `DEVLAUNCH_NO_CLAUDE_TOKEN=1` skips
  the whole thing, and
  [docs/workspace-tools.md](docs/workspace-tools.md) has the trust model, including
  who gets the token when the repo is a stranger's.

### Changed

- **Remote Control is on by default, so every `aid` claude session is one you can
  pick up on your phone.** It shipped in 0.21.0 as `--remote-control`, and a flag
  you have to remember is a flag you use once:

  ```
  aid blooop/devlaunch@fix/42 fix the flaky test
  ```

  now starts the session named `blooop/devlaunch@fix/42` on claude.ai/code and in
  the Claude app, with nothing typed. **This changes what an existing `aid
  <workspace>` does**, which is the point, and it is worth reading the next two
  paragraphs before upgrading.

  `--no-remote-control` is the way back to a plain local session, and
  `DEVLAUNCH_AID_REMOTE_CONTROL=0` is the way back for every launch from a shell.
  The variable takes `1`, `true`, `on` or `yes` and `0`, `false`, `off` or `no`,
  and refuses anything else by name rather than guessing which you meant; a flag
  on the command line beats it in both directions. `--remote` and `--no-remote`
  are accepted as the short spellings, because the long one is four hyphenated
  words and the guess at it used to fall through to `dl` and exit 2. Either switch
  can be appended to the end of a line the way `--rm` can, so a recalled line can be
  turned off without retyping the front of it, and the prompt survives it.

  **`aid` runs claude with permissions skipped, so a default-on session is
  drivable by the claude.ai account signed in inside the container.** That is the
  whole of the change in one sentence, and the variable above is how to turn it
  off globally.

  A default is not a request, so `aid --codex` and `aid --gemini` start with no
  Remote Control and say nothing: those two have not got the feature, and a
  default that refused would have refused every launch of them. Typing
  `--remote-control` beside either still exits 1 naming the agent, because that
  is somebody asking for a thing by name.

## [0.22.0] - 2026-08-28

### Added

- **`dl <ws> rme`: the delete, and then the shell.** A workspace tab reaches the
  same end every time. You are done with the branch, you type `dl <ws> rm`, you
  wait out a container teardown, and then you type `exit` to close a tab that has
  had nothing left to do since the delete started. `rme` is that pair as one word:
  the `rm` verb, and on a removal that worked a SIGHUP to whatever started `dl`,
  which ends an interactive shell and takes its terminal with it.

  ```
  $ dl blooop/devlaunch@fix/x rme
  Removing workspace devlaunch-fix-x-1a2b...
  Removed workspace clone: ~/.cache/devlaunch/repos/blooop/devlaunch/devlaunch-fix-x-1a2b
  Removed local clone for devlaunch-fix-x-1a2b
  Removed workspace devlaunch-fix-x-1a2b.
  Hanging up the shell dl was called from (pid 48213).
  ```

  The removal is `rm`'s, guard and `--force` and exit codes included, and the
  hangup is reached only if it came back clean. `--force` is the exception, since
  it asks for absence rather than a removal: a forced `rme` of a workspace that
  was never there succeeds and still closes the shell, which is `rm --force`'s
  existing hazard with the receipt's reader removed. That is the whole of the
  ordering: every way a delete can stop writes a sentence to stderr, and closing
  the window it was written to is a guaranteed way for nobody to read it. A guard
  that refused, or a devpod that would not finish, leaves the shell standing with
  the reason on screen and the workspace still there to retry. `dl rme` with five
  rows marked removes all five and hangs the shell up once, when the last of them
  has gone.

  What it hangs up is `dl`'s parent process, because there is no way to ask
  whether a parent owns a terminal, and which process that is depends on the shell
  rather than on the line: a subshell running one command is usually replaced by
  it, so `$(dl <ws> rme)` closes your terminal too, while the same line with a
  redirection leaves a subshell to take the signal. So `dl` names the pid instead
  of guessing. `nohup dl <ws> rme` is refused outright and says so, because
  disarming SIGHUP is how a run outlives its terminal in the first place and `dl`
  already honours that for its own handlers. A shell hung up this way takes its
  background jobs with it, which is what a shell does on SIGHUP, so `rme` is for
  the tab that has nothing left in it and `rm` for the one you are still working
  in.

  Neither of the two spellings already there: `rm` deletes now, `--rm` deletes
  when a session ends, and this one deletes now and then ends the *shell*.
  [docs/cli.md](docs/cli.md) has the contract.

## [0.21.0] - 2026-08-28

### Added

- **`aid --remote-control`, for a session you can carry on from your phone.**
  Claude Code's Remote Control makes a running session readable and steerable
  from claude.ai/code and the Claude app, and `aid` now has a flag for it:

  ```
  aid --remote-control blooop/devlaunch@fix/42 fix the flaky test
  ```

  The session is named after the workspace you typed, so the list on claude.ai
  reads as the workspaces you opened. That name is not optional here even though
  claude's flag makes it so: `claude --remote-control [name]` would take the
  first word of the prompt as the name, so `aid` always sends
  `--remote-control=<workspace>` as one word.

  Nothing about where the work happens changes. The agent is still the process
  in the container on your machine, so stopping or removing the workspace takes
  the session offline; the entry lingers in the claude.ai list for roughly
  4 hours afterwards, which is the web side timing out and not something still
  running.

  It is claude's feature alone, so `--codex` or `--gemini` beside it is refused
  by name before anything boots, as is a `DEVLAUNCH_AID_AGENT` naming either of
  them. It also wants a claude.ai (Pro, Max or Team) login inside the workspace:
  an API key cannot pair a session.

## [0.20.0] - 2026-08-26

### Added

- **`dl <ws> kill`, for a workspace that will not respond.** A `devpod up` that
  outlives the `dl` which started it holds the workspace `flock` forever, and
  until now nothing in `dl` got you out of it:

  ```
  $ dl restart
  09:58:51 info Trying to lock workspace, seems like another process is running that blocks this workspace
  09:58:56 info Trying to lock workspace, seems like another process is running that blocks this workspace
  ```

  That line is not a retry with a timeout behind it. devpod takes a blocking
  `flock` and logs the same string on a timer while it waits, so it waits for as
  long as the holder lives, and an init-reparented process is never reaped. The
  existing flags were all the wrong shape: `--force` means "delete despite
  unpushed work", and `--purge` removes every workspace on the machine, which is
  not what you want when one of them is wedged. The way out was `ps`, a `kill -9`,
  and knowing which of the two files named `workspace.lock` was the safe one.

  `kill` reads the host's own process table and acts on what is there. It kills
  the `devpod` processes that name this workspace and whose own parent has died,
  SIGTERM first and then SIGKILL for whatever sat through it; removes devpod's
  stale busy marker, but only once nothing is left holding the workspace; kills
  any container the workspace's compose project still has running; and prints
  every one of them, with the pid and the whole command line. It exits `0` only
  when nothing is left holding the workspace, so `dl <ws> kill && dl <ws>` is safe
  to type.

  Two things it deliberately does not do. **It never touches the lock file.**
  Killing the holder is what releases it, because the kernel drops an `flock` when
  its holder dies. Unlinking it would be worse than the hang: the old holder keeps
  a lock on an inode nobody else can see, the next caller locks a fresh file, and
  two processes both believe they have the workspace. And **it leaves a live build
  alone**, containers and process both, because those are that build's and killing
  what it is in the middle of creating would break it as surely as signalling it
  would. The report says so in both cases.

  It also asks devpod nothing when you name a workspace by id. Every other
  lifecycle verb resolves its target through a `devpod status` with no deadline
  behind it, which on the host this verb exists for is the same wait arriving one
  call early. A workspace id is already the id, so there is nothing for a round
  trip to settle, and a name devpod has never heard of sweeps nothing and is
  reported as a workspace nobody is holding. `dl owner/repo kill` does have to ask
  which workspace that resolved to, and gives that one call five seconds before
  falling back to the derived id. The two docker calls carry deadlines for the
  same reason: a daemon that never answers must not swallow the report of a
  SIGKILL that has already landed.

  `kill` takes several workspaces from the selector, the way `stop` and `rm` do. A
  machine that was suspended, or one whose `dl` the OOM killer took, wedges every
  workspace that was open at the time.

## [0.19.1] - 2026-08-26

### Fixed

- **The delete guard counted tags, so a repository that tags releases could not
  have a workspace deleted at all.** `dl <ws> rm` asks git what the clone holds
  that no remote does, and the question spanned every ref in the clone, `refs/tags`
  included. Tag a release, merge the branch, delete it — the ordinary shape of a
  release — and the tag is the last ref reaching those commits, so no
  `refs/remotes/*` contains them and the guard reads them as work that exists
  nowhere else. One repository carries 265 such commits, and six of the eight
  workspaces on a host would not be deleted because of them, reporting 265 to 269
  apiece and none of it real:

  ```
  kinisi-ros-feat-bt-with-wheels-on-brake-4ixn holds 265 unpushed commit(s).
  Push or commit it, or run: dl ... rm --force
  ```

  Read once, that is a clone kept when it could have gone — disk against the cost
  of the work, and the safe direction to fail in. Measured, it is a guard that
  cannot be satisfied by pushing anything, on every workspace of that repository
  forever, which teaches `--force` as the ordinary way to delete one. The clone
  that does hold an unpushed hour of work goes the same way, unread.

  `refs/tags` now comes out of the ref set and nothing else does, so local
  branches, every worktree's HEAD including detached ones, and `refs/stash` are
  asked about exactly as before (#485, and #471 keeps its answer). What is given up
  is a commit reachable only from a local tag, with no branch, worktree HEAD or
  stash in the clone naming it too.

## [0.19.0] - 2026-08-25

### Changed

- **The selector is a table, headings and all.** It had columns already, and two of
  the three were padded to a common width. What it did not have was a line saying
  what they were, or a promise that a column starts in the same place on every row:

  ```
  Select workspaces (type to filter, TAB to mark several):
  OWNER  | REPO             | BRANCH                  | WORKSPACE
  blooop | devlaunch        | main                    | devlaunch-main-3j1t
  blooop | devlaunch        | main                    | devlaunch-main-legacy
  blooop | wayfinder        | wayfinder/devlaunch-467
  myfork | bencher          | fix/thing
  -      | someones-project
  ```

  Three things moved to get there. The branch column is padded now, which is what
  lets the fourth column line up in the case that draws one: two workspaces of one
  repository on one branch, where both rows say their whole id. The heading is
  measured as a cell, so a column of short owners is padded out to `OWNER` rather
  than the word overhanging the column it names. And the headings are drawn in the
  picker's own header, beside the invitation, rather than offered as a row: a
  heading in the list would be filterable, markable with TAB and pickable, in a
  picker `dl rm` opens.

  A column is named exactly when some row has something in it, so a list of nothing
  dl cloned is headed `OWNER | REPO` and stops there.

  The one behaviour change under the rows: a workspace dl did not clone keeps
  devpod's name for it, and that name now sits *in* the repo column instead of
  running on through the space a repo and a branch would have taken. It is measured
  for that column too, so a long foreign name widens it for every row, which is the
  price of one grid and the same price a long repository name has always cost. It
  reads `REPO` over a workspace name, which is the one place the heading is looser
  than the cells under it: the alternative puts the only thing that row says
  furthest right on the line, after two empty cells.

## [0.18.0] - 2026-08-25

### Changed

- **Tab completion of the first word offers owners before workspace ids, so an
  owner completes past the ids of its own repository.** `dl kin<TAB>` used to stop
  at `kinisi-ro` and print a screen of workspace ids. Both namespaces were in one
  `compgen -W` list, and they collide for a single repository: an id is
  `<repo-slug>-<ref-slug>-<suffix>` and the slug turns `_` into `-`, so
  `kinisi-robotics/kinisi_ros` derives ids beginning `kinisi-ros`, against an owner
  named `kinisi-robotics`. bash completes to the longest prefix its candidates
  share, which was those nine characters. No fork and no second owner were needed
  to cause it, and typing more did not help until the two spellings diverged.

  The owner wins the tie because it continues: `/` is the next keystroke and the
  repository completes from there, so `dl kin<TAB><TAB>` now reaches
  `kinisi-robotics/kinisi_ros`. Workspace ids are held back rather than dropped,
  and for a prefix no owner matches they are what is offered, which is the case
  that had to keep working: an id pasted or half-typed out of `dl --ls`, since
  `dl <id>` is still a way to name a workspace. One keystroke swaps the list, so
  `dl kinisi-ros<TAB>` offers the ids and nothing else. The hold-back applies to a
  prefix only: `dl <TAB>` with nothing typed lists both, as it always did, and an
  id typed out in full is offered beside the owner it shares a name with, for
  which no longer prefix exists.

  A completing id also gets its trailing space back. The old branch suppressed the
  space for every candidate because some of them were owners, which need the
  cursor left against the `/`; now only the owners do, and an id can be followed
  straight by a verb.

  Nothing about `completions.bash` changed, so an older `dl` writing the cache and
  this script reading it agree, and the reverse.

## [0.17.0] - 2026-08-25

### Changed

- **The terminal tab reads `devlaunch@main` again, and the selector never gives up
  a branch name to keep two rows apart.** Both are the same correction: one
  workspace id, rendered for the surface that is reading it, rather than one string
  everywhere.

  The tab is the id with the two characters a glance cannot use taken off: the
  four-character identity suffix, and the dash between the repo and the branch,
  spelled `@`. `dl blooop/devlaunch` names the pane `devlaunch@main` where devpod,
  the container hostname and the `WORKSPACE` column of `dl --ls` all still say
  `devlaunch-main-3j1t`. It is a rendering of the id and not a second derivation of
  the spec, so the two are one string with two characters changed and a tab still
  matches a listing row by eye. The branch stays the id's slug, cut to the id's
  budget, which is what keeps a 200-character branch from making a
  200-character tab. The full spec, `owner/repo@branch`, had no such bound and is
  not what came back.

  What it costs is a name that is no longer a pure function of the workspace across
  every way of reaching it. Which dash the `@` replaces cannot be read off an id,
  since a repo slug holds dashes of its own, so the name travels with the launch that
  resolved the branch. A workspace named by its bare id on the command line is titled
  by that id, and a workspace opened both ways carries two profile lines with the
  last one winning.

  The selector is not one of those, and it is the one that matters, since `dl` with
  no arguments is how a workspace is reopened. It hands the launch an id like any
  other caller, but it read the owner, the repo and the branch to draw the row, so
  the pick carries them and the tab reads `devlaunch@main` either way. A triple that
  no longer derives that very id, which is what a `git switch` inside the container
  leaves, is dropped in favour of the id.

  In the selector, two rows that would be drawn alike now gain a fourth column
  holding their whole id instead of collapsing into it:

  ```
  blooop | devlaunch | main | devlaunch-main-3j1t
  blooop | devlaunch | main | devlaunch-main-legacy
  ```

  Both of those rows are on `main`, so the branch was never what was ambiguous, and
  taking it off screen left a person picking between two ids. `dl rm` is one of the
  verbs the selector opens for. Only the rows that collide grow the column.


## [0.16.0] - 2026-08-25

### Changed

- **A delete now says which workspace it deleted.** `dl rm` from the picker said
  nothing that named its own work: skim hands back a workspace id and takes its
  screen away, and the only thing naming the workspace afterwards was `devpod
  delete`'s own line on stdout — devpod's wording rather than dl's, on the other
  stream from every line dl says about the same delete, and absent entirely for a
  workspace with no clone recorded, where none of the clone notices fire either.
  The delete now names it going in, once the unsaved-work guard has passed so a
  refusal is never announced as a removal, and again on the way out, closing the
  block so a batch reads by its ends.

  A pick names **the row it took beside the id it resolved to**
  (`Picked blooop | devlaunch | main -> devlaunch-main-3j1t`), and both halves
  are load-bearing: an id is `<repo-slug>-<ref-slug>-<suffix>` and carries no
  owner, so a fork and its upstream are one id apart only in the hashed suffix
  the picker deliberately never draws. Reporting the id alone handed the user a
  name they could not check against the row they chose. A batch of TAB-marked rows
  is listed under a heading before the first workspace is touched, which is the
  only thing in the run that says how many rows were taken.

  `--force` closes with `Workspace <id> is gone.` rather than `Removed`, because
  that is what its exit code proves. It passes devpod's `--ignore-not-found`, so
  "there was nothing there" succeeds and cannot be told apart from a real delete,
  and a path is resolved without asking devpod anything at all — so
  `dl ./wrong-directory rm --force` reaches the delete and comes back successful.
  Saying `Removed` there would be dl affirming a delete that never happened.

## [0.15.0] - 2026-08-25

### Changed

- **Every workspace id moves, and the clone directories are renamed onto the new
  ones.** The identity suffix was eight characters spelled in pronounceable
  syllables (`devlaunch-main-zovomobo`); it is now four characters of base 36
  (`devlaunch-main-3j1t`). Base 36 carries 5.17 bits per character against the
  syllable table's 3.0, so the suffix halves in length and the four
  characters it gives back go to the branch, which is the part anyone reads: the
  ref budget goes from 17 characters to 21, and
  `kinisi-ros-ags-devcontainer-tooling-su-lenevere` becomes
  `kinisi-ros-ags-devcontainer-tooling-suppor-17uu`.

  What it costs is collision headroom, 20.7 bits against 24. The population that
  can actually collide is one repository's near-identical long refs, since two
  triples must also truncate to the same readable half, so ten of those carry a
  0.003% chance, one in thirty-seven thousand. Five hundred, the crop that broke
  an earlier 18-bit width, would be 7%. A collision is not detected today and
  means one clone directory and one devpod workspace shared silently;
  blooop/devlaunch#438 is the guard for that.

  `metadata.json` goes to schema 3, and the migration renames every clone
  directory onto its new id, so **uncommitted work survives**. The containers
  cannot be renamed in place: they keep their old ids, are reported as orphaned,
  and are listed in `orphaned-workspaces.txt` for `dl --reconcile` and
  `dl <workspace> recreate`.

- **One workspace, one name.** The terminal tab, the container hostname and the
  `WORKSPACE` column of `dl --ls` are all the workspace id now. They used to be
  three different strings: the tab carried `owner/repo@branch`, the hostname
  carried the id with its suffix dropped, and only the listing carried the id
  itself. A tab and a listing row can now be matched by eye.

  What that costs is real. The tab no longer names the owner, so a fork and its
  upstream read alike, and it spells the branch as a slug. The spec was the better
  name read on its own, but only one of the four launch arms ever had one: a bare
  devpod name, a path and a URL never form a triple, so three quarters of launches
  were titled by id anyway and the tab's shape depended on how the workspace had
  been reached. The tab was also unbounded, since nothing validates a ref's length,
  so a 200-character branch made a 200-character tab.

  The hostname is 47 characters where it was 38, which leaves 17 bytes of the
  64-byte limit for tools that stack their own prefixes onto the container name.

- **The picker reads the branch out of the clone instead of out of the id.** The
  `<owner> | <repo> | <branch>` columns used to be recovered by taking an id apart:
  strip the repo prefix, strip the suffix, slug what is left. That answered with a
  slug, so `feature/auth` and `feature-auth` drew one row twice and a long branch
  drew short, and it only worked because the syllable suffix had a shape a parser
  could recognise, which base 36 does not. The branch comes from the clone's own
  `HEAD` now: exact, slashes intact, one small file read with no subprocess and no
  metadata lock. It also reports the branch that is checked out *now* rather than
  the one the workspace was created for. Nothing reconstructs a triple from an id
  any more.

- **zellij is installed only into workspaces that asked for it, and
  `DEVLAUNCH_ZELLIJ=1` is the ask.** It used to go into every container `dl`
  opened. The seconds are real — the stage costs 2.2s warm to 3.5s cold of a
  setup pass, and **1.70s of that is bootstrapping pixi**, not installing zellij
  — but they are not what decided it. What decided it is that the install was
  opt-out while every use of it was opt-in, so the default combination paid for a
  capability the same defaults guaranteed nothing would touch. `DEVLAUNCH_ZELLIJ`
  now means "I want zellij in my containers" rather than "wrap this command", and
  one variable answers both halves: the setup pass carries the stage, and a
  `dl <spec> -- <cmd>` still makes sure the session exists first.

  Two costs, said plainly. A documented guarantee shrinks: workspaces no longer
  all have zellij, only the ones that asked. And an interactive attach that used
  to be able to type `zellij attach -c devlaunch` now needs the variable set, once
  in a shell profile, or gets `command not found`.

  Setting it on a workspace that is already up lands the stage on the next
  `dl <ws> up`, with no restart and no extra machinery: the verdict cache already
  records which switches a pass ran under, so a launch that wants the stage does
  not trust a marker written by one that skipped it and the top-up pass travels
  carrying the stage. An attach against a running workspace picks nothing up
  whatever shape it takes: `dl <ws>` and `dl <ws> -- <cmd>` both go straight to the
  attach, so opting in and immediately running a command against a container that
  is already up wraps it in a zellij that is not there yet.

- **`DEVLAUNCH_NO_ZELLIJ` is retired.** With skip as the default it had no
  remaining job. A stale `DEVLAUNCH_NO_ZELLIJ=1` in a shell profile is read by
  nothing and, in particular, can never turn provisioning back on for somebody who
  had asked for it off. `DEVLAUNCH_NO_TOOLS=1` still overrides a launch that did
  ask, because installing zellij is still tool provisioning.

### Fixed

- **`dl` looks for devpod's ssh host aliases where devpod writes them, so the pty
  transport stops disappearing in silence.** `dl <ws> -- <cmd>` runs over OpenSSH
  through the alias `devpod up` publishes, and `dl` decided whether that alias
  existed by reading a hardcoded `~/.ssh/config`. devpod does not necessarily
  write there: it targets the `SSH_CONFIG_INCLUDE_PATH` context option, else
  `--ssh-config` (whose default it fills in from `$DEVPOD_SSH_CONFIG`), else the
  `SSH_CONFIG_PATH` context option, else `~/.ssh/config` — and it writes to
  whichever it picks and to *no other*. So on any host that exports
  `DEVPOD_SSH_CONFIG` there was no `~/.ssh/config` to find, `dl` concluded the
  workspace had no alias, dropped every command to `devpod ssh --command` (no
  pty, `TERM=dumb`, interactive programs exiting on sight), and the only thing it
  said was that the *workspace* needed restarting. This repo's own scratch
  convention, `test/conftest.py` and `scripts/bench_launch.py` all export that
  variable, so the transport was unreachable on exactly the hosts we measure on:
  **before/after numbers from a run that set `DEVPOD_SSH_CONFIG` are not
  comparable across this change**, because the earlier side of them was silently
  on the other transport.
  The two context-option paths are read from the copy `dl` has already cached and
  never by a fresh `devpod context options`: that trip costs 0.4-0.7s (#393) on a
  path where the whole decision is worth less, and a cache miss falls back to
  devpod's own defaults, which is what `dl` assumed unconditionally before.
  And the silence is gone from the type rather than from a log line. `Terminal`'s
  one `NoAlias` arm was two facts wearing one name; it is now `NoAlias` (this
  config has no entry for this workspace, and `dl <ws> restart` republishes it),
  `ConfigMissing` (there is no ssh config where `dl` expects devpod to publish,
  named in the notice, and a restart helps only if devpod writes to that same
  file) and `ConfigUnlocatable` (no home directory and nothing naming a config,
  so there is nowhere to look). Each has its own sentence, and each names the
  path `dl` read. (#421)
- **`dl` hands OpenSSH the ssh config it read the alias out of, as `-F <path>`.**
  The other half of the same bug, and the half that made it worse rather than
  quieter. OpenSSH reads neither `$DEVPOD_SSH_CONFIG` nor `$HOME`; it resolves the
  default user config through `getpwuid(getuid())`. So once `dl` started deciding
  the alias existed by reading devpod's real config, the invocation it built still
  pointed OpenSSH at `~/.ssh/config`, and on a host where devpod publishes
  elsewhere `ssh -t <ws>.devpod <cmd>` failed with `Could not resolve hostname` at
  exit 255: the command did not run at all, where before it had merely run without
  a terminal. The config now travels inside `Terminal::Usable` and
  `ssh::command_args` takes it as a parameter, so an invocation with no `-F` is not
  expressible. **The trade:** `-F` makes OpenSSH read that file *instead of*
  `~/.ssh/config`, and it skips `/etc/ssh/ssh_config` unconditionally, including
  when the file named *is* your own user config. So a system-wide `Host *` block
  never applies to a devlaunch session, and one of your own stops applying as soon
  as devpod publishes somewhere other than your user config. Taken deliberately: `dl` cannot know whether `ssh` would have
  read the file `dl` read, since `$HOME` and `getpwuid`'s home are allowed to
  differ, and devpod's own block is self-contained. The e2e suite's `ssh` shim,
  which had been supplying exactly this `-F` and hiding the defect from a green
  run, is deleted. (#421)

## [0.14.0] - 2026-08-25

### Fixed

- **`dl --reconcile` no longer reports an adoption as landed when it wrote no
  record.** Re-pointing devpod at the clone and recording the worktree are two
  steps, and the second can find nothing to update — another run removed the
  record while the plan sat there waiting to be applied. That case was reported
  as `Repointed` like any other, with the run finishing successfully, so the one
  outcome worth knowing about looked identical to the ordinary one. It is now its
  own `Unrecorded` arm: devpod re-pointed, dl's record not written, said on
  stderr, and the run does not report itself finished. A store that refused the
  write lands in the same arm for the same reason — it is the same half-done
  adoption — and the refusal is named beside it.

### Added

- **CI fails when nothing reviewed a pull request.** Sourcery answers a quota
  refusal *as a review*, so `Sorry @blooop, you have reached your weekly rate
  limit…` arrives in the same shape as a review that found nothing. Twenty-six
  consecutive pull requests merged behind that sentence — the largest changes in
  this repo among them — and nothing anywhere said so. The `review` job, inside
  `gate`'s `needs`, asks whether the code was reviewed rather than whether
  Sourcery answered: a review by anyone but the author satisfies it, so does a
  `wf-review` report by the author (recognised by the provenance line those
  reports open with), and so does the `no-external-review` label. A quota outage
  lasts a week, and a gate that stopped a week of merges would be one somebody
  deletes. An author's plain "lgtm" does not satisfy it, and merging on a
  self-review is recorded as a notice on the run, and a review that predates the
  head is warned about rather than failed on.

### Fixed

- **claude no longer takes the terminal title back in a `dl` session it started
  itself.** dl names a pane after the workspace and claude renames it continuously
  from its own read of what the session is doing, so the two are one contest and
  claude wins every round after the first: dl's name was gone within about a
  second. The feature shipped with `aid` setting
  `CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1`, but only as a prefix on the claude it
  launched, which left every `claude` typed at a workspace's own prompt losing the
  name. The title stage now writes the variable into the container's login
  profile, so it reaches whoever starts claude without
  rewriting anybody's command — the one rule aid was right to keep. `DEVLAUNCH_NO_TITLE`
  governs all three pieces of the feature, and since a profile is read by shells that
  start after it is written, a workspace that was already up wants a re-login or a
  `dl <ws> recreate`.

- **`DEVLAUNCH_NO_TTY=FALSE` no longer means one thing to the prompt and another
  to the transport.** `dl` gates its own terminal behaviour on the same variable
  the ssh transport is gated on, and the two read it differently: core lowercases
  the value and strips it the way Python's `str.strip()` does before comparing it
  against the falsey words, while `dl` kept a copy that compared the raw bytes
  with a bare `matches!`. So `FALSE` and `" no "` opted out of the prompt and not
  out of the pty, and a non-UTF-8 value opted out of the *pty* and not the prompt
  — `std::env::var(..).ok()` reports such a value as unset, which is the
  opt-out-into-opt-in inversion `osext` exists to prevent and names in as many
  words. The copy existed because `osext` was `pub(crate)` and neither half of
  what makes the reading right — the lossy read or Python's strip — can be
  spelled without it, so the fix is a seam rather than a third copy:
  `clients::ssh::tty_disabled_by_environment` is binary surface, and `dl` asks it.
  The deleted tests only ever covered the spellings where the two agreed, which is
  why the divergence was invisible.

- **`aid` no longer starts the default agent when `DEVLAUNCH_AID_AGENT` holds a
  value it cannot decode.** The variable was read through
  `std::env::var(..).ok()`, which reports a value that is not valid UTF-8 as
  *unset* — so `DEVLAUNCH_AID_AGENT=$'\xff'` was not a broken agent name, it was
  no agent name at all. The default agent was chosen, the workspace was opened,
  and nothing anywhere mentioned the variable that had asked for something else.
  The `is not a known agent` refusal that `DEVLAUNCH_AID_AGENT=nope` already got
  was unreachable for exactly the values that cannot be written as a string. The
  read is a lossy decode now, so the undecodable byte arrives present under
  U+FFFD: a name to refuse rather than a variable to ignore, refused by name
  with no devpod call made.

- **On git 2.20 and older, a launch that asks for a new branch no longer fails
  outright.** Up to v2.20.0 git wrote `Couldn't find remote ref %s` through a
  bare `die()` (`remote.c:1785`) — capital C, and never routed through gettext,
  so the `LC_ALL=C` the fetch is pinned under could not normalise it; it is
  lowercase and translatable from v2.21.0. The reader that recognises "the
  remote has not got this ref" is the one that falls back to the default branch,
  and it matched only the later wording. On a host still running that git the
  ref-missing *answer* therefore read as a failure, the fallback never ran, and
  an ordinary "start a new branch" launch died on a message about a ref nobody
  had asked to exist yet. The refusal is classified from the verb that produced
  it now, and case does not decide it.

- **A repository that is not there on Codeberg or Forgejo now gets the
  wrong-owner hint.** Those hosts answer a 404 with `remote: Not found.`, and
  none of the three phrases the renderer sniffed for appear anywhere in that
  output — all three were GitHub's and GitLab's wordings. The only other line is
  git's own `fatal: repository '<url>' not found`, which does not contain the
  substring `repository not found` the renderer was looking for, so a mistyped
  owner on those hosts got the bare clone failure and no suggestion of what to
  try. The reader matches git's line as a whole line ending in `' not found`
  now, which is the host's wording out of the decision entirely, and still keeps
  out `branch '%s' not found`, `tag '%s' not found` and `repository '%s' does
  not exist`.

### Changed

- **devpod's on-disk layout is one module's, and that module now exists.**
  `clients::devpod` was the seam for devpod-the-command; devpod-the-filesystem
  had none, so `<devpod home>/contexts/<ctx>/workspaces/<id>/…` was rebuilt
  wherever it was needed — four times in `devlaunch-core`'s implementation and
  four more in its test fixtures, under a comment claiming it was spelled "in one
  place and not three". `clients::devpod_home::DevpodHome` owns it now, including
  the one write (`--reconcile` re-points a record's `source.localFolder`, which
  devpod v0.26.1 offers no subcommand for), and `devlaunch-core`'s new
  `tests/devpod_layout.rs` fails if any other module in the crate spells it
  again. `lifecycle::devpod_home()` becomes `DevpodHome::locate()`, and
  `lifecycle::RepointFailure` moves with the write that raises it;
  `api::workspace_delete`, `lifecycle::purge_all_data` and
  `lifecycle::apply_reconciliation` take a `DevpodHome` where they took a bare
  path. It also takes a test module back out of the crate's internal surface:
  `flows::lifecycle`'s `mod tests` was `pub(crate)` only so two other flows could
  import a devpod-home fixture from it, and the fixture now lives with the
  layout it builds.

## [0.13.0] - 2026-08-24

### Changed

- **The public-API freeze is three snapshots instead of one, so its diff means something
  again.** `devlaunch-core`'s snapshot splits into `public-api.api.txt` — the 37 declarations
  written at the `devlaunch_core::api` path, where a diff is a change to the promised contract —
  and `public-api.rest.txt`, the tripwire over the binary surface that a refactor may move
  freely. That guard is one-way, and the README says so: `cargo public-api` renders methods and
  impls only at a type's canonical path, so a promised type's constructors, methods and derived
  impls diff in the *rest* file (renaming `api::Launch::run` leaves the promise file
  byte-identical). Widening the classifier is #352.
  `devlaunch-runner` gets one of its own: the trait an external `Runner` implementer
  writes against used to enter core's snapshot as a single unexpanded glob row, so removing a
  method from it moved nothing and passed CI. `scripts/public-api-snapshots.sh` regenerates all
  three and is what CI runs, so the filter deciding which row is a promise, the `-ss` flag and
  the pinned `cargo-public-api` exist in one place; see "The public-API snapshots" in README.md.

### Fixed

- **A workspace brought up with `DEVLAUNCH_NO_ZELLIJ=1` no longer stays without
  zellij forever.** The verdict cache's marker recorded which container a pass was
  about and not which switches it ran under, so a pass that skipped the zellij
  stage still probed *provisioned* — rightly, since the probe is about the tools —
  and wrote a marker that the next launch, with no variable set, trusted. The trip
  was skipped, zellij was never installed, and no later top-up could notice,
  because every one of them read the same marker and skipped the same trip: silent
  for the life of the container. The marker now carries the switches, and one
  written under different switches reads as no verdict. A marker from an earlier
  build has no such field, fails to parse and is therefore untrusted — one
  redundant round trip on the first launch after upgrading, which is the direction
  this cache is allowed to be wrong in.

- **The dotfiles refresh's recovery can no longer make a workspace permanently
  unrecoverable.** When `chezmoi update` failed, the retry ran `chezmoi init`
  unconditionally — and `chezmoi init` with no repo argument `git init`s the
  source directory when it is not already a repository. The repo it makes has no
  upstream, so `update` then fails with `no tracking information` on that refresh
  and on every one after it, because each later attempt finds a repository and
  `init` is a no-op. One actionable error was converted into a permanent one with
  its own diagnosis destroyed. The retry now asks first, so a failure it cannot
  fix fails with the error that mattered.
- **The same retry can now fix the case it was written for.** chezmoi's `--force`
  is "make all changes without prompting", which is about changes and not about
  the `prompt*` functions a config template calls — so a dotfiles repo that added
  a `promptString` variable made `init` ask for it, and a refresh nobody is
  watching either died on `could not open a new TTY` or blocked on the question.
  `init` now carries `--promptDefaults`, and `--no-tty` so that a prompt with no
  default is a fast error rather than a hang inside the refresh's bound.

- **A `kill` or a closed terminal now runs the same cleanup Ctrl-C does.** Only
  SIGINT had a handler, so `kill <dl>` — a supervisor timing a run out, a CI job
  being cancelled, a shutdown sweep — and closing the terminal window (SIGHUP)
  both ended `dl` where it stood, leaving the staged plaintext `GH_TOKEN` file on
  disk and the `devpod up` child orphaned: the exact pair the SIGINT handler
  exists to prevent, and in SIGHUP's case unwatched, since the window any
  complaint would have appeared in is the one that just went away. All three
  signals now run the one async-signal-safe drain — kill the child's process
  group, unlink the registered temp files, `_exit` — and the code they exit with
  is **128 + the signal number**: 130 for Ctrl-C, 143 for a `kill`, 129 for a
  closed terminal. What still does not run on any of them is the `--rm`
  removal, which a signal handler may not do (#304).

  **`nohup dl …` still outlives its terminal.** A SIGTERM or SIGHUP that was
  already set to be ignored when `dl` started stays ignored and ends nothing,
  which is how `nohup` works and what keeps it working. Ctrl-C is deliberately
  not switchable the same way, and is unchanged from previous releases: a shell
  script backgrounding a job hands its child an ignored SIGINT whether anyone
  wanted one or not, so honouring it would silently stop the cleanup for every
  `dl` launched from a script or a CI step.

## [0.12.0] - 2026-08-23

### Removed

- **Reporting agent state to a host-side herdr session, added in 0.8.0, is gone** —
  the mount, the setup stage, the hook, the pane variables on the agent's command
  line and `DEVLAUNCH_NO_HERDR`. The container half needed a `python3` and most
  containers do not have one, which made the feature's majority case "installs
  nothing".

  It is the requirement rather than the code that decides this.
  `mcr.microsoft.com/devcontainers/base:ubuntu-24.04` — this repo's own base image,
  and the family a large share of devcontainers start from — carries no python at
  all: not `/usr/bin/python3`, not a versioned binary without the symlink, nothing
  on any entry of a login shell's PATH. So the stage's `command -v python3` failed
  and it exited before writing anything, on a container that had every other piece
  in place. The hook needs to talk to a unix socket and merge a JSON settings file,
  and 0.8.0's own history is the argument against doing that in shell: the version
  that shelled out installed an *empty* hook in a container with no `cat` and
  reported success. Neither half of that is fixable by writing the payload
  differently; a hook that runs inside the developer's own agent needs an
  interpreter that is really there.

  The other half of why it goes is that the failure could not be read. The stage
  prints its reason to stderr precisely so a developer can act on it — but only the
  exit status becomes a `ProvisionEvent`, so a launch said
  `<ws>: the herdr setup stage exited 1.` and nothing else, on every launch, with
  the sentence naming the cause discarded. A feature whose majority case is a
  refusal has to be able to say which refusal.

  **What a host running herdr can still do, with nothing from `dl`:**
  `herdr --remote <workspace-id>.devpod` runs a herdr server *inside* the
  workspace, where the agent really is the pane's foreground process, so the badges
  are correct with no mount and no hook. The price is one view per workspace rather
  than one spanning them all, and a herdr in the container whose version matches
  the host's.

  **Two leftovers in a workspace created by 0.8.0-0.11.0, and neither is removed by
  upgrading.** Both land only at creation, so both go on `dl <ws> recreate` and on
  nothing else. Run that on any workspace you created while 0.8.0-0.11.0 was
  installed.

  The **hook** — `~/.devlaunch/herdr-agent-state.py` plus its entries in that
  container's own `~/.claude/settings.json` — is inert *as `dl` now runs*: it returns
  immediately without the variables `aid` no longer sets, and it exits 0 in every
  state including every failure. It is not inert unconditionally, and the
  replacement recommended above is what wakes it. `HERDR_ENV`, `HERDR_PANE_ID` and
  `HERDR_SOCKET_PATH` are herdr's own variables, not `dl`'s, so a
  `herdr --remote <workspace-id>.devpod` session sets all three itself — and the
  leftover hook reads them and resumes reporting agent state, from a `dl` that no
  longer has anything to say about it. Because a reported state overrides herdr's
  native detection and does not decay, a stale report can pin a badge that the
  remote server would otherwise have got right.

  The **socket mount** is not inert at all: it is a capability the container still
  holds. 0.8.0's README said what it grants, and that sentence went out with the
  feature —

  > Mounting the socket gives the container control of your herdr session — it is
  > the same socket herdr's own CLI drives, so something in there could open panes
  > or read other panes' output.

  — which is unchanged for a container that already has the mount. `DEVLAUNCH_NO_HERDR`
  was the opt-out and is no longer read, so it cannot be turned off after the fact
  either; `dl <ws> recreate` is the only thing that removes it. `DEVLAUNCH_NO_TOOLS`
  is untouched and still covers the rest of provisioning.

## [0.11.0] - 2026-08-23

### Changed

- **The container hostname is now the workspace id without its identity suffix**, so
  a prompt reads `vscode@devlaunch-main:~/repo$` where it used to read
  `vscode@devlaunch-main-zovomobo:~/repo$`. The id is unchanged and still addresses
  everything it did — the devpod workspace, the clone directory, the verdict cache —
  and only the name in the container's UTS namespace is shorter.

  The suffix is eight characters of hash. It is in the id to make the id injective,
  one workspace per `(owner, repo, ref)`, and nothing addresses a container by its
  hostname: dl reads the id back from devpod, never from the container. So the
  hostname carried nine characters that no reader of a prompt has any use for, in the
  one place they were read most often.

  What it costs is one prompt for two workspaces where the suffix was the only thing
  telling them apart: one repository under two owners, and `feature/auth` beside
  `feature-auth`, which slug alike. They remain two workspaces with two ids, two
  containers and two clones, and the tab — which carries the spec whole,
  `owner/repo@ref` — is what tells them apart. A prompt long enough to be unique was
  not thereby legible.

  **A workspace that is already running keeps its old hostname.** The stage rides the
  pass that follows a `devpod up`, so the name is decided when a container starts and
  nothing re-sets it on attach — `dl <ws> restart` or `dl <ws> recreate` is what
  re-decides it, and the container this build was compiled in was named by the build
  that opened it.

  Two things follow that are worth knowing. A name dl did not derive is *mostly* left
  alone: `dl myworkspace` still gets `myworkspace`, because the suffix is parsed — its
  fixed width and its consonant-vowel alphabet both — rather than counted off the end.
  Mostly, because four consonant-vowel pairs is a shape English words have too, so a
  hand-named workspace ending in one — `foo-motorola` — does lose that word from its
  prompt. And the 64-byte hostname reserve that held the id at 38 characters until
  0.3.0 is no longer the binding one: what a downstream tool builds a name onto now
  tops out at 38 characters rather than 47, leaving ~26 of the 64. devpod's
  48-character ceiling on the id is what keeps the cap at 47.

### Fixed

- **The launch-latency trend has been publishing nothing since 0.3.0, and the bench
  workflow now puts devpod on the PATH it runs `dl` from.** `dl` shells out to a bare
  `devpod`, devpod is a pixi dependency rather than an install step, and the priming
  launch is the one launch in that job that runs outside `pixi run` — so it had no
  devpod at all. `devpod not found on PATH`, exit 127, eighty seconds, nothing timed:
  23 consecutive merges to main, every one from the commit that retired the Python
  tree through 0.10.0.

  The same edit is what made the trend measure the right build in the first place —
  before it, these steps ran `pixi run dl`, which resolved to the editable Python
  install — so the fix is a devpod symlink into the directory that already puts the
  release `dl` on PATH, not a return to `pixi run dl`. A symlink rather than the pixi
  environment's whole `bin`, because that directory carries a python and a git too,
  and what the benched launch resolves is part of what is being measured.


## [0.10.0] - 2026-08-22

### Changed

- **A workspace is now *named* by the spec you typed, where it used to be named by
  its id.** Two places a person reads a workspace changed, and the id itself did
  not: it still addresses every workspace, names every clone directory and is still
  the container's hostname.

  An id is `<repo-slug>-<ref-slug>-<suffix>`, and two of those three parts are what
  somebody looking at a workspace wants while the third is machinery. The suffix is
  eight characters of hash, there so two branches cannot share an id, and reading it
  is no part of choosing a workspace or of knowing which one a tab is. What the id
  *lacks* is the owner — it carries none at all, so a fork and its upstream were a
  row and a tab spelled the same — and it spells the branch as a slug, so
  `feature/auth` reads as `feature-auth`, which is also the name of a different
  branch the same repository could have.

- **The selector draws `owner | repo | branch`.**

  ```
  blooop          | devlaunch  | main
  kinisi-robotics | kinisi_ros | ags-devcontainer-tooling-su
  -               | myproject
  ```

  Both halves come off the source devpod already reported, so the picker still opens
  no records and reads no config. Three columns rather than `owner/repo@branch`,
  which reads like a spec `dl` would accept and is not one: a ref-slug is lossy, so
  retyping one can address the other branch.

  The elision is never unconditional. A picked row is mapped back to its workspace by
  the row's own text, so two rows drawn alike would act on one workspace — and `dl
  rm` is one of the verbs the selector opens for. Where a split would collide, the
  rows go back to their whole ids, which puts the suffix on screen in exactly the
  case it is doing work.

- **A tab is named `blooop/devlaunch@main`, and keeps that name for the session.**
  The escape dl writes just before the handover used to last about a second: Ubuntu's
  stock `~/.bashrc` puts `\e]0;\u@\h: \w\a` at the *front* of `PS1`, so every prompt
  renamed the pane after the hostname, which is the id. The setup pass now appends
  one line to the profile a login shell reads, so dl's name is the last write of
  every prompt:

  ```
  case $- in *i*) [ -n "$BASH_VERSION" ] && PS1="$PS1\[\e]2;"blooop/devlaunch@main"\a\]" ;; esac
  ```

  Appended, because two escapes in one prompt are applied in order and the last one
  wins — a `PROMPT_COMMAND` would lose, since bash runs that before it prints `PS1`.
  Nothing is rewritten, so the visible `user@host:path$` still says the hostname and
  only the tab changes. It rides the hostname stage's existing round trip and costs
  no extra one.

  Two bargains worth knowing. The line is installed when a workspace enters Running
  rather than on every attach — the same trade the hostname stage makes — so
  `DEVLAUNCH_NO_TITLE=1 dl <ws>` on a running workspace silences dl's own escape but
  not the prompt's, and `dl <ws> recreate` is what re-decides it. And only a spec is
  installed: a container told to title after its own id is told nothing, since that
  is already its hostname.

  `DEVLAUNCH_NO_TITLE` governs both halves.

### Fixed

- **A workspace named after another row's columns drew the same selector row.** A
  workspace dl did not clone, named `devlaunch | main`, drew
  `blooop | devlaunch | main` beside a clone of `blooop/devlaunch@main` — and picking
  it acted on the clone. Distinctness is now established over the drawn labels rather
  than argued from the names devpod permits.

- **An id that two repo spellings explain read back as the wrong branch.** The repo
  slug is cut to twenty characters only when an id would overflow, so a reader has
  two spellings to try, and for a repo whose slug has a dash at exactly the cap both
  can explain one id. The branch column showed the shorter reading, which is a branch
  name the row could plausibly have had. Such an id is now refused and the row draws
  the id whole.

- **Opening a workspace by its id renamed its tab back to the hash.** The profile
  line is deduped by a hash of its own text, so a second name for one workspace
  appended rather than replaced, and the last append won every prompt.

- **A dash login shell printed the title escape instead of setting it.** `~/.profile`
  is read by any POSIX login shell, and `/bin/sh` is dash on Debian and Ubuntu, where
  `\[`, `\e` and `\a` mean nothing — so the prompt showed the escape at every line. A
  corrupted prompt is worse than an unnamed tab.

- **A ref's trailing newline reached the profile unfiltered**, splitting one `PS1`
  assignment across two lines of a file every login sources. Both halves of the title
  now take the same filtered name.

## [0.9.0] - 2026-08-22

### Changed

- **`--rm` is docker's `--rm`: the workspace goes when the session ends.**
  `dl <ws> --rm` and `dl <ws> --rm -- <cmd>` hand over a session and delete the
  workspace and its clone once it ends — which is what `--autorm` did, under the
  name docker gives it. The `rm` verb is unchanged and is the only way to delete a
  workspace *now*, so the whole grammar is `docker rm` beside `docker run --rm`,
  and neither spelling has to be read twice to work out which was meant:

  ```bash
  dl kinisi/repo@fix/x rm                            # delete it now
  dl kinisi/repo@fix/x --rm                          # shell; it goes when you exit
  dl kinisi/repo@fix/x --rm -- make test             # one command, then it goes
  aid kinisi/repo@fix/x 'fix the flaky test' --rm    # the agent runs, then it goes
  ```

  Everything the removal already promised is unchanged: it stops at work that is
  nowhere else and leaves the workspace standing, it collects a build that died in
  `postCreateCommand`, and the exit code is the session's and never the removal's.
  `--force` still does not compose with it — that is `dl <ws> rm --force`, which is
  where docker keeps its `-f` too.

### Removed

- **`--autorm` is now spelled `--rm`.** A rename and nothing else; the behaviour
  above is what it always did. The old spelling is recognised and refused with the
  new one rather than dropped, so a line recalled from history says what happened
  instead of quietly doing nothing:

  ```
  $ dl <ws> --autorm
  --autorm is now spelled --rm: 'dl <workspace> --rm' opens the workspace and deletes
  it when the session ends, the way 'docker run --rm' does. Use 'dl <workspace> rm' to
  delete one now.
  ```

- **`--stop` is retired, and so is appending `--rm` to cancel a line.** Both were
  the *suffix* form of a verb: typed at the end of a line that already asked for
  something and winning over it, so `aid <ws> 'review this pr' --rm` deleted the
  workspace and printed `--rm overrode the rest of the line`. That shape cannot
  survive a `--rm` that means "delete when the session ends" — the two spellings
  look like a pair, and one cancelling the line while the other runs it is exactly
  the pair nobody can keep straight. So `aid <ws> 'review this pr' --rm` now runs
  the review and deletes afterwards, and `--stop` refuses with the word to use:

  ```
  $ dl <ws> --stop
  --stop is no longer a flag: the flag spellings now modify a session (--rm deletes
  the workspace once one ends) rather than name a verb. Use 'dl <workspace> stop' to
  stop a workspace.
  ```

  For "I am done with this workspace", `dl <ws> rm` names it and `dl rm` picks it —
  and the pick marks several with TAB, which for a long `aid` prompt line is fewer
  keystrokes than recalling it to type at the end. What is genuinely gone is
  deleting a workspace without naming or picking it, by appending to whatever the
  last line happened to be.

  One consequence worth knowing: `dl prune <ws> --rm` used to remove `<ws>`, and
  is now the `prune` retirement's refusal, since nothing overrides a line any more.
  Add `--force` to that line and the `--force`-beside-`--rm` refusal is what you
  get, because the pair is the more confused half and is named first.
  `dl --prune` is unchanged.

- **`dl <ws> rm --rm` is refused as the two requests it is**, rather than being
  quietly treated as one of them. The sentence names the verb, which is the
  spelling that already does what such a line most likely meant.

## [0.8.0] - 2026-08-22

### Added

- **A host-side [herdr](https://herdr.dev) session now shows what the agent in a
  workspace is doing.** herdr shows, per pane, whether the coding agent in it is
  working, idle or blocked waiting for a human, and under `aid` it showed none of
  that. The cause is structural: herdr identifies a pane's agent from the pane's
  foreground process, and the host's tree is `aid → dl → ssh` with the agent inside
  the container, where no process table on the host can see it.

  It was measured rather than assumed. Two panes in one container, same claude —
  one running it directly, one behind `script -qc claude /dev/null`, which is the
  same pty-proxy shape as the ssh hop — produce equivalent detection snapshots, and
  herdr registers an agent for the first and `agent_not_found` for the second.
  Screen content is not the missing signal; process identity is. herdr takes an
  answer for that over its socket, so devlaunch supplies it.

  Three things cross the container boundary and nothing else. The socket, bind
  mounted at `/var/tmp/devlaunch-herdr.sock`. The pane's identity, on the agent's
  own command line rather than in workspace environment — a pane id is a fact about
  this session, and attaching to a running workspace skips the `up` that would
  refresh workspace environment, so the container would otherwise report into
  whichever pane was current when it was last built. And a hook wired to claude's
  `SessionStart`, `UserPromptSubmit`, `Notification`, `Stop` and `SessionEnd`,
  because a held report nothing updates is a badge that lies. `Notification` is the
  event that earns the feature: it is what claude fires when it is waiting for a
  human.

  Not herdr's own `integration install claude`: that hook sends only
  `pane.report_agent_session`, which registers nothing by itself — calling it
  against an unregistered pane still answers `agent_not_found` — so forwarding it
  would carry session metadata for an agent herdr does not believe exists.

  It pairs with the terminal title above rather than competing with it. herdr can
  read state from a title too, but `aid` suppresses claude's own title so the
  workspace id is what stands, which is exactly why the state comes from the hook:
  the badge says what the agent is doing and the pane name says where.

  On a host not running herdr nothing happens at all — no mount, no stage, no
  notice, every command line byte-identical. That is decided from whether a socket
  exists rather than from whether the feature is on, so it is true of the payload
  and not merely of its effects. `DEVLAUNCH_NO_HERDR=1` opts out, and
  `DEVLAUNCH_NO_TOOLS=1` covers it too. Mounting the socket gives the container
  control of your herdr session, which is the trade and the reason for the opt-out;
  it is on by default for the reason the forwarded GitHub token is.

  The stage can never fail a launch, and three things have to be true for it to do
  anything: a `python3` in the container, a claude configuration directory that is
  not shared with the host, and the socket mount — which lands only at container
  creation, so a workspace that predates it needs `dl <ws> recreate` rather than a
  restart. The middle one refuses rather than merging, and a mounted *parent*
  counts: `dl` never mounts `~/.claude` into a workspace, but this repo's own
  devcontainer does, so devlaunch's own workspaces report the stage and install
  nothing while the arbitrary repos `dl` exists to launch get the badge.

## [0.7.3] - 2026-08-22

### Fixed

- **The selector's invitation is drawn inside the picker, so TAB is discoverable
  at last.** The line that says what the rows are — and, for `dl rm`, `dl stop`,
  `dl up`, `dl code` and `dl dotfiles`, the only thing that says TAB marks several
  — was printed to stdout immediately before the picker opened. skim's first act is
  to switch to the alternate screen, which replaces the visible screen wholesale, so
  that sentence was gone for the entire time the picker was up and came back only
  once it had exited. Multi-select had shipped in every release since 0.6.0 with its
  one piece of documentation on a screen nobody could see while choosing.

  It is now skim's sticky header, which the picker draws itself, directly above the
  matches and below the search bar. Wording is unchanged. stdout keeps the line only
  for the run that has no picker to put it on — no terminal, so no header either,
  and stdout is the only surface left; on a terminal the sentence is shown once, in
  the one place it can be read.

  Proved on a pty, not in the options: the test runs `dl` on a real terminal and
  reads the screen back, which is the only seam that can tell an option that is
  spelled right from one that draws something. It pins both halves — the sentence
  is on the picker's screen, and it is not on the screen the picker covers — so the
  redundant print cannot come back unnoticed.

## [0.7.2] - 2026-08-22

### Fixed

- **Changing your Claude account on the host reaches the containers again.** The
  `claude-code` feature mounted `~/.claude` a path at a time, and four of those
  paths were *files*. A bind mount of a file is attached to the dentry, so when
  the host replaces it by rename — which is what Claude does on every token
  refresh, and on an account switch — the mount is left pointing at an inode with
  no name. The container reads it happily and forever, which is why nothing
  reported it as broken: a workspace created before the switch went on
  authenticating as the account you had left, and each one froze at a different
  moment, so three running containers held three different credentials files and
  none of them held the host's.

  `~/.claude` is now mounted as the directory, read-write, and a directory mount
  resolves names on each access — so it follows the rename and the container
  reads what the host has. `.credentials.json` and `.claude.json` have no mount
  of their own any more; they are reached through it.

- **The read-only mounts over `CLAUDE.md` and `settings.json` are gone, because
  they were not read-only.** The same rename removes a nested file mount from the
  namespace entirely, and the path then falls through to whatever the parent
  provides. Measured on Docker, both ways round, since the direction of the
  failure follows the parent and neither direction is safe: under a read-write
  parent the file ends up **writable**, so a protection the manifest still
  advertises is silently gone from the first host edit onwards, and under a
  read-only parent a read-write file mount ends up **read-only**, so a token
  refresh fails.

  A mount of a *directory* survives the same rename with its flags intact, so the
  read-only list is now exactly the five instruction directories — `agents/`,
  `commands/`, `hooks/`, `skills/`, `wf-skills/` — and every source in the
  manifest is a directory. A test asserts that rather than asserting the paths,
  because the tempting change is to protect the two files by naming them again,
  which passes review, appears in `docker inspect`, and stops being true on the
  next edit.

  The cost is stated where it is met rather than buried: `CLAUDE.md` and
  `settings.json` are writable from the container, and `settings.json` can name
  hook commands inline, so this is a real hole. It is the same hole the previous
  layout had after one edit, minus the claim that it was closed.

- **The pre-create hook no longer seeds empty files.** With nothing mounted a
  file at a time, a missing `.credentials.json` can no longer refuse the create,
  and Claude writes each of these itself on first use. An empty `{}` credentials
  file on a host that has never run Claude is indistinguishable from a logged-out
  session, and existed only to satisfy a bind source that is gone. The stale-mount
  heal stays, for containers built by the older layout that are still running.
## [0.7.1] - 2026-08-22

### Changed

- **The fuzzy selector's columns are the owner and the workspace id.** The picker
  drew `id | local | /a/long/path`, and both of the columns that have gone were
  answering a question nobody standing at the picker is asking: the middle one
  reads `local` for every workspace `dl` makes, since `dl` always hands devpod a
  path, and the last is the clone directory `dl` chose and manages — whose own
  last component is already the id beside it.

  What an id cannot say is whose repository it is. An id is
  `<repo-slug>-<ref-slug>-<suffix>`, so it carries the repo and no owner, and a
  fork and its upstream are two rows spelled the same. The owner column is
  derived from the source devpod already reported — a git URL's owner, or `dl`'s
  own clone layout read backwards — and never from `metadata.json`, which records
  the owner outright but is a file a warm launch must be able to prove it never
  opened.

  This is a search change as much as a display one: the row text is what the
  fuzzy matcher matches, so typing an owner now narrows the list, which no
  arrangement of the id alone could do.

  A workspace whose owner `dl` cannot establish — one opened from a path, from a
  URL that is not GitHub's, or a clone under a `repos_dir` a `config.toml` moved
  outside the cache — shows `-`, padded like any other owner so the ids stay in
  one column.

## [0.7.0] - 2026-08-22

### Added

- **Every launch names the terminal after the workspace, so a multiplexer's tab bar
  says which workspace a pane is.** `dl` writes the workspace id as an OSC 2 title
  just before the session takes the terminal — one escape sequence to stderr, and
  therefore no detection: zellij and tmux both read it as the focused pane's title,
  and a bare kitty or xterm reads it as the window title. zellij publishes
  `<session> | <pane title>` outward, so the id is what reaches the outer tab bar.
  `DEVLAUNCH_NO_TITLE=1` turns it off; a "no" variable rather than an opt-in one
  because, unlike `DEVLAUNCH_ZELLIJ`, what it does is write bytes the next shell
  prompt overwrites anyway.

  The workspace id rather than the spec, because it exists for every launch where
  the spec does not: a bare `owner/repo` still has its branch unresolved at that
  point, and `./some/dir` is not a spec at all. It is also already the container's
  hostname, so dl's title and the `user@host` an interactive prompt paints over it
  are the same string rather than two. It stays tab-bar short because devpod
  refuses to create or report a workspace whose name runs past 48 characters, not
  because dl truncates anything.

  Written to stderr because stdout is parsed by the completion machinery and by
  `wf`, and skipped unless stderr is a terminal — which is why `dl <ws> -- make test
  > log`, whose stdout is a file and whose terminal is still there, is still named.

- **`aid` starts claude with `CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1`, which is what
  makes the workspace name stick.** A terminal title has one value and the last
  writer sets it; claude writes one continuously from its own read of what the
  session is doing, so the two are not two signals but one contest that claude wins
  within a second. Turning claude's off is the trade worth taking: what claude is
  doing is already on screen in the pane, and which workspace the pane *is* is not
  otherwise anywhere. Scoped to `aid`, which is what decided to start claude — a
  `dl <ws> -- claude ...` somebody typed themselves is their command and not aid's
  to rewrite.

  Nothing new had to be plumbed for it. aid's agent table is already an env prefix on
  a payload that runs under `bash -lc`, so this is one more entry beside the
  `IS_SANDBOX=1` that was already there, and no host variable is forwarded.

## [0.6.1] - 2026-08-22

### Changed

- **The fuzzy selector's search bar is at the top of the picker, not the bottom.**
  The prompt is now the first line and the matches read downward from it, so the
  best match is the row next to what you are typing rather than the one furthest
  from it, and narrowing a query no longer walks the whole list up past the cursor.
  skim's default layout is the other way round — query at the bottom, list growing
  upward — and `dl` had been taking that default rather than choosing it. Nothing
  else about the picker moves: devpod's order is still the order, and TAB still
  marks any number of rows for the verbs that take several.

  The layout is now pinned by tests that open a terminal, run `dl` on it and read
  the screen back, rather than by ones that read the options `dl` asked for. That
  distinction is the whole of why it is worth saying: skim carries a `reverse` flag
  next to the layout, documented as shorthand for exactly this, which is expanded by
  a `build()` that the entry point `dl` uses never calls — so setting it compiles,
  reviews as the fix, and draws the old picture. Measured, not reasoned about.

## [0.6.0] - 2026-08-22

### Added

- **The fuzzy selector takes several workspaces for the verbs that can use them.**
  `dl rm`, `dl stop`, `dl up`, `dl code` and `dl dotfiles` (and the `--rm`/`--stop`
  spellings) with no workspace named now open the picker in multi-select: TAB marks
  any number of rows, Enter applies the verb to each in turn, so five dead
  workspaces are cleared in one visit instead of five. Every marked workspace is
  attempted whatever happened to the ones before it — one `rm` refused over unsaved
  work does not drop the rest of the batch — and the exit code is the first
  failure's, so scripts still learn something went wrong. The forms that end in an
  interactive session (`dl`, `dl -- <command>`, `restart`, `recreate`, `reset`)
  still take exactly one, since several of those would just be sessions queued
  behind each other's exit.

## [0.5.0] - 2026-08-21

### Fixed

- **Workspace removal no longer leaks the devcontainer's Docker volumes.** Deleting
  a workspace now removes the two named volumes that workspace's devcontainer
  created — `<workspace-folder-basename>-pixi` from a devcontainer `mounts` entry,
  and `dind-var-lib-docker-<devcontainerId>` from the `docker-in-docker` feature —
  on every path that removes one: `dl <ws> rm`, the appended `--rm`, `--autorm` and
  `--purge`. Nothing in devlaunch had ever run a volume command, `devpod delete`
  removes the container and never a volume, and Docker never garbage-collects a
  *named* volume, so both outlived every workspace that made them. Measured on one
  development machine: **39 orphaned volumes holding 37.28 GB**, not one with a
  surviving workspace in `devpod list` (#324, #325).

  **The names are read from devpod's own record and never guessed from a pattern.**
  devpod writes down what it substituted into the devcontainer, and both names are
  built from that one read — so a workspace devpod never finished creating names
  nothing and runs no `docker` at all, rather than one carrying a made-up name that
  would be somebody else's disk. It is also why the names are read *before* the
  delete: `devpod delete` takes that record away with the workspace, so a removal
  that read afterwards would find nothing every time and look like it worked.

  **Best-effort by construction, and it cannot fail a delete.** The workspace is
  gone either way, and reporting failure would send the caller looking for a
  workspace that is not there — the same bargain the clone-removal arm beside it
  makes. A volume Docker will not release is a line on stderr; a machine with no
  `docker` says nothing at all, because a machine with no Docker never made these
  volumes.

### Changed

- **The sentence both cleanups end on now disclaims images rather than "images or
  volumes".** With the volumes of a deleted workspace actually removed, the old
  wording described a leak that had been fixed. Images stay outside deliberately
  rather than for want of a fix — they are shared between workspaces, expensive to
  rebuild, and which workspace owns one is genuinely ambiguous — which is why the
  sentence still exists (#325).
- **`devlaunch_core::api::workspace_delete` takes one more argument**, and so does
  `flows::lifecycle::purge_all_data`: an `Option<&Path>` for devpod's home
  directory, which is where the volume names are read from. Resolved by the caller
  rather than in core, for the reason every other environment answer is — the
  process that knows what its environment says hands the answer down, and a second
  answer inside core could disagree with the first. This is a breaking change to
  the frozen `api::` surface: an out-of-tree caller passes
  `devlaunch_core::flows::lifecycle::devpod_home().as_deref()` there, or `None` to
  keep the old behaviour of removing no volumes (#325).

## [0.4.1] - 2026-08-21

### Fixed

- **A dotfiles refresh can now recover a workspace whose chezmoi config predates
  a new template variable.** `chezmoi update` applies with the config rendered by
  `chezmoi init` at create, and nothing regenerated it — so a dotfiles repo that
  adds a variable left every existing workspace pulling fine and then aborting on
  `map has no entry for key`, on `dl <ws> dotfiles` and the attach refresh alike.
  The refresh now re-renders the config and applies again when the first attempt
  fails, after the pull rather than before it, since the template that names the
  new variable arrives in that pull. A workspace whose update succeeds never takes
  the branch.

## [0.4.0] - 2026-08-21

### Added

- **`aid` asks for the prompt while the workspace boots.** A promptless
  `aid <workspace>` on a terminal now starts the workspace booting in the
  background and reads the agent's prompt from the terminal while it does — typed
  free of shell quoting, submitted with Enter, and handed to the agent through
  the same rewrite an argv prompt takes. An empty Enter (or Ctrl-D) is the plain
  session a bare `aid` always started, and a piped stdin or `DEVLAUNCH_NO_TTY=1`
  skips the question entirely, so scripts are untouched. The boot is a background
  `aid --boot-up` child running dl's own `up` verb — the prewarm shape the
  per-workspace launch lock already serializes — with its output parked in a log
  and replayed after the Enter, so the build's progress is still seen, just not
  interleaved with the typing. Ctrl-C at the editor tears the whole boot down
  through the shared interrupt disposition: the boot child kills its `devpod up`
  and unlinks the staged token, exactly as an interrupted foreground launch does.
  One visible seam: with `DEVLAUNCH_TIMING` set, the boot child's summary arrives
  inside the replayed log beside the foreground run's own.

- **`DEVLAUNCH_NO_ZELLIJ=1`: no zellij in the container, without giving up the
  tools.** A second opt-out beside `DEVLAUNCH_NO_TOOLS`, dropping the zellij stage
  from the setup pass and nothing else — the pass still runs, the container is still
  named, and `gh` and `claude` are still probed for, lent and installed.

  Two variables because they answer two questions. A host whose containers get
  zellij another way — their own dotfiles, a base image, a devcontainer feature — or
  which wants none in there at all, is asking for one stage to stop running;
  `DEVLAUNCH_NO_TOOLS=1` is the switch that would also surrender the `gh` and
  `claude` guarantee `dl` forwards a GitHub token for, which is a large price for
  one `command -v`. The two are an **and**: the stage runs only when neither
  variable asked for it to go, and all three ways of being without it compose the
  same script byte for byte.

  Deliberately unrelated to `DEVLAUNCH_ZELLIJ`, which decides whether a
  `dl <ws> -- <cmd>` first makes sure a zellij *session* exists to open panes into.
  That one already tolerates a container with no zellij — its setup is allowed to
  fail and the command runs regardless — so the two switches compose without either
  one having to know about the other.

### Changed

- **A `dl <ws> up` against a container that is already up no longer pays the tools
  round trip.** The setup pass is one `devpod ssh`, ~1.7s of which almost all is
  connection and process setup rather than the script it carries, and a
  long-provisioned workspace was paying it on every launch to be told the same thing
  as last time. The verdict is now written down — one small JSON file per workspace
  under `${XDG_CACHE_HOME:-~/.cache}/devlaunch/tool-verdicts/` — and reused.

  **What makes a written-down verdict stop being true is a container that is not the
  one it was about**, and the host can read that without asking anything: devpod
  rewrites `workspace_result.json` on the way out of every completed `up`, whoever
  ran it — `dl`, VS Code, a hand-typed `devpod up`, a `--recreate`. The marker
  records that file's mtime and is believed only while the mtime is still *equal* to
  it. Equality rather than "no newer", because the question is which container this
  is and not how old the answer is. Every other doubt — no marker, one that will not
  parse, a workspace with no single result file to key on — also reads as no verdict,
  and every one of those falls back to making the trip, which is exactly the
  behaviour that shipped before.

  **Only a launch that found the container already running skips it**, and the
  hostname is why. `sudo hostname <ws>` is a stage of that same pass, and the name
  lives in the container's UTS namespace, which docker rebuilds from the container's
  config on every start — so a `devpod up` that created a container or started a
  stopped one has lost the name, and the pass has to run again to set it before the
  session reads it into a prompt. The two paths that skip are the `dl <ws> up`
  top-up (the pre-warm, where the trip is paid most often) and a launch that waited
  on a sibling which had already brought the workspace up. The pass after this
  launch's own `devpod up` always travels.

  Only a pass that probed *provisioned* is recorded. A lend, an install and a kept
  shim are not: `ShimKept` in particular is a documented residual in which a
  container re-attempts one failing transfer on every `up`, and a marker would
  quietly turn that into never attempting again. Each of those is followed by a
  later pass that probes provisioned, and that is the pass that records.

### Fixed

- **`aid`'s completion refresh no longer dies on arrival.** dl re-spawns its
  detached completion refresh through `current_exe --update-cache`, which under
  `aid` is `aid --update-cache` — a line aid used to refuse as "aid needs a
  workspace", so every refresh an aid launch fired silently failed and
  completions never refreshed. aid now forwards `--update-cache` verbatim to dl.

## [0.3.3] - 2026-08-21

### Added

- **`--autorm`: the workspace goes when the session does.** `dl <ws> --autorm` and
  `dl <ws> --autorm -- <cmd>` delete the workspace and its clone once the session
  they handed over has ended, the way `docker run --rm` does; `aid` takes it too,
  appendable like `--rm` but keeping the prompt, so the agent runs and *then* the
  workspace goes.

  The removal is `dl <ws> rm`'s rather than a second one, which decides three things
  at once. It goes through the **unsaved-work guard**, so a clone holding
  uncommitted or unpushed work — or one git could not read to find out — refuses,
  names which, and leaves the workspace standing: the flag never decides that your
  work was disposable, which is what makes it safe to leave on a line you recall.
  It resolves the target through the same `target::resolve` the `rm` verb uses, at
  the cost of one `devpod status` on the exit path, so `--autorm` and `rm` cannot
  disagree about which workspace they are addressing. And the **launch's** exit
  code is what reaches the shell — `dl repo --autorm -- make test` exits with the
  test's status — because a cleanup that refused is not the test failing.

  **What counts as "there is something to remove" is carried, not inferred from the
  exit code.** `dl` returns exit 1 both for a workspace that never existed and for a
  container that came up and would not open a session, and those are opposite answers
  to that question — so `render_launch` now reports a `Reached` beside the `Ending`.
  The case this gets right is a `devpod up` that dies in `postCreateCommand`: it
  leaves the container **running**, devpod's record written and the clone cut (which
  is why `lifecycle::create_record` exists at all), so an unattended
  `dl owner/repo --autorm -- make test` against a broken devcontainer would otherwise
  leak, every run, exactly the workspace the flag was reached for. A session devpod
  refused, and an OpenSSH that is not installed, leave the same thing behind and are
  collected for the same reason. A launch that stopped before devpod was asked for
  anything removes nothing.

  **The completion cache is rewritten after the removal, not only before it.**
  `Refresh` is one detached child per command, and the launch spends it the moment
  the session returns — describing a world with the workspace still in it. The new
  `Refresh::rearm` lets the one command that legitimately changes the workspace list
  *twice* spawn a second child, so tab-completion stops offering a workspace that has
  just been deleted instead of going on offering it until the cache TTL expires.

  `--force` does **not** compose with it, and is refused rather than ignored: a
  `--force` habitually appended to a recalled `--autorm` line would destroy work
  hours later, unattended, with nobody reading the sentence that explained it. Run
  `dl <ws> rm --force` when that is what you mean.

  Every verb word refuses the flag rather than dropping it, and `code` is why that
  has to be a refusal — it returns while VS Code is still connecting, so honouring
  `--autorm` there would delete the container out from under a window that is still
  opening. `restart`, `recreate` and `reset` are refused for a different reason
  worth not conflating with it: those three *do* end in a session, so the removal
  would work behind them, and they are out because `--autorm` is the throwaway
  workspace rather than a cleanup modifier on every verb that ends in a shell. The
  refusal names the two forms that work instead of claiming those verbs hand over
  nothing. The grammar makes the flag unwritable rather than merely refused:
  `Autorm` is carried by the two `Verb` arms it is defined for, so no other arm has
  a field to put it in, and widening it later is adding arms there.

  Best-effort by construction, and documented as such: `dl`'s Ctrl-C disposition is
  a signal handler that `_exit`s, so a Ctrl-C during the container build — or a
  closed terminal — ends `dl` before the session does and leaves the workspace
  behind. A Ctrl-C *inside* a running session is unaffected, since the terminal is
  in raw mode and the interrupt goes to the remote process.

## [0.3.2] - 2026-08-20

### Fixed

- **A workspace whose create never finished is no longer attached to**
  ([#291](https://github.com/blooop/devlaunch/pull/291)). A `devpod up` that dies in
  its lifecycle hooks leaves the container **running**, so `devpod status` answered
  `Running`, the fast-attach arm fired, and `dl` attached to a workspace devpod never
  finished setting up — on that launch and every later one, because a running
  container was the whole test. What the user saw was not a setup error: devpod
  records a create's result only on its way out of a *successful* `up`, and the
  remote user lives in that result (`.MergedConfig.remoteUser`), so `devpod ssh`
  without one falls back to **root**. Everything the image put on the remote user's
  PATH is then missing and the session dies naming whichever binary it reached for
  first, which has nothing to do with the cause.

  Measured against devpod 0.26.1 in an isolated `DEVPOD_HOME`, with a devcontainer
  whose `postCreateCommand` exits 1: `devpod status` answers `Running`, no
  `workspace_result.json` is written, no `Host <id>.devpod` alias is published, and
  `devpod ssh --command whoami` answers `root` with `HOME=/root`. The result file
  survives `devpod stop`, a later `up`, and a `docker restart`, so reading its
  absence does not misfire on a workspace that was merely restarted.

  `dl` now reads devpod's own records and brings such a workspace up instead of
  attaching to it, which re-runs the hooks that failed and surfaces their failure —
  the diagnosis that was unavailable before. Three states, not two: a host whose
  devpod records cannot be read, or that holds one id under two contexts, is
  `Unknown` and attaches exactly as it did before, so the check only ever acts on
  positive evidence that a create did not finish. All three places that read
  "running" are covered — the fast attach, `dl <ws> up` (the verb documented as the
  recovery, which previously answered `already running` and declined to perform it),
  and the sibling-skip on the far side of the launch lock, where a launch that
  waited out a failing sibling would otherwise inherit its container.

  The one accepted cost: a workspace created by a devpod too old to write
  `workspace_result.json` is rebuilt **once**, and the rebuild writes the file.

### Changed

- **The workspace-id length budget is pinned where the two sweeps meet**
  ([#282](https://github.com/blooop/devlaunch/pull/282)). Tests only, no behaviour
  change. `every_repo_length_fits` and `every_ref_length_fits` each move one length
  at a time, but the cap is a function of the *pair* — the repo slug decides how much
  room `fit_ref` gets — so reintroducing the pre-[#64](https://github.com/blooop/devlaunch/issues/64)
  hole (guarding at a literal instead of at the budget) left a 30-character repo with
  a one-character ref deriving an over-long id while the other 63 tests in the module
  still passed. The cross product now covers it, and asserts the budget is *reached*
  as well as respected, because a budget nothing reaches would pass a bound test
  while truncating harder than the format intends. Two boundary tests join it: the
  repo-slug floor against the total budget, and the ref shapes the segment pass
  cannot shorten.

## [0.3.1] - 2026-08-20

### Fixed

- **This repo's devcontainer installs the committed lock instead of solving its
  own** ([#288](https://github.com/blooop/devlaunch/pull/288)). `postCreateCommand`
  ran a bare `pixi install`, and a bare install treats a lock it cannot read as a
  missing one: it warns, exits 0, solves a fresh environment, and rewrites the
  tracked `pixi.lock` on the way past. Measured against this repo's own manifest
  and lock with the pixi the container pinned before #281 (0.63.1, committed lock
  version 7), that install exits 0 having rewritten `pixi.lock` from version 7 down
  to 6, where `pixi install --frozen` exits 1 and names the version gap. The solve
  also reaches the network — resolving pypi dependencies alongside conda ones needs
  a conda-pypi name mapping fetched remotely — and a create whose fetch failed died
  in `postCreateCommand` with the workspace never opening, which is how this
  surfaced. #281 pinned the container's pixi so it *can* read the lock; `--frozen`
  is the other half, because a create ignoring the lock is not a version question.
  With the mapping cache deleted, `pixi install --frozen --offline` installs the
  default environment and never recreates it, where a solving install does. No
  change to what ships: `dl` and `aid` are untouched.

### Changed

- **The dev-loop names build the implementation that ships**
  ([#268](https://github.com/blooop/devlaunch/issues/268)). `./dev.sh` compiles
  `rust/` and installs the two binaries as `dl-next`/`aid-next`; inside this repo's
  devcontainer, `pixi run dl` and `pixi run aid` are `cargo run` over the working
  tree. Both used to be the Python build, so after the 0.1.0 cutover the `-next`
  names previewed something that was no longer what shipped. A `dev-build` cargo
  feature appends `-dev` to the version line, so `dl-next --version` prints
  `dl <version>-dev` where the released `dl` prints the bare version — divergence
  row 16 removed Python's `(dev, editable from <tree>)` suffix and left the two
  builds distinguishable only by the name they were typed under. Nothing that ships
  enables the feature. The trade `dev.sh` makes is now the opposite one: a compiled
  snapshot that moves when you re-run it, where the editable install had no build
  step and no snapshot.
- **The pixi Rust pin names one toolchain.** `rust = "1.97.*"` allowed a patch the
  gate never used, while AGENTS.md told a reader the environment was "pinned to the
  1.97.1 that rust-toolchain.toml names". Tightened to `1.97.1.*`, which is what the
  lockfile already held, and kept in lockstep by a test.

- **A fake devpod honours `--ignore-not-found`.** The test shim refused a delete of
  a workspace that was already gone, where real devpod v0.26.1 exits 0 — and
  `dl <ws> rm --force` passes that flag on every forced remove, so a run against an
  absent workspace failed under the shim and succeeded against the real thing. The
  shim is what the Rust integration tests use as their whole devpod, so a fidelity
  gap there is the one way a fake can do real harm.

### Removed

- **The Python implementation and the parity harness are retired**
  ([#267](https://github.com/blooop/devlaunch/issues/267)). `dl` and `aid` have been
  compiled binaries since 0.1.0; the `devlaunch/` Python package was kept afterwards
  as the frozen reference implementation a two-way parity ratchet compared the Rust
  build against. With the manifest empty since cutover, what that ratchet asserted
  was that two implementations agreed — and there is one now. Gone with it:
  `rust/parity.py`, `rust/parity-manifest.txt`, `rust/spec-ledger.md`,
  `rust/pending-count.txt`, `rust/golden_vectors.py`, `rust/tools/`, and the ~1,200
  mock-based tests that judged Python internals. The goldens under `rust/` stay —
  they pin today's contract, whoever wrote it — and so does the divergence table in
  `docs/rust-rewrite-plan.md`, which is still cited by row number throughout the
  Rust sources.

  No user-facing behaviour changes: nothing published contained the Python package
  after 0.1.0. What a contributor sees is that CI no longer runs a py310–py313
  matrix (the interpreter was the product's and is now only the harness's), the root
  `pyproject.toml` builds nothing, and `pixi run test` builds
  `rust/target/release/{dl,aid}` first because the acceptance suite judges the
  binaries from outside. That suite did **not** retire: `test/` still spawns the real
  binaries against a real devpod and against the fake one, through the
  `DEVLAUNCH_DL_CMD` seam, which now defaults to the release build.

  The lending contract's README guards moved into
  `rust/devlaunch-core/src/flows/provision/`, where the constants and script
  generators they assert against actually live.

## [0.3.0] - 2026-08-20

### Changed

- **Workspace ids may now be 47 characters instead of 38, so long branch names
  keep their tail.** The budget was never a limit anything enforced: devpod's own
  ceiling is 48 and fatal (`workspace name cannot be longer than 48 characters` —
  a 49-character id is refused, not truncated), and 38 was devlaunch reserving 10
  characters for downstream tooling that stacks prefixes onto the container name
  against a 64-byte limit. 47 spends nine of those characters on legibility and
  keeps one against devpod's wall, leaving ~17 for whatever bolts itself on.
  `kinisi_ros@ags-devcontainer-tooling-support` reads
  `kinisi-ros-ags-devcontainer-tooling-su-lenevere` rather than
  `kinisi-ros-ags-devcontainer-t-lenevere`, and a dependabot ref keeps the whole
  action name (`devlaunch-dependabot-codecov-action-6-sifivasa`). Truncation
  policy has no effect on collisions — the eight-character suffix is hashed over
  the full `(owner, repo, ref)` triple before anything is cut — so nothing about
  uniqueness moves with this. Existing containers are unaffected: `dl` addresses
  a workspace by the devpod id recorded in `metadata.json` (#88), so an id that
  was derived under the old budget keeps opening the same container. A clone
  directory whose leaf does change is re-cloned under the new name on the next
  launch, leaving the old directory for `dl --prune` to report.

## [0.2.2] - 2026-08-20

### Fixed

- **The tools devlaunch installs no longer edit the container's own pixi
  manifest.** `gh`, `claude` and `zellij` go into `~/.devlaunch/pixi` rather than
  `~/.pixi`, because `pixi global install` is not only an install: it is an edit
  to `$PIXI_HOME/manifests/pixi-global.toml`, a *declarative* file that in a
  container already has an owner. Writing there cost something in both
  directions. `pixi global sync` removes every environment the manifest does not
  list, so a dotfiles apply that rewrote the manifest and synced **uninstalled**
  the zellij devlaunch had just installed — invisibly, and the next launch
  reinstalled it, forever. And the manifest is not always a file: a devcontainer
  is free to symlink it onto a tracked file inside the checkout, and
  `kinisi_ros`'s does, so the append landed in the work tree and every
  `git status` in the workspace came up dirty. An install that dirties the tree
  it was pointed at is the launch damaging the work it exists to serve, and
  `dl` launches arbitrary repos. A home devlaunch created makes both
  unrepresentable rather than handled: nothing syncs that manifest, and no repo
  state can sit beneath that path.

  Not `~/.local/share/devlaunch/pixi`, which is the conventional path and the
  wrong one here — containers bind-mount `~/.cache`, `~/.config` and
  `~/.local/share` straight from the host, so a prefix tree under one would be
  shared by every container on the machine and written into your own home;
  prefixes are baked with absolute paths, which is prefix-dev/pixi#5476, the
  hazard the shared package cache already keeps `PIXI_HOME` away from.
  `PIXI_HOME` is set only for devlaunch's own install scripts and never exported
  into the login profile, so **your own `pixi global install` in a workspace
  still goes to your own `~/.pixi`**; only the bin directories go on `PATH`.

  Existing containers are untouched: their tools are already on the login `PATH`,
  so the presence check passes and nothing is reinstalled. The devcontainer
  feature's installer still writes `~/.pixi` deliberately — it runs at image
  build time, where that path is the image's own and there is no checkout to
  dirty.

## [0.2.1] - 2026-08-20

### Changed

- **`dl --help` puts the verbs and the examples above the options table.** clap's default
  layout renders every flag between the usage line and the `after_help` block, so the half of
  this CLI clap cannot describe from its own arguments — the workspace verbs, the examples, the
  suffix-flag and retired-word notes, the environment variables — sat below fourteen options
  nobody opened `--help` to read. The examples and the verb list now come straight after the
  usage line (`before_help`, plus a `help_template` that is clap's own default with
  `{before-help}` moved above `{all-args}`), `Environment:` stays last, and a unit test pins
  the order. Note that clap already does this for a CLI whose verbs are subcommands — it writes
  `Commands:` before `Options:` — and dl's verbs are positional words only because the grammar
  is workspace-first, so this is the layout clap would have produced anyway. Same flags, same
  verbs, same text, for `-h` and `--help` alike.
- **The README is ordered the same way, for the same reason.** The options table, the workspace
  id derivation and the purge/prune/reconcile and disk-accounting detail used to come before
  the things someone actually types, and `## Examples` sat 1200 lines down. What a reader needs
  on the way in — features, install, usage with the examples beside it, workspace and global
  commands, `aid` — is now the top half; a rule and a note mark where reference begins; and the
  header carries a two-row index. The `dl --ls` table was split out of `## Global Commands`
  from the 500 lines of cleanup detail beneath it, now `## Cleaning up: purge, prune,
  reconcile`. One duplicated example block (`## Workspace Sources`) was folded into
  `### Examples`. Every existing anchor still resolves.

## [0.2.0] - 2026-08-20

### Added

- **`--stop` and `--rm` can be appended to a line that already says something
  else.** Deleting the workspace you were just working in used to cost an edit in
  the middle of a long line: `aid owner/repo@fix/x 'review this pr'` recalled from
  history had to have its prompt removed before a verb would fit, and `dl <ws>
  'review this pr' --rm` was `Unknown command 'review this pr'`. The two
  flag-spelled verbs are now a suffix: recall the previous line, type `--rm
  --force` at the end of it, and the workspace goes. `dl prune <ws> --force` with
  `--rm` appended works too — a leading verb word is no longer mistaken for the
  workspace name — and `aid` peels the same flags off the end of its own argv, so
  the prompt never reaches an agent. Whatever the suffix displaced is named on
  stderr before anything is removed (`--rm overrode the rest of the line: 'review
  this pr' was not acted on.`), because a line that deletes a workspace must not
  silently carry an instruction it will not carry out. The peel is bounded to the
  exact words at the very end of the line, so a prompt mentioning `--rm`, or one
  ending in a bare `--force`, is untouched; a `--` command tail cannot be
  overridden at all. Unsaved work still refuses the delete without `--force`.
  Divergence row 30.

### Removed

- **`prune` is no longer a spelling of the `rm` verb.** `dl <ws> prune` deleted one
  workspace; `dl --prune` removes clone directories and no workspace at all. One
  word, two unrelated commands, told apart by two dashes — so reaching for the wrong
  one either lost a workspace that was meant to be kept, or was refused with
  `--prune takes no workspace: it is not a workspace command.`, a sentence that
  cannot explain what happened. The verb spelling now says what to use instead and
  names both commands. `dl --prune` is unchanged, and `dl <ws> rm` is what deletes a
  workspace. The word is still recognised rather than forgotten, so it is never read
  as a workspace name: a `dl prune <ws> --force` line recalled with `--rm` appended
  still removes `<ws>`, and `dl stop prune` still stops a workspace that really is
  called `prune`. Divergence row 31.
## [0.1.2] - 2026-08-20

### Added

- **A clone refused as not-found names the owner dl knows.** `dl kinisi/kinisi_ros`
  where the repository is `kinisi-robotics/kinisi_ros` used to end at git's own six
  lines — "Repository not found" plus ssh advice — which read identically to a
  permissions problem and named nothing to try instead. dl now checks the same
  completion cache the shell offers and adds one line: `Did you mean
  'kinisi-robotics/kinisi_ros'?`, with the branch carried back when the spec had one.
  Only a host's own not-found wording earns it, and only when the cache does *not*
  also know the repository under the owner typed — so a refused key, a dead network
  and a revoked permission are all left alone. git's text above it is unchanged in
  every case. Divergence row 29.

## [0.1.1] - 2026-08-20

The Rust port's review follow-ups ([#265](https://github.com/blooop/devlaunch/pull/265),
closing #262, #263 and #264). No command grammar or JSON shape changed.

### Fixed

- **Three messages render Python's exact wording again.** An unsafe git ref name reads
  `Invalid git ref name: '--evil'` instead of a Rust debug rendering, and an unfetchable
  recorded default branch gets Python's own sentence (`Cannot fetch recorded default
  branch: ...`). Restorations, not divergences — the parity goldens pin them.
- **Provisioning notices stream as they happen** instead of arriving in a batch after the
  install finishes — a cold tool install streams hundreds of megabytes, and the warning is
  worth something while it is still happening. Line bytes unchanged.
- **A `--purge` failure is reported once**, at the step where it happened, instead of twice.
- **`--reconcile` reports each adoption's actual ending** — done or refused, in the order they
  were attempted — instead of inferring success from absence in a refusal list.
- **Two overlapping completion-cache refreshes can no longer clobber each other**: each write
  stages through its own per-target, per-process temp name. Final paths and bytes unchanged.
- **The background completions refresh survives `pixi global update` swapping the binary
  mid-run**: when `current_exe()` names a deleted path, the refresh child is spawned by bare
  name through `PATH` instead of failing silently.

### Changed

- **`devlaunch-core`'s public API is frozen by CI.** A `cargo public-api` snapshot
  (`rust/devlaunch-core/public-api.txt`) is checked on every PR; 50 declarations the binaries
  never name were demoted to `pub(crate)`. The `--ls --json` document remains the one external
  contract.
- **The strict `metadata.json` reader is divergence row 28**: `NaN`/`Infinity`, numbers beyond
  f64 range and lone-surrogate escapes — values no build of dl ever writes — read as corruption
  and quarantine the file (bytes intact) where Python's `json.loads` accepted them.

## [0.1.0] - 2026-08-19

### Changed

- **`dl` and `aid` are Rust.** Same commands, same cache, same `metadata.json`; a compiled
  binary instead of a Python package. The port, its order, and the complete list of what
  changed on purpose are in
  [docs/rust-rewrite-plan.md](https://github.com/blooop/devlaunch/blob/main/docs/rust-rewrite-plan.md)
  — the [divergence table](https://github.com/blooop/devlaunch/blob/main/docs/rust-rewrite-plan.md#divergence-table-grade-c)
  is that list, 24 numbered rows, and nothing outside it changed by intent. The Python build is
  feature-frozen at 0.0.29 and stays in the repository as the reference the parity harness runs
  against.

  The four rows most likely to be noticed:

  - **The fuzzy selector is built in** (row 6). No `fzf` on `PATH`, no `iterfzf` — one launch-failure
    class gone. With no terminal (`dl < /dev/null`) the picker declines silently where fzf wrote
    `inappropriate ioctl for device`; stdout and the exit code are unchanged.
  - **Reserved verbs win over bare workspace specs** (row 1). `dl stop` opens the selector to stop
    something rather than looking for a workspace named `stop`, and every verb takes the workspace
    on either side (`dl stop <ws>` and `dl <ws> stop`).
  - **Usage errors exit 2** (row 14), clap's convention, where the old build exited 1: unknown flags,
    `--json`/`--size` without `--ls`, two global commands at once, and the other combinations the
    documented grammar never meant to accept and used to discard silently (row 15).
  - **No tracebacks, ever** (row 4). A failure is one line with the same exit code; OS reasons read in
    Rust's phrasing (`Permission denied (os error 13)`).

- **Both channels ship two binaries and nothing else.** The PyPI wheel is a maturin bin-wheel
  (linux-64, `manylinux_2_28`: glibc 2.28 and newer — Ubuntu 20.04, RHEL 8) and the conda package is
  built with `cargo install`. Neither depends on Python, `iterfzf` or `tomli` any more; `devpod` on
  `PATH` is still the one requirement, and the conda package still declares it. The version is read
  from `rust/Cargo.toml` by everything that names one, so the wheel, the conda package and
  `dl --version` cannot disagree.

### Removed

- **The `(dev, editable from <tree>)` suffix on `--version`** (row 16). It came from the installed
  Python package's PEP 610 metadata, which a compiled binary does not have; `dl --version` now always
  prints the bare version. Released builds printed identically before.

### Rollback

0.0.29 is the last Python release, and going back to it needs no cleanup: both builds read and write
`metadata.json` at schema 2 under the same locks, so every workspace survives the downgrade.

```bash
pixi global install --channel conda-forge --channel https://prefix.dev/blooop "devlaunch<0.1"
pip install "devlaunch<0.1"
```

## [0.0.29] - 2026-08-18

### Fixed

- **The host's Agent Skills reach the container: `~/.claude/skills/` and
  `~/.claude/wf-skills/` are mounted read-only.** The claude-code feature's
  allow-list left both out, so a workspace this repo's devcontainer built came up
  with no `~/.claude/skills` at all — every skill installed on the host invisible
  inside, `/wf` and the rest of blooop/wayfinder's bundle included, which is how
  a `wf` launch into a node lands in a session that cannot see the skill it was
  launched to run. Two paths rather than one because `wf skills install` leaves
  *relative* links (`skills/wf -> ../wf-skills/wf`) and the bodies live in the
  sibling: mounting `skills/` alone delivers a directory of dangling links.
  Read-only, like `commands/` and `hooks/`, so the allow-list gains no write path
  onto the host — a skill is executable instructions. The one cost: `wf` refreshes
  its links on every launch, so a `wf` run from *inside* a container now prints
  that it could not, and carries on.

- **A launch reads every arm of the base answer, so a third one cannot be mistaken
  for a fresh base** ([#245](https://github.com/blooop/devlaunch/issues/245)).
  0.0.28 shipped the stale-base report; `prepare_cold` still consumed it with a bare
  `isinstance` check, which would have read an arm added later as a fresh base — the
  silent launch-from-stale-cache the sum type was introduced to close. The dispatch
  now names both arms and refuses an unhandled one, and the default branch travels
  as one name-or-why value rather than a name and a reason that can disagree.

## [0.0.28] - 2026-08-18

### Fixed

- **A launch that could not refresh the ref it bases on now says so, instead of only
  logging it** ([#245](https://github.com/blooop/devlaunch/issues/245)). 0.0.27 shipped the
  guarantee that a new branch is cut from the default branch's freshly fetched tip; this
  closes the three degraded arms beside that happy path, each of which used to proceed
  from a cache of unbounded age behind nothing but a `logger.warning`: the follow-up fetch
  of the default branch failing after the remote had confirmed the branch is new, the
  default branch not resolving at all (which cut the branch from the bare cache's own
  `HEAD`), and a recorded default-branch name the fetch validator refuses. Observed in the
  wild on `blooop/bencher`: a workspace checked out **201 commits behind** `origin/main`
  reporting success, which then reproduced a deprecation warning upstream had already
  fixed.

  `ensure_branch` now answers with which of the two things it delivered — a fresh base, or
  a stale one naming the unrefreshed ref and the reason nothing refreshed it — and a cold
  launch turns a stale answer into one consequence-stating line: `Prepared
  'owner/repo@branch' from the cache's 'main', which could not be refreshed (…); it may be
  behind the remote.` That is the line an agent harness reading `dl`'s output can act on,
  and it is emitted only when it is true.

  **Nothing became fatal, deliberately.** Launch-from-cache on an unreachable remote is
  the contract [#144](https://github.com/blooop/devlaunch/issues/144) settled and it is
  unchanged: losing the network still costs you freshness rather than the workspace. The
  happy path's network cost is unchanged too — still one targeted fetch, two when the
  branch is brand new. What changed is that a stale base can no longer pass for a fresh
  one silently.

  Two limits worth stating, both unchanged and both scoped out on purpose. Relaunching a
  workspace clone that already exists does not advance it — a plain checkout preserves
  local work, and the fast attach skips host preparation altogether — so freshness is a
  property of the launch that *creates* a workspace. And a branch that already exists on
  the remote is launched at its own tip, which may legitimately sit behind the default
  branch.

## [0.0.27] - 2026-08-18

The Rust rewrite is deferred, and Python remains the implementation. 0.0.11 called
itself the last release of the Python implementation, on the go decision recorded in
[#53](https://github.com/blooop/devlaunch/issues/53); 0.0.12 and 0.0.13 have shipped
since, and there is no cutoff to plan around now. Nothing about how you install or run
`dl` changes, and no release is withdrawn — this only retires an expectation the
changelog had set.

What it does change is what is worth doing to this codebase. Work that was ruled out as
wasted motion in front of a rewrite — the `dl.py` structural refactor #53 was gating,
and paying down anything scoped as "the Rust version will fix it" — is back on the
table and should be judged on its own merits.

### Added

- **Every workspace now has `zellij` on `PATH`, so an agent can open a terminal beside
  itself** ([#242](https://github.com/blooop/devlaunch/issues/242)). With a session
  running in the container, `zellij -s devlaunch action new-pane -- <cmd>` opens a
  working pane from a completely non-interactive command, with no terminal attached to
  anything — which is what lets an agent inside a container hand you a shell next to it
  that you can attach to and type in. It depends on no dotfiles and on no repo's
  `devcontainer.json`, because `dl` launches arbitrary repos and a guarantee that
  depended on the image would not be one.

  zellij comes from pixi, container-side, and that was decided by measurement rather
  than taste: a warm `pixi global install zellij` against the shared package cache cost
  0.56s, 0.23s and 0.23s over three fresh containers (3.0s against an empty cache).
  The alternative on the table — mounting a static musl binary downloaded host-side —
  is faster still but adds an upstream GitHub-release dependency and a bind mount that
  only lands at container creation, which is not worth buying for a fifth of a second.
  Because nothing here is a mount, an existing workspace picks zellij up on its next
  `dl <workspace> restart` rather than needing a full recreate.

  It rides the setup pass that every `devpod up` already pays, so it costs **no extra
  round trip**, and every launch after the first is one `command -v` — the whole warm
  pass measured at 50ms. It also **cannot fail a launch**: provisioning is a stage,
  whose failure is contained and reported by name, so a container with no network and
  no pixi opens exactly as it would have, without zellij. `DEVLAUNCH_NO_TOOLS=1` skips
  it along with the rest of tool provisioning.

- **`DEVLAUNCH_ZELLIJ=1` makes `dl <spec> -- <command>` run beside a zellij session**
  ([#242](https://github.com/blooop/devlaunch/issues/242)), so the command can open
  panes into it. **Off by default**, and off means no existing invocation changes
  meaning. The command runs *beside* the session rather than inside a pane of it, on
  purpose: a pane would hand the command's stdin, stdout and exit status to zellij, and
  `dl <ws> -- cmd > file` has to keep putting the command's own output in the file. A
  bare `dl <workspace>`'s session is untouched either way — it sends no command to
  wrap, which is what gets it a terminal from devpod, and it lands you in a login shell
  where `zellij attach -c devlaunch` reaches the session by hand. The one command a
  bare attach can send ahead of that shell is the opt-in `DEVLAUNCH_DOTFILES_ON_ATTACH`
  refresh, which is wrapped like any other command, so running both switches together
  means the session is already waiting when the shell arrives.

- **Every container `dl` creates now shares one host directory of downloaded pixi
  packages** ([#232](https://github.com/blooop/devlaunch/issues/232)). `devpod up`
  gains a bind mount of `~/.cache/devlaunch/pixi` (under `$XDG_CACHE_HOME` if you
  set one) onto `/var/tmp/devlaunch-pixi`, plus `PIXI_CACHE_DIR` pointed
  at it for both the workspace and the dotfiles install script — dotfiles that
  provision their tools with `pixi global sync` are the consumer, and devpod gives
  that script an environment separate from the workspace's, so the assignment is
  passed twice.

  Measured on a real pair of containers while building this: the first container
  downloaded 667 MB; the second, a fresh container finding the packages already
  there, finished its sync in **16 s having fetched 13 KB**. Two containers syncing
  against one empty cache at the same time both exited 0 and between them downloaded
  the same 667 MB rather than 667 MB each.

  **Deleting the directory is always safe**, at any moment, including under running
  containers — it holds nothing but re-fetchable package archives, and nothing inside
  a container refers into it. `dl --purge` takes it with the rest of the cache.

  Only the *download cache* is shared. `PIXI_HOME` is not, and must not be: installed
  environments are baked with absolute paths, and two containers on one environment
  tree is [pixi#5476](https://github.com/prefix-dev/pixi/issues/5476). Nor is it the
  host's own `~/.cache/rattler/cache` — a dedicated directory keeps a host-side
  `pixi clean cache` from pulling packages out from under a live container, and keeps
  containers writing as their own remote user out of a cache you rely on. A cache
  directory that cannot be created costs the sharing and not the launch: the container
  downloads its own packages, exactly as it did before. Nor does a source that is
  gone by the time the launch reaches it: the mount arguments are emitted only when
  the directory really exists, because a bind source that is not there fails
  `devpod up` and the `ssh` that follows a failed `up` starts the container anyway.

  **The container-side path is `/var/tmp/devlaunch-pixi`, and both halves of that
  are load-bearing** ([#240](https://github.com/blooop/devlaunch/issues/240)). It is
  outside every home directory, because a bind target whose parent the image does not
  ship is created by the runtime as `root:root` — pointed into `~/.cache`, this mount
  took the container's own home cache away from it on every image that ships no
  `~/.cache`, which the stock `devcontainers/base:ubuntu`, `base:ubuntu-24.04` and
  `rust:latest` do not. And its parent is world-writable, because a mount lands only
  when a container is created while `PIXI_CACHE_DIR` is re-applied on every `up`: a
  container that predates this gets the variable pointing at bare image filesystem,
  where pixi does not degrade to reading but fails the install outright. Measured as
  uid 1000 on the stock base with nothing mounted, `pixi global install jq` exits 1
  with `Permission denied` under `/var/cache/devlaunch/pixi` and 0 under
  `/var/tmp/devlaunch-pixi`. Being out of `$HOME` also puts the cache beyond dotfiles
  installs that chown a root-owned `$HOME/.cache` — which this mount used to
  manufacture, and the chown wrote through the bind onto the host.

  Both earlier targets existed only on `main`: [#232](https://github.com/blooop/devlaunch/issues/232)
  merged 2026-08-15 and the newest release, `v0.0.26`, is dated 2026-08-14, so **no
  release ever carried them** and there is nobody to migrate. What does need a
  migration is any container you built from `main` in between: mounts are fixed at
  creation, so it keeps the target it was born with until `dl <workspace> recreate`,
  and a `~/.cache` an earlier build left root-owned heals on that recreate but not on
  a `stop` and `up`.

  **Sharing requires the container's user to be able to write the host directory** —
  its uid matching yours, or root. This is a documented constraint, not something
  `dl` fixes: pixi fails an unwritable cache outright rather than reading it, and
  `dl` cannot see a container's uid before launching it. The common case is safe,
  since every mainstream base runs at uid 1000; the README states the limit and the
  recovery.

- **`DEVLAUNCH_DOTFILES_ON_ATTACH=1` refreshes dotfiles just before an interactive
  attach hands over the shell** ([#183](https://github.com/blooop/devlaunch/issues/183)).
  devpod applies dotfiles only when it *provisions* a workspace, so a long-lived one
  keeps whatever it was born with until somebody runs `dl <ws> dotfiles`. Set the
  variable and `dl` runs that same refresh for you, in front of the shell rather than
  behind it — dotfiles that arrive after the shell has started are dotfiles it has
  already finished sourcing.

  **Off unless you set it, and that is the feature.** An earlier attempt refreshed on
  every attach and cost every user a `devpod ssh` round-trip — ~1.7s, of which ~99% is
  connection setup — plus a git pull, to close a gap most of them did not have. Someone
  who has not asked for this sees no change at all: the spawn-count pins that measure
  the attach path are unedited and still green, which is the actual claim rather than
  the flag being present.

  Two limits, both deliberate. It **never runs for `dl <ws> -- <command>`**, on the same
  reasoning the attach has always applied — a one-shot renders no prompt and sources no
  interactive shell, so a refresh in front of it buys that command nothing and costs it
  a round-trip; that is the path agent launchers use. And it is **bounded at 60
  seconds**, spent inside the container, so an unreachable dotfiles remote or one
  waiting on a password nobody is there to type is a pause and then your shell rather
  than a hang. The bound signals the whole process group, so the git process actually
  doing the waiting dies too instead of lingering with the session held open.

  `dl <ws> dotfiles`, typed by hand, is unchanged and still unbounded: a deadline is
  worth having on the refresh nobody asked for, and is a way to abandon a half-finished
  `pixi global sync` on the one somebody did.

- **`dl --reconcile` re-points devpod workspaces the id-scheme change orphaned**
  ([#88](https://github.com/blooop/devlaunch/issues/88)). When workspace ids and clone
  directories gained a hashed suffix, `dl`'s own records were migrated and devpod's were
  not — on the reporting host, **36 of 39 devpod workspaces recorded a source folder that
  was missing (35) or was a config-only stub devpod had rebuilt from its cache (1)**,
  while the real checkout sat beside it under the new name. This matches the two record
  sets **by path, never by id** — the id is exactly what moved, so it joins nothing —
  rewrites devpod's `source.localFolder` at the clone that holds the checkout, and fills
  in the workspace id on `dl`'s record.

  **It deletes nothing, and it guesses at nothing.** A clone a live workspace already
  opens is never taken from it, a clone two dead records both match is claimed by
  neither, and an orphan with no clone to adopt is named and left standing — `dl` cannot
  know whether a workspace is finished with, and the two mistakes are not the same size.
  Shaped like `--purge` and `--prune`: print the plan, name what is being left and why,
  confirm, `-y` to skip. Running it twice changes nothing.

  It is deliberately **not** a mode of `--prune`, which states as its contract that it
  never touches a devpod workspace. A re-pointed workspace still needs
  `dl <workspace> recreate`: its container was built with the dead path bind-mounted, and
  no record change moves a mount. The plan says so before asking, not after acting.

- **`DEVLAUNCH_TIMING=json` reports a launch as one machine-readable document**, decomposed
  into five ownership-boundary stages — `handoff`, `host-prep`, `devpod-up`, `tools`,
  `attach` — with the finer per-subprocess spans nested inside the stage that paid for
  them, plus the total ([#194](https://github.com/blooop/devlaunch/issues/194)). A stage
  is total over its whole arm rather than over its round trips alone, so the host-side
  work between two spawns is attributed rather than lost. `DEVLAUNCH_TIMING=1` is
  untouched: the same flat prose summary, the same labels.

  A stage that never ran is **absent** from the document, never a `0.000s` that would
  claim it ran and cost nothing; a stage that raised on its way out is present, timed up
  to the failure, and marked `failed`. `worktree/` (the bare clone and its fetches, the
  lock waits, the LFS probe) and `tools.py` (the payload tar) gained spans, which the
  unmeasured launch still pays nothing for — with the switch off, both `span` and `stage`
  are the stdlib no-op.

- **Two env vars naming the hand-off seam**, read by dl and written by whatever launches
  it. `DEVLAUNCH_HANDOFF_T0` is the keystroke that resolved to this exec, as Unix epoch
  seconds (what `date +%s.%N` prints); the gap from it to dl starting becomes the
  `handoff` stage, which is the only measurement of exec plus interpreter startup that
  exists — `dl-timing: total` begins after both. `DEVLAUNCH_PREWARM_FIRED_AT` is when a
  prewarm was fired for this workspace, if one was.

  From the pair, the document reports what the prewarm was worth: the head start it
  bought, and which shape the launch then took — `hit` (already up), `partial` (queued
  behind a prewarm still running), or `miss` (this launch ran the `up` itself). The
  outcome is derived here rather than claimed by the firer, which fires and forgets and
  so can only stamp its own past action. No stamp means no field at all — not a zero, and
  not a `miss`.

- **`--prune` and `--purge` now end by naming the disk they do not free**
  ([#160](https://github.com/blooop/devlaunch/issues/160)) — one line, the same
  in both: devlaunch does not manage Docker images or volumes, the containers
  these workspaces used may still hold disk, and `docker system df` shows what
  Docker is holding. On the host this was measured a prune had 4.00 GB of stale
  clones to give back while `docker system df` read 86.5 GB of reclaimable
  images, 43.18 GB of volumes and 13.88 GB of build cache — so a freed figure
  printed on its own reads as all of it, and is off by an order of magnitude.
  A purge or prune you answered `n` to ends on it too: a report of what would
  go is exactly where the disk that would not is worth naming.

  A sentence, not a measurement: no `docker` process is started, so there is
  nothing to be slow and nothing to fail where Docker is absent or stopped. It
  points and never offers — no image ids to paste into `docker image rm`, and no
  `docker image prune -a`, which is unscoped and would take images devlaunch
  never built (the footgun [#129](https://github.com/blooop/devlaunch/pull/129)
  removed from `--purge`). devpod's images carry no devlaunch or devpod label, so
  a list of "yours" would be a guess.

### Fixed

- **Launching a branch now fetches exactly that ref first, every time — push upstream,
  then `dl` the branch, and you get the pushed tip**
  ([#144](https://github.com/blooop/devlaunch/issues/144), built in
  [#149](https://github.com/blooop/devlaunch/issues/149)/[#150](https://github.com/blooop/devlaunch/issues/150),
  merged as [#185](https://github.com/blooop/devlaunch/pull/185), which shipped without a
  changelog entry of its own; this adds it). The launch path used to refresh the bare
  cache through an interval-gated fetch, so any launch within `fetch_interval` (an hour
  by default) of the last one ran against whatever the cache held. The visible casualty
  was every brand-new branch — including each ticket branch `wf` asks devlaunch to cut —
  which was based on the cached default-branch tip rather than the remote's current one,
  silently up to an hour out of date with `main`. Now the requested ref is fetched
  unconditionally, and a branch that exists nowhere yet is created from a freshly
  fetched default-branch tip — one more targeted fetch, and no more than one. Offline
  behaviour is unchanged by design: a fetch failure warns and the launch of a cached
  branch proceeds. Every other ref still converges within `fetch_interval` via the
  detached updater sweep, so nothing new blocks the launch path.

- **An ssh key stored under a directory with a space in its name now reaches ssh whole**
  ([#225](https://github.com/blooop/devlaunch/issues/225)). Pushing a new branch with a
  named key builds `GIT_SSH_COMMAND`, which git hands to a shell rather than running as
  argv — so an unquoted path was split on whitespace, ssh got a truncated `-i` and the
  rest of the path as a hostname, and the push failed on the one piece of setup that
  naming a key exists to guarantee. The path is now shell-quoted, so any key path works
  regardless of what is in it. Keys at paths without shell metacharacters behave exactly
  as before.

  **A push git said nothing about now names its exit code instead of reporting `None`.**
  When the failure carried no stderr, the error read `Failed to push branch to remote:
  None` — a message with nothing in it to act on. Same class of gap
  [#212](https://github.com/blooop/devlaunch/issues/212) guarded against in the
  branch-creation arm, one function over (that arm printed an empty tail on a silent
  failure until [#234](https://github.com/blooop/devlaunch/issues/234), below, brought all
  three arms onto one answer).

- **A branch creation git said nothing about now names its exit code too**
  ([#234](https://github.com/blooop/devlaunch/issues/234)). A creation that failed with no
  stderr to quote raised `Failed to create branch: ` — a message that ends at the colon,
  and so reports only that something went wrong, which the exception itself already said.
  It now reads `Failed to create branch: git branch exited 128`, the answer the push arm
  has given since [#225](https://github.com/blooop/devlaunch/issues/225). Failures git did
  explain read as before, save that the quoted text no longer drags git's trailing newline
  into the middle of the sentence; which failures count as the benign "branch is already
  there" is unchanged.

  Behind all three — branch creation, branch push, and ref fetch — the text is now derived
  in one place rather than three. The missing-stderr guard, the trim and the exit-code
  fallback can no longer drift apart between siblings, and the reasoning for them is
  written once where they share it instead of restated at each site.

- **The rest of the git failures `dl` reports now name their exit code instead of
  reporting `None`** ([#238](https://github.com/blooop/devlaunch/issues/238)). Five
  messages were left quoting git's stderr raw, and printed the word `None` whenever git
  failed without writing any — the cached clone of a repository, the sweep that fetches
  every ref in it, the workspace clone taken from that cache, the remote repoint that
  follows it, and the branch checkout every launch runs. The last two are the ones most
  likely to be met: a checkout runs on every warm launch, and a local clone that fails
  usually fails for a reason git has nothing to say about, such as a full disk. They now
  read `Failed to checkout branch 'x': git checkout exited 128` and so on, each naming
  the subcommand that failed. Failures git did explain read as before, except that the
  quoted text no longer drags git's trailing newline into the middle of the sentence.

  With these, every worktree message that quotes a failed git's captured stderr derives
  its text in the one place [#234](https://github.com/blooop/devlaunch/issues/234)
  established. Two sites stay outside it on purpose: the git-lfs pull never captures
  stderr at all, so the exit code it already reports is everything it ever had to say;
  and the working-tree read behind the unsaved-work check that `dl --prune` and
  `dl <ws> rm` both consult inspects a completed process rather than an exception, and
  so cannot encounter the missing stderr the shared helper exists to guard.

- **`dl --reconcile` and `dl --prune` no longer answer differently depending on which
  directory you ran them from** ([#224](https://github.com/blooop/devlaunch/issues/224)).
  Run from inside `<repos-root>/<owner>/<repo>/`, `--reconcile` listed every workspace
  devpod sources from a git URL — anything started by `devpod up <url>`, by another tool,
  or by an older `dl` — as an orphan of whichever repository you happened to be standing
  in, at invented paths like `<root>/blooop/devlaunch/git@github.com:blooop/wayfinder.git`.
  From a neutral directory the same command listed none of them.

  A workspace source that carries a local path has to keep counting — `devpod up
  <path-to-a-repo>` records one, and a path `--prune` does not know about is a directory
  it would call unreferenced — so the arm was resolved as a path unconditionally. A remote
  URL is relative-looking text, so resolving it produced a path under the current
  directory. Text that is URL-shaped is now recognised as naming a repository elsewhere
  before anything tries to resolve it, and contributes no location at all; text that is a
  path is treated exactly as before. (`file://` URLs count as URL-shaped: they previously
  resolved to garbage like `<cwd>/file:/...`, so they contributed nothing real to lose.)

  **Nothing was ever deleted or re-pointed because of this.** Every affected path ran
  toward refusing: `--reconcile` reported and adopted nothing (no clone directory can be
  named the same as a URL), and `--prune` withheld clones it could have offered. What
  changes is that the reports are now about your repositories rather than about where your
  shell was.

- **A cache migration that could not rename everything no longer marks itself done**
  ([#180](https://github.com/blooop/devlaunch/issues/180)). The one-shot migration onto the
  post-#64 id scheme renamed what it could and then wrote the new schema header regardless.
  A rename the filesystem refuses — a read-only mount, a directory whose permissions were
  tightened, a full disk — is not a crash, so it never got the crash's resume treatment: the
  header said 2, the next run's version comparison returned immediately, and those records
  kept their pre-#64 `workspace_id` for good. Since `remove_workspace_by_id` matches the id
  `dl` derives today, `dl <owner>/<repo>@<branch> rm` could no longer find them, and a clone
  directory that may hold uncommitted work would be orphaned alongside its record.

  The header now advances only when nothing was refused. The save still happens either way,
  so renames that did work are recorded immediately and are not repeated; the next run finds
  them as the already-documented "destination present, source gone" resume and retries only
  the directories that were refused.

  **`MetadataStorage.save` writes the version it loaded rather than the current constant**,
  which is the half that makes the rest hold: the migration is not the only thing that
  writes `metadata.json`, and a save from opening a workspace or reconciling would otherwise
  re-stamp the current version and re-strand exactly the records the migration had
  deliberately left for a later run. A file written by a *newer* build is still rewritten at
  this build's version, because its entries have just been rewritten in this build's shape.

  **In practice this is template hygiene rather than a live rescue.** Caches still on the
  old scheme are effectively nonexistent — the builds that wrote them saw almost no use —
  so this is unlikely to have stranded anyone's workspace. It is worth fixing because this
  migration is the code a future schema bump gets copied from, and a header that can claim
  more than the filesystem has done is the kind of defect that gets copied with it. A cache
  that refuses permanently now re-reports on every invocation; the walk is bounded and the
  notice names directories that really do still need a hand.

- **The `claude-code` feature's read-only mounts now exist**
  ([#108](https://github.com/blooop/devlaunch/issues/108)). The feature's README documented
  granular mounts, with `CLAUDE.md`, `settings.json`, `agents/`, `commands/` and `hooks/`
  read-only, and gave the reason: those files hold *executable instructions*, so a prompt
  injection that edits one is not confined to the session that fell for it — it is on the
  host, and it runs again in every later session, in every other container. The manifest
  mounted the whole of `~/.claude` read-write, so the container could write every one of
  them. The protection was documented and absent from the first commit; there was no
  regression to find, and the feature's manifest had never been edited since.

  The mounts are now the list the README describes, plus the two files it argues have to
  stay writable — `.credentials.json` for token refresh, `.claude.json` for onboarding
  state. Checked in a real container rather than on the page: with this feature's mounts in
  place, `/proc/mounts` reports `ro` for all five protected paths, an append to `CLAUDE.md`
  and a new file under `hooks/` are refused with `Read-only file system`, the host's files
  are unchanged afterwards, and the writable pair still takes a write.

  **What this costs.** The mount list is an allow-list now, so everything else under
  `~/.claude` — session transcripts, `projects/`, `history.jsonl`, `skills/`, `plugins/` —
  is the container's own and dies with it. A container no longer resumes a session started
  on the host, and the skills and plugins installed on the host are not visible in there.
  That is what the allow-list buys: a directory Claude starts writing to next month cannot
  silently become another way onto the host.

  **What it does not cost.** Every mounted path has to exist before the container starts,
  and the host-side hook this repo already runs before each create now creates all of them,
  rewriting nothing that is already there — which is what lets that hook keep running
  *inside* a container built this way, where those paths are the read-only mounts. A host
  with no `~/.claude` fails exactly as it did before this change: `bind mount source path
  does not exist`, refused before any container exists, leaving nothing behind on the host.

- **`dl --purge` no longer says it removed what it was permitted to when it removed
  nothing** ([#182](https://github.com/blooop/devlaunch/issues/182)). The removal's answer
  was a flat list of refusals, which records *what refused* and never *whether anything
  went*, so a cache whose root was itself the obstruction — sealed, a symlink, or one that
  could not even be looked at — printed `Removed what was permitted under <cache>` with
  the whole cache still standing. The per-refusal reasons underneath were right in both
  cases, so nobody was left without information; the headline was simply false, and it is
  the line somebody reads before deciding whether they still have clones to go and find.

  The removal now answers with one of three values — removed everything, removed what it
  could, removed nothing — and the two that can carry refusals are the only two that have
  anywhere to put them, so "removed everything, and here is what it refused" is not a
  value this code can build. Whether anything came away is counted as it happens rather
  than inferred from the report afterwards, which is the inference that could not be made.
  A total refusal now reads `Removed nothing under <cache>. These refused:` over the same
  report as before.

  **The exit status is unchanged and stays two-valued**: `0` means the cache is gone and
  nothing else does, which is the only distinction a script can act on, and a third code
  would be an interface to keep forever. Which of the two failures happened is in the
  sentence, where the person who can act on it reads it. `dl --prune` shares the removal
  and its behaviour is unchanged — a clone directory is one unit of work there, and only
  the arm that says it is entirely gone counts it as removed. A fourth outcome would now
  be a type error at every reader rather than being read silently as one of these three.

- **The devcontainer feature's installer now writes its PATH lines into the profile bash
  actually reads** ([#191](https://github.com/blooop/devlaunch/issues/191)). bash sources
  only the first of `~/.bash_profile`, `~/.bash_login` and `~/.profile` that exists, which
  is why `dl`'s provision and lend scripts resolve the file instead of naming one.
  `.devcontainer/claude-code/install.sh` named `~/.profile` flatly, so on an image
  shipping a `~/.bash_profile` it wrote both `# devlaunch:`-marked lines into a file
  nothing ever sources — and looked for its marks there too, missing the identical lines
  the provision script had written in the file bash *does* read. The feature's PATH setup
  was dead on exactly those images, and the two writers deduped against different files.
  Latent rather than live on this repo's own base image, which ships no `~/.bash_profile`.

  The resolution is now rendered from one place and pasted into the installer with
  `$TARGET_HOME` for `$HOME` — the installer edits a home it does not run in — the same
  way the two marked append lines have been pasted since
  [#164](https://github.com/blooop/devlaunch/issues/164). A test runs each writer's edit
  in a scratch home of every shape and then asks a real login `bash` what its PATH is, so
  what pins this is bash's own answer rather than a rule restated; a second asserts each
  writer carries the one rendering, so the copies cannot drift apart again.

- **`dl` now writes down the devpod workspace id it creates, and follows it**
  ([#88](https://github.com/blooop/devlaunch/issues/88)). The id `dl` handed devpod was
  derived from `(owner, repo, ref)` on every command and stored nowhere, so the
  derivation was the only copy of it in existence — and when it changed, every workspace
  created under the old one stopped being addressable in the same instant. `WorktreeInfo`
  has declared a `devpod_workspace_id` field since the worktree backend was written and
  nothing had ever assigned it; it is now written when a clone is prepared, including on
  re-registration, so records from older builds acquire one without a migration.

  A launch still derives an id and asks devpod about it first, and only consults the
  record when devpod **denies** it — which keeps
  [#145](https://github.com/blooop/devlaunch/issues/145)'s warm attach path clear of the
  metadata lock, the parse and the migration check that reading the record costs. A
  stored id devpod also denies is not used: `metadata.json` is append-mostly, so a record
  naming a workspace deleted months ago is ordinary, and addressing it would substitute
  one absent workspace for another. `stop`, `rm`, `restart`, `recreate`, `reset` and the
  attach all read the one resolution, so they were fixed together.

  This is the lesson `remove_workspace_by_id` already records for the clone *path*,
  applied to the id. It prevents the next derivation change from costing anything; it
  repairs nothing already broken, which is what `dl --reconcile` above is for.

- **A non-English host locale can no longer turn git's harmless "branch already
  exists" into a fatal error** ([#187](https://github.com/blooop/devlaunch/issues/187)).
  Creating the branch in the bare cache tells the harmless "it is already there" from a
  real failure by looking for `already exists` in git's stderr — and git translates that
  message. Measured against git's own German catalog: under `LANGUAGE=de` it reads
  `Schwerwiegend: Branch 'dup' existiert bereits`, so the harmless case was classified
  as fatal. In the shipped tree that arm is reachable only in a race — both callers
  check for the branch before creating it, under the repo lock — so on a non-English
  host this was a latent misclassification waiting at the seam, not an everyday launch
  failure; it is closed before anything makes the arm ordinary. The
  git call now runs with `LC_ALL=C` and `LANGUAGE=C` — both, so the guarantee does not
  rest on the one glibc rule that lets `LC_ALL=C` outrank `LANGUAGE` — layered on the
  inherited environment rather than replacing it, so ssh auth survives. Same hazard and
  same pin as the fetch path already carried; this was the one remaining site that
  classified translated text without it.

  Found alongside it and fixed with it: the fetch of the branch to base a *new* branch
  on tested only its failure outcome and let the rest fall through, so an outcome the
  sum type does not yet have would have been read as a clean fetch. Every arm is now
  named and an unrecognised one is rejected loudly, matching what the dispatch beside it
  already guaranteed. No behaviour changes for the three outcomes that exist today.

- **Pushing a branch with a named ssh key no longer strips git's whole environment**
  ([#212](https://github.com/blooop/devlaunch/issues/212)). The push handed git a bare
  `{"GIT_SSH_COMMAND": ...}`, which *replaces* the inherited environment rather than
  extending it — so the one call that was told which key to authenticate with ran with
  no `PATH` to find `ssh` on, no `HOME` to read `~/.ssh/known_hosts` or the key's own
  config from, and no `SSH_AUTH_SOCK` to reach the agent. Naming a key was what broke
  the auth it was meant to set up, and the failure only reached the machines that pass
  one. Same env-replacement hazard [#187](https://github.com/blooop/devlaunch/issues/187)
  closed at the locale pin, same fix: the key's ssh command is now layered on the
  inherited environment.

  Aligned in the same pass, from #187's review: the two places that classify git's
  outcome by reading stderr text disagreed on `stderr` being `None` — the fetch path
  guarded it, branch creation did not. A failure git wrote nothing to stderr for now
  raises the same "failed to create branch" error as any other failure, instead of a
  `TypeError` from testing membership in `None` that names neither the branch nor the
  cause.

- **The devpod provider guard's three entry points can be stood in for by a test again**
  ([#217](https://github.com/blooop/devlaunch/issues/217)). Each named
  `run=subprocess.run` as a *default argument*. Python evaluates a default once, when the
  module is imported, so all three held the real `subprocess.run` for the life of the
  process and `mock.patch` could not reach them by construction — the seam was written,
  documented and inert. A caller that named no runner spawned a real `devpod provider ...`
  from under a suite that believed it had replaced every process in the tree, and if that
  suite had also patched `Popen`, the real `run` built its process out of the stand-in and
  died inside CPython's `subprocess.py` with an `AttributeError` naming neither devpod nor
  the fixture. The default is now `None`, resolved to `subprocess.run` at call time, which
  is what the signature always read as doing.

  **What this does not claim.** It is the door, not a witness to anything having walked
  through it. Nothing in `devlaunch/` imports this module today, and its own tests all
  pass `run=` explicitly, so the once-observed `FinishedSession`/`kill` flake that led
  here still has no established origin — closing this removes the only known leak of that
  shape without proving it was the one. The named-error guard
  [#216](https://github.com/blooop/devlaunch/pull/216) added to the spawn-count fixture
  stays, and would name any recurrence for what it is rather than leaving it to surface as
  a missing attribute two libraries away.

### Changed

- **The cache migration's orphaned-container notice now offers repair before disposal**
  ([#227](https://github.com/blooop/devlaunch/issues/227)). It used to answer "N devpod
  containers are orphaned" with nothing but `xargs -r -n1 devpod delete`, advice written
  before `dl --reconcile` existed. A container orphaned by the migration is sourced at the
  path the migration just renamed, with the real clone next to it under the new name —
  which is exactly the case `--reconcile` adopts, so the notice now names `dl --reconcile`
  and the `dl <workspace> recreate` that finishes the repair first, and states the limit:
  that gives back the clone association and the workspace's identity, not state that lived
  only inside the old container. The bulk delete is unchanged and still printed, as the
  answer for workspaces you are finished with rather than the only answer offered. Nothing
  about what the migration does changed; only what it tells you to do next.

- **A cold launch now holds the per-repo lock across the whole of its host
  preparation, where it used to take and release it four times**
  ([#200](https://github.com/blooop/devlaunch/issues/200)). Clone-if-missing, the
  targeted ref fetch, branch creation and the workspace clone run inside one scope, so
  the sequence can no longer be interrupted partway through by another `dl` acting on
  the same repository between two of the old acquisitions.

  **What that costs is a wider serialization window, and it is worth knowing about.**
  Two cold launches of *different branches of the same repo* now queue: the second waits
  out the whole of the first's preparation rather than interleaving with it. Launches of
  different repositories are unaffected — the lock has always been per repo — and warm
  attaches are unaffected, because they take the lock zero times for a named branch and
  once for a bare `owner/repo`. The wait is the clone and one fetch, and a launch that
  sits on it says so.

  One user-visible message changed with it. The three per-step failures of the old
  sequence became one, which names what was being prepared: `Failed to prepare workspace
  'owner/repo@branch': …`. The repo and branch used to be carried by the individual
  messages and would otherwise have been dropped.

- **The `auto_fetch` config knob is gone**
  ([#188](https://github.com/blooop/devlaunch/issues/188)). It never gated anything. The
  fetch that shared its name was gated by a separate `ensure_repo` parameter, no caller
  ever passed the config value into it, and that parameter went away with the fetch when
  the launch path stopped sweeping every ref
  ([#150](https://github.com/blooop/devlaunch/issues/150)) — so the knob was inert for its
  whole life, not merely stranded by the rework.

  **A `config.toml` that still sets it needs no edit.** The loader reads the keys it knows
  by name and ignores everything else, with no unknown-key warning to start firing, so a
  stale `auto_fetch = false` is now simply passed over and the rest of the file applies as
  before. Nothing about how often devlaunch fetches changes: `fetch_interval` is untouched
  and still decides that.

- **The executable-doc guard now reads the README too, and `bench_launch.py` stops
  accepting abbreviated flags** ([#192](https://github.com/blooop/devlaunch/issues/192)).
  Three documented-command defects have shipped in this lineage — a reset naming a
  `delete` subcommand `dl` does not have (twice), a recipe that said `-n 5` beside a
  median taken over three runs, and `python scripts/bench_launch.py` published to readers
  whose host has no `python` outside pixi. Each was found by *running* the documentation.
  The guard built after the first two extracts the cold recipe from the script's own
  epilog and drives it through `dl`'s `main()` — and the third defect shipped in the
  README, which the guard never opened.

  It does now: every fenced invocation of a bench script under "Measuring launch time" is
  extracted and handed to whatever would have caught each defect. The **interpreter** goes
  to a list of the two routes this repo can vouch for, because no parser will ever see
  that word; the **flags** to the script's own parser; the **`pixi run` shortcuts** the
  prose offers beside them to the project manifest, since a renamed task leaves the
  sentence confidently wrong; and any **`--before` reset** to the same nothing-to-delete
  harness the epilog's reset already goes through. While the section documents no reset of
  its own, the guard holds it to the pointer that stands in for one, so the cold recipe
  cannot become unreachable from the page.

  `bench_launch.py` was built on an argparse that accepts any unambiguous *prefix* of a
  long flag, which is what made those guards weaker than they read: rename `--record` to
  something it is a prefix of and every document keeps saying `--record`, the parser keeps
  accepting it, and the rename ships behind a green guard. It now refuses abbreviations,
  the way the sibling points script always has, and a test abbreviates each documented
  flag by one letter to keep both parsers that way. No documented or scripted invocation
  used an abbreviation.

- **The bare cache is now the repo's git-lfs store, and workspaces hardlink out of it**
  ([#163](https://github.com/blooop/devlaunch/issues/163), deciding
  [#154](https://github.com/blooop/devlaunch/issues/154)). git-lfs objects are not git
  objects, so the cache that makes a workspace's history free carried none of the large
  files: every workspace of an LFS repo downloaded the whole payload from the forge and
  kept a private copy of it in `.git/lfs/objects`, on top of the worktree copy. `dl` now
  fetches the launched branch's LFS objects once into `<repo>/.bare/lfs` — with the bare
  as cwd, and with `lfs.fetchrecentrefsdays`/`lfs.fetchrecentcommitsdays` zeroed so one
  branch does not drag several branches' payloads down with it — and materializes each
  workspace with `git lfs pull "file://<bare>"`.

  **Measured** (git-lfs 3.7.1, ext4): that pull **hardlinks**, so the workspace's object
  file is the same `(st_dev, st_ino)` as the cache's and its store costs zero bytes, and
  it completes with the remote **deleted from disk** — the second workspace of an LFS
  repo touches the network for its large files not at all. The worktree copy git-lfs
  writes is the one per-workspace cost that remains, and is not shareable: a container
  build has to read those bytes.

  **Nothing host-specific is persisted into the clone** — no `lfs.storage`, no added
  remote — and that is the constraint the design is shaped around rather than a detail.
  `dl` bind-mounts the clone into the devcontainer while `.bare` is a sibling that is
  not mounted, so a host path in the clone's config breaks every in-container
  `git checkout` of an LFS repo while working perfectly on the host. (`-c lfs.storage`
  was rejected on top of that: it was measured to break against local-path remotes
  outright, because `GIT_CONFIG_PARAMETERS` is inherited by the remote-side git-lfs
  child.) An integration test holds the clone to exactly one remote, still the forge.

  **The old behaviour is unchanged as the fallback.** The `origin` pull still runs when
  a pointer survives the cache phase — a first launch offline, an object the cache
  cannot supply — decided by the same pointer-content predicate that opens
  materialization rather than by the cache commands' exit codes, since git-lfs can exit
  zero having fetched only some objects. Neither cache step can fail a launch, the
  `RuntimeError`-and-retry contract is the one it always was, and materialization is
  still not gated on "did we just clone this".

- **One setup pass on the way into a running container, and one fewer `devpod ssh` on
  both the cold and the warm path** ([#168](https://github.com/blooop/devlaunch/issues/168),
  deciding [#157](https://github.com/blooop/devlaunch/issues/157) and
  [#167](https://github.com/blooop/devlaunch/issues/167)). Naming the container — the
  hostname the shell prompt shows — was a `devpod ssh` of its own. It is now a named
  stage in front of the tools probe, in the trip the probe already pays, composed on the
  host from the shipped probe script verbatim so there is still exactly one definition of
  what the probe asks.

  **Measured, on this machine and this date**: the two steps composed into one trip take
  **1.64s** against **3.56s** run as two sequential trips — medians of 5, `/usr/bin/time`
  around real `devpod` against a real container under a throwaway `DEVPOD_HOME`. **~1.92s
  saved per cold launch.** A `devpod ssh --command` trip is ~1.73s and is ~99% connection
  and process setup, so collapsing two trips into one saves a whole trip, near exactly.
  (The per-call figure quoted elsewhere for `devpod list` / `devpod status` does not
  apply here: those never enter a container, and they cost a fraction of a trip that
  does.)

  The warm interactive attach drops the same trip and does not replace it: every entry
  into Running goes through the pass, so a workspace you attach to is already named.
  `dl <ws>` is now two devpod processes (`status`, `ssh`) instead of three, a further
  ~1.75s off the warm path.

- **A cold `dl <ws> -- cmd` and a cold `dl <ws> up` now name their container too**, where
  before they left it nameless until somebody attached interactively. It costs them
  nothing — the trip was already being paid.

- **Each stage of the pass reports itself**: `ok`, `failed` with its exit status, or *not
  reached* when no outcome came back at all, and dl names any stage that is not `ok`
  rather than discarding it. The hostname's failure reports at **info** level, because it
  fails by design on every unprivileged image — setting a hostname needs `CAP_SYS_ADMIN`,
  which Docker drops by default — so it is the majority case and a warning would erode
  the signal. Until now that failure was a boolean nothing looked at, which is why
  containers that could never be named looked exactly like containers that were.

- **`DEVLAUNCH_NO_TOOLS` no longer switches off container naming.** It opts a machine out
  of installing tools, and the pass that carries the naming now runs either way — whether
  the pass runs and whether the tools work runs are two questions. A machine with the
  opt-out set pays one round trip per `up` that it did not pay before.

- **A workspace clone sharing the bare cache's pack files is now a stated, tested design
  rather than a default nobody had written down**
  ([#162](https://github.com/blooop/devlaunch/issues/162)). No behaviour changes: this is
  the guard that was missing. `git clone <path> <path>` hardlinks pack files by default,
  and that default was all that kept every workspace after the first cheap — a `file://`
  URL, an intermediate copy, or an explicit `--no-hardlinks` would each have forfeited it
  silently, with git exiting 0 either way. Measured on this repo — `du -sc` over the cache
  and each clone's `.git`, ext4, git 2.55.0 — cache plus one workspace is **2400 KB**
  shared against **4472 KB** unshared, and each further workspace's `.git` costs
  **196 KB** instead of **2268 KB**. (#154 decided this on the same measurement over a
  smaller history: 2044 KB against 3788 KB, 180 KB against 1924 KB. The ratio is what
  holds; the absolute figures grow with the repo.)

  An `integration` test now asserts each pack file in a workspace *is* the cache's file —
  equal `st_ino`, `st_nlink >= 2` — and goes red on all three of those changes; it also
  refuses to pass over an empty pack set, which the suite's three-object fixture would
  otherwise have given it. **No clone flag was added**, deliberately: `--local` is already
  the default and does not even reject a `file://` source, so it pins nothing, and
  `--shared`/`--reference` were measured to leave an fsck-broken workspace after the
  cache's force-refspec fetch and gc, for a 2 KB saving.

  Two erosions are now written down where the clone happens, both measured. A repack of
  the cache drops an existing clone's pack to one link — its own complete copy, still
  passing `git fsck`, which is the safety property that makes alternates unnecessary. And
  a destination on another filesystem makes git fall back to a full copy with exit 0 and
  no warning (measured across ext4 and tmpfs); devlaunch's layout puts `.bare` and every
  clone inside one directory, so that one is unreachable by construction.

## [0.0.26] - 2026-08-14

### Added

- `dl <workspace> dotfiles` refreshes dotfiles inside a workspace that is already
  provisioned — `chezmoi update --force && pixi global sync` over one `devpod ssh`,
  falling back to cloning `DOTFILES_URL` and running `install.sh` when `chezmoi` is
  not on the image. devpod applies dotfiles only when it *provisions* a workspace,
  and attaching to a Running one deliberately skips `devpod up` altogether, so a
  long-lived workspace otherwise keeps whatever dotfiles it was born with. The
  subcommand starts the workspace first if it is not Running.

- `dl --prune [-y] [--force]` removes exactly the clone directories no live
  workspace opens any more, and nothing else
  ([#159](https://github.com/blooop/devlaunch/issues/159)).

### Changed

- Launch and update timing: the interval fetch moved into the detached updater, and
  an env-gated launch timing summary plus a median bench harness now make the
  remaining cost measurable rather than argued about.

- **The 0.0.24 lending entry no longer claims the transfer is "checksum-verified"**
  ([#152](https://github.com/blooop/devlaunch/issues/152)). Nothing in `devlaunch/`
  computes a checksum, and nothing ever did: the only gate is that both lent
  binaries are run in a staging directory, and nothing moves into place until they
  do. The entry now says that instead. The `5.1s` beside it is gone as well — it
  was an inherited working number that nobody measured, unlike the 342MB, which
  [#158](https://github.com/blooop/devlaunch/issues/158) reproduced and which is
  now attributed there.

  Noted here rather than corrected silently, because the edit changes a section
  that has already shipped: anyone who read the 0.0.24 notes before this was
  relying on an integrity check the lend does not perform, and a released claim
  about verification is not one to withdraw without saying so.

### Fixed

- **Two guards around the tools lend were weaker than what was claimed of them**
  ([#166](https://github.com/blooop/devlaunch/issues/166)) — the follow-ups the
  final re-verdict on [#164](https://github.com/blooop/devlaunch/pull/164) judged
  non-blocking, worked once. "The probe never executes the candidate `claude`"
  was asserted by scrubbing the rendered script's text for an invocation, and a
  probe that executed `"$(command -v claude)"` walked straight past it — once the
  lookup is scrubbed, no literal `claude` remains in the execution. The property
  is now proven behaviourally: the probe runs against a claude that records
  being invoked (shell builtins only, so the recorder cannot silently fail on
  the probe's stripped `PATH`), and the record must stay empty. The shipped
  probe passes — it never did execute the candidate — so this hardens a guard
  rather than fixing a live defect; the text scrub stays as a complement under
  a docstring that no longer overclaims.

  The `# devlaunch:` marks guarding profile edits used hand-picked tags, and
  nothing kept the tags distinct: two lines under one mark silently drop
  whichever is appended second, with every script still exiting 0. The tag is
  now derived from the content of the line it guards, so a collision is
  unrepresentable rather than asserted. A profile marked by an older devlaunch
  gains one duplicate `PATH` entry the first time it is seen — the cost the
  module already accepts for any mark change — and nothing after.

  `.devcontainer/claude-code/install.sh` now carries the same guards. It was
  excluded from the #164 sweep on the stated grounds that it guards its own
  line in its own file; that reason was wrong — `$TARGET_HOME/.profile` is the
  *user's* login profile, and the installer's guards substring-matched
  `.pixi/bin` and `pixi/envs/claude-shim`, the very strings that sweep stopped
  matching. Latent rather than live (the stock base-image profile contains
  neither string), and corrected along with the record. Its two edits are now
  devlaunch's own rendered fragments verbatim, marks included, so the installer
  (at image build) and the provision script (at `up`) recognise each other's
  work instead of each appending its own copy of the same line.

- **`dl <ws> rm` could destroy unsaved work without being asked for `--force`**
  ([#174](https://github.com/blooop/devlaunch/issues/174)). The guard read the
  clone directory off `local_path` while the delete fell back to the derived path
  whenever that one was not on disk, so a record pointing somewhere stale had the
  guard clearing an *absent* directory — nothing absent holds anything — and the
  delete then removing the derived one, which was the directory holding the work.
  Exit 0, nothing logged. `dl --ls --json` read the record the same way, so its
  `path` and `unsaved` could describe a third directory again.

  All three now resolve through one method, `WorkspaceCloneManager.resolve_clone_path`.

  A second face of the same field: `WorktreeInfo.from_dict` builds `local_path`
  with `Path(data["local_path"])`, and `Path("")` is `Path(".")` — truthy, and
  its `exists()` is True. An empty recorded path therefore passed both of the old
  tests and handed `shutil.rmtree` **dl's own working directory**, which it
  emptied, `.git` included, before failing on `os.rmdir(".")`. A recorded path is
  now honoured only when it is absolute.

## [0.0.25] - 2026-08-10

### Added

- `docs/rust-port-scope.md` — a scoping note reconciling three records that
  disagreed about how wayfinder should consume devlaunch: [#53](https://github.com/blooop/devlaunch/issues/53)
  decided **GO** on a Rust `devlaunch-core` crate for `wf` to link and rejected
  subprocess-on-PATH, this changelog then deferred the rewrite, and
  [blooop/wayfinder#80](https://github.com/blooop/wayfinder/issues/80) — with no
  crate to consume — chose subprocess-on-PATH and recorded the rewrite as out of
  scope, reinforced. Neither cited the other.

  It adds the measurements both arguments were missing: the 370 MB environment is
  275 MB of CPython, 118 MB of devpod and 84 KiB of devlaunch, so a Rust port
  lands near 120 MB and devpod is 118 MB of that — the floor is devpod, not the
  language. The port is 7,373 lines of source against 18,039 lines of tests, of
  which the 61 mock-free acceptance tests carry over.

  It also records the one prediction #53 made that has since been tested: that
  the crate wins because a breaking change fails `wf`'s build where subprocess
  drift is silent until runtime. `dl <workspace> up` shipping in `wf` 0.14.0
  before 0.0.24 carried it was exactly that, and neither repo's CI noticed. `wf`
  0.15.0 now holds the `dl` it finds to a version floor, which is the strongest
  thing a subprocess seam can do.

  No decision is taken there. The live question is narrowed to #53's own
  falsifier — whether `wf` renders per-ticket workspace state.

## [0.0.24] - 2026-08-10

### Added

- `dl <workspace> up` starts or creates a workspace **without attaching**. The
  warm half of a launch, for a caller that wants the container ready before a
  user arrives: wayfinder fires it in the background the moment a launch is
  staged, so the container builds while the human is still choosing a mode and
  typing steering text. Idempotent — a workspace already running is a no-op
  and says so.

### Changed

- **A workspace with no LFS content no longer forks git-lfs on every launch.**
  Preparing a workspace always asked `git lfs ls-files` whether there was
  anything to materialize, and git-lfs is a large binary whose startup dominates
  that answer. The question is now settled first from the clone itself.
  `git lfs ls-files` reports the union of HEAD's tree and the index, and
  `git ls-files --with-tree=HEAD` enumerates exactly that union — so if none of
  those paths holds a pointer, the probe has nothing to report and the fork is
  skipped.

  That check is cheaper, not free: it is a `git ls-files` fork plus reading the
  first few bytes of each listed path, so it is the same O(tracked files) shape
  as the probe it replaces, at a much smaller constant. Measured on the
  reference machine, median of 7–9 runs: ~34ms → ~4ms for this repo's own
  checkout (124 tracked files), ~119ms → ~18ms at 3000 files, ~1180ms → ~202ms
  at 50 000. A workspace that really is holding pointers still pays the probe
  and materializes exactly as before, and a clone whose paths cannot be
  enumerated at all falls open to probing rather than being written off.

  The union is load-bearing, not belt-and-braces. The index alone is a strictly
  smaller set than what git-lfs can name: a clone left with no `.git/index` —
  an interrupted clone or checkout, which is precisely what the retry path
  exists to recover from — makes `git ls-files` succeed with *empty* output, and
  reading that as "nothing tracked, therefore no pointers" would strand the
  workspace on stub files on every later launch.

  Deliberately a question about pointer content rather than about whether the
  repo declares `filter=lfs`: a repo can hold committed pointers while declaring
  nothing, and can be LFS-tracked through attributes git reads from outside the
  clone. Either would have been read as "no LFS here" — leaving that workspace on
  stub files on every launch, not just once.

- **A warm launch no longer builds the clone manager it never uses.** Every
  `dl owner/repo@branch -- cmd` read `config.toml`, loaded `metadata.json` twice
  under its flock, created `repos_dir` and ran the id-scheme migration — and
  then attached to the running workspace without touching any of it.
  Construction now happens in the two arms that need it: resolving the default
  branch for a bare `owner/repo`, and the cold clone. The cold path is
  unaffected and the pinned devpod argv sequences are unchanged.

  Measured on the reference machine, the removed work is **~0.29ms** (median of
  25 fresh processes, 4-worktree `metadata.json`, already migrated) — real, but
  small next to the two devpod round trips a launch spends. The reason to do it
  is that a warm attach now touches no shared cache state at all.

  The consequence worth knowing: on that one shape, the one-shot cache
  migration and the quarantine of an unreadable `metadata.json` no longer run.
  They run on the next command that does build the manager, which is any cold
  launch, any bare `owner/repo`, and every workspace-management command.

- **A launch is one `devpod status`, not a `devpod list` and then a status.**
  Every workspace command opened with `devpod list --output json` purely to ask
  whether devpod knew this workspace, then asked `devpod status` about the same
  workspace a moment later. One `status` answers both questions, so the listing
  is gone from the path: `dl <ws> -- cmd` on a running workspace is now three
  devpod spawns rather than four, and `dl owner/repo@branch -- cmd` — the shape
  wayfinder hands every agent launch — two rather than three. Measured on the
  reference machine, ~0.4–0.5s off every launch, warm or cold, and it no longer
  grows with the number of workspaces on the machine.

  The trade is that `devpod status` cannot distinguish "no such workspace" from
  "devpod failed to answer", where the listing raised
  `UnreadableWorkspaceList`. A launch made wrongly cold by that redoes
  idempotent git work and hands devpod a source it already knows; devpod's own
  error then names the real problem. A **bare name** gets a second opinion
  before being refused, because there the wrong answer is worse: `status`
  consults the provider while `list` only reads devpod's own records, so a
  workspace whose provider is broken or gone still lists and cannot be
  described — and that is exactly the workspace somebody is about to
  `dl <ws> rm`. Refusing on the status alone would be both a wrong diagnosis
  and a refusal of the command that fixes it, so the listing decides. It is
  read only on that path.

  `validate_workspace_spec` went with the listing — it existed to check a spec
  against a list nothing fetches any more, and leaving it invited someone to
  fetch one again.

- **A cold container is lent the host's own `claude` and `gh` instead of
  downloading its own.** Provisioning ran `curl | bash` for pixi and two
  `pixi global install`s inside every fresh container, and the `claude-shim`
  package then pulled a ~285MB binary from GCS — tens of seconds to minutes of
  network, per container, on the critical path of every cold launch. The host
  running `dl` almost always has both tools already, and the container is one
  pipe away on the same disk, so they are now streamed in as a tar over the
  `devpod ssh` channel dl already holds. The payload is **342MB**, measured in
  [#158](https://github.com/blooop/devlaunch/issues/158), with both lent binaries
  proved to run in a staging directory before anything was moved into place.

  The network install is still there and still correct — it runs when the host
  has nothing to lend (no official `claude` install, no resolvable `gh`) or
  when the lent binaries do not run in that container. A pixi trampoline on the
  host is resolved to the binary it names; copying the launcher alone would
  copy nothing that runs.

  **Nothing lands in the container until it has been proved to run there.** The
  tar is unpacked into a staging directory, both binaries are run once, and
  only then are they moved into place, symlinked and put on the login `PATH`;
  a trap removes the staging directory whichever way the script leaves. Doing
  it the other way round was worse than a failed transfer: the host's `claude`
  is dynamically linked, so a musl or older-glibc container fails that check
  routinely, and an earlier arrangement that unpacked straight into `$HOME`
  left the `PATH` edit and a broken `claude` symlink behind when it did. The
  network fallback then decided what to install with `command -v`, which a
  broken binary satisfies — so it installed nothing, reported success, and
  every later launch's probe agreed with it. The workspace was left with a
  `claude` that could never run.

  The probe that decides all this is captured, unlike the trips that may follow
  it: what it prints is the answer the caller branches on rather than progress
  anybody needs to watch.

- **A baked `claude` counts as provisioned only if it is the real one.** The
  probe used to ask `command -v claude` and believe the answer, which the
  `claude-shim` downloader satisfies — so an image carrying the shim (including
  any built from this repo's own `.devcontainer/claude-code/` feature) skipped
  the lend and paid the ~285MB GCS download on first use, the exact cost the
  lending exists to remove. It now answers one of three states: `provisioned`
  when `gh` is on the login `PATH` **and** `claude` resolves to a binary the
  official installer itself put in `~/.local/share/claude/versions/`;
  `lendable` when both answer but the claude is a shim or wrapper; `absent`
  otherwise.

  "The official install" is one definition, asked from both ends of the pipe.
  The container reports two facts only it can know — where its `claude`
  resolves to, and where that directory in its own home resolves to — and
  which state those mean is decided on the host, by the same code that decides
  what the host may lend. Two copies of that rule, one per language, is what a
  shared constant alone does not prevent: a downloader parked at
  `versions/latest/bin/claude` satisfies "somewhere under the versions
  directory" while failing "a binary the installer wrote", and a probe holding
  the looser of the two opinions trusts it.

  Both paths are compared fully resolved, which is what makes the upgrade
  terminate on an image whose `$HOME` is reached through a symlink: a
  `lendable` container is quietly upgraded — the host streams in its own binary
  and the transfer's `~/.local/bin` `PATH` prepend is what makes it win from
  then on — so the *next* launch probes `provisioned` and the tar is paid once
  rather than on every launch for the life of the workspace.

  That prepend only actually happens because the guard in front of it now asks
  the right question. **Every line devlaunch appends to a container's login
  profile is written under a `# devlaunch:` mark, and the "have I already done
  this?" guard is an exact match on that mark** — not, as before, a search for
  the directory being added. Searching for the directory made the answer a base
  image's to give, and it gave the wrong one: Ubuntu's stock `~/.profile`
  prepends `~/.local/bin` itself, near the top of the file, so on
  `mcr.microsoft.com/devcontainers/base:ubuntu-24.04` — the image this repo's
  own devcontainer builds on — the transfer read that block as its own work,
  skipped the prepend, and left the shim ahead of the binary it had just lent.
  The workspace never converged: it answered `lendable`, re-paid the whole
  transfer, and answered `lendable` again, every `devpod up`, forever. The
  convergence test now lets the profile decide `PATH` — sourced from a home
  seeded with that image's stock file plus the lines this repo's devcontainer
  appends — because a test that builds `PATH` itself cannot see the ordering
  the lend depends on. A profile some earlier devlaunch already edited gains
  one duplicate `PATH` entry the first time it is seen, and nothing after that.

  If the host has
  nothing to lend, or the lent binaries do not run there, the container is
  accepted as it stands rather than falling through to the network install —
  that install decides what to do with its own `command -v` guards, which a
  shim already satisfies, so the trip would install nothing.

  The probe never executes the candidate `claude`; on a shim, *any* invocation
  triggers the very download the probe exists to detect. It resolves the path
  instead. It also exits 0 in every state now — including in an image that
  never set `HOME` — which retires the red devpod
  `fatal ... Process exited with status 1` that the old probe's everyday cold
  answer painted on the terminal.

  Two things this deliberately does not do. It does not compare versions: a
  real `claude` already in the container is left alone however old it is, since
  keeping versions in sync would make this a package manager (the binary
  self-updates, and a workspace rebuild re-provisions). And it does not make
  the payload per-tool — an image with only `gh` still receives both.

- **Two `up`s of one workspace serialize on a per-workspace lock.** Background
  prewarming makes concurrent `up`s of a single workspace an everyday event
  rather than an edge case, and two `devpod up`s of one workspace is not a race
  devpod promises to survive. The loser waits; a loser that *had* to wait
  re-checks the state first, because the likeliest reason for the wait is that
  the winner just brought this very workspace up — so the launch attaches to
  the container the prewarm built instead of re-walking a whole container
  lifecycle to arrive where it already is. The re-check costs one status round
  trip and is paid only on contention. It is skipped for calls wanting a side
  effect a sibling cannot have had: an IDE to open, a recreate, a reset, or a
  `--devcontainer` variant — that last one especially, since skipping it would
  hand the user the default container while they asked for another and say
  nothing about it.

  A skipped `up` still checks the tools. `Running` says the sibling's `devpod
  up` returned, not that its install did: it can be interrupted between the two
  (the flock dies with the process), its `up` can fail after the container has
  started, and it can have run with `DEVLAUNCH_NO_TOOLS` set where this one did
  not. The check is a probe round trip against a workspace already up, and
  silent when there is nothing to do.

  A lock that cannot be taken does not fail the launch. The cache directory can
  be unwritable — a container writing as another uid is a documented occurrence
  in this very cache — and serialization guards a race that may not be
  happening, so an errno traceback in front of a `devpod up` that would have
  worked is the worse answer.

- `devpod context options` is cached on disk for an hour. It was re-read in
  front of every `up` to fetch two dotfiles settings that change only when
  somebody runs `devpod context set-options`. The TTL is not the only thing
  that expires it: these options are per *context* and this is one cache file,
  so a cache older than devpod's own config file is stale whatever its age —
  otherwise `devpod context use <other>` would feed the previous context's
  settings to `devpod up` for an hour, a wrong answer nobody could connect to a
  cache they did not know existed.

- **The hourly freshness fetch is now the background updater's job.** `dl
  --update-cache` — the detached child dl already spawns to refresh completions
  after a command — now also sweeps the bare-clone cache, fetching every repo
  whose fetch interval has elapsed. It takes each repo lock non-blockingly, so a
  repo some launch is mid-clone in is skipped and picked up next time: the sweep
  never queues behind a launch. It is worth being exact about the other
  direction, since it is the one that can cost somebody time — a launch *can*
  still queue behind the sweep, because the lock is held for the length of the
  fetch, and the wait is reported only as "waiting for another dl run" even
  though the holder is a detached child nothing on screen accounts for. The
  background fetch is therefore capped at five minutes, so that wait has a
  ceiling that is dl's rather than the network's. A failed or timed-out fetch is
  stepped over rather than reported, since the interval brings it round again
  and a detached child has no terminal to report to.

  Nothing about freshness changes yet — the launch path still runs the same
  interval fetch when it draws the short straw, and both sides read the same
  `last_fetched` clock, so whichever gets there first spares the other. What
  changes is that on most machines the background child gets there first, and
  that launch never pays. Taking the fetch off the launch path for good is the
  next step.

### Fixed

- **`dl <workspace> rm` could delete a clone that held unsaved work, and say
  nothing** ([#171](https://github.com/blooop/devlaunch/issues/171)). The guard
  ran `git` in the clone directory with nothing pinning it there — no
  `--git-dir`, no `--work-tree`, no ceiling — so git's repository discovery
  walked up the parent chain. A clone whose `.git` was unusable (half-removed by
  an interrupted delete, truncated, never finished) did not make git refuse: it
  made git find an **ancestor** repository and answer about that one. With
  `dl`'s cache under `$XDG_CACHE_HOME` and a dotfiles repository in `$HOME`,
  that ancestor is ordinary — and when it was clean and fully pushed, the guard
  reported "nothing would be lost" about somebody else's repository and the
  clone went, untracked scratch files and all. Only a *tidy* host could hit it:
  a dirty ancestor made the guard fire for the wrong reason and hid the bug.

  Git is now asked about one directory and cannot leave it, and "could not tell"
  is an answer of its own that refuses the delete exactly as "would lose" does
  — previously both were `None` and `None` meant delete freely. A directory that
  is *there* but is not a repository git can read is now a refusal rather than a
  clean bill of health; a directory that is *not* there still holds nothing, so
  clearing up after a half-finished delete needs no `--force`. `--force` still
  overrides, in both cases.

  **Breaking, in `dl --ls --json`:** `unsaved` was a string or `null` and is now
  an object with exactly one key — `{"nothingToLose": true}`,
  `{"wouldLose": "<what>"}` or `{"couldNotTell": "<why>"}` — the shape `disk`
  already uses. It is `null` exactly where `devlaunch` is `false`: a workspace
  `dl` did not create. The break is the safe way round: a reader that tested the
  old field for truthiness now sees a truthy object for every arm, so it leaves
  workspaces alone rather than deleting them.

  `unsaved`, `checkedOut` and `path` are answered for every workspace `dl` owns,
  not only for the ones it still has a metadata record for. They used to gate on
  the record while `devlaunch` and `disk` gated on the clone directory, so a
  clone under the cache whose record had gone reported `devlaunch: true` with a
  measured `disk` and `unsaved: null` beside them — `null` documented as "not
  `dl`'s clone", on a clone `dl` had just called its own. That is the same
  sentinel this entry is about, one layer out, and the same divergence
  [PR #165](https://github.com/blooop/devlaunch/pull/165) closed for `disk`.

  A clone dl cannot even look at — a parent directory it has no search
  permission on — is a "could not tell" too, and `Path.is_dir()` had no way to
  say so. It gave a different wrong answer on each supported Python: up to and
  including 3.13 it re-raised `PermissionError`, so `dl <ws> rm` failed closed
  by crashing and `dl --ls --json` became a traceback for the whole listing
  because of one workspace; on 3.14 it returns `False`, which read as "not
  there, so nothing to lose" — a clone that may be full of work, reported as
  free to delete. The errno is now read directly: ENOENT and ENOTDIR mean there
  is no clone there, and everything else means dl was not allowed to find out.
  A path with a NUL byte in it — a record a hand-edited `metadata.json` can
  produce — is a "could not tell" as well rather than a `ValueError` out of the
  listing.

  The boundary above was executed on 3.10.20, 3.11.15, 3.12.13, 3.13.14 and
  3.14.6, and the `ci` matrix now runs every one of those minor versions; it
  previously stopped at 3.13, so `pixi run ci` never ran on the newest Python
  this project supports. This entry said "3.13+" for two rounds of review, and
  no test would have said otherwise — what they assert is the same on every
  version, so they are green either side of wherever the prose puts the line.
  Somebody running it is what corrected it.

- A cold `devpod up` no longer prints a red `fatal ... Process exited with
  status 1` from the tools probe. The probe asks a yes/no question and reports
  nothing; "no" is its everyday answer on a fresh workspace, and devpod
  rendered that as an error describing the probe working. It is captured now.

- `.dockerignore` excludes `.pixi` at any depth, not just at the repository
  root. A git worktree under `.claude/worktrees/` has an environment of its
  own, and one left behind by an earlier effort put the very symlink the file
  was written to exclude back into the build context — so the e2e suite failed
  to build a container with the exact error the comment above the pattern
  quotes.

## [0.0.23] - 2026-08-08

### Fixed

- `dl --purge` no longer abandons the whole cache when one directory refuses to
  be removed ([#131](https://github.com/blooop/devlaunch/issues/131)). A
  container writes into its bind-mounted clone as its own user — uid 1000 in the
  standard devcontainer base image — so where the host user is not also uid 1000
  (CI, a shared machine, a container running as root, devlaunch developed inside
  its own devcontainer) those directories cannot be emptied by the host. The
  purge used `shutil.rmtree`, which stops at the first failure, so a single
  unremovable clone left the completion caches, `metadata.json` and every other
  clone standing, and reported an errno.

  It now removes everything it is permitted to and names the paths that refused,
  with the command that finishes the job. Exit status is still `1` — a clone the
  user was told would go is still on disk — but the report distinguishes
  "removed most of it" from "removed none of it", which an exit code cannot.

  Only paths that actually obstructed are listed, and the obstruction is not
  the path that raised. Unlinking needs write permission on the *directory*,
  not on the file, so a clone owned by the container's user refuses every one
  of its children separately — on a real e2e workspace that was forty-odd
  `.git/objects` entries, hooks and a README, none an ancestor of another and
  all of them the same single fact. A failure is attributed upward to the
  outermost directory that cannot be written into, which is the directory the
  original errno named, so that clone is now one line.

  Found by the `e2e` job on the first attempt at this fix, which no unit test
  could have caught: a directory owned by *another user* is not something a
  test process can build.

  A symlinked cache root is refused rather than followed, naming what it points
  at. `os.walk`'s `followlinks=False` governs subdirectories only — the top is
  always scanned — so a hand-rolled walk descends a symlinked
  `~/.cache/devlaunch`, empties whatever it points at, and reports a clean
  sweep. `shutil.rmtree` refuses that outright, and losing the refusal turned it
  into a silent recursive delete outside the named directory.

  Unlinking just the link was tried first and is also wrong: the clones are
  still on the other volume and the purge says `Removed`. A cache root is a
  symlink because somebody moved their cache, so following it and unlinking it
  cost them the same thing by opposite routes — one deletes the workspaces, the
  other reports them gone. Refusing is the only one of the three that is not a
  lie, and `sudo rm -rf <cache>` would remove the link and nothing else, so the
  reason carries the real location. Both found in review; there had been no
  symlink coverage at all.

  Each refusal now carries what the system actually said, and the advice is
  offered rather than asserted. The old report claimed "Written by a container
  running as a different user" unconditionally without ever looking at the
  errno — false for a read-only mount, `chattr +i` or a busy mountpoint, none of
  which `sudo rm -rf` fixes either. That path is also `shlex.quote`d now: it is
  handed to a person to paste into `sudo rm -rf`, and `$XDG_CACHE_HOME` with a
  space in it made that two targets, the first of them wrong.

  "Cannot look at it" is no longer read as "it is gone". A cache whose parent
  directory could not be traversed came out as `No data to purge.` and exit 0
  with the cache fully intact. `Path.exists()` is what could not tell the two
  apart, and it is not consistent about how it fails to: it returns False on
  Python 3.14 and raises `PermissionError` on 3.13, so the old check answered
  wrongly on one version and crashed on the next. Presence and symlink-ness now
  come from a single `os.lstat`, where the three outcomes are distinguishable.

  Two *separately* unwritable directories on one path are reported as two lines.
  Clearing the inner one leaves the outer one just as stuck, so each is work
  somebody has to do, and the earlier "ancestors are never listed" wording
  described neither the code nor what is useful.

  What a purge reports is decided from the disk once the walk is over, rather
  than from what raised during it. Randomised trees found why that matters:
  `os.walk` cannot scan an unlistable directory and says so, but if that
  directory is empty the `rmdir` afterwards succeeds — so reporting at the point
  of raising named a path that is not there, and through the ancestor rule could
  have silenced a genuine refusal above it. Deciding afterwards makes both
  invariants — nothing survives unsaid, nothing is said that is not there — hold
  by construction.

## [0.0.22] - 2026-08-08

### Changed

- `unsaved` now names the first few changed paths, not just a count:
  `1 uncommitted change(s) (pixi.lock)`. Found by using 0.0.21 for real — this
  repo's own devcontainer runs `pixi install` in its `postCreateCommand`, which
  leaves the tracked lockfile modified in **every** workspace it builds. As a
  bare count that is indistinguishable from an hour of someone's unsaved work,
  so a cleanup tool reading it correctly refuses to clean anything, forever.
  Named, the same fact is judgeable — by a person, and by a caller deciding
  whether to insist.

### Fixed

- The first named path lost its first character (`ixi.lock` for `pixi.lock`).
  `git status --porcelain` writes a modified *tracked* file as `` M path`` —
  leading space — and this module stripped git's output at both ends, eating
  the status column of the first line only. Untracked entries start `??` and
  were unharmed, which is why the tests written alongside the feature all
  passed. Only trailing newlines are trimmed now.

## [0.0.21] - 2026-08-08

One workspace per branch means workspaces accumulate, and until now the only
tool for it was `--purge`, which is all-or-nothing and takes the caches too.

devlaunch deliberately does **not** decide which workspaces are finished:
whether work is over is a fact about a ticket, a review or somebody's intent,
and `dl` knows about clones and containers. A branch-shaped inference — merged
into the default branch, or gone from the remote — was built first and dropped;
it reads as a git fact but is a guess at intent, and it cannot tell a
squash-merged branch from an abandoned one. What ships instead is the mechanism
a tool that *does* know can drive.

### Added

- `dl --ls --json`: the workspace list as JSON, each entry carrying `repo`,
  `branch`, `checkedOut`, `path`, `state`, `lastUsed`, `devlaunch` (did dl make
  it), and `unsaved` — a description of what deleting would destroy, or null.
  Workspaces dl did not create report `devlaunch: false` and are not inspected.

### Changed

- `dl <workspace> rm` refuses when the clone holds uncommitted changes or
  commits no remote has, naming what would be lost and how to insist. `--force`
  deletes anyway. This is the only judgement dl makes here, and it is about the
  only copy of something rather than about finished work. `--purge` is
  unaffected: it already scopes itself to what it is about to delete anyway.

## [0.0.20] - 2026-08-08

Launching several workspaces at the same moment is now safe. It nearly was
already — the point of the isolated-devcontainer work — but the launches
themselves still raced each other over the shared bookkeeping on the host: two
first launches of one repo both ran `git clone --bare` into the same cache path,
and the loser's cleanup deleted the winner's half-written clone out from under
it; and every launch rewrote `metadata.json` from a copy loaded at its own
startup, so simultaneous launches silently dropped each other's workspace
records. Firing two `dl owner/repo@branch` (or two `aid`) at once could
therefore cost you a clone or a workspace listing, with nothing said.

### Fixed
- Concurrent `dl` processes now serialize their work on any one repo's cache
  with an inter-process lock (`repos/<owner>/<repo>/.lock`, `flock`, so a
  crashed run can never leave the cache wedged). The second launch waits — and
  says it is waiting — then reuses the clone the first one made, instead of
  racing it and destroying it.
- `metadata.json` writers reload the file under a lock before rewriting it, so
  a workspace record added by one process can no longer be erased by another
  process that loaded earlier. This also covers the background completion
  refresh, which shares the same file.
- A bare clone found on disk without a metadata record — another process just
  made it, or an earlier run died before saving — is now registered as it
  stands. Previously `dl` tried to clone over it, failed, and its cleanup
  deleted the cache the other launch was using.

## [0.0.19] - 2026-08-08

Three of these are about `dl` and its dev container leaving alone what is not
theirs. `dl --purge` deletes only the workspaces devlaunch itself created, where it
used to take every workspace `devpod list` returned — including ones you made by
hand. The dev container mounts the two ssh files it actually needs instead of your
whole `~/.ssh`, so a devpod running inside it stops leaving entries in your real
config that nothing outside the container can use. And a workspace whose source
`dl` cannot read is now named rather than dropped in silence. The fourth is CI,
which turned out not to have been running on stacked pull requests at all.

Nothing about how you install or run `dl` changes and no workspace needs
rebuilding, but the dev container has to be rebuilt once to pick up the ssh mount
change, and `--purge` now leaves more standing than it used to — read the note
under Changed if you have opened workspaces with `dl ./path` or `dl <git-url>`.

### Added
- A `gate` job that depends on every other job in the CI workflow and fails unless
  all of them succeeded, so that a branch ruleset has one stable name to require
  instead of a list of literal job names that nobody reviews and that goes stale
  whenever a job is added or renamed. It insists on `success` rather than on the
  absence of `failure`, so a job that was cancelled or skipped fails it too — a
  check that did not run is not a check that passed.

### Changed
- `dl --purge` now deletes only the DevPod workspaces devlaunch created — the
  clones it made under its own cache directory — instead of every workspace
  `devpod list` returns. devpod's namespace is shared, and a workspace you made
  with `devpod up`, or that another tool made, was being destroyed along with
  devlaunch's own.
- `dl --purge` names the workspaces it is leaving behind, before it asks for
  confirmation, and the count it asks you to approve is now the number it will
  actually delete. **If you have used `dl ./path` or `dl <git-url>`:** those
  workspaces open a source `dl` did not clone, so `--purge` cannot tell them from
  one you made by hand and now leaves them standing. They are listed in the
  output; remove one with `dl <workspace> rm`.
- A workspace's source is one value rather than a `source_type` tag beside a
  parallel `source` string. Each arm carries only what that arm has — a folder
  path, a repository URL, or the raw payload for a source devlaunch cannot read —
  so the tag and the value can no longer disagree, and every reader of a source is
  exhaustive under the type checker CI already runs.

### Fixed
- CI runs on every pull request, not only on pull requests targeting `main`. The
  `branches:` filter on a `pull_request` trigger matches the base branch, so a
  pull request onto any other base triggered the workflow not at all — no run,
  pending or otherwise. This repository's `/stack` workflow exists to produce
  chains in which every link but the last targets its predecessor, so every one of
  those links was merging with nothing behind it, e2e and the interpreter matrix
  alike.
- The dev container no longer bind-mounts the developer's whole `~/.ssh`. Only the
  ssh agent socket and a read-only `known_hosts` are mounted, so the `Host
  <id>.devpod` blocks that a nested devpod writes stay inside the container and die
  with it, instead of accumulating on the developer's real ssh config with a
  `ProxyCommand` nothing outside the container can run.
- The dev container image builds from a checkout that already has a pixi
  environment in it. It could not before, for want of a `.dockerignore`.
- Pointing `XDG_CACHE_HOME` at a scratch directory now protects `dl --purge`. It
  never did: `devpod list` reads `~/.devpod`, so a scratch run still saw — and
  deleted — every real workspace on the machine.
- `dl` no longer drops a workspace whose source it cannot read. Repo discovery
  skipped it in silence, which is the same outcome as a source it read fine and
  found no repo in; it now says which workspace, and what devpod described. `dl
  --ls` and the fuzzy picker show that payload rather than a Python `repr` of it,
  and the picker still offers the workspace instead of leaving it out of the list.
- A `devpod list` entry `dl` cannot make sense of is refused or reported instead of
  being half-read. A `source` that is not an object at all is now an unreadable
  listing, where it used to reach a substring test — `"localFolder" in
  "/srv/localFolder/x"` is true, and the indexing that follows is a `TypeError`.
  A `localFolder` or `gitRepository` that devpod left empty, or filled with
  something other than text, is a source `dl` cannot read rather than a folder at
  the empty path: `git -C ""` succeeds, so the second of those would have credited
  a workspace with whatever repository you happened to be standing in.

## [0.0.18] - 2026-08-08

Mostly a release about developing `devlaunch` rather than running it: the dev
container now carries its own Docker daemon, so the e2e suite and `dl` itself run
inside it against that daemon and not the host's, and the same suite runs in CI —
where a green tick now means it did something, which it did not always before.
Riding along is the one user-visible fix of the three, a `dl` that stops claiming
you have no workspaces when what actually happened is that it could not find out.
Nothing about how you install or run `dl` changes and no workspace needs
rebuilding, but the dev container has to be rebuilt once and costs meaningfully
more disk than it used to. 0.0.17 shipped the AGENTS.md half of this same arc.

### Added
- The dev container carries its own Docker daemon, so the e2e suite and `dl`
  itself both run inside it — against that daemon, not the host's. Several
  branches can be developed and e2e-tested at once on one machine without
  touching the host's Docker, its devpod workspace list, or each other. `pixi run
  test-e2e` runs the suite; it is still skipped by the default `pixi run test`,
  because what it needs is a real daemon and a real devpod, not nesting, and it
  creates and deletes real containers — in the private devpod home it makes for
  the run, never yours. The container also registers the docker provider when it
  is created — a fresh container has an empty devpod home and devpod seeds nothing
  into it, so without that step `dl` inside would exit on the first command it
  ran.
- The README now says what the dev container costs: roughly 2 GB on the host per
  branch plus about 2.3 GB in the nested daemon's volume, so budget around 4 GB
  per branch you are actively working on and about 12 GB for three at once.
  Nothing reclaims those volumes — `devpod delete` removes containers without
  touching volumes, and Docker never garbage-collects a named one — so the
  section also shows how to find what has piled up. This is documented rather
  than mitigated on purpose: every candidate mechanism cost about an order of
  magnitude more than it saved, and pruning images from a task would have thrown
  away exactly the ones the next e2e run needs.
- The e2e suite runs in CI, in a job of its own, on pushes to `main` and on pull
  requests targeting `main`. It is
  plain `pytest -m e2e` against the runner's own Docker rather than a nested
  daemon: a development machine needs one because it is shared and long-lived,
  and a runner is an ephemeral VM with Docker already on it. The job sits outside
  the py310–py313 matrix, because what it exercises is devpod and Docker and not
  a Python version, and it needs no devpod install step, devpod being a pixi
  dependency already in the lockfile. It finishes before the matrix does.
  `pixi run test-e2e` is the same run on your own machine — where it builds real
  containers on your Docker, so read the README first.

### Changed
- The dev container no longer shares the host's network namespace. Nothing this
  repo reaches for needed it, and it caused a real collision: a listener in the
  container was a listener on the host, so two containers could not both run the
  Claude OAuth callback flow and neither could one while the host held the port.
  It is also incompatible with nesting a daemon, since a second daemon in the
  host's namespace co-manages the host's bridge and writes its NAT rules into the
  host's tables.
- The `claude-code` feature's docs no longer tell you to turn host networking on.
  The argument they made for it had a real mechanism and a wrong conclusion: the
  OAuth callback listener genuinely is inside the container while your browser is
  outside it, but the answer is to authenticate on the host once — which the
  mounted credentials already arrange, so the flow never runs — or to forward the
  port for a single session. Both documents now say that, and say what the flag
  costs. The VS Code extension limitation recorded alongside it is gone, having
  been a consequence of host networking rather than a fact about the feature.

### Fixed
- `dl` no longer reports that a machine has no workspaces when it merely failed
  to find out. `devpod list` can fail by exiting non-zero and it can fail by
  answering with something that is not a listing, and both used to come back as
  an empty list — which is also how devpod says there genuinely are none. The
  sharpest cost was `dl --purge`: it iterates that list, so a purge that never
  learned what to delete printed that there was nothing to purge and then removed
  your local cache anyway, looking exactly like a purge that had nothing to do.
  It now stops before touching anything, quoting what devpod said. Elsewhere the
  same empty list read as "this workspace does not exist yet", which is the wrong
  branch to take when the truth is "I could not tell". A listing that reads fine
  and is empty is still empty, so `dl --ls` on a fresh machine still says "No
  workspaces found" and exits 0. Silence from devpod counts as a failure to
  answer, checked against the real binary: devpod with an empty home prints `[]`.
- The `dev-add-docker` provider guard reports a failed `devpod provider add` with
  devpod's own explanation attached, where it used to report only an exit code.
  Its handler also no longer catches every `RuntimeError` in the process, so an
  unrelated bug in a `pixi run dev` stops looking like a devpod problem.
- Shell completion still installs and still completes when devpod cannot be
  reached. `dl --install` warms the completion cache before it installs, so it is
  the one place that reads the workspace list without the list being the point:
  the repos, owners and branches it offers come off your own disk. It now says
  which part it could not fill in and gets on with the rest, rather than
  installing nothing at all — `dl --install`, `dl --refresh` and
  `dl --completion-data` behave exactly as they did before this release.
- An e2e run that could not do anything no longer reports that it passed. Two
  unrelated outcomes were both spelled `skipped`: tests declining an opt-in they
  were never given, and tests that could not reach what they needed. A run
  against a registry serving the suite's 1.25 GB fixture image at 640 B/s
  reported `7 passed, 14 skipped` having created no containers at all, which is
  the summary line a healthy run prints — and with thirteen legitimate skips in
  the baseline, one more was invisible. Deliberate skips now say so in a word of
  their own — a distinct exception type, so the check is what a test raised and
  not how it worded it; any other skip under the e2e directory is reported as a
  failure against the test's own name; a missing devpod fails the session once
  instead of skipping five tests quietly; and every run prints the workspaces it
  actually built and refuses to exit zero if the tests that promised one built
  none.
- `test_git_status_via_ssh` tests git in a container again. It had been pointed
  at the fixture's bare repository, which has no work tree, so `git status`
  inside the container exited 128 on any machine; it now gets the working copy.
  Nobody had seen it, because until the creation
  step was made unskippable its assertions sat behind a condition that was never
  true on a headless machine. The first session to reach them was the first CI
  run of this suite.

### Removed
- The standalone `test/docker/` dind harness. Its own header named one job, which
  is now verbatim the dev container's job and measured. The one real argument for
  keeping it — a CI runner that cannot nest a container — does not hold, because
  a hosted runner is already an ephemeral VM with Docker on it and has no host to
  protect. It was also the wrong image regardless: Alpine, a plain `pip install`
  and a download of whatever devpod release was newest, diverging from the shipped
  Ubuntu-and-pixi environment on every axis under test and reaching around the
  lockfile the devpod pin exists to enforce.

## [0.0.17] - 2026-08-08

### Changed
- `AGENTS.md` says which build to run inside this repo's devcontainer, instead of
  leaving the host's two-install advice to be followed in a place it does not work.
  There is one build in there and it is the checkout — the devcontainer installs it
  editable at create time — so the answer is `pixi run dl` and `pixi run aid`, and
  `./dev.sh` should not be run in there at all: it exits at its first check because
  the container has no `uv`, which is the right outcome rather than a gap to fill.
  The reason `pixi run` matters is which devpod `dl` finds. devpod injects its own
  agent binary onto the bare `PATH` of every container it creates, so a devlaunch
  installed outside the project environment finds a devpod when the container was
  opened by devpod and none when it was opened by VS Code — intermittent by how you
  got in. The project environment's devpod is present either way and is the version
  the tree is pinned against. Nothing about `dl` on a host changes, and the two
  builds the section already described are unaffected.

## [0.0.16] - 2026-08-08

One fix, and it is the first of this run of releases that an ordinary `dl` user
will notice: a launch that could not find a GitHub login used to say nothing about
it. Nothing about how you install or run `dl` changes, and no workspace needs
rebuilding.

### Fixed
- `dl` says so when it opens a workspace with no GitHub credentials. It forwards
  the host's token into every workspace it launches, but each way of failing to
  find one returned quietly, so the first sign of trouble was `gh` failing inside a
  container that had already been built. Every such path now warns, naming what
  went wrong and never printing the value it read. The `gh auth token` failure also
  names the config directory it read, because the usual cause is a scratch run that
  scoped `XDG_CONFIG_HOME` away from the host's login — for which `gh auth login`
  is exactly the wrong remedy. Relatedly, the scratch-run recipe in `AGENTS.md` and
  `dev.sh` no longer tells you to set `XDG_CONFIG_HOME`, which had been breaking
  `gh auth token` on every run that followed it; the trade that recipe makes is now
  written down rather than implied.

## [0.0.15] - 2026-08-08

Three changes. Only the `aid` one changes what a command does; the other two are to
the test suite and the development tasks, and they matter most to anyone who runs
them on their own machine — where, until now, doing so could cost them their
workspaces. Those two are recorded here after the fact: they were merged into this
release but were not described when it was cut.

### Changed
- `aid` now starts `claude` with `--dangerously-skip-permissions`, so
  `aid owner/repo fix the bug` runs to completion instead of stopping at the first
  tool prompt. The prompts guard a host with your whole filesystem on it; the agent
  `aid` starts is already inside a disposable devpod container with one repo in it,
  where they cost an unattended run its point and buy no isolation that the
  container is not already providing. `--codex` and `--gemini` are unchanged —
  neither takes this flag — and `dl <ws> -- claude` still runs exactly the command
  you typed, permission prompts and all. Nothing here changes what a workspace is
  or how it is built.

  `IS_SANDBOX=1` is set on the agent process for the same reason. `claude` refuses
  `--dangerously-skip-permissions` outright under `uid 0` — it prints "cannot be
  used with root/sudo privileges" and exits 1 — and a devcontainer running as root
  is ordinary, so the flag on its own would have stopped `aid` from starting at all
  in those workspaces rather than merely failing to help. The variable is scoped to
  that one command and is not exported into the login shell around it.

  A side effect worth knowing: an agent started this way will edit, run and delete
  inside the container without asking. It cannot reach the host, but it can rewrite
  the checkout it is in, so treat an `aid` workspace as something to review before
  pushing rather than as a sandbox that will stop it for you.

### Fixed
- The test suite gets a devpod namespace of its own, so running the e2e suite on a
  development machine can no longer delete that machine's real workspaces. The
  suite exercises `dl --purge`, which lists every workspace devpod knows about and
  force-deletes each one; run on a host rather than in a container, "every
  workspace devpod knows about" was the developer's own. `pytest_configure` now
  points `DEVPOD_HOME` and `DEVPOD_SSH_CONFIG` at a fresh per-run directory before
  collection begins, so every devpod subprocess the session spawns — including the
  one inside `--purge` — inherits a namespace with nothing of the user's in it.
  Setting it before collection rather than in a fixture is deliberate: a fixture is
  something a test has to ask for, and the test that must not forget is the one
  nobody has written yet. The per-run directory is left behind rather than cleaned
  up, since a deletion is the failure mode being designed out.
- `pixi run dev`, its siblings and `test-e2e` work again. Their devpod provider
  guard looked for `docker` in the output of `devpod provider list`, which prints a
  colour-coded table; the escape sequence sits directly against the provider name,
  so a word-boundary match never fired and the guard re-added a provider that was
  already there, failing the task before any of its real work started. The guard
  now asks devpod for `--output json` and reads the answer, rather than matching
  against a rendering that is free to change again. In the same pass, an e2e test
  that skipped when its workspace-creation step failed was leaving the container it
  had already built running while reporting green — every e2e workspace now goes
  through one helper that registers the workspace for cleanup before creation is
  attempted, passes `--ide none`, and fails rather than skips.

## [0.0.14] - 2026-08-08

Workspaces come with the tools a session needs. Nothing about how you install or
run `dl` changes; existing workspaces pick the tools up on their next restart.

### Added
- `gh` and `claude` are installed into every workspace `dl` opens, so both are on
  PATH in an interactive session, in `dl <ws> -- <command>`, and under `aid`,
  whatever the repo's devcontainer.json provides. `dl` already forwarded the
  host's GitHub login into every container but not the `gh` to spend it on, so
  `dl <ws> -- gh auth status` died with `command not found` while holding a valid
  token. Installed with `pixi global` on `devpod up` and exposed through
  whichever of `~/.bash_profile`, `~/.bash_login` or `~/.profile` bash actually
  sources; `pixi` itself is installed first if the image has none. A
  workspace that already has both is left alone, so the cost after the first
  launch is one round-trip and no network. An install that fails costs the
  workspace its tools and not its launch. Set `DEVLAUNCH_NO_TOOLS=1` to opt out.
  Attaching to an already-running workspace skips `devpod up` and so skips this;
  such a workspace picks the tools up on its next `dl <ws> restart`.

## [0.0.13] - 2026-08-08

One fix: `dl <ws> -- <command>` now gives the command a terminal when you have
one, so interactive programs — a coding agent, a REPL, `git rebase -i` — start
and stay up instead of exiting immediately. This is what made `aid <repo>` return
straight to your shell.

### Fixed
- Interactive commands get a terminal. `devpod ssh --command` never requests a
  pty, so anything it started ran with stdin, stdout and stderr on pipes and
  `TERM=dumb`. Nothing about that looks like a missing terminal from the outside:
  `claude` reads the pipe as a non-interactive invocation, switches to `--print`
  mode and exits, so `aid <repo>` left no session behind and `aid <repo> 'fix it'`
  printed one answer and stopped. `dl` now hands such commands to OpenSSH through
  the `<workspace>.devpod` host alias `devpod up` already writes, with `-t`, which
  also puts window size and SIGWINCH in OpenSSH's hands rather than dl's.

  The choice is the one `ssh` itself makes — a terminal when there is a terminal
  to use — so `dl <ws> -- ls > files.txt` keeps the devpod transport and stays
  free of escape sequences. A workspace with no host alias falls back with a
  warning that says how to republish it, and `DEVLAUNCH_NO_TTY=1` forces the
  fallback everywhere. A bare `dl <ws>` attach is untouched; devpod already gives
  that one a pty.

### Changed
- The devpod floor moves from 0.8 to 0.26.1, in the conda recipe and in the
  development environment. dl's behaviour depends on devpod's, and the two differ
  across that range — 0.8 gives `devpod ssh --command` a pty and 0.26 does not —
  so the suite had been exercising a devpod five years of releases behind the one
  `dl` ships alongside, and could not have reproduced the bug above at all.

## [0.0.12] - 2026-08-08

One fix: `dl` stops reporting a failure every time you leave a workspace, and a
one-shot `dl <ws> -- <command>` now exits with the command's own status instead
of a flat 1. Nothing about how you install or run `dl` changes.

### Fixed
- Leaving a workspace no longer reports a failure. devpod turns any nonzero exit
  from the program it ran into a fatal of its own ("tunnel to container: run in
  container: ssh session: Process exited with status 130") and exits 1, because it
  type-asserts on an `*ssh.ExitError` it has already wrapped. Typing `exit` in a
  shell whose last command was interrupted was enough to trigger it. `dl` now
  reads that status back out and reports it as the session's, so an ordinary exit
  is silent and `dl <ws> -- <command>` propagates the command's real exit code
  instead of a flat 1. Failures that are genuinely devpod's still print in full.

## [0.0.11] - 2026-08-08

This completes the review that ran across [#51](https://github.com/blooop/devlaunch/issues/51):
seven targeted fixes to performance, correctness and maintainability, of which six
shipped in 0.0.10 and the cache migration lands here. It is also intended to be the
last release of the Python implementation — the successor is a Rust rewrite whose core
becomes a library shared with [blooop/wayfinder](https://github.com/blooop/wayfinder),
decided in [#53](https://github.com/blooop/devlaunch/issues/53). Nothing about how you
install or run `dl` changes in this release.

> **Superseded.** The Rust rewrite was deferred on 2026-08-08 and Python remains the
> implementation, so this was not the last Python release — 0.0.12 and 0.0.13 followed.
> The rest of the entry stands as shipped. See [Unreleased](#unreleased).

### Changed
- Existing caches are migrated onto the new workspace id scheme once, by the first
  command that touches a workspace. Clone directories are renamed in place —
  `~/.cache/devlaunch/repos/blooop/devlaunch/main` becomes
  `.../devlaunch-main-zovomobo` — a plain `mv` of a git clone, which carries its `.git`
  with it and refers to its own path nowhere, so history and **uncommitted changes
  survive**; `metadata.json` is updated in the same atomic write and its `version`
  becomes `2`. `dl --help`, `dl --version` and `dl --ls` do not trigger it, and a
  second run does nothing.
- Existing devpod containers keep their old ids and are orphaned, since the new id
  names a new container. dl does not delete containers for you: it prints the count
  and writes the old ids to `~/.cache/devlaunch/orphaned-workspaces.txt`, so
  `xargs -r -n1 devpod delete < ~/.cache/devlaunch/orphaned-workspaces.txt` clears
  them when you are ready. A clone directory with no metadata record cannot be
  renamed — nothing records which branch it holds — so it is left alone and listed
  in `~/.cache/devlaunch/unmigrated-clones.txt`.

### Fixed
- The test suite no longer reads or writes the real `~/.cache/devlaunch`. One test
  reached a code path that builds a real clone manager, which with the migration in
  place would have renamed the developer's own workspace clones.

## [0.0.10] - 2026-08-07

### Added
- `dl --version` reports which install it is. A released build and an editable
  install of the same commit both printed a bare `dl <version>`, so a stale
  released binary was indistinguishable from a working tree at runtime — pulling
  a fix and still seeing the old behaviour read as a failed merge rather than as
  the wrong binary on `PATH`. An editable install now says so and names the tree
  it resolves to. Detection reads PEP 610 `direct_url.json` through
  `importlib.metadata` and is strictly additive: absent, malformed or
  missing-key metadata all fall back to the bare output rather than raising.
  `aid --version` inherits it.

### Fixed
- A corrupt `~/.cache/devlaunch/metadata.json` no longer takes down every `dl`
  command, `dl --help` included. It used to raise while the storage object was being
  built, before any command ran. An unreadable file is now moved aside to
  `metadata.json.corrupt` and dl starts with empty metadata; a single malformed entry
  is skipped rather than costing the whole file; and any load that would drop
  information — a skipped entry, a field only a newer build knows about, a newer
  schema version — copies the original to `metadata.json.bak` before the next write
  can overwrite it, and says so. Saving is atomic, writes through a symlinked
  `metadata.json` rather than replacing the link, and preserves the file's mode.
  The file gains a `version` key.
- `dl` says so when devpod is not installed, instead of printing a
  `FileNotFoundError` traceback. One line naming the install page, and exit `127` —
  the shell's own "command not found" code. `dl --help` and `dl --version` keep
  working without devpod, and the completion commands leave stdout empty, since that
  is what the shell parses.
- `dl <repo> -- <cmd>` runs its command in a login shell, so it gets the same
  `PATH` an interactive `dl <repo>` attach gets. devpod runs a `--command` payload
  under a non-login, non-interactive `bash -c`, which sources neither `~/.profile`
  nor `~/.bashrc` — so `PATH` entries an image adds there (notably
  `$HOME/.pixi/bin`) were missing and the payload died with `command not found`
  and exit 127. This is what made `aid` unable to find `claude` in a workspace
  where `dl` could. dl launches arbitrary repos, so the parity comes from the
  invocation rather than from any particular `devcontainer.json`.

### Changed
- Workspace ids are derived at a single parse boundary, with a wider id suffix, so
  two specs can no longer collide onto one workspace.
- Fewer devpod shell-outs per invocation: the same devpod answer is no longer
  fetched twice, and the completion cache refreshes on a TTL once per invocation
  rather than on every completion. Both cut startup latency.
- A development install from the working tree installs as `dl-next`, leaving a
  released `dl` in place, and reads its entry points from `pyproject.toml`.

## [0.0.9] - 2026-08-07

### Added
- `aid`, a second entry point that opens a workspace and starts a coding agent in
  it: `aid owner/repo@branch fix the flaky test`. It is a shortcut, not a second
  launcher — it rewrites its command line into `dl owner/repo@branch -- claude
  'fix the flaky test'` and hands that to `dl`, so an `aid` workspace is the `dl`
  workspace: same clone, same workspace id, same container, reused rather than
  rebuilt. Pick the agent with `--claude` (default), `--codex` or `--gemini`, or
  set `DEVLAUNCH_AID_AGENT`; `--devcontainer` passes through, and everything after
  the workspace is the prompt. This replaces the `aid` in `blooop/rockerc`, which
  ran on rocker and built an image per launch instead of reusing the workspace.
- `dl` and `aid` share one completion function, so `aid` tab-completes the same
  workspaces, repos, owners and branches. Reinstall with `dl --install`.

### Changed
- `dl.main()` takes an optional argv list, so a sibling entry point can hand `dl`
  a command line and get `dl`'s own behaviour rather than a copy of it. Calling it
  with no arguments is unchanged.

## [0.0.8] - 2026-08-07

### Added
- The host's GitHub CLI login is forwarded into every workspace as `GH_TOKEN`, so
  `gh` works inside whatever container is launched without its devcontainer.json
  arranging anything. The token comes from `GH_TOKEN`, `GITHUB_TOKEN`, or
  `gh auth token`, and reaches devpod through a private file (`devpod up`) and
  devpod's own environment (`devpod ssh`) rather than a command line, so it stays
  out of `ps`. Everything in the container can read it, including a repo's own
  `postCreateCommand`, so set `DEVLAUNCH_NO_GH_TOKEN=1` — for one launch or for the
  machine — to opt out.

### Fixed
- A corrupt `metadata.json` no longer takes down every `dl` command, `dl --help`
  included. Loading is total now: an unreadable or non-object file is quarantined
  to `metadata.json.corrupt` and load continues with empty state, a single
  malformed entry is skipped instead of the whole file, and an entry carrying a
  field only a newer build declares loads without that field rather than failing.
  Any load that drops information copies the original to `metadata.json.bak`
  before the next write can overwrite it, and says so on stderr.
- On a box without devpod, workspace commands print one line on stderr and exit
  127 instead of a raw `FileNotFoundError` traceback. `--help`, `--version` and
  the completion paths never touch devpod and still work; `--update-cache` now
  leaves a good cache in place rather than overwriting it with an empty one.

### Removed
- Deletion-only hygiene pass, no behavior change: template leftovers from the
  python_template origin (`PROMPT.md`, `ralph.yml`, `@fix_plan.md`, `@AGENT.md`,
  `WORKTREE_BACKEND_PLAN.md`, `WORKTREE_BACKEND_README.md`) and dead code with no
  references from source or tests — `dl.get_git_branches`, `dl.workspace_status`,
  `dl.get_remote_head_sha`, `worktree.config.save_config`,
  `BranchManager.checkout_branch` and `BranchManager.create_remote_branch_via_ssh`.
- The README's "Backend Selection" section, which documented a `--backend` flag
  and `DEVLAUNCH_BACKEND` env var that exist nowhere in the code.

## [0.0.7] - 2026-08-06

### Added
- `--devcontainer <variant|path>` to select a non-default `devcontainer.json`, for
  repos carrying several variants. A bare name expands to the spec's
  `.devcontainer/<name>/devcontainer.json`; a path is used as given. Accepts
  `--devcontainer=x` too, and tab-completes the repo's variant directories. devpod
  stores the choice with the workspace, so it only has to be passed once.
- `DEVLAUNCH_WORKSPACE_ID` is injected into workspace initialization (via devpod's
  `--init-env`), so a project's host-side `initializeCommand` can tell branch
  workspaces apart. devpod passes the hook no workspace identity of its own, and
  devlaunch clones every branch to `<repo>/<branch>`, so a project deriving
  per-checkout names from the path cannot distinguish them. See
  `docs/devcontainer-projects.md`.
- Worktree backend for efficient multi-branch workspace management
  - Clones repositories once, then creates git worktrees for each branch
  - Shares git objects across all branches for faster workspace creation
  - Automatic backend selection based on workspace spec (owner/repo format uses worktree)
  - Backend override via `--backend worktree|devpod` flag or `DEVLAUNCH_BACKEND` env var
- New worktree module with:
  - `RepositoryManager` for cloning and managing base repositories
  - `WorktreeManager` for creating and managing git worktrees
  - `WorkspaceManager` for DevPod workspace lifecycle with worktree backing
  - `BranchManager` for branch operations (create, track, push)
  - `MetadataStorage` for persistent worktree tracking
- Configurable worktree directories via `~/.config/devlaunch/config.toml`
- `--purge` command to remove all devlaunch data (repos, worktrees, caches)
- All data now stored in `~/.cache/devlaunch/` (XDG compliant)

### Fixed
- Cloning a git-lfs repository no longer fails during checkout. Workspaces are
  cloned from the local bare cache, which holds no LFS objects, so the smudge
  filter aborted; LFS content is now pulled from the real remote after the origin
  URL is set. A failed or interrupted pull is retried on the next run — whether
  content is missing is decided by looking for pointer files, so a workspace
  cannot get stuck holding pointers.
- `dl <ws>` no longer starts the session in `$HOME` for projects that set a custom
  `workspaceFolder`. It passed a guessed `--workdir /workspaces/<id>`, and devpod
  falls back to `$HOME` when that path does not exist in the container.
- `dl <ws>` no longer opens VS Code on top of the terminal shell it attaches when
  devpod's default IDE is configured. `dl <ws> code` is unaffected.
- A failed `devpod delete` no longer strands a workspace. devpod re-parses the
  workspace's `devcontainer.json` to tear the container down, so deletion fails if
  that file has moved — and the local clone was removed regardless, leaving devpod
  with no config to retry from. The clone is now kept unless devpod succeeded.
- Proper exception handling for workspace creation failures
- Pylint compliance for all worktree module code

### Removed
- `devlaunch.dl.get_container_workdir()`. It built a guessed container path that
  is no longer passed to `devpod ssh` (see the `workspaceFolder` fix above), so it
  had no correct use. `workspace_ssh(workdir=...)` still accepts an explicit
  override.

## [0.0.4] - 2026-01-18

### Added
- Branch completion and auto-creation for `dl` command
- Support for multiple branch workspaces

### Fixed
- Use SSH for git operations instead of HTTPS
- Type checker None check in tests

## [0.0.3] - 2026-01-17

### Changed
- Updated README to match current CLI syntax and `--help` output

### Added
- PyPI badge to README

## [0.0.2] - 2026-01-17

### Added
- `--version` flag to display version information
- Comprehensive tests and improved coverage

### Changed
- CLI to workspace-first syntax (`dl <workspace> <command>`)
- Reorganized restart/reset/recreate commands

### Removed
- `nocache` command (devpod doesn't support it)

## [0.0.1] - 2026-01-17

### Added
- Initial release of DevLaunch
- `dl` CLI wrapper for devpod workspaces
- Commands: `up`, `ssh`, `stop`, `delete`, `status`, `restart`, `reset`, `recreate`
- Shell completion support with `--install` flag
- Fuzzy workspace selection via `iterfzf`
