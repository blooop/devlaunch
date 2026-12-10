//! The eight launch verbs, judged at the binary boundary.
//!
//! Every expectation in this file was captured by running the frozen Python build
//! — `python -m devlaunch.dl` — against `tests/launch_scenario.py`'s world with
//! `test/fixtures/devpod_shim.py` on PATH as `devpod`, under a scratch
//! `HOME`/`XDG_CACHE_HOME`/`XDG_CONFIG_HOME`/`DEVPOD_HOME`, and pasting what it
//! printed. Nothing here was read off the Rust implementation. Where the two
//! deliberately differ, the divergence row is cited beside the expectation.
//!
//! Python's diagnostics go to stderr as the bare message: `dl.py` configures
//! `logging.basicConfig(level=logging.INFO, format="%(message)s")`, so `info`,
//! `warning` and `error` all arrive with no level, no logger name and no prefix —
//! and a `debug` arrives not at all, which is why the launch lock's refusal and
//! `devpod ssh failed with exit code N` appear in none of these goldens.
//!
//! Every golden below is Python's bytes **in Python's order**, notices and session
//! output alike: core says each notice at the moment it happens (its channel is a
//! sink, not a list the binary drains at the end), so `Workspace X is already
//! running, attaching...` comes before the session it announces and the storage
//! flows' progress lines come before the work they explain.
//!
//! # The one thing that is deliberately not compared line for line
//!
//! - **A `--command` payload longer than 24 characters**, which is a 40-line POSIX
//!   script for the two provisioning trips. [`Calls::summarised`] clips it the way
//!   the golden-capture harness clipped it; the scripts themselves are pinned
//!   against Python's bytes in `devlaunch-core`'s own `flows::provision` goldens,
//!   which is where a shell fix would have to move them.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use devlaunch_test_support::KeepingCoverage;

/// The workspace id this build derives for `blooop/devlaunch@main`, and the one
/// `launch_scenario.py` records and devpod knows.
const MAIN: &str = "devlaunch-main-3j1t";

/// The same for `blooop/devlaunch@cold`, which nothing has ever launched.
const COLD: &str = "devlaunch-cold-8iyb";

/// The same for `blooop/devlaunch@armature`, the `--arm-branch` fixture's branch.
/// The `arm` in the middle of it is the whole point: it is there because somebody
/// named a branch after a word, and devpod's agent injection reads it as a
/// processor (blooop/devlaunch#560 §3).
const ARM: &str = "devlaunch-armature-cyi9";

/// The repository root, from the crate this test is compiled into.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the repository root")
}

/// One scratch world, and the `dl` runs against it.
struct World {
    root: PathBuf,
    _scratch: tempfile::TempDir,
}

impl World {
    fn with(fixtures: &[&str]) -> Self {
        let scratch = scratch_dir();
        let root = scratch.path().to_path_buf();
        let built = Command::new("python3")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/launch_scenario.py"))
            .arg(&root)
            .arg(repo_root().join("test/fixtures/devpod_shim.py"))
            .args(fixtures)
            .output()
            .expect("python3 is installed");
        assert!(
            built.status.success(),
            "launch_scenario.py failed: {}",
            String::from_utf8_lossy(&built.stderr)
        );
        World {
            root,
            _scratch: scratch,
        }
    }

    fn dl(&self, args: &[&str]) -> Run {
        self.dl_with(args, &[])
    }

    /// Run `dl`, with `extra` on top of the world's environment.
    ///
    /// `{ROOT}` in an argument is the scratch root, so a test can name a path in
    /// the world it built.
    fn dl_with(&self, args: &[&str], extra: &[(&str, &str)]) -> Run {
        let root = self.root.display().to_string();
        let expanded: Vec<String> = args
            .iter()
            .map(|word| word.replace("{ROOT}", &root))
            .collect();
        let mut command = Command::new(env!("CARGO_BIN_EXE_dl"));
        command
            .args(&expanded)
            .env_clear()
            .keeping_coverage()
            // /usr/bin and /bin for git, which a cold launch really runs; the fake
            // devpod is first, under its real name, and the fake `gh` is in a
            // directory of its own that only the `--gh` fixture fills.
            .env("PATH", format!("{root}/bin:{root}/gh-bin:/usr/bin:/bin"))
            .env("HOME", format!("{root}/home"))
            .env("XDG_CACHE_HOME", format!("{root}/cache"))
            .env("XDG_CONFIG_HOME", format!("{root}/config"))
            .env("DEVPOD_HOME", format!("{root}/devpod"))
            .env("DEVPOD_SHIM_STATE", format!("{root}/shim-state.json"))
            .env("DEVPOD_SHIM_LOG", format!("{root}/shim-log.jsonl"))
            .env("DEVPOD_SHIM_CONFIG", format!("{root}/shim-config.json"))
            // No network in a test: the fixture's remote is a local `origin.git`,
            // so this only ever refuses a call nothing here makes.
            .env("GIT_SSH_COMMAND", "false")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null");
        // Make the world hermetic about gh: the `--gh` fixture puts a fake gh in
        // gh-bin, and a test without it means "no gh". PATH still carries /usr/bin
        // for git, and a CI runner has a real /usr/bin/gh there — so without this
        // the runner's gh leaks in, runs against the scratch config, exits 1, and
        // adds a "no GitHub login" line (and a `gh auth token` span) these tests
        // do not expect. The opt-out reproduces the no-gh world deterministically.
        if !self.root.join("gh-bin/gh").exists() {
            command.env("DEVLAUNCH_NO_GH_TOKEN", "1");
        }
        for (name, value) in extra {
            command.env(name, value);
        }
        let output = command.output().expect("the dl binary runs");
        Run::of(&output, &self.root)
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    /// The whole cache, contents included, as a listing two runs can be compared
    /// by — `devlaunch_test_support::cache_fingerprint`.
    fn cache_fingerprint(&self) -> Vec<String> {
        devlaunch_test_support::cache_fingerprint(&self.root)
    }

    /// An `ssh` that fails the way a host refusing a clone fails, saying *reason*.
    ///
    /// The world's stock `GIT_SSH_COMMAND` is `false`, which is silent — enough to
    /// keep a test offline, and useless for anything that reads what the host said.
    /// Returned as a path for the caller to pass back in, so the wording is the
    /// test's own.
    ///
    /// The wording goes in a file beside the script rather than into the script, so
    /// that no reason has to be shell-safe: interpolated into `echo '…'` an
    /// apostrophe would close the quote and turn the script into a syntax error —
    /// which is a test failing for a reason unrelated to the code, and GitLab's real
    /// message ("you don't have permission to view it") carries one.
    fn fake_ssh(&self, reason: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt as _;

        let said = self.path("bin/ssh-refusing.reason");
        std::fs::write(&said, format!("{reason}\n")).expect("the refusal wording is written");
        let path = self.path("bin/ssh-refusing");
        std::fs::write(
            &path,
            format!("#!/bin/sh\ncat {} >&2\nexit 128\n", said.display()),
        )
        .expect("the fake ssh is written");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
            .expect("the fake ssh is executable");
        path
    }

    /// A completion cache holding *repos* and nothing else.
    ///
    /// Only the `repos` list is filled: it is the one list the wrong-owner hint
    /// reads, and a cache dl wrote itself would carry branches and workspaces this
    /// has no use for.
    fn write_completion_cache(&self, repos: &[&str]) {
        let dir = self.path("cache/devlaunch");
        std::fs::create_dir_all(&dir).expect("the cache directory");
        let repos = repos
            .iter()
            .map(|repo| format!("\"{repo}\""))
            .collect::<Vec<_>>()
            .join(", ");
        std::fs::write(
            dir.join("completions.json"),
            format!(
                "{{\"workspaces\": [], \"repos\": [{repos}], \"owners\": [], \"branches\": []}}"
            ),
        )
        .expect("the completion cache is written");
    }

    /// The devpod calls made so far, in order.
    ///
    /// **`devpod list --output json` is left out**, and that is the known race
    /// rather than a convenience: every one of these verbs ends by spawning the
    /// detached completion refresh, whose first act is a `devpod list` into this
    /// very log, and whether it lands before the parent exits is a matter of
    /// scheduling. No launch path asserted here makes a `list` call of its own —
    /// the one that does is the unknown-workspace refusal, which spawns no
    /// refresh, and which asks for the full log through [`Calls::including_list`].
    fn calls(&self) -> Calls {
        Calls {
            argvs: self.raw_calls(),
            keep_list: false,
        }
    }

    /// The same log with the listing left in, for a command that spawns no child.
    fn calls_including_list(&self) -> Calls {
        Calls {
            argvs: self.raw_calls(),
            keep_list: true,
        }
    }

    fn raw_calls(&self) -> Vec<Vec<String>> {
        std::fs::read_to_string(self.path("shim-log.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| {
                let call: serde_json::Value = serde_json::from_str(line).expect("a log line");
                call["argv"]
                    .as_array()
                    .expect("an argv")
                    .iter()
                    .map(|word| word.as_str().expect("a word").to_owned())
                    .collect()
            })
            .collect()
    }

    /// Whether `relative` appears within as long as a detached child could
    /// reasonably take. The one thing a detached child can be observed by from out
    /// here: nothing waits on it, so its arrival is the assertion.
    fn appears(&self, relative: &str) -> bool {
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            if self.path(relative).exists() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }
}

/// The devpod calls one run made, as lines a golden can be pasted as.
struct Calls {
    argvs: Vec<Vec<String>>,
    keep_list: bool,
}

impl Calls {
    /// One `devpod <argv>` line per call, with every word whole.
    fn exact(&self, root: &Path) -> Vec<String> {
        self.lines(root, |word| word.to_owned())
    }

    /// The same, with a word over 24 characters clipped to its first line: this is
    /// how the golden-capture harness rendered the two provisioning payloads, whose
    /// bytes are pinned in core rather than here.
    fn summarised(&self, root: &Path) -> Vec<String> {
        self.lines(root, |word| {
            if word.chars().count() <= 24 {
                return word.to_owned();
            }
            let head: String = word.lines().next().unwrap_or("").chars().take(24).collect();
            format!("{head}…")
        })
    }

    fn lines(&self, root: &Path, shape: impl Fn(&str) -> String) -> Vec<String> {
        let template = root.display().to_string();
        self.argvs
            .iter()
            .filter(|argv| self.keep_list || argv.first().map(String::as_str) != Some("list"))
            .map(|argv| {
                let words: Vec<String> = argv
                    .iter()
                    .map(|word| shape(&word.replace(&template, "{ROOT}")))
                    .collect();
                format!("devpod {}", words.join(" "))
            })
            .collect()
    }
}

/// A scratch directory whose path is always the same *length*, as the two sibling
/// suites make: the golden-capture harness makes `/tmp/dltXXXXXX` too, and a path
/// length that varies between capture and comparison is one more thing to think
/// about.
fn scratch_dir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix("dlt")
        .rand_bytes(6)
        .tempdir_in("/tmp")
        .expect("a scratch directory under /tmp")
}

/// What one run printed and how it ended, with the scratch root templated out.
struct Run {
    out: String,
    err: String,
    code: Option<i32>,
}

impl Run {
    fn of(output: &Output, root: &Path) -> Self {
        let template = |bytes: &[u8]| {
            String::from_utf8_lossy(bytes).replace(&root.display().to_string(), "{ROOT}")
        };
        Run {
            out: template(&output.stdout),
            err: template(&output.stderr),
            code: output.status.code(),
        }
    }

    fn exited(&self, code: i32) -> &Self {
        assert_eq!(
            self.code,
            Some(code),
            "expected exit {code}; stdout: {}; stderr: {}",
            self.out,
            self.err
        );
        self
    }

    fn stderr_lines(&self) -> Vec<&str> {
        self.err.lines().collect()
    }
}

// ===========================================================================
// dl <ws> and dl <spec>: the fast attach
// ===========================================================================

#[test]
fn a_warm_attach_is_one_status_probe_and_then_the_session() {
    // The whole of devlaunch#145 as an observation: a workspace devpod already
    // reports as Running is attached to without a `devpod up` and without the
    // records ever being opened.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN]);
    run.exited(0);
    assert_eq!(run.out, "");
    assert_eq!(
        run.stderr_lines(),
        [
            &format!("Workspace {MAIN} is already running, attaching...") as &str,
            &format!("SSH command: devpod ssh {MAIN}"),
        ]
    );
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN}"),
        ]
    );
}

#[test]
fn a_warm_triple_asks_devpod_about_the_derived_id_and_stops_there() {
    // The same two calls for `owner/repo@branch` as for the bare id: the derived id
    // is the hint, devpod recognises it, and no record is read to second-guess it.
    let world = World::with(&["--warm"]);
    let run = world.dl(&["blooop/devlaunch@main"]);
    run.exited(0);
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN}"),
        ]
    );
    // A checkout that agrees with the ref it was fetched to is the ordinary case
    // and gets no line of its own: the stale-checkout report below is what a triple
    // gains, and a hot attach that gained a sentence for saying nothing was wrong
    // would be worse than one that said nothing.
    assert_eq!(
        run.stderr_lines(),
        [
            &format!("Workspace {MAIN} is already running, attaching...") as &str,
            &format!("SSH command: devpod ssh {MAIN}"),
        ]
    );
}

#[test]
fn a_warm_triple_whose_checkout_is_behind_says_how_far_and_still_runs_no_git_fetch() {
    // blooop/devlaunch#560, from the outside. The session it closes: a branch was
    // pushed to repeatedly, `dl <owner>/<repo>@<branch>` attached to the container
    // that was already up, and the checkout inside it was an old commit. Every line
    // dl printed was true and none of it was that.
    //
    // The count comes out of dl's own clone -- one `rev-list` against a local
    // repository -- so the two devpod calls below are still the whole of what this
    // launch spends on devpod, and the git call it adds reaches no network. That
    // negative is the point of asserting the calls again here: the fix was chosen
    // *over* a fetch on attach, which is devlaunch#144's settled decision.
    let world = World::with(&["--warm", "--stale-checkout"]);
    let run = world.dl(&["blooop/devlaunch@main"]);
    run.exited(0);
    assert_eq!(
        run.stderr_lines(),
        [
            &format!(
                "Workspace {MAIN}: its checkout is 2 commits behind origin/main as this \
                 workspace last fetched it, and a launch of a workspace devpod already has \
                 fetches nothing. Run 'git fetch' inside it, or 'dl <workspace> rm' and launch \
                 again, if you meant to run against the branch as it is now."
            ) as &str,
            &format!("Workspace {MAIN} is already running, attaching..."),
            &format!("SSH command: devpod ssh {MAIN}"),
        ]
    );
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN}"),
        ]
    );
}

/// How far behind `origin/main` the warm workspace's checkout is, asked of the
/// clone the same way `dl` asks.
///
/// A test reads this rather than trusting a verb's description of itself: the
/// claim being pinned below is that `reset` leaves the checkout where it was, and
/// the only evidence for that is the clone.
fn commits_behind(world: &World) -> String {
    let clone = world.path(&format!("cache/devlaunch/repos/blooop/devlaunch/{MAIN}"));
    let done = Command::new("git")
        .args(["rev-list", "--count", "HEAD..refs/remotes/origin/main"])
        .current_dir(&clone)
        .envs([
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_SYSTEM", "/dev/null"),
        ])
        .output()
        .expect("git is installed");
    assert!(
        done.status.success(),
        "git rev-list in {}: {}",
        clone.display(),
        String::from_utf8_lossy(&done.stderr)
    );
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

#[test]
fn reset_reports_the_stale_checkout_it_is_about_to_rebuild_over_and_leaves_it_alone() {
    // The half of blooop/devlaunch#560 §1 that cost the reporter a session: `reset`
    // is documented as a clean slate, so it looks like the answer to a checkout
    // that is out of date, and it is not one. It rides the same warm arm -- devpod
    // already knows the workspace -- and `--reset` removes a devpod-managed source,
    // which dl does not have: dl hands devpod its own local folder. So the
    // container is rebuilt and the code in it does not move.
    //
    // Both halves are asserted, because the fix is that the launch *says* so while
    // still not doing it: the line is there, the flag is there, and the clone is
    // exactly as far behind afterwards as before.
    let world = World::with(&["--stopped", "--stale-checkout"]);
    assert_eq!(commits_behind(&world), "2", "the world this test needs");

    let run = world.dl(&["blooop/devlaunch@main", "reset"]);
    run.exited(0);

    assert!(
        run.stderr_lines()
            .iter()
            .any(|line| line.contains("2 commits behind origin/main")),
        "{:?}",
        run.stderr_lines()
    );
    assert!(
        up_argv(&world).contains("--reset"),
        "the rebuild still happened: {}",
        up_argv(&world)
    );
    assert_eq!(
        commits_behind(&world),
        "2",
        "reset moved the checkout, which is a promise it has never kept"
    );
}

#[test]
fn a_bare_workspace_name_reports_no_checkout_however_stale_it_is() {
    // The shape that has to stay silent, and the same world that makes the triple
    // speak. A bare name carries no triple, so there is no branch to name and no
    // clone path to derive -- and a report has to name a branch to mean anything.
    let world = World::with(&["--warm", "--stale-checkout"]);
    let run = world.dl(&[MAIN]);
    run.exited(0);
    assert_eq!(
        run.stderr_lines(),
        [
            &format!("Workspace {MAIN} is already running, attaching...") as &str,
            &format!("SSH command: devpod ssh {MAIN}"),
        ]
    );
}

#[test]
fn a_command_travels_as_one_quoted_bash_lc_payload() {
    // Byte parity on the payload, which is a contract with a remote shell rather
    // than prose for a person: `shlex.quote`'s spelling, and the login shell that
    // gives `-- <cmd>` the same PATH an interactive attach gets.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "--", "echo", "hi"]);
    run.exited(0);
    assert_eq!(
        run.stderr_lines()[1],
        format!("SSH command: devpod ssh {MAIN} --log-output json --command bash -lc 'echo hi'")
    );
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'echo hi'"),
        ]
    );
}

#[test]
fn a_quoted_prompt_reaches_the_agent_intact() {
    // The payload travels in argv and argv is what the harness compares, so the
    // *spelling* of the quoting is the contract and not just its meaning: Python
    // always single-quotes and escapes each `'` as `'"'"'`, where the `shlex` crate
    // would switch to double quotes for the same word. Both are the same word to a
    // POSIX shell and only one of them is the same bytes.
    //
    // What this asserted until the quoting fix was the opposite of its own name: the
    // read `bash -lc 'claude it'"'"'s here'`, which is `claude it's here` to the
    // remote shell -- two arguments, and the prompt was never intact at all. The
    // apostrophe made it look right, because escaping it is the visible half of
    // quoting and keeping the word whole is the half that was missing.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "--", "claude", "it's here"]);
    run.exited(0);
    assert_eq!(
        world.calls().exact(&world.root).last(),
        Some(&format!(
            "devpod ssh {MAIN} --log-output json --command bash -lc \
             'claude '\"'\"'it'\"'\"'\"'\"'\"'\"'\"'\"'s here'\"'\"''"
        ))
    );
}

#[test]
fn the_zellij_opt_in_puts_a_session_beside_the_command() {
    // #242, and the `;` rather than `&&` is the point: what the payload exits with
    // is the command's status, never the session setup's.
    let world = World::with(&["--warm"]);
    let run = world.dl_with(
        &[MAIN, "--", "claude", "fix it"],
        &[("DEVLAUNCH_ZELLIJ", "1")],
    );
    run.exited(0);
    assert_eq!(
        run.stderr_lines()[1],
        format!(
            "SSH command: devpod ssh {MAIN} --log-output json --command bash -lc 'zellij attach -b devlaunch \
             >/dev/null 2>&1 || true; claude '\"'\"'fix it'\"'\"''"
        )
    );
}

#[test]
fn a_devcontainer_choice_a_running_workspace_cannot_honour_is_said_not_discarded() {
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "--devcontainer", "robot"]);
    run.exited(0);
    assert_eq!(
        run.stderr_lines()[1],
        format!(
            "Ignoring --devcontainer: {MAIN} is already running. Use 'dl {MAIN} recreate \
             --devcontainer ...' to switch config."
        )
    );
}

#[test]
fn a_warm_triple_launch_writes_nothing_to_the_cache() {
    // devlaunch#145, observed on disk rather than through a mock. The cache is
    // seeded with an unparsable `metadata.json`: any path that *opens* it
    // quarantines it to `metadata.json.corrupt` and says so, and any path that takes
    // the metadata lock leaves `metadata.json.lock` behind. A launch that wrote
    // nothing leaves the garbage byte-identical and creates neither sibling.
    //
    // **A warm launch does read the file**, and this test is deliberately not about
    // that. The collision guard (blooop/devlaunch#438) reads it through
    // `MetadataStorage::look`, which takes no lock, runs no migration and writes
    // nothing -- so every assertion below still holds, and holds honestly. What #145
    // bought was that a user waiting on an attach does not pay for the *machinery*;
    // the name of this test used to say "no I/O at all", which claimed more than the
    // assertions do and would send a reader looking to undo that read.
    let world = World::with(&["--warm"]);
    std::fs::write(world.path("cache/devlaunch/metadata.json"), "not json")
        .expect("a corrupt document");
    let before = world.cache_fingerprint();

    let run = world.dl(&["blooop/devlaunch@main", "--", "echo", "hi"]);
    run.exited(0);

    assert_eq!(
        std::fs::read_to_string(world.path("cache/devlaunch/metadata.json")).unwrap(),
        "not json"
    );
    assert!(!world.path("cache/devlaunch/metadata.json.corrupt").exists());
    assert!(!world.path("cache/devlaunch/metadata.json.lock").exists());
    // The general form of the three lines above, and of the parity case this test
    // stands in for (`--warm -- blooop/devlaunch -- echo hi`, which the retired
    // compare ran with `--fingerprint`): the warm path writes *nothing* anywhere
    // under the cache, not merely nothing beside `metadata.json`. The two siblings
    // are still named individually because they are the specific pair #145 was
    // about, and a failure that names them reads better than a listing diff.
    assert_eq!(
        world.cache_fingerprint(),
        before,
        "the warm path wrote somewhere in the cache"
    );
    // And the shape wayfinder hands dl for every agent launch is still two trips.
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'echo hi'"),
        ]
    );
}

#[test]
fn a_warm_launch_whose_id_another_triple_holds_is_refused_by_the_real_binary() {
    // blooop/devlaunch#438, through the shipping code path rather than a stub.
    //
    // **This is the test that watches `ColdPath::recorded`.** Every other test of
    // the guard hands `Launch` a cold path built for the test, so all of them stay
    // green if the production implementation answers "nothing recorded" -- which is
    // exactly what a rebase did to it once, grafting `NoColdPath`'s body onto
    // `ColdPath` and switching the guard off with the suite still passing. Only a
    // run of the real binary against a real `metadata.json` can tell the two apart.
    //
    // The world is the warm one, with its record moved onto a different branch: the
    // clone and the devpod workspace stay exactly where they were, so `main` still
    // derives `MAIN` and devpod still has it running, but the record holding that id
    // now names `blooop/devlaunch@other`. That is what a collision looks like from
    // disk, and it is staged rather than derived because a real suffix collision is
    // a one-in-1.7-million search.
    let world = World::with(&["--warm"]);
    let records = world.path("cache/devlaunch/metadata.json");
    let seeded = std::fs::read_to_string(&records).expect("the fixture's records");
    let moved = seeded
        .replace("\"blooop/devlaunch/main\"", "\"blooop/devlaunch/other\"")
        .replace("\"branch\": \"main\"", "\"branch\": \"other\"");
    assert_ne!(
        moved, seeded,
        "the record was not moved, so this proves nothing"
    );
    std::fs::write(&records, &moved).expect("the edited records");

    let run = world.dl(&["blooop/devlaunch@main", "--", "echo", "hi"]);

    run.exited(1);
    let said = run.stderr_lines().join("\n");
    assert!(said.contains(MAIN), "the id is named: {said}");
    assert!(
        said.contains("blooop/devlaunch@main"),
        "the launched triple is named: {said}"
    );
    assert!(
        said.contains("blooop/devlaunch@other"),
        "the triple already holding it is named: {said}"
    );
    // Refused before devpod was asked anything, which is the point of where the
    // guard sits: the damage is done by the attach, so a check behind the status
    // call would fire after the wrong container had already been chosen.
    assert_eq!(world.calls().exact(&world.root), Vec::<String>::new());
}

// ===========================================================================
// the opt-in dotfiles refresh
// ===========================================================================

#[test]
fn the_dotfiles_opt_in_refreshes_in_front_of_an_interactive_shell() {
    // devlaunch#183: off unless switched on, because the fix costs a ~1.73s round
    // trip in front of every shell. In front of the session and not behind it,
    // because the shell being handed over is the whole point — dotfiles that landed
    // after it started are dotfiles it has already finished sourcing.
    let world = World::with(&["--warm"]);
    let run = world.dl_with(&[MAIN], &[("DEVLAUNCH_DOTFILES_ON_ATTACH", "1")]);
    run.exited(0);
    assert_eq!(
        world.calls().summarised(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            "devpod context options --output json".to_owned(),
            // Bounded, and spent *inside* the container: `timeout` puts the managed
            // command in its own process group, so the git or pixi process actually
            // waiting dies with the shell that started it rather than holding the
            // session open.
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'timeout 60 bas…"),
            format!("devpod ssh {MAIN}"),
        ]
    );
}

#[test]
fn a_one_shot_command_is_not_worth_a_dotfiles_refresh() {
    // The same reasoning the hostname round-trip was skipped for: `dl <ws> -- cmd`
    // renders no prompt and sources no interactive shell, so a refresh in front of it
    // buys it nothing and costs it a round trip. That path is the shape wayfinder
    // hands dl for every agent launch.
    let world = World::with(&["--warm"]);
    let run = world.dl_with(
        &[MAIN, "--", "echo", "hi"],
        &[("DEVLAUNCH_DOTFILES_ON_ATTACH", "1")],
    );
    run.exited(0);
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'echo hi'"),
        ]
    );
}

#[test]
fn a_switch_set_to_a_denial_is_still_off() {
    // `_FALSEY`: a variable exported with no value, or set to `0`/`false`/`no`, means
    // no. Anything else a user went out of their way to set means what they set it
    // for.
    for denial in ["", "0", "false", "NO"] {
        let world = World::with(&["--warm"]);
        let run = world.dl_with(&[MAIN], &[("DEVLAUNCH_DOTFILES_ON_ATTACH", denial)]);
        run.exited(0);
        assert_eq!(
            world.calls().exact(&world.root),
            [
                format!("devpod status {MAIN} --output json"),
                format!("devpod ssh {MAIN}"),
            ],
            "DEVLAUNCH_DOTFILES_ON_ATTACH={denial:?} refreshed anyway"
        );
    }
}

// ===========================================================================
// the cold path
// ===========================================================================

/// The three flags that put a container on the host's shared pixi package cache,
/// which every `devpod up` dl makes carries and which end every one of these argvs.
///
/// The third is not a duplicate of the second: devpod gives the dotfiles install
/// script an environment of its own, so a variable set only for the workspace never
/// reaches the `pixi global sync` that is the whole consumer of this cache.
const PIXI: &str = "--mount type=bind,source={ROOT}/cache/devlaunch/pixi,target=/var/tmp/\
                    devlaunch-pixi --workspace-env PIXI_CACHE_DIR=/var/tmp/devlaunch-pixi \
                    --dotfiles-script-env PIXI_CACHE_DIR=/var/tmp/devlaunch-pixi";

/// The fallback image every create hands devpod when `config.toml` sets none
/// (devlaunch#706): the image a repository with no devcontainer config opens on.
const FALLBACK: &str = "--fallback-image ghcr.io/blooop/python_template/devcontainer:latest";

/// The one `devpod up` line out of a call log, byte for byte.
///
/// Byte-exact where the sequences around it are summarised, because this argv *is*
/// the contract: a flag dropped or reordered here is a container built differently.
fn up_argv(world: &World) -> String {
    let calls = world.calls().exact(&world.root);
    let up = calls
        .iter()
        .find(|call| call.starts_with("devpod up "))
        .unwrap_or_else(|| panic!("no `devpod up` in {calls:?}"));
    up.clone()
}

/// The `--fallback-image` a create hands devpod, if any.
fn fallback_image_of(world: &World) -> Option<String> {
    let up = up_argv(world);
    let mut words = up.split(' ');
    words.find(|word| *word == "--fallback-image")?;
    words.next().map(str::to_owned)
}

#[test]
fn a_create_hands_devpod_the_shared_image_for_a_repo_with_no_devcontainer() {
    // devlaunch#706. With nothing configured, a repo with no devcontainer config
    // opens on the owner's shared image rather than devpod's own `base:ubuntu`.
    let world = World::with(&[]);

    world.dl(&["blooop/devlaunch@cold"]).exited(0);

    assert_eq!(
        fallback_image_of(&world).as_deref(),
        Some("ghcr.io/blooop/python_template/devcontainer:latest")
    );
}

#[test]
fn a_create_hands_devpod_the_configured_fallback_image() {
    // `[worktree] fallback_image` in config.toml was parsed and read by nothing.
    let world = World::with(&[]);
    let config = world.path("config/devlaunch/config.toml");
    std::fs::create_dir_all(config.parent().expect("a parent")).expect("the config dir");
    std::fs::write(&config, "[worktree]\nfallback_image = \"ubuntu:22.04\"\n").expect("the config");

    world.dl(&["blooop/devlaunch@cold"]).exited(0);

    assert_eq!(fallback_image_of(&world).as_deref(), Some("ubuntu:22.04"));
}

#[test]
fn a_cold_triple_prepares_a_clone_creates_the_workspace_and_attaches() {
    let world = World::with(&[]);
    let run = world.dl(&["blooop/devlaunch@cold"]);
    run.exited(0);
    // devpod's own line, on **stderr**: the `up` is watched rather than inherited
    // and its log is progress, not this run's payload. stdout belongs to whatever
    // command the caller asked for, and a launch that was handed none writes
    // nothing there at all.
    assert_eq!(run.out, "");
    assert!(
        run.err.contains(&format!("Workspace {COLD} is ready")),
        "devpod's line reaches the user, on stderr: {}",
        run.err
    );
    // The host's own work first, said as it happens: the one targeted fetch, what the
    // branch step found, and the clone about to be cut. Then what the `up` asked
    // devpod for, and then the setup stages, which report nothing because the fake
    // devpod's `ssh` runs no remote command — the same answer a real container with
    // no `readlink` gives, named rather than passed over.
    //
    // Two stages and not three: this launch set no `DEVLAUNCH_ZELLIJ`, so it never
    // asked for zellij and pays nothing for it (#391). `dl <spec> --` with the
    // variable set is the case that carries the third, below.
    assert_eq!(
        run.stderr_lines(),
        [
            "Fetching cold for blooop/devlaunch",
            "Branch cold already exists locally and remotely",
            &format!(
                "Creating workspace clone at {{ROOT}}/cache/devlaunch/repos/blooop/devlaunch/{COLD}"
            ),
            "dotfiles: none set in devpod context options, so this up asked for none. 'devpod \
             context set-options -o DOTFILES_URL=<repo>' is the only place dl reads it from.",
            // `env_clear()` above is a host with no agent, and the up says so.
            "ssh-agent: none on this host (SSH_AUTH_SOCK is unset), so this workspace has no \
             SSH key to push with. GitHub still works over HTTPS with the forwarded gh token. \
             Start an agent and export SSH_AUTH_SOCK to change that.",
            // devpod's own, in the order it said it: the `up`'s log joins dl's
            // notices on one stream rather than splitting across two.
            &format!("Workspace {COLD} is ready"),
            &format!("{COLD}: the hostname setup stage did not report; it may not have run."),
            &format!("{COLD}: the session-name setup stage did not report; it may not have run."),
            &format!("{COLD}: the title setup stage did not report; it may not have run."),
            &format!("{COLD}: the onboarding setup stage did not report; it may not have run."),
            &format!("{COLD}: the trust setup stage did not report; it may not have run."),
            &format!("SSH command: devpod ssh {COLD}"),
        ]
    );
    assert_eq!(
        world.calls().summarised(&world.root),
        [
            // The derived id first: cold is what devpod *denying* it means.
            format!("devpod status {COLD} --output json"),
            "devpod context options --output json".to_owned(),
            // The provider guard, which every `up` asks ahead of itself.
            "devpod provider list --output json".to_owned(),
            "devpod up {ROOT}/cache/devlaunch/r… --id devlaunch-cold-8iyb --fallback-image ghcr.io/blooop/python_te… --ide none \
             --init-env DEVLAUNCH_WORKSPACE_ID=d… --mount type=bind,source={ROOT}/… \
             --workspace-env PIXI_CACHE_DIR=/var/tmp/… --dotfiles-script-env \
             PIXI_CACHE_DIR=/var/tmp/…"
                .to_owned(),
            // Then the three trips the tools cost: the setup pass, the network
            // install a container with nothing gets, and the session.
            format!("devpod ssh {COLD} --command bash -lc 'if sudo hostna…"),
            format!("devpod ssh {COLD} --command bash -lc 'set -u…"),
            format!("devpod ssh {COLD}"),
        ]
    );
    // The clone as the source, the derived id as `--id` (a create), `--ide none` so
    // devpod opens no editor over dl's own shell, and the stamp a project's
    // host-side `initializeCommand` reads to tell branch workspaces apart.
    assert_eq!(
        up_argv(&world),
        format!(
            "devpod up {{ROOT}}/cache/devlaunch/repos/blooop/devlaunch/{COLD} --id {COLD} \
             {FALLBACK} --ide none --init-env DEVLAUNCH_WORKSPACE_ID={COLD} {PIXI}"
        )
    );
    // The clone and the record the preparation made are the cold path's own trace.
    assert!(
        world
            .path(&format!("cache/devlaunch/repos/blooop/devlaunch/{COLD}"))
            .is_dir(),
        "the workspace clone was not created"
    );
}

/// Every docker call the launch made, each with the number of devpod calls
/// logged before it.
fn docker_calls(world: &World) -> Vec<(usize, String)> {
    std::fs::read_to_string(world.path("docker-log"))
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let (before, argv) = line.split_once(' ').expect("a count and an argv");
            (before.parse().expect("a count"), argv.to_owned())
        })
        .collect()
}

/// A cold launch of a workspace devpod holds no record of, over containers an
/// older one left under the same id: they go before the `devpod up`, which
/// would otherwise trip over their fixed names, and the launch says so.
#[test]
fn a_cold_launch_removes_the_leftovers_of_a_forgotten_workspace_before_the_up() {
    let world = World::with(&[]);
    let root = world.root.display().to_string();
    let clone = format!("{root}/cache/devlaunch/repos/blooop/devlaunch/{COLD}");
    let agent = format!(
        "{root}/devpod/agent/contexts/default/workspaces/{COLD}/.docker-compose/\
         docker-compose.devcontainer.containerFeatures-0.yml"
    );
    std::fs::write(
        world.path("docker-ps"),
        format!(
            "aaa\tdev_old\t{clone}/.devcontainer\t{clone}/.devcontainer/a.yml,{agent}\n\
             ccc\tsomeone_else\t/srv/other\t/srv/other/compose.yml\n"
        ),
    )
    .expect("a docker listing");

    let run = world.dl(&["blooop/devlaunch@cold"]);

    run.exited(0);
    let calls = docker_calls(&world);
    let removal = calls
        .iter()
        .find(|(_, argv)| argv.starts_with("rm "))
        .unwrap_or_else(|| panic!("no removal in {calls:?}"));
    assert_eq!(removal.1, "rm --force aaa");
    let up = world
        .raw_calls()
        .iter()
        .position(|argv| argv.first().is_some_and(|word| word == "up"))
        .expect("a devpod up");
    assert!(removal.0 <= up, "the removal ran after the up: {calls:?}");
    assert!(
        run.err
            .contains(&format!("Removed containers {COLD} left behind: dev_old\n")),
        "{}",
        run.err
    );
}

/// A workspace devpod holds a record of is devpod's to manage: the launch asks
/// docker nothing, so an ordinary `up` costs no docker call at all.
#[test]
fn a_launch_of_a_workspace_devpod_holds_asks_docker_nothing() {
    let world = World::with(&[]);
    let record = world.path(&format!(
        "devpod/contexts/default/workspaces/{COLD}/workspace.json"
    ));
    std::fs::create_dir_all(record.parent().expect("a record directory")).expect("a record dir");
    std::fs::write(&record, "{}").expect("devpod's record");

    world.dl(&["blooop/devlaunch@cold"]).exited(0);

    assert_eq!(docker_calls(&world), []);
}

#[test]
fn a_bare_owner_repo_names_the_default_branch_before_it_derives_an_id() {
    // No `@branch`, so the default branch has to be named first — from the record
    // here, which is what keeps this offline — and the id derived from it is the one
    // devpod is asked about.
    let world = World::with(&["--no-workspaces"]);
    let run = world.dl(&["blooop/devlaunch"]);
    run.exited(0);
    assert!(
        world
            .calls()
            .summarised(&world.root)
            .starts_with(&[format!("devpod status {MAIN} --output json")]),
        "expected the derived id to be asked about first: {:?}",
        world.calls().summarised(&world.root)
    );
}

#[test]
fn a_path_spec_is_named_lexically_symlinks_and_all() {
    // **Divergence row 20.** `foreign/link` points at `foreign/real`; Python's
    // `Path.resolve()` followed the link and named the workspace `real`, and this
    // names it `link`. Every other byte of the two runs is the same, which is what
    // the row promises: identical for every real path without symlinked components,
    // and the name a user typed is the name they get.
    let world = World::with(&["--symlinked-path"]);
    let run = world.dl(&["{ROOT}/foreign/link"]);
    run.exited(0);
    assert_eq!(run.out, "");
    assert!(
        run.err.contains("Workspace link is ready"),
        "devpod's line reaches the user, on stderr: {}",
        run.err
    );
    // Nothing is asked of devpod before the `up`: everything creatable goes through
    // `up`, which is idempotent for a workspace devpod already has.
    assert_eq!(
        world.calls().summarised(&world.root)[0],
        "devpod context options --output json"
    );
    // Python's line for the same run names `real` in all three places this names
    // `link`, and is otherwise identical.
    assert_eq!(
        up_argv(&world),
        format!(
            "devpod up {{ROOT}}/foreign/link --id link {FALLBACK} --ide none --init-env \
             DEVLAUNCH_WORKSPACE_ID=link {PIXI}"
        )
    );
}

#[test]
fn a_path_spec_whose_directory_devpod_cannot_take_as_an_id_is_sent_the_id_devpod_derives() {
    // `dl ./FIC_Interface` used to send `--id FIC_Interface`, and devpod refuses an
    // explicit id outside `[a-z0-9-]` before it does anything else. The id here is
    // the one devpod's own `ToID` gives the same directory when no `--id` is
    // passed: lowercased, `.` turned into a dash, `_` dropped.
    let world = World::with(&[]);
    let run = world.dl(&["{ROOT}/foreign/My_Proj.v2"]);
    run.exited(0);
    assert_eq!(
        up_argv(&world),
        format!(
            "devpod up {{ROOT}}/foreign/My_Proj.v2 --id myproj-v2 {FALLBACK} --ide none \
             --init-env DEVLAUNCH_WORKSPACE_ID=myproj-v2 {PIXI}"
        )
    );
}

// ===========================================================================
// dl <ws> up, code
// ===========================================================================

#[test]
fn up_on_a_running_workspace_says_so_and_still_provisions_the_tools() {
    // dl.py:4770. `up` is one of the two verbs named as how a workspace that missed
    // provisioning gets it, so returning here without the tools would make the
    // documented recovery the one path that cannot recover. One setup-pass round
    // trip against a workspace that is already up, and no `devpod up` at all.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "up"]);
    run.exited(0);
    assert_eq!(
        run.stderr_lines(),
        [
            // In Python's order: the workspace is reported already up *before* the
            // pass that tops its tools up runs, because that is when it was found.
            &format!("Workspace {MAIN} is already running.") as &str,
            &format!("{MAIN}: the hostname setup stage did not report; it may not have run."),
            &format!("{MAIN}: the session-name setup stage did not report; it may not have run."),
            // The title stage runs for every arm now, where it used to run only for
            // a launch that resolved a triple: the name it installs is the workspace
            // id, which every arm has. See `Placement::title`.
            &format!("{MAIN}: the title setup stage did not report; it may not have run."),
            &format!("{MAIN}: the onboarding setup stage did not report; it may not have run."),
            &format!("{MAIN}: the trust setup stage did not report; it may not have run."),
        ]
    );
    assert_eq!(
        world.calls().summarised(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN} --command bash -lc 'if sudo hostna…"),
            format!("devpod ssh {MAIN} --command bash -lc 'set -u…"),
        ]
    );
}

#[test]
fn a_launch_that_asks_for_zellij_carries_the_stage_and_one_that_does_not_pays_nothing() {
    // The default change of #391, end to end and from the outside: the same verb on
    // the same workspace, told apart only by the variable. A launch that asked
    // reports a zellij stage; a launch that did not never mentions one, and the
    // ~2.2s of pixi bootstrap plus install behind that stage is the seconds the
    // default no longer spends.
    //
    // The stages report *nothing* here, because the fake devpod's `ssh` runs no
    // remote command; which stages the pass carried is exactly what those "did not
    // report" lines name, which is what makes them the assertion.
    let world = World::with(&["--warm"]);

    let asked = world.dl_with(&[MAIN, "up"], &[("DEVLAUNCH_ZELLIJ", "1")]);
    asked.exited(0);
    assert!(
        asked
            .stderr_lines()
            .iter()
            .any(|line| line.contains("the zellij setup stage")),
        "{:?}",
        asked.stderr_lines()
    );

    let unasked = world.dl(&[MAIN, "up"]);
    unasked.exited(0);
    assert!(
        !unasked
            .stderr_lines()
            .iter()
            .any(|line| line.contains("zellij")),
        "{:?}",
        unasked.stderr_lines()
    );
}

#[test]
fn up_on_a_stopped_workspace_brings_it_up_and_hands_over_no_session() {
    let world = World::with(&["--stopped"]);
    let run = world.dl(&[MAIN, "up"]);
    run.exited(0);
    // `up` hands over no session, so nothing at all is owed to stdout: devpod's
    // readiness line is progress and goes out with the rest of its log.
    assert_eq!(run.out, "");
    assert!(
        run.err.contains(&format!("Workspace {MAIN} is ready")),
        "devpod's line reaches the user, on stderr: {}",
        run.err
    );
    let calls = world.calls().summarised(&world.root);
    assert_eq!(
        calls[..2],
        [
            format!("devpod status {MAIN} --output json"),
            "devpod context options --output json".to_owned(),
        ]
    );
    // No `--id`: devpod already knows this workspace, so `up` addresses it by the id
    // it answers to and passes no create-id at all.
    assert_eq!(
        up_argv(&world),
        format!("devpod up {MAIN} --ide none --init-env DEVLAUNCH_WORKSPACE_ID={MAIN} {PIXI}")
    );
    // The session is the one call that is *not* here: `up` is the warm half of a
    // launch, for a caller that wants the container ready before a user arrives.
    assert!(
        !calls
            .iter()
            .any(|call| call == &format!("devpod ssh {MAIN}")),
        "up attached: {calls:?}"
    );
}

#[test]
fn code_asks_devpod_for_the_ide_and_hands_over_no_session() {
    // An IDE to open is a request a running workspace is not the answer to, so
    // `code` runs `devpod up` even on the workspace the fast attach would have
    // taken — and then leaves, because the editor is the session.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "code"]);
    run.exited(0);
    assert_eq!(
        up_argv(&world),
        format!("devpod up {MAIN} --ide vscode --init-env DEVLAUNCH_WORKSPACE_ID={MAIN} {PIXI}")
    );
    let calls = world.calls().summarised(&world.root);
    assert!(
        !calls
            .iter()
            .any(|call| call == &format!("devpod ssh {MAIN}")),
        "code attached: {calls:?}"
    );
}

// ===========================================================================
// restart, recreate, reset
// ===========================================================================

#[test]
fn restart_stops_and_starts_without_rebuilding_then_attaches() {
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "restart"]);
    run.exited(0);
    let calls = world.calls().summarised(&world.root);
    assert_eq!(
        calls[..3],
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod stop {MAIN}"),
            "devpod context options --output json".to_owned(),
        ]
    );
    assert!(
        calls
            .iter()
            .any(|call| call.starts_with(&format!("devpod up {MAIN} --ide none"))),
        "expected a plain up: {calls:?}"
    );
    assert_eq!(
        calls.last(),
        Some(&format!("devpod ssh {MAIN}")),
        "restart did not attach: {calls:?}"
    );
}

#[test]
fn a_stop_that_refuses_takes_the_restart_with_it_and_says_nothing() {
    // devpod's own diagnostics are already on this process's stderr, so dl has
    // nothing to add but the status — and nothing was started.
    let world = World::with(&["--warm", "--fail-stop"]);
    let run = world.dl(&[MAIN, "restart"]);
    run.exited(9);
    assert_eq!(run.err, "devpod: provider is gone\n");
    assert_eq!(
        world.calls().summarised(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod stop {MAIN}"),
        ]
    );
}

#[test]
fn recreate_and_reset_each_pass_their_own_flag_and_then_attach() {
    for (verb, flag) in [("recreate", "--recreate"), ("reset", "--reset")] {
        let world = World::with(&["--stopped"]);
        let run = world.dl(&[MAIN, verb]);
        run.exited(0);
        // The rebuild flag goes after the stamp and before the pixi mount, which is
        // Python's order.
        assert_eq!(
            up_argv(&world),
            format!(
                "devpod up {MAIN} --ide none --init-env DEVLAUNCH_WORKSPACE_ID={MAIN} {flag} \
                 {PIXI}"
            )
        );
        let calls = world.calls().summarised(&world.root);
        assert_eq!(
            calls.last(),
            Some(&format!("devpod ssh {MAIN}")),
            "{verb} did not attach: {calls:?}"
        );
    }
}

// ===========================================================================
// dotfiles
// ===========================================================================

#[test]
fn an_up_says_which_dotfiles_it_asked_devpod_for_and_the_argv_agrees() {
    // blooop/devlaunch#560's second section. dl forwards `--dotfiles` from `devpod
    // context options` and from nowhere else — not the process environment, and not
    // `~/.devpod/config.yaml`, which dl only ever stats — and it used to do that
    // silently either way. Three plausible causes and no observation to cut between
    // them is what made "the dotfiles never landed" a fortnight rather than an
    // afternoon.
    //
    // The line and the flag are asserted in one test on purpose: what a reader
    // needs is not a sentence but a *checkable* one, and the two can only be
    // trusted to agree if a single test fails when they stop agreeing.
    const URL: &str = "https://github.com/blooop/dotfiles";
    let world = World::with(&["--dotfiles"]);
    let run = world.dl(&["blooop/devlaunch@cold"]);
    run.exited(0);

    assert!(
        run.stderr_lines().contains(
            &format!(
                "dotfiles: {URL} (devpod context options), passed to devpod up; devpod installs \
                 them when it creates the container."
            )
            .as_str()
        ),
        "{:?}",
        run.stderr_lines()
    );
    assert!(
        up_argv(&world).contains(&format!("--dotfiles {URL}")),
        "the line said it was passed: {}",
        up_argv(&world)
    );
}

#[test]
fn dotfiles_refreshes_a_running_workspace_without_bringing_anything_up() {
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "dotfiles"]);
    run.exited(0);
    let calls = world.calls().summarised(&world.root);
    assert_eq!(
        calls,
        [
            // Two state probes and not one, which is Python's shape: the spec
            // resolution asks whether devpod knows this workspace, and the verb asks
            // again whether it is *running*. The second is the one that decides
            // whether anything is brought up.
            format!("devpod status {MAIN} --output json"),
            format!("devpod status {MAIN} --output json"),
            // Then the context options the refresh's fallback clone URL comes from,
            // and one session carrying the refresh.
            "devpod context options --output json".to_owned(),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'if command -v …"),
        ]
    );
    // Unbounded, unlike the refresh nobody asked for: this one is typed, in the
    // foreground and interruptible, and a deadline on it is a way to lose work.
    assert!(
        !run.err.contains("timeout "),
        "the foreground refresh was bounded: {}",
        run.err
    );
}

#[test]
fn dotfiles_starts_a_stopped_workspace_first_and_says_so() {
    let world = World::with(&["--stopped"]);
    let run = world.dl(&[MAIN, "dotfiles"]);
    run.exited(0);
    assert_eq!(
        run.stderr_lines()[0],
        format!("Starting workspace {MAIN}...")
    );
    let calls = world.calls().summarised(&world.root);
    // The `up` this verb makes passes **no** `--init-env` stamp, because Python's
    // call passes only `workspace_id=custom_id`: for a workspace devpod already
    // knows there is no identity, and so no launch lock and no tools either.
    assert_eq!(
        up_argv(&world),
        format!("devpod up {MAIN} --ide none {PIXI}"),
        "the dotfiles up must pass no workspace identity"
    );
    assert!(
        calls.iter().any(|call| {
            call.starts_with(&format!(
                "devpod ssh {MAIN} --log-output json --command bash -lc 'if command -v "
            ))
        }),
        "the dotfiles refresh did not run: {calls:?}"
    );
}

// ===========================================================================
// the liveness pins
// ===========================================================================
//
// How many times one launch asks devpod whether a container is running, per
// launch shape. devlaunch#393 tabulated that — the table is in the issue, not in
// this file — and stated its rule as *0 status calls is a failure for every warm
// shape*; devlaunch#408 falsified it by measuring a warm shape whose 0 is
// correct. The rule that is true of the code as it stands, over every arm of
// `Placement`:
//
// > A launch that attaches without an `up` has made at least one liveness
// > observation. A launch that has made none must `up`.
//
// So 0 is a failure for a shape that skips the `up`, and correct for a shape
// that does not — and the two halves of `a_path_spec_attach_asks_nothing_and_ups`
// can only move together. That is what a future cache, or a future substitution
// of `Placement::is_running()` for a live ask, has to trip over.
//
// **"At least one", not "exactly one", and the difference is not slack.** One
// shape asks twice today —
// `dotfiles_refreshes_a_running_workspace_without_bringing_anything_up`, some 60
// lines up — which attaches with no `up` after two observations (the spec
// resolution's and `run_dotfiles`'s own) and says so in its own comment.
// Exactly-one is the state devlaunch#419 leaves behind when it drops that second
// ask, not the state here now, and the cold row below
// (`a_cold_triple_dotfiles_denies_the_same_id_twice`) pre-announces where its own
// 2 becomes 1. Until then the named-spec dotfiles shape is the one exception, and
// naming it is the point rather than an aside: devlaunch#418's type split is
// going to be argued from this paragraph, and #408 is what a decision written on
// half of a doc comment's meaning costs.
//
// These four rows are the ones whose absence hid #408's defect. Every pin earlier
// in this file that *counts* status calls addresses the workspace by **name**;
// three of the four below address it by **path**, where nothing has asked devpod
// anything (`Plan::Creatable`), and the fourth is the cold named shape that asks
// twice and is refused twice. The named-spec dotfiles pins pass on the broken
// code, which is why the defect was invisible.

/// The clone that `--warm` and `--stopped` both lay down, as a path.
///
/// Spelled with `MAIN` where `launch_scenario.py` calls this leaf `MAIN_LEAF`, and
/// the two are one string only because `launch_scenario.py:66` says
/// `MAIN_LEAF = MAIN_WS` — the one line whose existence is permission for them to
/// differ. That coincidence is what these rows spend: the leaf is the id devpod
/// knows, so a path spec reaches devpod's own workspace with no new fixture, and
/// reaches it through the arm that asked devpod nothing on the way.
fn main_clone() -> String {
    format!("{{ROOT}}/cache/devlaunch/repos/blooop/devlaunch/{MAIN}")
}

#[test]
fn a_path_spec_dotfiles_asks_once_and_brings_nothing_up() {
    // One status call, and it is `run_dotfiles`'s own: a path spec is placed
    // without asking devpod anything, so this is the command's *only* liveness
    // observation rather than a second one. Substituting the placement for it
    // takes this row to 0 and buys a full `devpod up` against a container that is
    // already running — which is what #408 measured and this row now catches.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[&main_clone(), "dotfiles"]);
    run.exited(0);
    let calls = world.calls().summarised(&world.root);
    // Before the total comparison, not after it: the `assert_eq!` below subsumes
    // this, so behind it this line could never run and never did — under the
    // `Placement::is_running()` substitution it names, the equality panicked first.
    // In front, it fires on exactly the regression it is about, and says which.
    assert!(
        !calls.iter().any(|call| call.starts_with("devpod up ")),
        "a running workspace was brought up anyway: {calls:?}"
    );
    assert_eq!(
        calls,
        [
            format!("devpod status {MAIN} --output json"),
            "devpod context options --output json".to_owned(),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'if command -v …"),
        ]
    );
}

#[test]
fn a_path_spec_attach_asks_nothing_and_ups() {
    // The one warm shape in the table with 0 status calls, and it is correct
    // *because* of the `up` beneath it: nothing asked devpod about this id, so
    // nothing knows it is running, and the idempotent `up` is what settles it.
    // The `up` is fully identified, unlike the dotfiles verb's, and both setup
    // trips follow it because a start rebuilds the container's UTS namespace.
    //
    // This is the before-picture of the shape this map is named after: ~5.7s to
    // ~6.4s of avoidable work. Whoever removes it takes the 0 to 1 and the `up`
    // away in the same change — the rule above is what says those two moves are
    // one move.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[&main_clone(), "--", "true"]);
    run.exited(0);
    let calls = world.calls().summarised(&world.root);
    // First, for the reason given on the same assertion in the row above.
    assert!(
        !calls
            .iter()
            .any(|call| call.starts_with(&format!("devpod status {MAIN}"))),
        "this shape is supposed to ask nothing: {calls:?}"
    );
    assert_eq!(
        calls,
        [
            "devpod context options --output json".to_owned(),
            // The provider guard, which every `up` asks ahead of itself.
            "devpod provider list --output json".to_owned(),
            "devpod up {ROOT}/cache/devlaunch/r… --id devlaunch-main-3j1t --fallback-image ghcr.io/blooop/python_te… --ide none \
             --init-env DEVLAUNCH_WORKSPACE_ID=d… --mount type=bind,source={ROOT}/… \
             --workspace-env PIXI_CACHE_DIR=/var/tmp/… --dotfiles-script-env \
             PIXI_CACHE_DIR=/var/tmp/…"
                .to_owned(),
            format!("devpod ssh {MAIN} --command bash -lc 'if sudo hostna…"),
            format!("devpod ssh {MAIN} --command bash -lc 'set -u…"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc true"),
        ]
    );
    assert_eq!(
        up_argv(&world),
        format!(
            "devpod up {{ROOT}}/cache/devlaunch/repos/blooop/devlaunch/{MAIN} --id {MAIN} \
             {FALLBACK} --ide none --init-env DEVLAUNCH_WORKSPACE_ID={MAIN} {PIXI}"
        ),
        "the attach's up carries the launch's identity"
    );
}

#[test]
fn a_cold_triple_dotfiles_denies_the_same_id_twice() {
    // Two status calls, both denials of an id devpod does not have: the placement
    // asked and was refused, and `run_dotfiles` asks the same question again. The
    // second is bought and thrown away, so this row is the one that legitimately
    // goes to 1 — unlike the path-spec row above, whose 1 is load-bearing.
    let world = World::with(&[]);
    let run = world.dl(&["blooop/devlaunch@cold", "dotfiles"]);
    run.exited(0);
    let calls = world.calls().summarised(&world.root);
    assert_eq!(
        calls,
        [
            format!("devpod status {COLD} --output json"),
            format!("devpod status {COLD} --output json"),
            "devpod context options --output json".to_owned(),
            // The provider guard, which every `up` asks ahead of itself.
            "devpod provider list --output json".to_owned(),
            "devpod up {ROOT}/cache/devlaunch/r… --id devlaunch-cold-8iyb --fallback-image ghcr.io/blooop/python_te… --ide none \
             --init-env DEVLAUNCH_WORKSPACE_ID=d… --mount type=bind,source={ROOT}/… \
             --workspace-env PIXI_CACHE_DIR=/var/tmp/… --dotfiles-script-env \
             PIXI_CACHE_DIR=/var/tmp/…"
                .to_owned(),
            format!("devpod ssh {COLD} --command bash -lc 'if sudo hostna…"),
            format!("devpod ssh {COLD} --command bash -lc 'set -u…"),
            format!("devpod ssh {COLD} --log-output json --command bash -lc 'if command -v …"),
        ]
    );
}

#[test]
fn a_path_spec_dotfiles_on_a_stopped_workspace_ups_it_by_id() {
    // The dotfiles verb's *other* `up`, and the only shape that reaches it: one
    // liveness observation, `run_dotfiles`'s own, and it comes back not-running, so
    // the `up` beneath it is the one `run_dotfiles` builds from a `Creating`
    // placement. That `up` is fully identified — `--id`, the
    // `DEVLAUNCH_WORKSPACE_ID` stamp, and the two setup trips identity buys —
    // where `dotfiles_starts_a_stopped_workspace_first_and_says_so`, in the block
    // before this one, is the same verb against the same stopped workspace named by
    // *id* and gets `devpod up {MAIN} --ide none` with none of that. Two `up`
    // shapes behind one verb, and until this row only the anonymous one was pinned.
    //
    // Which is why this row is here rather than in the batch above: it is the arm
    // devlaunch#418/#419 split, and a split that groups the new `Plan::Creatable`
    // arm with `Known | Listed` in `run_dotfiles`'s own match — the natural
    // grouping, since those two already share that line — takes this `up` to
    // `Naming::Anonymous` and drops `--id`, the stamp and both setup trips. devpod
    // then derives its own id from the path leaf, and the launch lock and the tools
    // go with it. Nothing else in the suite notices.
    let world = World::with(&["--stopped"]);
    let run = world.dl(&[&main_clone(), "dotfiles"]);
    run.exited(0);
    let calls = world.calls().summarised(&world.root);
    assert_eq!(
        calls,
        [
            format!("devpod status {MAIN} --output json"),
            "devpod context options --output json".to_owned(),
            // The provider guard, which every `up` asks ahead of itself.
            "devpod provider list --output json".to_owned(),
            "devpod up {ROOT}/cache/devlaunch/r… --id devlaunch-main-3j1t --fallback-image ghcr.io/blooop/python_te… --ide none \
             --init-env DEVLAUNCH_WORKSPACE_ID=d… --mount type=bind,source={ROOT}/… \
             --workspace-env PIXI_CACHE_DIR=/var/tmp/… --dotfiles-script-env \
             PIXI_CACHE_DIR=/var/tmp/…"
                .to_owned(),
            format!("devpod ssh {MAIN} --command bash -lc 'if sudo hostna…"),
            format!("devpod ssh {MAIN} --command bash -lc 'set -u…"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'if command -v …"),
        ]
    );
    // Byte-exact, because the summary above clips the two flags this row exists for.
    assert_eq!(
        up_argv(&world),
        format!(
            "devpod up {{ROOT}}/cache/devlaunch/repos/blooop/devlaunch/{MAIN} --id {MAIN} \
             {FALLBACK} --ide none --init-env DEVLAUNCH_WORKSPACE_ID={MAIN} {PIXI}"
        ),
        "the dotfiles up of a path-spec workspace carries the launch's identity"
    );
}

// ===========================================================================
// the refusals and the exit codes
// ===========================================================================

#[test]
fn an_unknown_workspace_is_refused_only_after_both_answers() {
    // `status` failing is not the same as the workspace not existing, and the
    // difference decides whether the user can clean it up — so the listing gets the
    // final word. It costs a round trip only on the failure path.
    let world = World::with(&["--warm"]);
    let run = world.dl(&["nope"]);
    run.exited(1);
    assert_eq!(
        run.err,
        "Unknown workspace 'nope'. Use 'dl --ls' to list workspaces, or specify owner/repo or \
         ./path\n"
    );
    assert_eq!(
        world.calls_including_list().exact(&world.root),
        [
            "devpod status nope --output json",
            "devpod list --output json",
        ]
    );
}

#[test]
fn a_target_no_spec_shape_matches_gets_the_unknown_workspace_refusal() {
    // `a b/repo@main` has a space in it, so nothing parses it as `owner/repo@ref`
    // and it can only be a bare name — which is the shape the refusal above
    // describes. Python answers identically, and for the same reason.
    let world = World::with(&["--warm"]);
    let run = world.dl(&["a b/repo@main"]);
    run.exited(1);
    assert_eq!(
        run.err,
        "Unknown workspace 'a b/repo@main'. Use 'dl --ls' to list workspaces, or specify \
         owner/repo or ./path\n"
    );
}

#[test]
fn a_repository_that_cannot_be_cloned_says_so_in_gits_own_words() {
    // The line a mistyped repository name ends at. `blooop/other` has no clone in the
    // cache and its remote is the derived GitHub URL, which `GIT_SSH_COMMAND=false`
    // makes unreachable — so this is the ordinary "that repo does not exist" failure,
    // offline. Python's two lines, and the second one carries git's own stderr rather
    // than a rendering of dl's error type.
    let world = World::with(&["--warm"]);
    let run = world.dl(&["blooop/other"]);
    run.exited(1);
    let said = run.stderr_lines();
    assert_eq!(
        said[0],
        "Cloning repository git@github.com:blooop/other.git to \
         {ROOT}/cache/devlaunch/repos/blooop/other/.bare"
    );
    // The rest of the line is git's, whose wording is git's version's; what is dl's
    // is the frame around it, and that is what is pinned.
    assert!(
        said[1].starts_with("Repository 'blooop/other': Failed to clone repository: "),
        "{:?}",
        said[1]
    );
    assert!(
        said.iter()
            .any(|line| line.contains("Could not read from remote repository")),
        "git's own reason did not reach the user: {said:?}"
    );
    // Nothing was asked of devpod: the host could not prepare a workspace to open.
    assert!(world.calls().exact(&world.root).is_empty());
}

#[test]
fn a_repository_not_found_under_one_owner_is_offered_the_owner_dl_knows() {
    // The wrong-owner case, which git cannot diagnose: `kinisi/kinisi_ros` is a
    // repository the host says it has not got, and `kinisi-robotics/kinisi_ros` is
    // in the same completion cache the shell offers. git's own words stay — they
    // are what a reader with no cache entry has — and the second line names the
    // spec to run instead.
    let world = World::with(&["--warm"]);
    let ssh = world.fake_ssh("ERROR: Repository not found.");
    world.write_completion_cache(&["blooop/devlaunch", "kinisi-robotics/kinisi_ros"]);

    let run = world.dl_with(
        &["kinisi/kinisi_ros"],
        &[("GIT_SSH_COMMAND", ssh.to_str().expect("a utf-8 path"))],
    );

    run.exited(1);
    let said = run.stderr_lines();
    assert!(
        said.iter()
            .any(|line| line.contains("Failed to clone repository: ")),
        "git's own refusal did not reach the user: {said:?}"
    );
    assert!(
        said.contains(
            &"Did you mean 'kinisi-robotics/kinisi_ros'? git could not find \
              'kinisi/kinisi_ros', and dl knows that repository name under another owner."
        ),
        "the wrong-owner hint is missing: {said:?}"
    );
}

#[test]
fn a_spec_with_a_branch_is_offered_the_same_branch_under_the_owner_dl_knows() {
    // A spec that names a branch fails one step further along — the preparation
    // rather than the default-branch lookup — and the suggestion has to be retypable
    // as it reads, so it carries the branch back.
    let world = World::with(&["--warm"]);
    let ssh = world.fake_ssh("ERROR: Repository not found.");
    world.write_completion_cache(&["kinisi-robotics/kinisi_ros"]);

    let run = world.dl_with(
        &["kinisi/kinisi_ros@fix/support-polygon"],
        &[("GIT_SSH_COMMAND", ssh.to_str().expect("a utf-8 path"))],
    );

    run.exited(1);
    let said = run.stderr_lines();
    assert!(
        said.iter().any(|line| line
            .starts_with("Did you mean 'kinisi-robotics/kinisi_ros@fix/support-polygon'?")),
        "the branch did not travel with the suggestion: {said:?}"
    );
}

#[test]
fn a_repository_the_cache_holds_under_the_owner_given_is_not_second_guessed() {
    // The cache holding the spec that was typed is the strongest evidence available
    // that the owner is right: this machine has launched it. A host refusing it
    // today — access revoked, made private, a clone pruned from under its record —
    // is not a reader who misremembered the owner, so pointing at a different one
    // would be actively misleading.
    let world = World::with(&["--warm"]);
    let ssh = world.fake_ssh("ERROR: Repository not found.");
    world.write_completion_cache(&["kinisi/kinisi_ros", "kinisi-robotics/kinisi_ros"]);

    let run = world.dl_with(
        &["kinisi/kinisi_ros"],
        &[("GIT_SSH_COMMAND", ssh.to_str().expect("a utf-8 path"))],
    );

    run.exited(1);
    let said = run.stderr_lines();
    assert!(
        !said.iter().any(|line| line.starts_with("Did you mean")),
        "a repository the cache knows under the owner given was second-guessed: {said:?}"
    );
}

#[test]
fn more_candidates_than_the_line_can_carry_are_counted_not_listed() {
    // A repository name common across many cached owners would otherwise make one
    // unreadable line out of the one line whose whole job is to be read. Three are
    // named and the rest are counted — the count is what keeps the cap honest.
    let world = World::with(&["--warm"]);
    let ssh = world.fake_ssh("ERROR: Repository not found.");
    world.write_completion_cache(&[
        "a/dotfiles",
        "b/dotfiles",
        "c/dotfiles",
        "d/dotfiles",
        "e/dotfiles",
    ]);

    let run = world.dl_with(
        &["mine/dotfiles"],
        &[("GIT_SSH_COMMAND", ssh.to_str().expect("a utf-8 path"))],
    );

    run.exited(1);
    let said = run.stderr_lines();
    assert!(
        said.contains(
            &"Did you mean 'a/dotfiles', 'b/dotfiles' or 'c/dotfiles'? git could not find \
              'mine/dotfiles', and dl knows that repository name under 5 other owners — \
              'dl --repos' lists them all."
        ),
        "the capped list did not account for what it left out: {said:?}"
    );
}

#[test]
fn a_repository_no_owner_in_the_cache_has_is_left_with_gits_words() {
    // The other half: a name the cache cannot second-guess gets no "did you mean",
    // because there is nothing to mean. A guess here would be noise on every
    // first-ever clone of a repository.
    let world = World::with(&["--warm"]);
    let ssh = world.fake_ssh("ERROR: Repository not found.");
    world.write_completion_cache(&["blooop/devlaunch"]);

    let run = world.dl_with(
        &["blooop/never-heard-of-it"],
        &[("GIT_SSH_COMMAND", ssh.to_str().expect("a utf-8 path"))],
    );

    run.exited(1);
    let said = run.stderr_lines();
    assert!(
        !said.iter().any(|line| line.starts_with("Did you mean")),
        "a repository with no candidate was guessed at anyway: {said:?}"
    );
}

#[test]
fn a_clone_that_failed_on_something_other_than_a_missing_repository_is_not_second_guessed() {
    // A refused key or a dead network names a repository that may well exist under
    // the owner given, and "did you mean" would send the reader after a problem
    // they have not got. Only the host's own not-found wording earns the line.
    //
    // GitHub's refused-key message in full, because its last line is the trap the
    // classification has to survive: git's stock ssh advice ends "and the
    // repository exists", one word away from the wording that *does* earn a hint.
    let world = World::with(&["--warm"]);
    let ssh = world.fake_ssh(
        "git@github.com: Permission denied (publickey).\n\
         fatal: Could not read from remote repository.\n\
         \n\
         Please make sure you have the correct access rights\n\
         and the repository exists.",
    );
    world.write_completion_cache(&["kinisi-robotics/kinisi_ros"]);

    let run = world.dl_with(
        &["kinisi/kinisi_ros"],
        &[("GIT_SSH_COMMAND", ssh.to_str().expect("a utf-8 path"))],
    );

    run.exited(1);
    let said = run.stderr_lines();
    assert!(
        !said.iter().any(|line| line.starts_with("Did you mean")),
        "a credential failure was read as a wrong owner: {said:?}"
    );
}

#[test]
fn a_devpod_up_that_refuses_hands_its_own_status_back_and_adds_nothing() {
    let world = World::with(&["--stopped", "--fail-up"]);
    let run = world.dl(&[MAIN]);
    run.exited(7);
    // devpod's own sentence, and nothing after it: what the refusal costs a reader
    // is devpod's line and the exit code, with no wrapper of dl's own. The line in
    // front of it is not about the refusal — it is what this `up` asked devpod for
    // before devpod refused (#560) — and it has to stay in front of the failure
    // rather than after it, because it describes a request and not a result.
    assert_eq!(
        run.stderr_lines(),
        [
            "dotfiles: none set in devpod context options, so this up asked for none. 'devpod \
             context set-options -o DOTFILES_URL=<repo>' is the only place dl reads it from.",
            // `env_clear()` above is a host with no agent, and the up says so.
            "ssh-agent: none on this host (SSH_AUTH_SOCK is unset), so this workspace has no \
             SSH key to push with. GitHub still works over HTTPS with the forwarded gh token. \
             Start an agent and export SSH_AUTH_SOCK to change that.",
            "devpod: image pull failed",
        ]
    );
    // No session: there is no container to attach to.
    assert!(
        !world
            .calls()
            .exact(&world.root)
            .iter()
            .any(|call| call.starts_with(&format!("devpod ssh {MAIN}"))),
        "a refused up still attached"
    );
}

#[test]
fn a_failed_up_of_an_arm_named_workspace_names_the_agent_binary_devpod_picked() {
    // blooop/devlaunch#560 §3, as far as dl can reach it. devpod globs `uname -a`
    // for `arm` to choose which agent binary to inject, `uname -a` prints the
    // nodename beside the machine, and dl's setup pass sets that nodename to the
    // workspace id — so `armature` is enough to get the arm64 agent on an x86
    // host, and the launch dies with `exit status 126`, which reads as "not
    // executable" and names neither the architecture nor the word that chose it.
    //
    // dl cannot confirm that is what happened: `devpod up` is a passthrough, so
    // what dl holds is a nonzero exit and a name. The line is therefore a
    // conditional pointing at devpod's own output above it, and it lands after
    // that output for exactly that reason.
    let world = World::with(&["--arm-branch", "--fail-up"]);
    let run = world.dl(&["blooop/devlaunch@armature"]);
    // devpod's status, unchanged: the hint is a line, not a different ending.
    run.exited(7);

    let lines = run.stderr_lines();
    let devpod = lines
        .iter()
        .position(|line| *line == "devpod: image pull failed")
        .unwrap_or_else(|| panic!("devpod said nothing: {lines:?}"));
    // On a host that is itself ARM devpod's guess is right and dl says nothing, so
    // the assertion follows the binary rather than assuming the runner.
    if devlaunch_core::clients::devpod::reads_as_arm(std::env::consts::ARCH) {
        assert_eq!(
            lines.len(),
            devpod + 1,
            "an ARM host was told its own architecture was a mistake: {lines:?}"
        );
        return;
    }
    assert_eq!(
        lines.get(devpod + 1).copied(),
        Some(
            format!(
                "If devpod said 'inject agent' and 'exit status 126' above, this is why: the \
                 workspace id {ARM} contains 'arm', devpod picks its agent binary by matching \
                 'uname -a' against '*arm*', and 'uname -a' includes the container's hostname — \
                 which dl sets to that id. So devpod fetched the arm64 agent for a container on \
                 a host reporting {}, and could not execute it. Rename the branch, or copy the \
                 right binary in with 'docker cp \"$(command -v devpod)\" \
                 <container>:/usr/local/bin/devpod' and reconnect; a recreate wipes that.",
                std::env::consts::ARCH
            )
            .as_str()
        ),
        "{lines:?}"
    );
}

#[test]
fn an_ordinary_workspace_whose_up_failed_gets_no_arm_explanation() {
    // The negative that keeps the line from being noise on every failed build.
    // `devlaunch-cold-8iyb` holds no `arm`, so the same failure says only what
    // devpod said.
    let world = World::with(&["--fail-up"]);
    let run = world.dl(&["blooop/devlaunch@cold"]);
    run.exited(7);
    assert!(
        !run.err.contains("inject agent"),
        "{}",
        run.stderr_lines().join("\n")
    );
}

#[test]
fn a_session_devpod_could_not_start_ends_with_devpods_own_status() {
    let world = World::with(&["--warm", "--fail-session"]);
    let run = world.dl(&[MAIN]);
    run.exited(3);
    // dl's two notices and then devpod's forwarded line, which is the order all
    // three happened in: both channels are live, so a session's own diagnostics land
    // after the lines that announced the session.
    assert_eq!(
        run.stderr_lines(),
        [
            "Workspace devlaunch-main-3j1t is already running, attaching...",
            "SSH command: devpod ssh devlaunch-main-3j1t",
            "devpod: connection refused",
        ]
    );
}

#[test]
fn a_remote_program_that_exited_130_ends_130_and_not_devpods_1() {
    // devpod reports 1 for every nonzero remote exit and buries the real status in
    // a `fatal` line, because its own error is wrapped three times before the type
    // assertion that would have found it. The status belongs to the remote program,
    // and the line it was buried in is held back rather than shown.
    let world = World::with(&["--warm", "--remote-exit"]);
    let run = world.dl(&[MAIN, "--", "false"]);
    run.exited(130);
    assert!(
        !run.err.contains("Process exited with status"),
        "devpod's own report of the status reached the user: {}",
        run.err
    );
    assert!(
        !run.err.contains("--debug flag"),
        "the hint that introduced the withheld fatal was released on its own: {}",
        run.err
    );
}

/// The one line a host with no devpod on it gets, whatever it asked for.
const MISSING_DEVPOD: &str = "devpod not found on PATH: dl cannot manage workspaces without it. Install devpod from \
     https://devpod.sh/docs/getting-started/install (pixi/conda installs of devlaunch include \
     it; pip installs do not).\n";

#[test]
fn a_missing_devpod_is_exit_127_and_the_line_that_names_both_installs() {
    let world = World::with(&["--warm", "--no-devpod"]);
    let run = world.dl(&[MAIN]);
    run.exited(127);
    assert_eq!(run.err, MISSING_DEVPOD);
}

#[test]
fn a_missing_devpod_stops_a_cold_launch_before_it_clones_anything() {
    // The fast-attach probe is the first thing a `owner/repo@branch` launch does,
    // and a devpod that is not installed is not an answer of "no such workspace":
    // Python's `get_workspace_state` raises `DevpodNotInstalled` out of
    // `resolve_known_workspace`, so the launch ends at the probe with nothing on
    // disk. Reading that failure as a denial instead sends the launch down the
    // cold path -- which fetches the branch and builds a workspace clone on a host
    // that cannot open it, prints three progress lines nobody can act on, and
    // leaves the clone and its record behind for the 127 to be discovered after.
    let world = World::with(&["--no-devpod"]);
    let run = world.dl(&["blooop/devlaunch@main"]);
    run.exited(127);
    assert_eq!(run.err, MISSING_DEVPOD);
    let clone = world
        .root
        .join("cache/devlaunch/repos/blooop/devlaunch")
        .join(MAIN);
    assert!(
        !clone.exists(),
        "a host with no devpod built the workspace clone at {}",
        clone.display()
    );
}

#[test]
fn a_missing_devpod_stops_a_default_branch_launch_before_it_clones_anything() {
    // The same, for the shape that has to name the default branch first: the bare
    // cache is read (offline, off the fixture's clone) and then the probe ends it.
    let world = World::with(&["--no-devpod"]);
    let run = world.dl(&["blooop/devlaunch"]);
    run.exited(127);
    assert_eq!(run.err, MISSING_DEVPOD);
}

// ===========================================================================
// the host's GitHub login
// ===========================================================================

#[test]
fn the_hosts_token_reaches_up_as_a_private_file_and_a_session_as_a_name() {
    // Only the *name* of the variable is ever in argv: the value travels in
    // devpod's environment for the session, and in a 0600 file for the `up`, so
    // `ps` never shows a credential to another user on the host.
    let world = World::with(&["--stopped", "--gh"]);
    let run = world.dl(&[MAIN, "up"]);
    run.exited(0);
    let calls = world.calls().exact(&world.root);
    let up = calls
        .iter()
        .find(|call| call.starts_with(&format!("devpod up {MAIN}")))
        .expect("an up");
    let (_, staged) = up
        .split_once("--workspace-env-file ")
        .expect("the token file flag, last in the argv as Python appends it");
    assert!(
        staged.starts_with("/tmp/devlaunch-gh-") && staged.ends_with(".env"),
        "expected a private token file, got {staged:?}"
    );
    assert!(
        !up.contains("gho_"),
        "the token itself reached argv: {up:?}"
    );
    // The file is removed when the launch that staged it ends.
    assert!(
        !Path::new(staged).exists(),
        "the staged token outlived the launch"
    );

    let warm = World::with(&["--warm", "--gh"]);
    let attach = warm.dl(&[MAIN]);
    attach.exited(0);
    assert_eq!(
        warm.calls().exact(&warm.root),
        [
            format!("devpod status {MAIN} --output json"),
            // Attaching skips `devpod up` and its workspace env entirely, so the
            // login has to be offered here too.
            format!("devpod ssh {MAIN} --send-env GH_TOKEN"),
        ]
    );
}

#[test]
fn a_host_with_no_gh_forwards_nothing_and_says_nothing_about_it() {
    // An absent `gh` is a choice, not a failure: no flags, and no warning either.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN]);
    run.exited(0);
    assert!(!run.err.contains("GitHub login"), "{}", run.err);
    assert_eq!(
        world.calls().exact(&world.root).last(),
        Some(&format!("devpod ssh {MAIN}"))
    );
}

// ===========================================================================
// the completion refresh every launch verb forces
// ===========================================================================

#[test]
fn a_launch_forces_the_completion_refresh_once_it_is_finished() {
    // dl.py 4803/4822/4837/4876/4900: the cache is wrong however recently it was
    // written, because the workspace list just changed. Observed by the file the
    // detached child writes, which is the only thing a child nobody waits on can be
    // observed by.
    let world = World::with(&["--stopped"]);
    world.dl(&[MAIN, "up"]).exited(0);
    assert!(
        world.appears("cache/devlaunch/completions.json"),
        "no refresh child wrote a cache"
    );
}

#[test]
fn a_refused_up_still_warms_the_cache_where_a_refused_attach_does_not() {
    // Python's order, which is the whole of this: for `up` and `code` it asks for
    // the refresh *before* it reads the return code (dl.py 4803/4822), so a `devpod
    // up` that failed still warms the cache; every other verb returns on the failure
    // first. Reproduced rather than tidied, because the observable difference is a
    // background child.
    let world = World::with(&["--stopped", "--fail-up"]);
    world.dl(&[MAIN, "up"]).exited(7);
    assert!(
        world.appears("cache/devlaunch/completions.json"),
        "a refused up asked for no refresh"
    );
}

#[test]
fn a_refused_launch_asks_for_no_refresh_because_nothing_changed() {
    // The unknown-workspace refusal never got as far as devpod acting, so there is
    // nothing for a cache to be stale about — and this is what lets the test above
    // assert an exact call log.
    let world = World::with(&["--warm"]);
    world.dl(&["nope"]).exited(1);
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        !world.path("cache/devlaunch/completions.json").exists(),
        "a refusal spawned a refresh"
    );
}

// ===========================================================================
// timing
// ===========================================================================

#[test]
fn the_prose_timing_summary_names_a_launchs_round_trips() {
    // The Python `test_timing`'s prose mode at the boundary. The labels are Python's
    // `" ".join(cmd[:2])` for every devpod call, and the vocabulary is read from
    // outside this repo (a trend job that decomposes a launch), so a name here is
    // renamed only deliberately.
    let world = World::with(&["--warm"]);
    let run = world.dl_with(&[MAIN], &[("DEVLAUNCH_TIMING", "1")]);
    run.exited(0);
    let timed: Vec<&str> = run
        .stderr_lines()
        .into_iter()
        .filter(|line| line.starts_with("dl-timing: "))
        .map(|line| {
            &line[.."dl-timing: ".len()
                + line["dl-timing: ".len()..]
                    .find(char::is_numeric)
                    .expect("a duration")]
        })
        .collect();
    assert_eq!(
        timed,
        [
            "dl-timing: devpod status ",
            "dl-timing: devpod ssh ",
            "dl-timing: total "
        ]
    );

    // And the cold half, where the stages a trend job decomposes actually have
    // something in them.
    let cold = World::with(&["--stopped"]);
    let up = cold.dl_with(&[MAIN, "up"], &[("DEVLAUNCH_TIMING", "1")]);
    up.exited(0);
    for label in [
        "devpod status ",
        "devpod context ",
        "devpod up ",
        "devpod ssh ",
    ] {
        assert!(
            up.err.contains(&format!("dl-timing: {label}")),
            "expected {label:?} in {}",
            up.err
        );
    }
}

// ===========================================================================
// --rm: the workspace, once the session it was opened for has ended
// ===========================================================================

#[test]
fn rm_on_exit_removes_the_workspace_once_the_session_has_ended() {
    // The whole flag as one observation: the fast attach happens exactly as it does
    // without the flag, and *then* the removal — resolved through the same
    // `devpod status` a `dl <ws> rm` resolves through, so the two cannot disagree
    // about which workspace they are addressing.
    let world = World::with(&["--warm"]);
    let clone = "cache/devlaunch/repos/blooop/devlaunch/devlaunch-main-3j1t";
    assert!(world.path(clone).exists(), "the fixture's clean clone");

    let run = world.dl(&[MAIN, "--rm"]);
    run.exited(0);
    // devpod's own line, inherited: the delete is a passthrough call.
    assert_eq!(run.out, format!("Successfully deleted workspace {MAIN}\n"));
    assert_eq!(
        run.stderr_lines(),
        [
            &format!("Workspace {MAIN} is already running, attaching...") as &str,
            &format!("SSH command: devpod ssh {MAIN}"),
            // Said before the removal, not after: what it names is the reason to
            // reach for Ctrl-C, and a notice that arrives once the container is
            // gone is a receipt rather than a warning.
            &format!("--rm: the session has ended, removing {MAIN}."),
            // The removal's own two lines, which the `rm` verb prints from the same
            // place: the first names the workspace devpod is about to be asked for
            // (here the same word, because the target *was* an id), and the last
            // closes the delete.
            &format!("Removing workspace {MAIN}..."),
            "Removed workspace clone: {ROOT}/cache/devlaunch/repos/blooop/devlaunch/\
             devlaunch-main-3j1t",
            &format!("Removed local clone for {MAIN}"),
            &format!("Removed workspace {MAIN}."),
        ]
    );
    assert!(!world.path(clone).exists(), "the clone was left behind");
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN}"),
            // The removal's own resolution. One round trip this path could have
            // saved by carrying the launch's answer forward, spent on there being
            // exactly one answer to "which workspace is this".
            format!("devpod status {MAIN} --output json"),
            format!("devpod delete {MAIN}"),
        ]
    );
}

#[test]
fn rm_on_exit_runs_the_command_first_and_removes_the_workspace_after_it() {
    // `dl <ws> --rm -- <cmd>` is the throwaway one-shot: the payload is the same
    // quoted `bash -lc` an ordinary `-- <cmd>` sends, and the removal follows it.
    let world = World::with(&["--warm"]);
    let run = world.dl(&[MAIN, "--rm", "--", "echo", "hi"]);
    run.exited(0);
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'echo hi'"),
            format!("devpod status {MAIN} --output json"),
            format!("devpod delete {MAIN}"),
        ]
    );
}

#[test]
fn rm_on_exit_stops_at_work_that_is_nowhere_else_and_leaves_the_workspace_standing() {
    // The guard is the whole safety story of the flag, and it is `rm`'s guard rather
    // than a second one: an uncommitted file in the clone refuses the removal, in
    // the same sentence `dl <ws> rm` refuses it with, and the workspace survives the
    // session it was opened for.
    let world = World::with(&["--warm"]);
    let clone = "cache/devlaunch/repos/blooop/devlaunch/devlaunch-main-3j1t";
    std::fs::write(world.path(clone).join("scratch.txt"), "unsaved\n")
        .expect("the clone is dirtied");

    let run = world.dl(&[MAIN, "--rm"]);
    // The session's ending, not the cleanup's: a script reading `$?` after this
    // wants the session's answer, and a removal that refused is not the session
    // failing.
    run.exited(0);
    assert_eq!(run.out, "");
    assert_eq!(
        run.stderr_lines().last().copied(),
        Some(
            &format!(
                "{MAIN} holds 1 uncommitted change(s) (scratch.txt). Push or commit it, or run: \
                 dl {MAIN} rm --force"
            )[..]
        )
    );
    assert!(world.path(clone).exists(), "the refusal deleted it anyway");
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN}"),
            format!("devpod status {MAIN} --output json"),
        ],
        "nothing was asked of devpod but which workspace the removal would address"
    );
}

#[test]
fn rm_on_exit_hands_back_the_sessions_own_status_and_still_removes() {
    // The two halves are independent: `--remote-exit` ends the session with the
    // remote program's 130, which is what the shell reads, and the removal that
    // follows changes it to nothing.
    let world = World::with(&["--warm", "--remote-exit"]);
    let run = world.dl(&[MAIN, "--rm"]);
    run.exited(130);
    assert!(
        world
            .calls()
            .exact(&world.root)
            .contains(&format!("devpod delete {MAIN}")),
        "a session that ended badly still ended, and the flag acts on the ending"
    );
}

#[test]
fn rm_on_exit_removes_nothing_when_no_session_was_ever_handed_over() {
    // A launch that refused before a session created nothing this line should now
    // delete, and answering one refusal with a second unrelated one is exactly what
    // keying the removal on `Ending::Session` avoids.
    let world = World::with(&["--warm"]);
    let run = world.dl(&["no-such-workspace", "--rm"]);
    run.exited(1);
    assert!(
        !world
            .calls_including_list()
            .exact(&world.root)
            .iter()
            .any(|call| call.contains("delete")),
        "a refused launch reached the removal"
    );
}

#[test]
fn a_cold_launch_with_rm_on_exit_removes_the_clone_it_just_created() {
    // The one ordering this flag could plausibly get wrong. A cold launch *writes*
    // `metadata.json` — the record naming the clone it cut — and the removal then
    // reads it to find that clone. Both go through the command's one `ColdPath`, so
    // the removal sees the record the launch just wrote; a second view opened before
    // the write would answer `NothingRecorded` and strand the clone on disk with no
    // workspace to reach it, which is the shape `dl --prune` exists to mop up.
    let world = World::with(&[]);
    let clone = format!("cache/devlaunch/repos/blooop/devlaunch/{COLD}");

    let run = world.dl(&["blooop/devlaunch@cold", "--rm"]);
    run.exited(0);
    assert!(
        run.err.contains(&format!("Removed local clone for {COLD}")),
        "the clone the launch created was not removed: {}",
        run.err
    );
    assert!(
        !world.path(&clone).exists(),
        "the clone outlived the workspace it belonged to"
    );
    assert!(
        !world
            .path("cache/devlaunch/metadata.json")
            .exists()
            .then(|| std::fs::read_to_string(world.path("cache/devlaunch/metadata.json")).unwrap())
            .is_some_and(|records| records.contains(COLD)),
        "the record outlived the workspace"
    );
    let calls = world.calls().exact(&world.root);
    assert_eq!(
        calls.last(),
        Some(&format!("devpod delete {COLD}")),
        "the removal is the last thing a throwaway launch does: {calls:?}"
    );
}

#[test]
fn rm_on_exit_removes_a_workspace_whose_session_devpod_never_ran() {
    // A deliberate choice, pinned rather than left to fall out of `Ending::Session`:
    // `devpod ssh` refusing is still a session that was handed over and came back,
    // and the removal happens. The alternative — keep the workspace when the
    // transport failed — leaks exactly the workspaces an unattended
    // `dl repo --rm -- <cmd>` was reached for to stop leaking, and the container
    // is reproducible from the spec where a leaked one has to be found by hand.
    let world = World::with(&["--warm", "--fail-session"]);
    let run = world.dl(&[MAIN, "--rm"]);
    // devpod's own status, unchanged by the removal that followed it.
    run.exited(3);
    assert!(
        world
            .calls()
            .exact(&world.root)
            .contains(&format!("devpod delete {MAIN}")),
        "a session devpod never ran still ended"
    );
}

#[test]
fn rm_on_exit_collects_a_workspace_whose_up_failed() {
    // The case keying the cleanup on the exit code got wrong, and the one that
    // matters most: a `devpod up` that dies leaves the container running, devpod's
    // record written and the clone cut — see `clients::devpod_home::create_record`, which exists
    // because of it. An unattended `dl owner/repo --rm -- <cmd>` against a broken
    // devcontainer would otherwise leak exactly the workspace the flag was reached
    // for, on every run, silently.
    let world = World::with(&["--stopped", "--fail-up"]);
    let clone = "cache/devlaunch/repos/blooop/devlaunch/devlaunch-main-3j1t";

    let run = world.dl(&[MAIN, "--rm"]);
    // devpod's own status, unchanged: the removal is not the `up` failing.
    run.exited(7);
    assert!(
        run.err.contains("--rm: the session has ended, removing"),
        "the removal never ran: {}",
        run.err
    );
    assert_eq!(
        world
            .calls()
            .exact(&world.root)
            .last()
            .cloned()
            .unwrap_or_default(),
        format!("devpod delete {MAIN}")
    );
    assert!(!world.path(clone).exists(), "the clone was left behind");
    // And no session was attempted, which is what makes this the failed-`up` path
    // rather than the ordinary one.
    assert!(
        !world
            .calls()
            .exact(&world.root)
            .iter()
            .any(|call| call.starts_with(&format!("devpod ssh {MAIN}"))),
        "a refused up still attached"
    );
}

#[test]
fn a_launch_that_created_nothing_is_not_followed_by_a_removal() {
    // The other side of the same line. `dl /` normalises to a path with no final
    // component, which is refused before devpod is asked for anything — so there is
    // nothing to remove, and a removal attempted anyway would report a second,
    // unrelated failure about a workspace that never existed.
    let world = World::with(&["--warm"]);
    let run = world.dl(&["/", "--rm"]);
    run.exited(1);
    assert!(
        !run.err.contains("--rm"),
        "a launch that created nothing announced a removal: {}",
        run.err
    );
    assert!(
        !world
            .calls_including_list()
            .exact(&world.root)
            .iter()
            .any(|call| call.contains("delete")),
        "a launch that created nothing reached the removal"
    );
}

#[test]
fn rm_on_exit_refreshes_the_completions_after_the_removal_and_not_only_before_it() {
    // The launch forces a refresh the moment the session returns, which spends this
    // command's one detached child — and that child is indexing a world with the
    // workspace still in it. Without re-arming the latch, the cache a user's next
    // keystroke reads goes on offering the workspace that was just deleted until the
    // TTL expires, which is the one name that should have stopped being offered.
    //
    // Two children is the observable: each one's first act is a `devpod list`, and
    // nothing else on this path lists at all.
    let world = World::with(&["--warm"]);
    world.dl(&[MAIN, "--rm"]).exited(0);

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut lists = 0;
    while Instant::now() < deadline {
        lists = world
            .calls_including_list()
            .exact(&world.root)
            .iter()
            .filter(|call| call.starts_with("devpod list"))
            .count();
        if lists >= 2 {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(
        lists >= 2,
        "only {lists} refresh child(ren) ran: the removal never rewrote the completions"
    );
}

#[test]
fn new_herdr_container_panes_use_the_workspace_profile_before_the_siblings_profile() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let world = World::with(&["--warm"]);
    let result = world.path(&format!(
        "devpod/contexts/default/workspaces/{MAIN}/workspace_result.json"
    ));
    fs::create_dir_all(result.parent().unwrap()).unwrap();
    fs::write(&result, "{}").unwrap();
    fs::write(result.with_file_name("workspace.json"), "{}").unwrap();
    let stamp = fs::metadata(&result)
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let memo = world.path(&format!("cache/devlaunch/tool-verdicts/{MAIN}.claude"));
    fs::create_dir_all(memo.parent().unwrap()).unwrap();
    fs::write(memo, serde_json::json!({"claude": "ours", "result_mtime": {"secs": stamp.as_secs(), "nanos": stamp.subsec_nanos()}}).to_string()).unwrap();
    let profile = world.path("home/.claude-profiles/work");
    fs::create_dir_all(&profile).unwrap();
    fs::write(
        profile.join(".credentials.json"),
        r#"{"claudeAiOauth":{"accessToken":"workspace-token"}}"#,
    )
    .unwrap();
    let herdr = world.path("bin/herdr");
    fs::write(&herdr, format!(r##"#!/bin/sh
case "$1 $2" in
'pane list') printf '%s\n' '{{"result":{{"panes":[{{"pane_id":"w1:p1","tab_id":"w1:t1","focused":true}}]}}}}' ;;
'pane process-info') printf '%s\n' '{{"result":{{"process_info":{{"foreground_processes":[{{"argv":["dl","--claude-profile","missing-sibling-profile","{MAIN}"]}},{{"argv":["devpod","ssh","{MAIN}"]}}]}}}}}}' ;;
*) printf '%s\n' '{{}}' ;;
esac
"##)).unwrap();
    fs::set_permissions(&herdr, fs::Permissions::from_mode(0o755)).unwrap();
    let devpod = world.path("bin/devpod");
    let old = fs::read_to_string(&devpod).unwrap();
    fs::write(&devpod, old.replacen("#!/bin/sh\n", "#!/bin/sh\nif [ \"$1\" = ssh ]; then printf '%s' \"${CLAUDE_CODE_OAUTH_TOKEN-unset}\" > \"$HOME/session-token\"; fi\n", 1)).unwrap();
    let context = [
        ("HERDR_ENV", "1"),
        ("HERDR_BIN_PATH", herdr.to_str().unwrap()),
        ("HERDR_WORKSPACE_ID", "w1"),
        ("HERDR_SOCKET_PATH", "/tmp/devlaunch-test-herdr.sock"),
        ("HERDR_TAB_ID", "w1:t1"),
        ("CLAUDE_CODE_OAUTH_TOKEN", "inherited-token"),
    ];
    world
        .dl_with(&["--herdr-env", "profile", "work"], &context)
        .exited(0);
    let run = world.dl_with(&["--herdr-shell"], &context);
    run.exited(0);
    assert!(
        run.err.contains("already running, attaching"),
        "{}",
        run.err
    );
    assert_eq!(
        fs::read_to_string(world.path("home/session-token")).unwrap(),
        "workspace-token"
    );
    assert!(
        world
            .calls()
            .exact(&world.root)
            .iter()
            .any(|call| call == &format!("devpod ssh {MAIN} --send-env CLAUDE_CODE_OAUTH_TOKEN"))
    );
}

// ===========================================================================
// the editor split beside an agent launch
// ===========================================================================
//
// `herdr_editor::start` runs on the launch path, in front of the agent, and the
// suite next door drives only the detached waiter it spawns. These three rows are
// the launch side: what a wedged manager costs, what the switch buys when it is
// on, and what it costs when it is not.

/// A fake `herdr` on the world's PATH, appending every call to `bin/herdr-calls`.
///
/// `@SEEN@` and `@GATE@` in `body` are marker paths in the world, so a script can
/// answer the second question differently from the first and can say when the
/// waiter has finished.
fn fake_herdr(world: &World, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt as _;

    let path = world.path("bin/herdr");
    let script = format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> @CALLS@\n{body}")
        .replace(
            "@CALLS@",
            &world.path("bin/herdr-calls").display().to_string(),
        )
        .replace(
            "@SEEN@",
            &world.path("bin/herdr-seen").display().to_string(),
        )
        .replace("@GATE@", &split_done(world).display().to_string());
    std::fs::write(&path, script).expect("the fake herdr is written");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
        .expect("the fake herdr is executable");
    path.display().to_string()
}

/// A herdr that answers, and whose agent is a new one from the second question on.
///
/// `start` reads the pane before the agent exists and hands that reading to the
/// waiter as the baseline, so a fixture answering the same thing twice would leave
/// the waiter waiting for thirty minutes rather than splitting.
const ANSWERS: &str = r##"case "$*" in
  "agent get w1:p1")
    if [ -e @SEEN@ ]; then
      printf '%s\n' '{"result":{"agent":{"agent":"claude","agent_status":"working","state_change_seq":42}}}'
    else
      : > @SEEN@
      printf '%s\n' '{"result":{"agent":{"agent":"claude","agent_status":"done","state_change_seq":41}}}'
    fi ;;
  "pane layout --pane w1:p1") printf '%s\n' '{"result":{"layout":{"panes":[{"pane_id":"w1:p1"}]}}}' ;;
  "pane split w1:p1 --direction right --no-focus") printf '%s\n' '{"result":{"pane":{"pane_id":"w1:p2"}}}' ;;
  "pane run w1:p2 nvim") : > @GATE@; printf '%s\n' '{"result":{}}' ;;
  *) exit 1 ;;
esac
"##;

/// A herdr that takes the question and never answers it.
const NEVER_ANSWERS: &str = "sleep 30\n";

/// The marker the answering fixture drops once the editor has been started.
fn split_done(world: &World) -> PathBuf {
    world.path("bin/herdr-split-done")
}

/// The calls the fake herdr recorded, in order.
fn herdr_calls(world: &World) -> Vec<String> {
    std::fs::read_to_string(world.path("bin/herdr-calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Hold the session call until `gate` exists.
///
/// The waiter's lease is the launching process itself, so a launch that exits
/// first cancels the split it asked for: without this the row below would be
/// asserting a race rather than the feature. Bounded, so a split that never
/// happens fails on the calls rather than hanging.
fn gate_the_session_on(world: &World, gate: &Path) {
    let devpod = world.path("bin/devpod");
    let script = std::fs::read_to_string(&devpod).expect("the fake devpod");
    std::fs::write(
        &devpod,
        script.replacen(
            "#!/bin/sh\n",
            &format!(
                "#!/bin/sh\nif [ \"$1\" = ssh ]; then n=0; while [ ! -e {} ] && [ $n -lt 1500 ]; \
                 do n=$((n+1)); sleep 0.01; done; fi\n",
                gate.display()
            ),
            1,
        ),
    )
    .expect("the gated devpod is written");
}

#[test]
fn a_herdr_that_never_answers_costs_the_split_and_not_the_launch() {
    // The launch half of the fix in `f2a6b29`, which the suite next door covers
    // only for the waiter. The first question is asked in front of the agent, over
    // a unix socket, so a manager that accepts the connection and says nothing used
    // to hold the whole launch open behind it. What it costs now is one second and
    // the editor: the agent still runs, and the line says which of the two was
    // given up.
    let world = World::with(&["--warm"]);
    let herdr = fake_herdr(&world, NEVER_ANSWERS);
    let started = Instant::now();
    let run = world.dl_with(
        &[MAIN, "--", "claude", "go"],
        &[
            ("HERDR_ENV", "1"),
            ("HERDR_PANE_ID", "w1:p1"),
            ("HERDR_BIN_PATH", &herdr),
            ("NVIM_SPLIT", "1"),
            ("VISUAL", "nvim"),
        ],
    );
    let took = started.elapsed();
    run.exited(0);
    assert!(
        took < Duration::from_secs(15),
        "the launch waited {took:?} on a herdr that never answers"
    );
    assert!(
        run.stderr_lines()
            .contains(&"dl: herdr did not answer within 1s, so this launch gets no editor split"),
        "{:?}",
        run.stderr_lines()
    );
    // The agent still got its session, and the one question that was asked is the
    // whole of what the wedged manager was asked: nothing was spawned to go on
    // waiting behind a baseline nobody could read.
    assert_eq!(
        world.calls().exact(&world.root),
        [
            format!("devpod status {MAIN} --output json"),
            format!("devpod ssh {MAIN} --log-output json --command bash -lc 'claude go'"),
        ]
    );
    assert_eq!(herdr_calls(&world), ["agent get w1:p1"]);
}

#[test]
fn an_agent_launch_that_asked_for_a_split_gets_one_beside_it_and_keeps_the_focus() {
    // The enabled path end to end, from the command line rather than from the
    // waiter's re-entry: two questions about the pane -- the launch's baseline and
    // the waiter's, which is how a finished agent is told from the new one -- then
    // the split and the editor in it.
    let world = World::with(&["--warm"]);
    let herdr = fake_herdr(&world, ANSWERS);
    gate_the_session_on(&world, &split_done(&world));
    let run = world.dl_with(
        &[MAIN, "--", "claude", "go"],
        &[
            ("HERDR_ENV", "1"),
            ("HERDR_PANE_ID", "w1:p1"),
            ("HERDR_BIN_PATH", &herdr),
            ("NVIM_SPLIT", "1"),
            ("VISUAL", "nvim"),
        ],
    );
    run.exited(0);
    // `--no-focus` is the half a person notices: the editor opens beside the agent
    // and the keystrokes still go to the agent.
    assert_eq!(
        herdr_calls(&world),
        [
            "agent get w1:p1",
            "agent get w1:p1",
            "pane layout --pane w1:p1",
            "pane split w1:p1 --direction right --no-focus",
            "pane run w1:p2 nvim",
        ]
    );
    assert_eq!(
        world.calls().exact(&world.root).last(),
        Some(&format!(
            "devpod ssh {MAIN} --log-output json --command bash -lc 'claude go'"
        ))
    );
}

#[test]
fn an_agent_launch_asks_herdr_nothing_until_the_split_is_switched_on() {
    // The shipped default, pinned where the feature is reached from: no variable,
    // no question. The switch is read before the pane is, so a launch that did not
    // ask for a split costs one nothing -- and the fixture here is the answering
    // one, so silence is the switch's doing and not a herdr that could not reply.
    let world = World::with(&["--warm"]);
    let herdr = fake_herdr(&world, ANSWERS);
    let run = world.dl_with(
        &[MAIN, "--", "claude", "go"],
        &[
            ("HERDR_ENV", "1"),
            ("HERDR_PANE_ID", "w1:p1"),
            ("VISUAL", "nvim"),
            ("HERDR_BIN_PATH", &herdr),
        ],
    );
    run.exited(0);
    assert!(
        !world.path("bin/herdr-calls").exists(),
        "herdr was asked {:?}",
        herdr_calls(&world)
    );
    assert!(!split_done(&world).exists());
}

// ===========================================================================
// A devpod record devpod cannot load (devlaunch#705)
// ===========================================================================

/// The workspace whose record is damaged. Not one this world launches: devpod
/// warns about every record it cannot load, whichever workspace it was asked about.
const BROKEN: &str = "devlaunch-resume-6omv";

/// devpod's warning about it, the way devpod 0.26.1 prints it in plain mode.
const LOAD_WARNING: &str = "20:13:25 warn could not load workspace: \
                            workspace=devlaunch-resume-6omv, error=unexpected end of JSON input \
                            list.go:137";

/// The same warning under `--log-output json`, measured against devpod 0.26.1.
const LOAD_WARNING_JSON: &str = r#"{"time":"2026-10-25T20:13:25.948765652Z","message":"could not load workspace: workspace=devlaunch-resume-6omv, error=unexpected end of JSON input","level":"warning"}"#;

/// What dl says instead, once per call.
const DAMAGED_NOTICE: &str = "dl: devpod's record of workspace devlaunch-resume-6omv is empty, so \
                              devpod cannot load it and warns about it on every call. 'devpod \
                              delete' cannot remove it; clear it with: rm -r \
                              {ROOT}/devpod/contexts/default/workspaces/devlaunch-resume-6omv";

impl World {
    /// The world `fixtures` builds, plus one empty `workspace.json` under the
    /// devpod home, and a devpod that warns about it the way devpod does: on
    /// stderr on every call, in json when asked for json, and on stdout as well
    /// during an `up`, where devpod's `info` lines go.
    fn with_a_damaged_record(fixtures: &[&str]) -> Self {
        let world = Self::with(fixtures);
        let record = world.path(&format!(
            "devpod/contexts/default/workspaces/{BROKEN}/workspace.json"
        ));
        std::fs::create_dir_all(record.parent().expect("a record directory"))
            .expect("a record directory");
        std::fs::write(&record, "").expect("an empty record");

        let devpod = world.path("bin/devpod");
        let original = std::fs::read_to_string(&devpod).expect("the scenario's devpod");
        let delegate = original
            .lines()
            .find(|line| line.starts_with("exec "))
            .expect("the delegate exec line")
            .to_owned();
        let script = format!(
            "#!/bin/sh\n\
             case \" $* \" in\n\
             \x20 *' --log-output json '*) echo '{LOAD_WARNING_JSON}' >&2 ;;\n\
             \x20 *) echo '{LOAD_WARNING}' >&2 ;;\n\
             esac\n\
             if [ \"$1\" = \"up\" ]; then echo '{LOAD_WARNING}'; fi\n\
             {delegate}\n"
        );
        std::fs::write(&devpod, script).expect("rewrite devpod");
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&devpod, std::fs::Permissions::from_mode(0o755))
            .expect("keep devpod executable");
        world
    }
}

/// How many of `run`'s stderr lines are dl's notice, and how many are devpod's
/// warning in any of its shapes.
fn notices_and_warnings(run: &Run) -> (usize, Vec<&str>) {
    let notices = run
        .stderr_lines()
        .iter()
        .filter(|line| **line == DAMAGED_NOTICE)
        .count();
    let warnings = run
        .stderr_lines()
        .into_iter()
        .filter(|line| line.contains("could not load workspace"))
        .collect();
    (notices, warnings)
}

#[test]
fn a_warm_command_names_a_damaged_record_once_and_drops_devpods_warning() {
    // devlaunch#705: a warm `dl <ws> -- cmd` printed devpod's warning on every
    // call and never said which record it was or how to clear it.
    let world = World::with_a_damaged_record(&["--warm"]);
    let run = world.dl(&[MAIN, "--", "true"]);
    run.exited(0);
    assert_eq!(
        notices_and_warnings(&run),
        (1, vec![]),
        "stderr: {}",
        run.err
    );
}

#[test]
fn a_cold_launch_names_a_damaged_record_once_and_drops_devpods_warning_from_the_up() {
    // The `up` is the call that repeated it most: devpod prints the warning on
    // both of its streams while it builds, and dl echoes both to stderr.
    let world = World::with_a_damaged_record(&[]);
    let run = world.dl(&["blooop/devlaunch@cold", "--", "true"]);
    run.exited(0);
    assert!(
        world
            .calls()
            .exact(&world.root)
            .iter()
            .any(|call| call.starts_with("devpod up ")),
        "a cold launch runs an up"
    );
    assert_eq!(run.out, "");
    // One of devpod's lines is left, and it is not the `up`'s: this world's
    // container has no tools, so the launch installs them over a `devpod ssh`
    // that inherits dl's stderr (`devpod::run`), a stream dl does not read and so
    // cannot filter. Pinned so that closing that gap changes this line on purpose.
    // A container that already has its tools makes no such trip.
    assert_eq!(
        notices_and_warnings(&run),
        (1, vec![LOAD_WARNING]),
        "stderr: {}",
        run.err
    );
}

#[test]
fn a_removal_names_a_damaged_record_once_and_drops_devpods_warning_from_the_delete() {
    // `dl <ws> rm` printed it too: its `devpod delete` is watched, like the `up`.
    let world = World::with_a_damaged_record(&["--warm"]);
    let run = world.dl(&[MAIN, "rm", "--force"]);
    run.exited(0);
    assert!(
        world
            .calls()
            .exact(&world.root)
            .iter()
            .any(|call| call.starts_with("devpod delete ")),
        "a removal runs a delete"
    );
    assert_eq!(
        notices_and_warnings(&run),
        (1, vec![]),
        "stderr: {}",
        run.err
    );
}

// ===========================================================================
// The event log: one JSON line per launch, under XDG_STATE_HOME
// ===========================================================================

/// The lines of the event log under `state`, the world's XDG state directory.
fn events_under(state: &Path) -> Vec<serde_json::Value> {
    let path = state.join("devlaunch/events.jsonl");
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    text.lines()
        .map(|line| serde_json::from_str(line).expect("each line is one JSON object"))
        .collect()
}

/// The event log at the XDG default, `~/.local/state`, with `HOME` the world's.
fn events(world: &World) -> Vec<serde_json::Value> {
    events_under(&world.path("home/.local/state"))
}

#[test]
fn a_warm_attach_logs_a_warm_launch_and_then_the_end_of_its_session() {
    let world = World::with(&["--warm"]);
    world.dl(&["blooop/devlaunch@main"]).exited(0);

    let lines = events(&world);
    let names: Vec<&str> = lines
        .iter()
        .map(|line| line["ev"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["launch", "session_end"]);
    let launch = &lines[0];
    assert_eq!(launch["ws"], MAIN);
    assert_eq!(launch["repo"], "blooop/devlaunch");
    assert_eq!(launch["branch"], "main");
    assert_eq!(launch["cold"], false);
    assert!(
        launch["seconds"].as_f64().is_some_and(|s| s >= 0.0),
        "{launch}"
    );
    assert!(launch["stages"].is_object(), "{launch}");
    let ts = launch["ts"].as_str().expect("a timestamp");
    assert!(
        ts.ends_with('Z') && ts.len() == "2026-11-21T09:30:05.250Z".len(),
        "{ts}"
    );
    assert_eq!(lines[1]["ws"], MAIN);
    assert_eq!(lines[1]["exit"], 0);
}

#[test]
fn a_cold_launch_is_logged_as_cold() {
    let world = World::with(&[]);
    world.dl(&["blooop/devlaunch@cold"]).exited(0);

    let lines = events(&world);
    let launch = lines
        .iter()
        .find(|line| line["ev"] == "launch")
        .expect("a launch line");
    assert_eq!(launch["ws"], COLD);
    assert_eq!(launch["cold"], true);
    assert!(
        launch["stages"]
            .as_object()
            .is_some_and(|stages| !stages.is_empty()),
        "a cold launch has stages: {launch}"
    );
}

#[test]
fn an_up_logs_one_launch_and_no_session() {
    let world = World::with(&["--stopped"]);
    world.dl(&[MAIN, "up"]).exited(0);

    let lines = events(&world);
    let names: Vec<&str> = lines
        .iter()
        .map(|line| line["ev"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["launch"]);
    assert_eq!(lines[0]["verb"], "up");
}

#[test]
fn a_code_or_dotfiles_logs_one_launch_and_no_session() {
    for verb in ["code", "dotfiles"] {
        let world = World::with(&["--stopped"]);
        world.dl(&[MAIN, verb]).exited(0);

        let lines = events(&world);
        let names: Vec<&str> = lines
            .iter()
            .map(|line| line["ev"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["launch"], "dl <ws> {verb}: {lines:?}");
        assert_eq!(lines[0]["verb"], verb);
    }
}

#[test]
fn the_event_log_follows_xdg_state_home() {
    let world = World::with(&["--warm"]);
    let state = world.path("state");
    world
        .dl_with(&[MAIN], &[("XDG_STATE_HOME", &state.display().to_string())])
        .exited(0);

    assert_eq!(events_under(&state).len(), 2);
    assert!(events(&world).is_empty(), "nothing under ~/.local/state");
}

#[test]
fn devlaunch_events_off_writes_no_log() {
    let world = World::with(&["--warm"]);
    world
        .dl_with(&[MAIN], &[("DEVLAUNCH_EVENTS", "0")])
        .exited(0);

    assert!(!world.path("home/.local/state/devlaunch").exists());
}

#[test]
fn an_event_log_that_cannot_be_written_costs_the_launch_nothing() {
    let plain = World::with(&["--warm"]);
    let said = plain.dl(&[MAIN]);
    said.exited(0);

    let world = World::with(&["--warm"]);
    let state = world.path("state-is-a-file");
    std::fs::write(&state, "not a directory\n").expect("a regular file");
    let run = world.dl_with(&[MAIN], &[("XDG_STATE_HOME", &state.display().to_string())]);

    run.exited(0);
    assert_eq!(run.stderr_lines(), said.stderr_lines());
    assert_eq!(
        std::fs::read_to_string(&state).expect("the file is still there"),
        "not a directory\n"
    );
}

#[test]
fn a_relative_xdg_state_home_is_ignored_for_the_default() {
    let world = World::with(&["--warm"]);
    world
        .dl_with(&[MAIN], &[("XDG_STATE_HOME", "rel/state")])
        .exited(0);

    let names: Vec<String> = events(&world)
        .iter()
        .map(|line| line["ev"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, ["launch", "session_end"]);
}

#[test]
fn a_stopped_workspace_started_by_its_up_is_not_a_cold_launch() {
    let world = World::with(&["--stopped"]);
    world.dl(&[MAIN]).exited(0);

    let lines = events(&world);
    let launch = lines
        .iter()
        .find(|line| line["ev"] == "launch")
        .expect("a launch line");
    assert_eq!(launch["ws"], MAIN, "{launch}");
    assert_eq!(launch["cold"], false, "{launch}");
    assert!(
        launch["stages"]
            .as_object()
            .is_some_and(|stages| stages.contains_key("devpod-up")),
        "{launch}"
    );
}

#[test]
fn an_up_devpod_refuses_logs_no_launch() {
    for args in [&[MAIN][..], &[MAIN, "up"][..]] {
        let world = World::with(&["--stopped", "--fail-up"]);
        world.dl(args).exited(7);

        let lines = events(&world);
        assert!(
            lines.iter().all(|line| line["ev"] != "launch"),
            "dl {args:?}: {lines:?}"
        );
    }
}
