//! `dl` as a library: the whole of the binary except the process it runs in.
//!
//! The binary is [`main.rs`](../main.rs) and holds three things — the signal
//! dispositions, the process's argv, and `exit()`. Everything else is here, because
//! `dla` is a second entry point into the *same* command line rather than a second
//! launcher: Python's `aid.py` rewrites its argv and calls `dl.main(dl_args)`
//! in-process, and [`run`] is that function. A `dla` that spawned `dl` instead
//! would be a second process, a second `devpod` resolution and a second timing
//! summary; a `dla` with launch logic of its own is the drift the Python module was
//! written to end.
//!
//! Four modules, and the boundary between them is the invariant (#251's invariant 1:
//! the binary holds nothing beyond parsing, rendering and interactive selection):
//!
//! - [`cli`] — the grammar. argv in, one `Command` out, pure.
//! - [`session`] — the two answers only this process can give: where devlaunch
//!   keeps its things, and how to re-run this build. The records it used to open
//!   are core's since #340 ([`devlaunch_core::flows::launch::ColdPath`], opened
//!   lazily), and [`target`] is which workspace a verb's target word names.
//! - [`commands`] — one `render_*` per command, and the exhaustive match;
//!   [`launch`] is the eight launch verbs' half of it, and [`select`] is the
//!   embedded picker that supplies the workspace when the command line named none.
//! - [`render`] — typed values in, bytes out. Every user-facing English word `dl`
//!   prints is written in that module or in [`commands`]; core holds none of it.

mod cli;
mod commands;
pub mod events;
mod hangup;
mod herdr_editor;
mod herdr_environment;
mod herdr_kit;
mod launch;
mod pane_shell;
mod prompt_editor;
mod render;
mod select;
mod session;
mod target;

use std::path::Path;

use devlaunch_core::clients::ssh;
use devlaunch_core::flows::completion_cache;
use devlaunch_core::flows::lifecycle::{Refresh, RefreshReason};
use devlaunch_core::runner::ProcessRunner;
use devlaunch_core::timing;

/// Re-exported for `dla`, which may name nothing but `dl`.
///
/// `build_agent_command` returns the agent's argv, and an empty one is not a
/// degenerate answer but a wrong one: `build_dl_args` would emit `[<spec>, "--"]`,
/// a separator with nothing after it, which dl reads as a plain interactive attach.
/// An agent was asked for and a shell would arrive. The type is what refuses it.
pub use devlaunch_core::domain::workspace_state::NonEmpty;
/// `shlex.quote`, for the entry point that builds a `dl` command line out of its
/// own: `dla` reaches it through here rather than through `devlaunch-core`, so the
/// only thing it can see of devlaunch is `dl`'s command line and the quoting that
/// composes one.
pub use devlaunch_core::shell;

/// Python's `repr()`, for the entry point that quotes an untrusted name the way
/// Python did: `dla` names a bad `DEVLAUNCH_AID_AGENT` value with `{name!r}`, and
/// reaches the one renderer through here rather than carrying a second copy, so a
/// name holding a quote or a control byte is spelled the same as everywhere else
/// `dl` quotes what a tool or an environment said.
pub use render::python_repr;

/// The one-row chooser `dla`'s model and effort pickers are drawn with. See
/// [`select::choose`].
pub use select::{Choice, choose};

/// `os.environ.get`, for the entry point that has environment variables of its
/// own: `dla` reads `DEVLAUNCH_AID_AGENT` through here rather than through
/// `std::env::var(..).ok()`, which reports a value that is not valid UTF-8 as
/// *unset* — so an undecodable agent name silently started the default agent
/// instead of being refused by name. The reading is core's, reached the same way
/// `shell` and `python_repr` are, because neither half of what makes it right —
/// the lossy decode, and treating present-but-undecodable as present — can be
/// spelled correctly outside `devlaunch_core::osext`.
pub use devlaunch_core::osext::env_str;

/// The version both binaries print, single-sourced from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What both binaries append to [`VERSION`] to say which build this is.
///
/// Empty for everything that ships. `-dev` for a build of somebody's working
/// tree, which is what `./dev.sh` installs as `dl-next`/`dla-next` beside the
/// released pair (#268): two names on one PATH are only worth having if the
/// builds behind them are told apart by their output too, and a compiled binary
/// has no editable-install metadata to describe the way Python's did
/// (**divergence row 16**).
///
/// Gated on a cargo feature, so cargo rebuilds when it moves. It is deliberately
/// not read from the environment: `option_env!` is resolved at compile time
/// without cargo knowing, so a marker flipped that way leaves the previous
/// binary standing and mislabelled.
pub const BUILD_MARKER: &str = if cfg!(feature = "dev-build") {
    "-dev"
} else {
    ""
};

/// The code a `dl` cut short by signal `signal` exits with: **128 + the signal
/// number**, the convention a shell reports for a process a signal ended.
///
/// One rule for every signal in [`DRAINED`] rather than one constant each, because
/// the alternative — a code chosen per signal — is a table that has to be
/// remembered, and this one can be read off `kill -l`. It is also what a Ctrl-C
/// already exited with: Python's `except KeyboardInterrupt: sys.exit(130)` was
/// 128 + SIGINT written out long-hand.
///
/// The exit is reproduced rather than left to the default disposition because the
/// difference is observable: a process that dies *by* the signal has no exit code
/// at all, and a caller reading `Popen.returncode` sees `-2` where it used to see
/// `130`.
///
/// **This is not the same question as a child's status, and the repo answers the
/// two opposite ways on purpose.** `flows::launch::Session::exit_status` renders a
/// *remote program* killed by a signal as Python's negative `returncode`, and says
/// so in as many words — "rather than inventing 128+n". That is about reporting
/// what happened to somebody else's process, where Python had already fixed the
/// spelling and parity is the whole point. This is about what code `dl`'s own
/// death leaves behind, where Python had also already fixed the spelling — and
/// fixed it at 130. Each follows its own precedent; neither generalises to the
/// other.
const fn signalled(signal: i32) -> i32 {
    128 + signal
}

/// Whether a `SIG_IGN` disposition `dl` inherited at startup survives, for one
/// signal in [`DRAINED`].
///
/// Two named variants rather than a `bool`, because which one a signal gets is a
/// judgement about what an inherited ignore *means* coming from that signal, and
/// the two meanings are not two settings of one dial.
#[derive(Clone, Copy)]
enum InheritedIgnore {
    /// The inherited disposition wins: the signal is left ignored, reaches no
    /// handler, and ends nothing.
    Wins,
    /// The handler goes in regardless, so the signal drains even though it
    /// arrived already ignored.
    Loses,
}

/// The signals whose delivery runs the drain instead of ending `dl` where it
/// stands, and what an inherited `SIG_IGN` means for each. Every one of them says
/// "this run is over", and leaves `dl` holding a staged plaintext token and a live
/// `devpod up` child if nothing intervenes.
///
/// **SIGINT** is the terminal's Ctrl-C, and the one that was always handled. An
/// inherited ignore *loses* for it, which is to say Ctrl-C behaves exactly as it
/// did before SIGTERM and SIGHUP were added. That is not an oversight in the rule
/// below but the point of stating the rule per signal: a non-interactive shell
/// backgrounding a job hands its child an ignored SIGINT and SIGQUIT under POSIX
/// job control (measured: `SigIgn` `0x6`), and nobody typed anything to ask for
/// that. Honouring it would stop the drain for every `dl` launched as `… &` from a
/// script or a CI step — leaving the staged credential and the `devpod up` child
/// to outlive a run that was cancelled, in the case where the abandoned run is
/// least likely to be noticed.
///
/// **SIGTERM** is every orderly kill there is — a supervisor timing a run out, a
/// cancelled CI job, the shutdown sweep — and was the gap this closes: `kill <dl>`
/// leaked the exact pair the Ctrl-C handler exists to prevent. **SIGHUP** is the
/// terminal window closing, which leaked the same pair for the same reason,
/// unwatched: the window any complaint would have appeared in is the one that just
/// went away.
///
/// An inherited ignore *wins* for both, and there it is a statement rather than an
/// accident: something disarmed a signal this process had no handler for until
/// now, and `nohup dl …` disarms SIGHUP for the express purpose of outliving the
/// terminal. Draining on it would take that away.
///
/// SIGQUIT is deliberately absent: it means "die now and dump core", and a
/// handler that tidies up first is not what someone reaching for it asked for.
const DRAINED: [(libc::c_int, InheritedIgnore); 3] = [
    (libc::SIGINT, InheritedIgnore::Loses),
    (libc::SIGTERM, InheritedIgnore::Wins),
    (libc::SIGHUP, InheritedIgnore::Wins),
];

/// Install the signal disposition both binaries share: any of `DRAINED` exits
/// `signalled` with that signal's code after cleaning up, rather than killing
/// the process by signal.
///
/// The handler does the little a signal handler safely may:
/// [`devlaunch_runner::interrupt::cleanup_and_exit`] kills the foreground child's
/// process group (so a `devpod up` cannot outlive the run), `unlink`s the temp
/// files registered at their creation — chiefly the plaintext GitHub-token file a
/// Ctrl-C mid-`up` used to leave on disk — and then `_exit`s. Everything it calls
/// is async-signal-safe; see that module. The one thing still not done is the
/// timing summary of an interrupted run, which Python's unwinding
/// `KeyboardInterrupt` managed to write and which docs/rust-rewrite-plan.md row 5
/// says is not a parity dimension — it cannot be, as none of what it needs
/// (allocation, formatting, a lock) is safe here. For the same reason none of
/// these signals can run an `--rm` removal; see README's "How you exit decides
/// whether it fires".
///
/// **A SIGTERM or SIGHUP already ignored when `dl` started stays ignored; a SIGINT
/// does not.** `nohup dl …` sets SIGHUP to `SIG_IGN` and that disposition survives
/// the `exec` — it is how `nohup` works, and honouring it is the only way `dl` can
/// still outlive its terminal. The check is the classic POSIX idiom, applied to
/// exactly the two signals where an inherited ignore is a statement; `DRAINED`
/// has the argument for why SIGINT is not one of them, and gets read rather than
/// guessed at because the answer lives in that table.
///
/// **And it is now read, not only obeyed.** `rme` sends SIGHUP to `dl`'s parent, and a
/// shell runs `nohup dl …` by `exec`ing it in place, so that parent is the very
/// terminal `nohup` was typed to outlive. A run that both refuses to act on SIGHUP
/// and sends one is `dl` disagreeing with itself, so [`sighup_arrived_ignored`]
/// carries the answer to [`crate::hangup`], which declines.
///
/// Note what the idiom does *not* cover, since it is easy to over-credit: `disown`
/// and `setsid` set no `SIG_IGN` at all (measured). A disowned job survives its
/// terminal because the shell does not send it SIGHUP, and a `setsid` one because
/// it left the session — neither reaches this code, and neither needs to.
///
/// It lives in the library both entry points share rather than in either `main`
/// because `dl` and `dla` must install the *same* disposition: `dla` runs [`run`]
/// in-process, so a signal during a `dla` launch stages and orphans exactly what a
/// `dl` launch does. Two copies in two `main`s drifted once — dla's stayed a bare
/// `_exit` that left the token file on disk and the `up` child running — which is
/// the drift a single definition ends.
/// Whether SIGHUP was already `SIG_IGN` when this process started.
///
/// Recorded here because this is the only moment it can be read: the `Wins` branch
/// below installs `SIG_IGN` itself, so from the end of that loop onwards the
/// disposition of an ignored SIGHUP and a disarmed-by-`nohup` one are the same
/// bytes. [`crate::hangup`] is what needs the answer, and it runs at the other end
/// of the process.
static SIGHUP_ARRIVED_IGNORED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Whether something disarmed SIGHUP before `dl` started, which is what
/// `nohup dl …` does.
///
/// `false` on a process that never installed the handlers — a unit test, or a
/// `dl::run` called by something that skipped it — and that is the right default:
/// it means "nothing said otherwise", which is what every ordinary run is.
pub(crate) fn sighup_arrived_ignored() -> bool {
    SIGHUP_ARRIVED_IGNORED.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn install_signal_handlers() {
    extern "C" fn drain(signal: libc::c_int) {
        // SAFETY: called only as a signal handler; `cleanup_and_exit` is
        // async-signal-safe and never returns. The code is derived from the
        // signal the kernel passed in, so one handler serves every signal in
        // `DRAINED` and none of them can be given the wrong code.
        unsafe { devlaunch_runner::interrupt::cleanup_and_exit(signalled(signal)) }
    }
    for (signal, inherited_ignore) in DRAINED {
        match inherited_ignore {
            // SAFETY: installing a handler before any thread is started. The
            // handler is `extern "C"` and does nothing but call the
            // async-signal-safe cleanup, which does not return.
            InheritedIgnore::Loses => unsafe {
                libc::signal(signal, drain as *const () as libc::sighandler_t);
            },
            // SAFETY: as above. The first call reads the inherited disposition —
            // `signal` returns the one it replaced — and the SIG_IGN it installs
            // to do so is the safe thing to be holding in the meantime, since the
            // only window it widens is one in which the signal is ignored.
            InheritedIgnore::Wins => unsafe {
                let inherited = libc::signal(signal, libc::SIG_IGN);
                if inherited == libc::SIG_IGN {
                    if signal == libc::SIGHUP {
                        SIGHUP_ARRIVED_IGNORED.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                } else {
                    libc::signal(signal, drain as *const () as libc::sighandler_t);
                }
            },
        }
    }
}

/// Whether this process is talking to a person at a terminal.
///
/// stdin *and* stdout, because the question is asked before reading a line the
/// user is expected to see themselves type: a piped stdin has no one typing, and
/// a piped stdout gives them no echo to type against. `DEVLAUNCH_NO_TTY` is the
/// same escape hatch it is for the ssh transport — set to anything but a falsey
/// value it means "behave as if there were no terminal", so one variable turns
/// off everything dl and dla only do on one.
///
/// Exported for `dla`, whose interactive prompt is gated on it: dla's one
/// dependency is `dl`, so the isatty call lives here rather than giving dla a
/// libc of its own.
pub fn interactive_terminal() -> bool {
    // SAFETY: `isatty` reads a property of the descriptor and touches nothing.
    let tty = unsafe { libc::isatty(0) == 1 && libc::isatty(1) == 1 };
    // Core's reading, not a copy of it. The copy that used to live here answered
    // `std::env::var(..).ok()` and a bare `matches!` over the falsey words, so
    // `FALSE`, ` no ` and a non-UTF-8 value each meant one thing to the ssh
    // transport and the other to the prompt below.
    tty && !ssh::tty_disabled_by_environment()
}

/// Name the terminal and the herdr tab for `spec`, before anything is launched.
///
/// Exported for `dla`, and for one call in it. With no prompt on the line dla opens
/// the prompt editor and boots the workspace behind it, so the launch that would
/// name the pane has not happened yet and does not for as long as the typing takes.
/// Measured on live herdr 0.8.2: `dla blooop/rocker@nb1` left its tab reading the
/// label it already had for the whole editor window, 40 seconds in, and renamed it
/// to `rocker@nb1` within 6 seconds of the prompt being submitted. `dl` on the same
/// build, and `dla` with a prompt on the line, both named it within 6 seconds.
///
/// **The name is read off the spec rather than resolved from it, with one
/// exception,** and the difference is deliberate. The launch's title is a fact
/// about the spec that resolved, which for an `owner/repo` with no ref costs a
/// `git ls-remote` to learn the default branch, and an editor may not wait behind
/// one. The exception is a bare workspace id, because it says nothing about itself
/// at all: the triple is in `metadata.json` or it is nowhere. That row is looked
/// up, through the very function the launch's own id arm calls
/// ([`recorded_label_in`](devlaunch_core::flows::launch::recorded_label_in)), which
/// costs a file read and no lock:
///
/// | spec | named while you type | the launch then says |
/// |---|---|---|
/// | `owner/repo@ref` | `repo@ref` | the same |
/// | `owner/repo` | `repo` | `repo@<default branch>` |
/// | an existing workspace name | `repo@ref` when a record holds the triple, else itself | the same |
/// | anything else `plan` cannot classify | itself | the launch refuses it |
/// | a path, or a source URL | nothing | the leaf devpod resolves |
///
/// So one of the four rows that name anything is still corrected by the launch a
/// moment later, and that is the trade: a tab that reads `rocker` while you type
/// and `rocker@main` afterwards beats one that reads `7`. It is the only row left:
/// a triple with a ref on it needs no resolving at either end, and the bare-id row
/// is looked up through the very function the launch's own id arm calls, so the one
/// row that still costs a `git ls-remote` to settle is the whole of what the launch
/// corrects. Both names go through
/// [`names_for`](devlaunch_core::flows::launch::names_for), so the tab and the pane
/// are never given different answers at either point.
///
/// Best effort and silent, like every other naming write: nothing here is worth a
/// line, and a `spec` this cannot make sense of is simply not named.
pub fn name_before_launch(spec: &str) {
    use devlaunch_core::flows::launch::{Host, LaunchNotice, names_for};
    use devlaunch_core::notices::Notices as _;

    let Ok(cache) = session::cache_dir() else {
        return;
    };
    let Some(named) = early_name(spec, &cache) else {
        return;
    };
    let (title, herdr_tab) = names_for(&Host::from_process(cache), &named);
    let mut saying = render::Saying;
    saying.say(LaunchNotice::TerminalTitle(title));
    saying.say(LaunchNotice::HerdrTab(herdr_tab));
}

/// The spec a workspace word stands for, once a GitHub pull request reference in
/// it has been looked up, or the exit code to end on.
///
/// `Ok(word)` for everything that is not a pull request reference, which is
/// everything but the three spellings
/// [`domain::pull_request`](devlaunch_core::domain::pull_request) recognises: the
/// classification is pure, so an ordinary word costs no round trip on the way
/// past. A reference that resolved is reported on stderr and comes back as
/// `owner/repo@branch`; one that could not is reported the same way and comes back
/// as the code to exit with.
///
/// **Public for `dla`, and for that one reason.** `dl` does this itself, inside
/// `dispatch`, at the one point a typed target exists before anything reads it.
/// dla cannot use that: it holds the spec in three places dl never sees — the
/// banner, the early tab name, and the background boot's own argv — and the boot
/// and the launch after it are two separate `dl::run` calls, so leaving the
/// reference in place would look it up twice and could resolve the two to
/// different branches. dla calls this once, in front of all three, and dl's own
/// rewrite then sees an ordinary spec and does nothing.
pub fn pull_request_spec(word: &str) -> Result<String, i32> {
    commands::resolve_pull_request(&ProcessRunner, word.to_owned()).map_err(commands::Ending::code)
}

/// The workspace id `spec` names, the way `dl <spec> kill` works it out.
///
/// **Public for `dla`, which names Claude Code's Remote Control session with it.**
/// The session used to be named after the spec as typed, and `blooop/bencher@fix`
/// is a name no other agent can message: Claude Code's `SendMessage` reads a `/` in
/// its `to` as `team/member` and refuses the address before it looks for a peer
/// ("to must be a bare teammate name"). The id has no `/`, is unique, and is the
/// name `dl --ls`, devpod and the container's hostname already use, so the session
/// takes a name that exists rather than a fourth rendering of the triple.
///
/// Resolved through [`target::resolve`] under [`target::Vetting::Unnecessary`]
/// rather than derived from the spec, because an `owner/repo` with no ref has no id
/// until its default branch is known, and a workspace made under an older id
/// scheme is called what its record says. That is the resolution `kill` uses: a
/// bare id costs no round trip, a triple costs one bounded `devpod status`, and a
/// devpod that does not answer in time leaves the derived id. Nothing is cloned
/// or created, and the notices it would say are dropped, because the launch that
/// follows says them.
///
/// `None` is a spec no workspace id can be found for: one `plan` refuses, or dl's
/// records could not be opened. The launch refuses the first itself.
pub fn workspace_id_of(spec: &str) -> Option<String> {
    target::workspace_id_of(&ProcessRunner, spec)
}

/// The id of one workspace the user picks from dl's own picker, or the exit code
/// to end on.
///
/// **Public for `dla resume`, which needs the id before it can build its line.**
/// `dl -- <command>` with no workspace already opens this picker, and a plain
/// `dla resume` could have ridden on that. It does not, because the agent line
/// names Claude Code's Remote Control session after the workspace id
/// ([`workspace_id_of`]), and inside dl's picker the line is already built. So dla
/// asks for the pick first and builds a line for a named workspace, which is the
/// path every other dla launch takes.
///
/// A bare `dla`, and a line of flags with no workspace, take the same pick for the
/// same reason: the agent, model and effort pickers, the banner and the background
/// boot all come between the pick and the launch.
///
/// A pick that never came (Esc, an empty list, no terminal) is `Err(1)`, with the
/// reason on stderr where there is one.
pub fn pick_workspace() -> Result<String, i32> {
    commands::pick_one(&ProcessRunner).map_err(commands::Ending::code)
}

/// What `spec` states it is called, without resolving anything.
///
/// Split out from [`name_before_launch`] because it is the whole of the decision
/// and the rest of that function is two writes: a test can state a spec and read
/// the name, where the writes need a terminal and a herdr. `None` is "say nothing",
/// and the table in [`name_before_launch`] is the contract.
///
/// `cache_dir` is devlaunch's cache, which the one row that is not purely
/// syntactic reads: an existing workspace name is looked up in the records rather
/// than rendered, so the name in front of the launch is the name the launch will
/// give. Passed in rather than resolved here for
/// [`Host::from_process`](devlaunch_core::flows::launch::Host::from_process)'s
/// reason -- the caller has already resolved it, and a second answer could
/// disagree with the first.
fn early_name(spec: &str, cache_dir: &Path) -> Option<String> {
    use devlaunch_core::domain::spec::{SpecIdentity, identity};
    use devlaunch_core::domain::workspace_id::WorkspaceId;
    use devlaunch_core::flows::launch::{Plan, plan, recorded_label_in};

    // A pull request reference names nothing here. Only the lookup in
    // `flows::pull_request` knows which branch it is, so the honest early answer
    // is silence, where `Plan::Existing` below would otherwise label the tab
    // `owner/repo@#579`.
    //
    // dla, the only caller in this tree, resolves the reference before it names
    // anything (`dl::pull_request_spec`), so it never reaches this guard. It
    // stays because this function is public and cannot assume its caller did:
    // the whole point of naming early is to name before a launch, and a caller
    // that has not looked the reference up yet is exactly the caller that would
    // be here.
    if !matches!(
        devlaunch_core::domain::pull_request::classify(spec),
        devlaunch_core::domain::pull_request::Classified::NotOne
    ) {
        return None;
    }

    // Through `plan`, which is the parse boundary rather than a second reading of
    // one: it refuses an owner or repo that is not a safe git name, which is what
    // stops a tab being named `..` or `-weird` for a launch that then refuses the
    // same spec. `spec::parse` alone admits both -- its pattern takes any
    // `[A-Za-z0-9_.-]+` for a repo -- and naming in front of the boundary is a
    // label herdr then persists past the launch that never happened.
    match plan(spec).ok()? {
        Plan::Triple {
            owner,
            repo,
            branch: Some(branch),
            ..
        } => WorkspaceId::new(&owner, &repo, &branch)
            .ok()
            .map(|workspace| workspace.label()),
        // No ref, so no triple and no label to derive. The repo alone is what the
        // spec states, and the launch appends the branch it resolves -- but rendered
        // the way the launch will render it. `SpecIdentity::RepoLabel` is that
        // rendering, and core's answer for this exact row: `slug`ged, so the case
        // and the dots and the underscores match `WorkspaceId::label`'s repo part,
        // and capped, which nothing downstream is -- `sanitize_title` filters
        // control characters and trims and has no opinion about length.
        Plan::Triple { branch: None, .. } => match identity(spec).ok()? {
            SpecIdentity::RepoLabel(label) => Some(label),
            _ => None,
        },
        // `plan`'s fallback, which is wider than "a workspace name": anything not a
        // triple, a path or a git source lands here, a mistyped triple included.
        //
        // The one row that is not read off the spec text, and it cannot be: an id
        // carries no triple, so the answer is in the records or it is nowhere. The
        // launch reached by the same id looks it up the same way and derives the
        // same label from the same record (`recorded_label_in` is the function it
        // shares), which is what makes this row agree with the launch instead of
        // being corrected by it a `devpod up` later (blooop/devlaunch#632).
        //
        // The id itself when no record answers, which is what this arm always
        // said, and still the only honest answer for a name that is not a
        // workspace at all -- a mistyped triple lands here too. The cost is a label
        // in front of a launch that then finds no such workspace -- see the test.
        Plan::Existing { name } => Some(recorded_label_in(cache_dir, &name).unwrap_or(name)),
        // A path, a URL, a host path or an scp-style remote. devpod names a path
        // after the directory it resolves, which is the filesystem's answer and not
        // this module's, and a source after an id derived from the source. Neither
        // is recoverable from the spec text, so nothing is said.
        Plan::Creatable { .. } => None,
    }
}

/// Send SIGINT to one process, as a terminal Ctrl-C would.
///
/// Exported for `dla`. A cancel in its picker is a key, not a signal, so its
/// background boot never sees it. SIGINT is what makes that boot run the handler
/// [`install_signal_handlers`] installs: kill its `devpod up` group and unlink its
/// staged token file. `Child::kill` sends SIGKILL, which does neither.
pub fn interrupt(pid: u32) {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return;
    };
    // SAFETY: `kill` on one pid this process spawned; the result is ignored
    // because a child that already ended is the outcome being asked for.
    unsafe {
        libc::kill(pid, libc::SIGINT);
    }
}

/// Have the child `command` spawns take a SIGINT when this process dies.
///
/// For `dla`'s background boot, which is `dla --boot-up` and runs a whole launch:
/// a `dla` that is SIGKILLed, or that dies any other way that runs no handler,
/// used to leave the boot running with nobody to cancel it, and the boot's
/// `devpod up` behind it. SIGINT because it is what `cancel` already sends, so the
/// boot's own handler kills its `devpod up` group and unlinks its staged token, as
/// a cancelled boot does. A SIGKILL here would skip that handler and leave the
/// token file on disk. See
/// [`devlaunch_runner::interrupt::ends_with_this_process`], and its note on
/// threads: `dla` spawns the boot from `main`.
pub fn interrupted_with_this_process(command: &mut std::process::Command) {
    devlaunch_runner::interrupt::ends_with_this_process(command, libc::SIGINT);
}

pub use render::ClaudeProfileOffer;

/// The Claude logins this host can launch with, for `dla`'s account picker: the
/// heading of the `dl --claude-profiles` table, and one row per login that can
/// launch. See [`render::claude_profile_offers`].
pub fn claude_profile_offers() -> (String, Vec<ClaudeProfileOffer>) {
    render::claude_profile_offers(&devlaunch_core::flows::claude_profiles::from_process())
}

/// The name that means "the login this host uses anyway", which passes no flag.
pub const DEFAULT_CLAUDE_PROFILE: &str = devlaunch_core::flows::claude_profiles::DEFAULT_PROFILE;

/// devlaunch's cache directory, or `None` with no home directory to find it by.
///
/// Exported for `dla`, which keeps its recent model and effort choices there, so
/// `XDG_CACHE_HOME` scopes them with everything else devlaunch stores.
pub fn cache_dir() -> Option<std::path::PathBuf> {
    devlaunch_core::domain::xdg::devlaunch_cache().ok()
}

pub use prompt_editor::{Submission, read_prompt};

/// Run one `dl` command line — the words after the program name — and say how it
/// ended.
///
/// Python's `dl.main(argv)`, and a parameter for its reason: a sibling entry point
/// hands dl a command line it built and gets dl's behaviour rather than a second
/// copy of it. The timing summary begins and ends inside this call, as Python's
/// `main()` does, so a second command in the same process gets a summary of its own.
pub fn run(argv: &[String]) -> i32 {
    run_with(argv, None)
}

/// [`run`], for a caller that also knows how the agent it asked for is started
/// again after herdr restarts.
///
/// `dla` is that caller: it wrote the agent's line, so it is what can say which
/// session the line opens. A typed value beside the command line rather than words
/// in it, because a `dl` that read a resume line back out of a command tail would be
/// guessing at another program's flags.
pub fn run_resumable(argv: &[String], resume: AgentResume) -> i32 {
    run_with(argv, Some(resume))
}

fn run_with(argv: &[String], resume: Option<AgentResume>) -> i32 {
    // Timing is per-command: begin() here so a second run in the same process
    // starts a fresh summary, and the report is written however the command ended.
    // The event log rides the same clock: its hook writes the `launch` line when
    // the workspace is ready, and `events::end` writes what the command ended.
    timing::begin(events::hook());
    events::begin();
    let ending = one_command(argv, resume);
    report_timing();
    events::end(ending);
    ending
}

/// How the agent `dla` starts is started again after herdr restarts, re-exported
/// for [`run_resumable`]'s one caller.
pub use devlaunch_core::clients::AgentResume;

/// The command itself, between the timing summary's two ends.
fn one_command(argv: &[String], resume: Option<AgentResume>) -> i32 {
    // Before the command runs and before anything is parsed into: `dl --help` must
    // not pay for a refresh it has no use for, and the predicate is a pure
    // function of argv for exactly that reason. Asked here rather than after the
    // parse because Python asks it there too — a command line dl goes on to refuse
    // has still warmed the cache.
    let wanted =
        completion_cache::wants_startup_cache_refresh(&cli::argv_without_value_flags(argv));

    // One process, one cache directory, and one background refresh. Both are
    // resolved out here rather than per command: two halves of one run that
    // resolved the cache separately could disagree about where it is, and two
    // `Refresh` values would spawn the child Python's process-wide latch spawns
    // once.
    let updater = session::self_invocation();
    match session::cache_dir() {
        Ok(cache) => {
            let cache_path = completion_cache::cache_path(&cache);
            let mut refresh = Refresh::new(&updater, &cache_path);
            if wanted {
                // Nothing is printed either way: a refresh nobody asked to see is
                // not news, and a child that could not be started costs
                // completions their freshness and nothing else.
                refresh.ask(&ProcessRunner, RefreshReason::IfStale);
            }
            match command_line(argv) {
                Err(ending) => ending,
                Ok(command) => {
                    commands::dispatch(&ProcessRunner, &cache, &mut refresh, command, resume).code()
                }
            }
        }
        // No home directory and no `XDG_CACHE_HOME`: there is nowhere to warm and
        // nowhere to run most commands against, so the parse still happens (a
        // usage error is still a usage error) and the command says why.
        Err(_) => match command_line(argv) {
            Err(ending) => ending,
            Ok(command) => commands::without_a_cache_directory(command).code(),
        },
    }
}

/// The command this argv asks for, or the exit code the refusal already printed.
fn command_line(argv: &[String]) -> Result<cli::Command, i32> {
    // The program name clap wants at argv[0] is written here rather than taken from
    // the process: for `dla` the process is `dla`, and the usage line a refused `dl`
    // command line prints has to name the grammar it was refused by.
    let words = std::iter::once("dl".to_owned()).chain(argv.iter().cloned());
    let parsed = match <cli::Cli as clap::Parser>::try_parse_from(words) {
        Ok(parsed) => parsed,
        Err(usage) => {
            // clap's own exit codes: 0 when it printed help or a version, 2 for a
            // usage error. Printed through clap so `--help` reaches stdout and an
            // error reaches stderr, and handled here rather than by clap's
            // `parse()` so the timing summary still lands.
            let _ = usage.print();
            return Err(usage.exit_code());
        }
    };
    if let Some(flag) = parsed.misplaced_setup_modifier() {
        // A usage error in clap's own words and with clap's exit 2, because it is
        // the refusal `requires` was meant to make (see the method).
        let usage = <cli::Cli as clap::CommandFactory>::command().error(
            clap::error::ErrorKind::MissingRequiredArgument,
            format!("{flag} can only be used with --herdr-setup"),
        );
        let _ = usage.print();
        return Err(usage.exit_code());
    }
    cli::resolve(parsed, argv).map_err(|grammar| {
        eprintln!("{}", grammar_refusal(&grammar));
        // Python's `logging.error(...); return 1` for every shape it refused after
        // parsing. Deliberately not clap's 2: these are the refusals Python also
        // made, and they keep its code.
        commands::Ending::Refused.code()
    })
}

/// What a command line clap accepted but `dl` could not make a command of.
///
/// The two Python also refused keep Python's words, because they are the ones a
/// user has seen and a script may match on.
fn grammar_refusal(refused: &cli::GrammarError) -> String {
    use devlaunch_core::domain::spec::DevcontainerRefError;

    match refused {
        cli::GrammarError::UnknownVerb { target, word } => {
            format!("Unknown command '{word}'. Use 'dl {target} -- {word}' to run a shell command.")
        }
        // Both halves of the collision that retired the word, because a person who
        // typed one of them was reaching for one of the two and the sentence cannot
        // tell which. Divergence row 31.
        cli::GrammarError::RetiredVerb(retired) => format!(
            "'{}' is no longer a workspace verb. Use 'dl <workspace> {}' to delete a \
             workspace, or 'dl --prune' to remove the clone directories no workspace \
             opens any more.",
            retired.word(),
            retired.instead()
        ),
        // Divergence row 32. Each names the spelling that replaced it, because both
        // moved on account of `--rm` changing meaning and neither person typing one
        // can be assumed to know that yet.
        cli::GrammarError::RetiredFlag(cli::RetiredFlag::Stop) => {
            "--stop is no longer a flag: the flag spellings now modify a session \
             (--rm deletes the workspace once one ends) rather than name a verb. Use \
             'dl <workspace> stop' to stop a workspace."
                .to_owned()
        }
        cli::GrammarError::RetiredFlag(cli::RetiredFlag::Autorm) => {
            "--autorm is now spelled --rm: 'dl <workspace> --rm' opens the workspace and \
             deletes it when the session ends, the way 'docker run --rm' does. Use \
             'dl <workspace> rm' to delete one now."
                .to_owned()
        }
        cli::GrammarError::TabTakesNoWorkspace => format!(
            "{} takes no workspace: it removes the workspace this herdr tab is named after. \
             Use 'dl <workspace> rm' to name one.",
            cli::REMOVE_THIS_TAB
        ),
        cli::GrammarError::TargetNotAllowed { command } => {
            format!("{command} takes no workspace: it is not a workspace command.")
        }
        cli::GrammarError::ModifierNotAllowed { modifier, command } => {
            format!("{modifier} means nothing for {command}.")
        }
        cli::GrammarError::CommandNotAllowed { verb } => format!(
            "A shell command can only be run by 'dl <workspace> -- <command>', not with \
             '{verb}'."
        ),
        cli::GrammarError::DevcontainerNotAllowed { command } => {
            format!("--devcontainer means nothing for {command}: it opens no workspace.")
        }
        cli::GrammarError::ClaudeProfileNotAllowed { command } => {
            format!("--claude-profile means nothing for {command}: it forwards no Claude login.")
        }
        cli::GrammarError::FromNotAllowed { command } => {
            format!("--from means nothing for {command}: it opens no workspace.")
        }
        cli::GrammarError::FromNeedsATarget => "--from needs a workspace spec that names the new \
             branch: the picker lists only workspaces that exist, and those have their branch \
             already."
            .to_owned(),
        // The two forms it *does* apply to are named, and so is what to type to
        // delete a workspace now: somebody who reached for `--rm` on another verb
        // wants the workspace gone at some point, and this sentence is where they
        // find out when. Deliberately no claim about *why* the verb refuses —
        // `restart`, `recreate` and `reset` do hand over a session, and the reason
        // they are out is that `--rm` is defined for the throwaway workspace rather
        // than as a modifier on every verb that ends in a shell.
        //
        // It has to read correctly for `command` = `rm`, which `dl <ws> rm --rm`
        // reaches, and it does: the flag is not the verb, and the verb alone is
        // already the answer the sentence points at.
        cli::GrammarError::RmNotAllowed { command } => format!(
            "--rm deletes the workspace when a session ends, so it applies to \
             'dl <workspace>' and 'dl <workspace> -- <command>', not to '{command}'. Use \
             'dl <workspace> rm' to delete a workspace now."
        ),
        cli::GrammarError::RmForced => {
            "--force does not apply to --rm: a removal that waits for the session always \
             stops at work that is nowhere else, which is what makes it safe to leave on a \
             line you recall. Use 'dl <workspace> rm --force' to delete one despite it."
                .to_owned()
        }
        cli::GrammarError::HerdrEnvUsage => {
            "use --herdr-env set KEY=VALUE, unset KEY, profile NAME, show, or clear".to_owned()
        }
        cli::GrammarError::Devcontainer {
            raw,
            why: DevcontainerRefError::Missing,
        } => {
            let _ = raw;
            "--devcontainer requires a variant name or path".to_owned()
        }
        cli::GrammarError::Devcontainer {
            raw,
            why: DevcontainerRefError::FlagLike,
        } => format!(
            "--devcontainer needs a value, got the flag {}",
            render::python_repr(raw)
        ),
    }
}

/// Write the timing summary, if `DEVLAUNCH_TIMING` asked for one.
///
/// stderr, because stdout is parsed by the completion machinery (`--repos`,
/// `--completion-data`) and by `wf` (`--ls --json`).
fn report_timing() {
    if let Some(report) = timing::emit() {
        for line in report.lines() {
            eprintln!("{line}");
        }
    }
}

#[cfg(test)]
mod build_marker {
    //! What [`BUILD_MARKER`] is, asserted once per build rather than once.
    //!
    //! The two cases cannot both be compiled at once — the marker is a `cfg`, so a
    //! single build has exactly one value — and that is the point: the ordinary
    //! `cargo test` the gate runs proves the released half, and `./dev.sh`'s
    //! feature-on build proves the other. Neither half is asserted by a test that
    //! could not have failed.

    use super::{BUILD_MARKER, VERSION};

    #[test]
    #[cfg(not(feature = "dev-build"))]
    fn a_released_build_appends_nothing() {
        assert_eq!(
            BUILD_MARKER, "",
            "a build without `dev-build` is what ships, and it must print the bare version"
        );
    }

    #[test]
    #[cfg(feature = "dev-build")]
    fn a_working_tree_build_says_which_build_it_is() {
        assert_eq!(
            BUILD_MARKER, "-dev",
            "`./dev.sh` builds with `dev-build` so that `dl-next --version` differs from `dl`'s"
        );
    }

    #[test]
    fn the_version_itself_never_carries_a_marker() {
        // Otherwise the two could be conflated: a `-dev` written into
        // `rust/Cargo.toml` would mark every released artifact, and the assertion
        // above it would still pass.
        assert!(
            !VERSION.contains("-dev"),
            "the marker is the build's, not the version's; `rust/Cargo.toml` says {VERSION:?}"
        );
    }
}

#[cfg(test)]
mod drained_signals {
    //! A guard on the handled-signal set, and the honest limit of what it buys.
    //!
    //! Each signal's *behaviour* is proved at the binary boundary by
    //! `INHERITED_IGNORE` in `dl/tests/interrupt.rs` — which is a second,
    //! independent list. It has to be: an integration test is a separate crate, so
    //! it cannot see [`DRAINED`] at all (measured: `constant DRAINED is private`),
    //! and giving it sight would mean `pub`-ing an implementation detail of a crate
    //! whose surface is deliberately small. So nothing can machine-check that the
    //! two lists *agree*.
    //!
    //! What this guard buys instead is that the set cannot be extended in
    //! **silence**: a fourth signal added to [`DRAINED`] fails the assertion below,
    //! and the failure names the file whose table has to grow with it. That is the
    //! whole claim — "cannot be added without being told what else to edit", not
    //! "cannot disagree".
    //!
    //! What still slips through, said plainly so nobody reads more into it: an
    //! author who edits this expectation *and* [`DRAINED`] together and still leaves
    //! the boundary table alone. That is a deliberate act rather than an oversight —
    //! the class of mistake a tripwire cannot catch and review can — and accepting
    //! it is what keeps this at four lines instead of a `pub`.

    use super::{DRAINED, InheritedIgnore};

    #[test]
    fn the_handled_set_cannot_grow_without_the_boundary_table_growing_too() {
        let held: Vec<(libc::c_int, bool)> = DRAINED
            .iter()
            .map(|(signal, inherited)| (*signal, matches!(inherited, InheritedIgnore::Wins)))
            .collect();
        assert_eq!(
            held,
            vec![
                (libc::SIGINT, false),
                (libc::SIGTERM, true),
                (libc::SIGHUP, true),
            ],
            "the handled signals changed. Add or remove the matching row in \
             `INHERITED_IGNORE` in `dl/tests/interrupt.rs`, which proves each \
             one's behaviour at the binary boundary, and only then update this \
             expectation."
        );
    }
}

#[cfg(test)]
mod early_name_tests {
    use std::path::Path;

    use super::early_name;

    /// A cache directory with nothing recorded in it.
    ///
    /// Every row of the table but one is read off the spec text and opens no file,
    /// and passing this is what says so: `MetadataStorage::look` on a path that is
    /// not there creates nothing, reports nothing and answers with an empty store,
    /// so a case that passes it is asserting the syntactic answer and only that.
    /// The row that does read the records is `recorded_label_in`'s, and
    /// `devlaunch-core` owns the test of what it derives; what reaches a real
    /// record through this function is watched on a pty in
    /// `dla/tests/interactive.rs`.
    fn no_records() -> &'static Path {
        Path::new("/nonexistent/devlaunch-cache")
    }

    #[test]
    fn a_triple_is_named_the_way_the_launch_will_name_it() {
        // The row that has to be exact, because it is the common one and because a
        // name the launch then changes is a tab that flickers. `repo@ref`, which is
        // `WorkspaceId::label`, which is what `Placement::title` carries.
        assert_eq!(
            early_name("blooop/rocker@nb1", no_records()).as_deref(),
            Some("rocker@nb1")
        );
        assert_eq!(
            early_name("blooop/devlaunch@main", no_records()).as_deref(),
            Some("devlaunch@main")
        );
        // A branch with a slash keeps it here too, since this is the same
        // `WorkspaceId::label` the launch calls. A name derived some other way would
        // show up as the tab changing from `devlaunch@feature-auth` to
        // `devlaunch@feature/auth` a few seconds in.
        assert_eq!(
            early_name("blooop/devlaunch@feature/auth", no_records()).as_deref(),
            Some("devlaunch@feature/auth")
        );
        assert_eq!(
            early_name(
                "https://github.com/blooop/devlaunch/tree/feature/auth",
                no_records()
            ),
            early_name("blooop/devlaunch@feature/auth", no_records())
        );
        // Measured on live herdr 0.8.2: `dla blooop/rocker@nb1` named the tab
        // `rocker@nb1` during the editor and the launch afterwards named it
        // `rocker@nb1` again, so nothing moved.
    }

    #[test]
    fn a_repo_with_no_ref_is_named_the_repo_and_the_launch_adds_the_branch() {
        // The row where the two deliberately differ. Deriving the label needs the
        // default branch, which needs a record or a `git ls-remote`, and the editor
        // opens in front of both. Measured: the tab read `rocker` for the whole
        // editor window and `rocker@main` within 6s of the prompt being submitted.
        assert_eq!(
            early_name("blooop/rocker", no_records()).as_deref(),
            Some("rocker")
        );
    }

    #[test]
    fn an_existing_workspace_name_no_record_answers_for_is_its_own_name() {
        // What the launch's bare-name arm does when the records have nothing to say
        // either (`Launch::recognised_title` ends `.unwrap_or_else(|| id)`), so the
        // two agree here as well as on the row where a record does answer.
        assert_eq!(
            early_name("rocker-nb1-pjke", no_records()).as_deref(),
            Some("rocker-nb1-pjke")
        );
    }

    #[test]
    fn nothing_is_said_for_a_spec_whose_name_only_resolution_knows() {
        // `plan` calls these `Creatable`: a path is named after the directory devpod
        // resolves and a source URL after an id derived from the source, neither of
        // which is in the spec text. Saying nothing leaves the tab as it was, which
        // is what happened before this existed.
        for spec in [
            "./somewhere",
            "/abs/path",
            "~/under-home",
            "github.com/blooop/rocker",
            "https://github.com/blooop/rocker.git",
        ] {
            assert_eq!(early_name(spec, no_records()), None, "{spec}");
        }
    }

    #[test]
    fn plans_fallback_arm_is_named_whatever_the_launch_would_call_it() {
        // The arm is wider than "a workspace name", because it is `plan`'s fallback:
        // anything that is not a triple, a path or a git source lands here, a
        // mistyped triple included. `plan` does not validate it and neither does
        // this, deliberately -- `Plan::Existing { name }` is what the launch titles
        // the workspace, so passing it through is the only answer that agrees.
        //
        // What that costs is a label in front of a launch that then finds no such
        // workspace, and herdr persists `custom_name`, so it stays until the next
        // launch in that tab. Gating it would need core's `is_safe_name`, which is
        // `pub(crate)`; a second copy of the rule here is the thing this tree
        // refuses everywhere else, and the harm is a tab label after a typo.
        for spec in [
            "rocker-nb1-pjke",
            "git@github.com:blooop/rocker.git",
            "blooop/rocker@",
            "blooop/rocker@my branch",
        ] {
            assert_eq!(
                early_name(spec, no_records()).as_deref(),
                Some(spec),
                "{spec}"
            );
        }
    }

    #[test]
    fn a_spec_the_launch_will_refuse_is_not_named() {
        // `plan` is the parse boundary: it refuses an owner or repo that is not a
        // safe git name before anything builds a path out of them, and `x/..`
        // resolving to the repos directory itself is the reason it is there. Naming
        // from in front of that boundary put `..` and `-weird` on a tab for a launch
        // that then failed with `UnsafeName`, and herdr persists `custom_name`, so
        // the bogus label outlived the launch that never happened.
        for spec in [
            "blooop/..",
            "blooop/.",
            "blooop/-weird",
            "blooop/rocker@../../etc",
        ] {
            assert_eq!(early_name(spec, no_records()), None, "{spec}");
        }
    }

    #[test]
    fn a_pull_request_reference_is_not_named_before_it_is_looked_up() {
        // Only `flows::pull_request` knows which branch these are, and it runs
        // inside the launch. `blooop/devlaunch@#579` would otherwise reach
        // `Plan::Existing` and label the tab with the reference itself.
        for spec in [
            "blooop/devlaunch@#579",
            "blooop/devlaunch@https://github.com/blooop/devlaunch/pull/579",
            "https://github.com/blooop/devlaunch/pull/579",
            "github.com/blooop/devlaunch/pull/579",
        ] {
            assert_eq!(early_name(spec, no_records()), None, "{spec}");
        }
    }

    #[test]
    fn a_repo_with_no_ref_is_rendered_the_way_the_launch_renders_it() {
        // The launch reaches this row through `WorkspaceId::label`, whose repo part
        // is `slug(repo)`. The raw repo is not that: it keeps the case, the dots and
        // the underscores, so the early name and the launch's disagreed in more than
        // the branch suffix this row is meant to be missing.
        assert_eq!(
            early_name("blooop/Rocker.git", no_records()).as_deref(),
            Some("rocker-git")
        );
        assert_eq!(
            early_name("blooop/my_repo", no_records()).as_deref(),
            Some("my-repo")
        );
        // And capped, which nothing downstream does: `sanitize_title` filters
        // control characters and trims, and has no opinion about length, so an
        // uncapped repo reached the escape and the tab label at whatever width the
        // spec was typed at.
        let long =
            early_name(&format!("blooop/{}", "z".repeat(200)), no_records()).expect("a name");
        assert!(long.len() <= 47, "uncapped at {} chars", long.len());
    }

    #[test]
    fn a_triple_no_workspace_id_can_be_built_from_is_not_named() {
        // `WorkspaceId::new` is the parse boundary that refuses an unsafe owner, repo
        // or ref. A spec it rejects must not be named from here either: the launch
        // will refuse it, and a tab named after something that never launched is
        // worse than a tab left alone.
        assert_eq!(early_name("blooop/rocker@../../etc", no_records()), None);
    }
}
