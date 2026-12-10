//! Opening a workspace: from a spec on the command line to a session in a
//! container.
//!
//! Ported from the launch half of `dl.py` — `workspace_up`, `workspace_ssh`,
//! `attach_workspace`, `dotfiles_update`, `get_context_options`,
//! `_pixi_cache_up_args`, `_launch_lock_path` and the spec-resolution and
//! fast-attach arms of `_run_cli`. See docs/rust-rewrite-plan.md (M7). This is
//! the one flow the plan calls *designed fresh* rather than ported shape-first:
//! `dl.py` spreads it over a 300-line `if` chain in `_run_cli` plus four helpers
//! that pass each other tuples, and what it is actually made of is four stages.
//!
//! # Four stages, and each one's outcome is what the next matches on
//!
//! ```text
//!   spec  ──plan──▶  Plan  ──resolve──▶  Resolution  ──prepare──▶  Placement
//!                                                                      │
//!                                             ┌────────up─────────────-┘
//!                                             ▼
//!                                        UpOutcome  ──attach──▶  Session
//! ```
//!
//! - [`plan`] classifies the spec. Pure, and the only place that decides whether
//!   a launch *could* be cold.
//! - [`resolve_triple`] asks devpod which workspace a triple is, and answers
//!   [`Resolution`]: `Warm` when devpod knows it, `Cold` when it does not. The
//!   warm arm carries a [`Placement`] and has read no `metadata.json` — that is
//!   devlaunch#145, and here it is a property of the signature rather than a
//!   promise in a docstring (see [`ColdMachinery`]).
//! - [`prepare`] is the cold arm's host-side work, delegated whole to
//!   [`WorkspaceCloneManager::prepare_cold`] (one repo lock for the clone, the
//!   fetch, the branch and the workspace clone — devlaunch#200).
//! - [`workspace_up`] is `devpod up`, serialized against a sibling launch of the
//!   same workspace on a per-workspace lock.
//! - [`attach_workspace`] hands the workspace over: one round trip, and it is the
//!   session.
//!
//! # What the sums buy over `dl.py`'s tuples
//!
//! `_run_cli` carries four correlated locals — `workspace_spec`, `workspace_id`,
//! `custom_id`, `known_state` — and reads the fast-attach condition off two of
//! them (`custom_id is None and known_state == "Running"`). Three of the sixteen
//! combinations are meaningful; the rest are unreachable only because three
//! separate arms happen to fill them consistently. [`Placement`] is those three
//! combinations and nothing else, so "is this launch warm" is a question about
//! one value.
//!
//! Same for the `up` request. Python takes `workspace_id`, `workspace_identity`,
//! `recreate: bool` and `reset: bool`; `Naming` is the three shapes the first
//! two are ever in (and makes "an `--id` with no identity" unrepresentable), and
//! [`Rebuild`] is a sum so `--recreate --reset` cannot be asked for at once.
//!
//! # Nothing here prints
//!
//! Every `logging.*` call and every `print` on this path is an arm of
//! [`LaunchNotice`] carrying exactly what that line interpolated; the words, the
//! levels and the exit codes are the `dl` binary's (#251 §5). The one thing that
//! *is* a string here is a remote payload — `bash -lc <quoted>` — because those
//! bytes are a contract with a shell rather than prose for a person.

use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::clients::claude;
use crate::clients::codex;
use crate::clients::devpod::{
    self, Call, ContainerState, EnsureProviderFailed, ListingUnreadable, NotRun, Patience,
    ProviderRegistration,
};
use crate::clients::devpod_home::{CreateRecord, DevpodHome, create_record};
use crate::clients::docker;
use crate::clients::gh::{self, GhEvent, StagedToken, Token, TokenLookup};
use crate::clients::herdr;
use crate::clients::ssh;
use crate::domain::locks::{self, Contention, LockError};
use crate::domain::metadata::{MetadataStorage, stored_as};
use crate::domain::model::WorktreeInfo;
use crate::domain::spec::{self, DevcontainerPath, SpecIdentity, WorkspaceSpec};
use crate::domain::workspace_id::{
    NamePart, UnsafeName, WorkspaceId, identity_of, path_workspace_id, validate_ref_name,
};
use crate::domain::workspace_state::NonEmpty;
use crate::flows::agent_sessions;
use crate::flows::kept_copies::KeptCopies;
use crate::flows::kill;
use crate::flows::launch_locks::LaunchLocks;
use crate::flows::lifecycle::{
    self, KnownWorkspace, LifecycleNotice, Refresh, RefreshReason, StopOutcome,
};
use crate::flows::listing::CommandContext;
use crate::flows::orphan_containers::OrphanSweep;
use crate::flows::provision::verdict_cache::VerdictCache;
use crate::flows::provision::{
    self, ClaudeConfig, ClaudeMountFacts, DevpodMissing, HostLayout, PassOccasion, ProvisionEvent,
    Provisioning, Switches, ZellijSwitch,
};
use crate::flows::records::{self, Records, RecordsNotice, StartupError};
use crate::flows::repo_manager::CacheNotice;
use crate::flows::repo_manager::EnsureRepoError;
use crate::flows::session_manager;
use crate::flows::workspace_clone::{
    self, EnsureBranchError, PrepareColdError, WorkspaceCloneManager,
};
use crate::notices::{Notices, Wrapped};
use crate::runner::{EnvSpec, Exit, Heard, Runner};
use crate::shell;
use crate::timing;

// ===========================================================================
// the vocabulary the host is read through
// ===========================================================================

/// `DEVLAUNCH_DOTFILES_ON_ATTACH`: refresh the dotfiles before handing over an
/// interactive shell.
pub(crate) const DOTFILES_ON_ATTACH_VAR: &str = "DEVLAUNCH_DOTFILES_ON_ATTACH";

/// `DEVLAUNCH_ZELLIJ`: put `dl <spec> -- <cmd>` beside a zellij session (#242),
/// and — since #391 — put a zellij in the container for it to be beside.
///
/// Defined in [`provision`][crate::flows::provision] rather than here, because one
/// signal read in two places is one place too many: the same constant gates the
/// setup pass's zellij stage. This module is the reader that starts a session; that
/// one is the reader that makes sure there is something to start.
pub(crate) use crate::flows::provision::ZELLIJ_VAR;

/// The one session name every workspace uses.
///
/// One fixed name rather than one per workspace, because a zellij server lives
/// *inside* a container and dies with it: two workspaces cannot collide on this
/// name, since neither can see the other's sessions. That makes the name a
/// constant a human can type without looking it up, which is the whole of the
/// documented interface — `zellij -s devlaunch action new-pane -- <cmd>`.
pub(crate) const ZELLIJ_SESSION: &str = "devlaunch";

/// `DEVLAUNCH_NO_TITLE`: do not name the terminal after the workspace.
///
/// A "no" variable rather than an opt-in one, unlike [`ZELLIJ_VAR`], and the
/// asymmetry is the cost of being wrong. `DEVLAUNCH_ZELLIJ` installs a package into
/// a container and starts a session in it; this writes one escape sequence to a
/// stream that the next shell prompt overwrites anyway. Defaulting it on costs a
/// title nobody asked
/// for; defaulting it off costs everybody the feature.
pub(crate) const TITLE_DISABLE_VAR: &str = "DEVLAUNCH_NO_TITLE";

/// `HERDR_TAB_ID`: the herdr tab this process is running in, if it is.
///
/// herdr's own variable, not dl's, exported into every pane it spawns alongside
/// `HERDR_ENV`, `HERDR_PANE_ID` and `HERDR_WORKSPACE_ID`. Read rather than probed,
/// which is the whole reason this stage exists at all: [`TerminalTitle`] declines to
/// detect a multiplexer because detection costs a round trip, and this one costs an
/// environment lookup.
///
/// The tab id and not `HERDR_ENV`, because the id is what the rename is *addressed
/// to* — a pane with no tab id is a pane with nothing to name, whatever else it
/// says about itself.
pub(crate) const HERDR_TAB_VAR: &str = "HERDR_TAB_ID";

/// The variable a project's host-side `initializeCommand` reads to tell branch
/// workspaces apart; devpod gives the hook no workspace identity of its own (see
/// docs/devcontainer-projects.md).
pub(crate) const WORKSPACE_ID_VAR: &str = "DEVLAUNCH_WORKSPACE_ID";

/// What the opt-in refresh may spend before it gives up and hands over the shell.
///
/// Generous enough that a real `chezmoi update` plus `pixi global sync` finishes
/// inside it on a working remote, short enough that an unreachable one is a pause
/// rather than a hang. Not a knob: the failure it guards is already survivable —
/// the refresh is best-effort and the shell arrives either way.
pub(crate) const DOTFILES_ATTACH_TIMEOUT: Duration = Duration::from_secs(60);

/// How often a `devpod up` that has printed nothing is reported as still running.
///
/// Long enough that a launch which is talking never reaches it -- devpod's own
/// steps are seconds apart -- and short enough that the five minutes
/// devlaunch#576 measured read as ten lines rather than as none.
pub(crate) const UP_QUIET_REPORT: Duration = Duration::from_secs(30);

/// How long a cached copy of devpod's context options is believed.
pub(crate) const CONTEXT_OPTIONS_TTL: Duration = Duration::from_secs(3600);

/// Where the shared pixi package cache is bound inside a container, and the value
/// `PIXI_CACHE_DIR` takes there.
///
/// Outside every home directory, which devlaunch#240 measured the cost of getting
/// wrong: a bind target whose parent the image does not ship is created by the
/// runtime as root, so pointing this into `~/.cache` handed containers a
/// root-owned home cache. `/var/tmp` and not `/var/cache/devlaunch` on two
/// properties only a `1777` parent gives the leaf — nothing above it is invented,
/// and the path still works with nothing mounted on it, since devpod re-applies
/// `--workspace-env` on every `up` while a mount only lands at creation.
pub(crate) const PIXI_CACHE_TARGET: &str = "/var/tmp/devlaunch-pixi";

/// `$SSH_AUTH_SOCK`, OpenSSH's own name for the agent it would forward.
///
/// Named here rather than read as a literal for [`ssh::CONFIG_VAR`]'s reason: it
/// is somebody else's spelling, and one place to look for it is the whole of what
/// keeps a rename from becoming a silently shared master.
pub(crate) const SSH_AUTH_SOCK_VAR: &str = "SSH_AUTH_SOCK";

/// Everything on the host this flow reads, gathered once by the caller.
///
/// Values rather than reads of the process environment, so every decision below is
/// a function of its inputs — and so a test states the host it means instead of
/// mutating an environment the rest of the binary shares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Host {
    pub(crate) gh: gh::HostEnv,
    /// `DEVLAUNCH_NO_CLAUDE_TOKEN`, and any `CLAUDE_CODE_OAUTH_TOKEN` the host
    /// already exported. A host value like [`Host::gh`], read the same way.
    pub(crate) claude: claude::HostEnv,
    /// `DEVLAUNCH_NO_CODEX_TOKEN`, `CODEX_HOME`, and any `CODEX_ACCESS_TOKEN` the
    /// host already exported. A host value like [`Host::claude`], read the same way.
    pub(crate) codex: codex::HostEnv,
    /// `DEVLAUNCH_DOTFILES_ON_ATTACH`.
    pub(crate) dotfiles_on_attach: Option<String>,
    /// `DEVLAUNCH_ZELLIJ`.
    pub(crate) zellij: Option<String>,
    /// `DEVLAUNCH_HERDR`, and the four coordinates herdr exports into its own
    /// panes. A host value like [`Host::gh`], read the same way.
    pub(crate) herdr: herdr::HostEnv,
    /// `DEVLAUNCH_NO_TTY`.
    pub(crate) no_tty: Option<String>,
    /// `DEVLAUNCH_NO_TITLE`.
    pub(crate) no_title: Option<String>,
    /// `HERDR_TAB_ID`: the herdr tab to name, or `None` outside herdr.
    ///
    /// Beside `no_title` rather than inside it because it answers a different
    /// question: `no_title` is whether to name anything, this is whether there is a
    /// tab to name as well as a pane. Both are read by [`naming_gate`]'s two
    /// callers — see [`HerdrTabRename`].
    pub(crate) herdr_tab_id: Option<String>,
    /// `HERDR_BIN_PATH`: which herdr to ask, falling back to `PATH`.
    pub(crate) herdr_bin: Option<String>,
    /// argv\[0\] as this process was started: the `dl` a resume line names
    /// ([`herdr::restore_program`]). `None` reads as the released `dl`.
    pub(crate) invoked_as: Option<String>,
    /// How the agent this launch starts is started again after herdr restarts,
    /// when the caller knows. Not read from the environment: `dla` knows it because
    /// it wrote the agent's line, and hands it over with [`Self::with_agent_resume`].
    pub(crate) agent_resume: Option<herdr::AgentResume>,
    pub(crate) stdin_tty: bool,
    pub(crate) stdout_tty: bool,
    /// Whether stderr is a terminal, which is the stream the title is written to
    /// and so the only one whose tty-ness decides whether to write it. Tracked
    /// apart from `stdout_tty` because the two genuinely differ, and the
    /// difference is a case worth serving: `dl <ws> -- make test > log` has
    /// redirected stdout and still has a terminal to name.
    pub(crate) stderr_tty: bool,
    /// `$DEVPOD_SSH_CONFIG`, which `devpod up` takes `--ssh-config`'s default
    /// from — so it names the file devpod publishes its host aliases into, and
    /// the only one it publishes them into.
    pub(crate) devpod_ssh_config: Option<String>,
    /// `$SSH_AUTH_SOCK`: the agent this run would forward.
    ///
    /// Read for one purpose, and it is not a flag — it goes into the identity of
    /// the ssh control socket. A reused master forwards whichever agent opened it
    /// and ignores the later client's, so two runs with different agents must not
    /// find one another's master (devlaunch#389).
    pub(crate) ssh_auth_sock: Option<String>,
    /// The home directory, which holds the `~/.ssh/config` devpod falls back to
    /// and expands a `~/` in any of the paths above. `None` on a machine with no
    /// home directory; `dl` still runs there when `XDG_CACHE_HOME` is set, and
    /// then there is no ssh config for it to look in at all.
    pub(crate) home: Option<PathBuf>,
    /// Where named Claude profiles live, if this machine resolves one.
    ///
    /// Resolved once by the caller, as [`Self::cache_dir`] is and for the same reason:
    /// resolving it can fail on a machine that names no home directory, and a second
    /// answer computed further down could disagree with the first. `None` is that
    /// machine, and a launch that named a profile there refuses rather than falling
    /// back to the unnamed credential.
    ///
    /// **Under the config home, never the cache**
    /// ([`crate::domain::xdg::claude_profiles_root`]): `--purge` deletes the cache
    /// entire, and a login is not a cache.
    pub(crate) claude_profiles_root: Option<PathBuf>,
    /// The unnamed login's own configuration directory: `$CLAUDE_CONFIG_DIR`, else
    /// `$HOME/.claude`, else `None` on a host that names neither.
    ///
    /// Carried for [`Self::claude_profiles_root`]'s reason: the decision that reads
    /// it ([`ClaudeProfileMount::ensure`]) is then a function of this struct, so a
    /// test states the machine it means instead of mutating an environment every
    /// other test in the binary shares.
    ///
    /// It exists so `--claude-profile default` binds this directory exactly as a
    /// named profile binds its own, rather than binding nothing: without a bind
    /// there is no `CLAUDE_CONFIG_DIR` in the container, so Claude Code looks for
    /// the user's `CLAUDE.md`, agents, skills, hooks and commands under a container
    /// `$HOME` that has none of them, and a workspace opened on `default` runs with
    /// no instructions and says nothing about it.
    pub(crate) claude_config_dir: Option<PathBuf>,
    /// Everything devlaunch stores: the launch locks, the shared pixi cache and
    /// the context-options cache all hang off this.
    pub(crate) cache_dir: PathBuf,
    /// devpod's own home, whose `config.yaml` mtime expires the options cache.
    pub(crate) devpod_home: Option<DevpodHome>,
    /// Where a create's `devpod up --fallback-image` comes from (devlaunch#706).
    pub(crate) fallback_image: FallbackImage,
}

/// Where a create's `devpod up --fallback-image` comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FallbackImage {
    /// No flag: devpod's own fallback.
    #[default]
    DevpodOwn,
    /// `[worktree] fallback_image`, read from `config.toml` at the create and not
    /// before, so a launch that creates nothing reads no config (devlaunch#145).
    FromConfig,
}

impl FallbackImage {
    /// The image to hand devpod.
    ///
    /// A `config.toml` that cannot be read gives the default image. The clone path
    /// has already refused on such a file by the time it creates, but a path-spec
    /// create opens no records and goes ahead on the default without a word.
    fn resolve(self) -> Option<String> {
        match self {
            Self::DevpodOwn => None,
            Self::FromConfig => {
                crate::domain::config::worktree_config()
                    .map(|(config, _)| config)
                    .unwrap_or_else(|_| crate::domain::config::WorktreeConfig::defaults())
                    .fallback_image
            }
        }
    }

    /// The image for an `up` named `naming`: a create's only.
    fn for_up(self, naming: Naming<'_>) -> Option<String> {
        naming.create_as().and_then(|_| self.resolve())
    }
}

impl Host {
    /// devlaunch's copies of what devpod substituted, under this host's cache.
    ///
    /// Derived here rather than carried as a field, so the store and everything
    /// else the cache holds cannot be pointed at two different directories: there
    /// is one `cache_dir` and this is a view of it.
    pub(crate) fn kept_copies(&self) -> KeptCopies {
        KeptCopies::under(&self.cache_dir)
    }
}

impl Host {
    /// The host this process is running on, with `cache_dir` supplied.
    ///
    /// The cache directory is a parameter because resolving it can fail (no home
    /// directory) and the binary has already had to resolve it for everything
    /// else; a second answer here could disagree with the first.
    pub fn from_process(cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            gh: gh::HostEnv::from_process(),
            claude: claude::HostEnv::from_process(),
            dotfiles_on_attach: crate::osext::env_str(DOTFILES_ON_ATTACH_VAR),
            zellij: crate::osext::env_str(ZELLIJ_VAR),
            herdr: herdr::HostEnv::from_process(),
            no_tty: crate::osext::env_str(ssh::DISABLE_VAR),
            no_title: crate::osext::env_str(TITLE_DISABLE_VAR),
            herdr_tab_id: crate::osext::env_str(HERDR_TAB_VAR),
            herdr_bin: herdr::binary_from_process(),
            invoked_as: std::env::args().next(),
            agent_resume: None,
            stdin_tty: is_a_terminal(libc::STDIN_FILENO),
            stdout_tty: is_a_terminal(libc::STDOUT_FILENO),
            stderr_tty: is_a_terminal(libc::STDERR_FILENO),
            devpod_ssh_config: crate::osext::env_str(ssh::CONFIG_VAR),
            ssh_auth_sock: crate::osext::env_str(SSH_AUTH_SOCK_VAR),
            home: crate::osext::home_dir(),
            codex: codex::HostEnv::from_process(),
            claude_profiles_root: crate::domain::xdg::claude_profiles_root().ok(),
            claude_config_dir: claude::unnamed_config_dir_from_process(),
            cache_dir: cache_dir.into(),
            devpod_home: DevpodHome::locate(),
            fallback_image: FallbackImage::FromConfig,
        }
    }

    /// Name the Claude profile this run forwards, if one was typed.
    ///
    /// A builder rather than a parameter on [`Self::from_process`], so adding it does
    /// not move that signature, and so a caller with nothing to say passes nothing.
    /// The value is not validated here: [`crate::clients::claude`] owns that check and
    /// owns the refusal, which keeps one boundary rather than two.
    #[must_use]
    pub fn with_claude_profile(mut self, profile: Option<String>) -> Self {
        self.claude.profile = profile;
        self
    }

    /// Say how the agent this run starts is started again after herdr restarts.
    ///
    /// A builder for [`Self::with_claude_profile`]'s reason. Read only by a launch
    /// running a command in a herdr pane, which reports it so that a restored pane
    /// comes back into the agent's own session (`clients::herdr::AgentResume`).
    #[must_use]
    pub fn with_agent_resume(mut self, resume: Option<herdr::AgentResume>) -> Self {
        self.agent_resume = resume;
        self
    }

    /// The launch locks under this host's cache.
    ///
    /// Derived here rather than carried as a field, for [`Host::kept_copies`]'s
    /// reason: there is one `cache_dir` and this is a view of it.
    pub(crate) fn launch_locks(&self) -> LaunchLocks {
        LaunchLocks::under(&self.cache_dir)
    }

    /// The lock two `up`s of one workspace serialize on.
    pub(crate) fn launch_lock_path(&self, workspace_id: &str) -> PathBuf {
        self.launch_locks().path_for(workspace_id)
    }

    /// Where this host's ssh control sockets live.
    ///
    /// Under the cache dir, so it follows `XDG_CACHE_HOME` like the rest of dl's
    /// storage: a scratch run gets scratch sockets, and `dl --purge` takes them
    /// away with everything else. Losing them costs the next trip its ~2s and
    /// nothing more, which is what makes that correct by construction.
    pub(crate) fn ssh_control_dir(&self) -> PathBuf {
        self.cache_dir.join(ssh::CONTROL_DIR)
    }

    /// The host directory containers share their downloaded pixi packages through.
    ///
    /// Under devlaunch's own cache dir, so it follows `XDG_CACHE_HOME` like the
    /// rest of dl's storage and `dl --purge` takes it away with everything else —
    /// correct by construction, because this is a pure cache and the worst a
    /// deletion costs is the next container's downloads.
    pub(crate) fn pixi_cache_source(&self) -> PathBuf {
        self.cache_dir.join("pixi")
    }

    /// The socket `dl` names to devpod when the host has no agent to forward.
    ///
    /// Under the cache dir like the control sockets, so `XDG_CACHE_HOME` scopes it
    /// and `--purge` clears it. One per host rather than one per workspace: it
    /// carries no state and every launch that needs it needs the same thing.
    ///
    /// Inside its own [`AGENT_SOCKET_DIR_NAME`] subdirectory rather than sitting
    /// directly in the cache root: see the doc on the free function
    /// `absent_agent_socket` for why that directory, and not the socket, is what
    /// this fix is actually about.
    pub(crate) fn absent_agent_socket(&self) -> PathBuf {
        self.cache_dir
            .join(AGENT_SOCKET_DIR_NAME)
            .join(AGENT_SOCKET_FILE_NAME)
    }

    /// Where the answer to `devpod context options` is remembered between runs.
    pub(crate) fn context_options_cache(&self) -> PathBuf {
        self.cache_dir.join("context-options.json")
    }

    /// devpod's own config file, which holds every context and its options.
    pub(crate) fn devpod_config(&self) -> Option<PathBuf> {
        self.devpod_home.as_ref().map(DevpodHome::config)
    }

    /// The ssh config `devpod up` publishes this host's aliases into.
    ///
    /// `options` is the answer dl has **already** cached. Two of devpod's four
    /// candidate paths are context options, and asking devpod for them costs
    /// 0.4-0.7s (devlaunch#393) — more than the pty transport this decides on
    /// saves. A cache miss reads as "devpod's own defaults", which is what dl
    /// assumed unconditionally before, so the miss is never worse than the bug
    /// this replaced.
    pub(crate) fn ssh_config(&self, options: &ContextOptions) -> Option<PathBuf> {
        ssh::config_path(ssh::ConfigSources {
            include_option: options.ssh_config_include_path(),
            env: self.devpod_ssh_config.as_deref(),
            path_option: options.ssh_config_path(),
            home: self.home.as_deref(),
        })
    }
}

fn is_a_terminal(descriptor: std::ffi::c_int) -> bool {
    // SAFETY: `isatty` reads one descriptor and returns a flag; "not a terminal"
    // and "no such descriptor" are the same answer to this question.
    unsafe { libc::isatty(descriptor) == 1 }
}

/// Python's `_FALSEY`: the values that mean "no" rather than "set, therefore yes".
///
/// `dl.py`, `tty_session.py` and `gh_auth.py` each keep their own copy, and so do
/// [`ssh::tty_disabled`] and [`gh::forwarding_disabled`]; the shape is
/// deliberately the same at all of them, because two escape hatches answering to
/// one shared constant are one edit away from becoming one escape hatch.
const FALSEY: [&str; 4] = ["", "0", "false", "no"];

/// Whether a `DEVLAUNCH_*` switch of this family is on.
///
/// Off unless switched on, and the default falls out of the reading rather than
/// needing to be stated: unset reads as the empty string, which is a denial.
fn switched_on(value: Option<&str>) -> bool {
    match value {
        None => false,
        Some(value) => !FALSEY.contains(&crate::osext::strip(value).to_lowercase().as_str()),
    }
}

// ===========================================================================
// the notices
// ===========================================================================

/// A stale workspace whose image devpod built, and devpod's tag for that image
/// could not be removed: a recreate would build the container from the older
/// image again. [`LaunchNotice::DerivedImageKept`] says it when the recreate
/// goes ahead; [`LaunchRefusal::DerivedImageKept`] when it does not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DerivedImageKept {
    pub workspace_id: String,
    /// devpod's tag for the image.
    pub image: String,
    /// Why the tag could not be removed.
    pub why: String,
}

/// Something the launch did that the `dl` binary may want to report.
///
/// One vocabulary for the whole flow, because a single launch produces notices
/// from every stage of it. Every arm is one `logging.*` call `dl.py` made,
/// carrying what that line interpolated and nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchNotice {
    // --- the shared pixi cache (dl.py `_pixi_cache_up_args`)
    /// The shared pixi cache could not be created, so each container downloads
    /// its own packages. A warning and not a debug line: the launch survives, but
    /// the degradation is invisible and permanent until the cache home is
    /// writable again.
    PixiCacheNotCreated { source: PathBuf, reason: String },
    /// `mkdir` reported success and the path is not a directory after all — an
    /// `exist_ok` hit on a plain file, or something deleting it between the two
    /// calls. Narrow, and honestly so.
    PixiCacheNotADirectory { source: PathBuf },

    // --- the launch lock (dl.py `workspace_up`)
    /// Another launch of this workspace holds the lock, and this one is about to
    /// wait. Handed over *before* the blocking acquisition, which is the only
    /// moment at which "this run is now waiting" can be reported at all.
    WaitingForSiblingLaunch { workspace_id: String },
    /// `devpod up` has printed nothing for this long and is still running.
    ///
    /// Said every [`UP_QUIET_REPORT`] while the silence lasts. The duration is
    /// measured from the last line devpod wrote on either stream, so it is the
    /// age of the step devpod is on and restarts when devpod moves to the next
    /// one. That restart is what tells a long step from a wedged one
    /// (devlaunch#576).
    UpHasGoneQuiet { quiet: Duration },
    /// The launch lock could not be taken, so this `up` is unserialized. Nothing
    /// worth failing a launch over: serialization guards a race that may not even
    /// be happening.
    LaunchLockUnavailable {
        workspace_id: String,
        reason: String,
    },
    /// The sibling this launch waited on had already brought the workspace up, so
    /// `devpod up` was not re-run.
    BroughtUpBySibling { workspace_id: String },

    // --- the devpod provider this `up` needs to exist
    //
    // Neither arm is a Python line. devpod ships with no provider registered and
    // devlaunch's install adds none, so the first `dl` on a fresh machine used to
    // die in `devpod up` with "no default provider found" -- devpod's words, naming
    // a concept the reader has not met and no command to fix it.
    /// devpod had no provider at all, so this `up` gave it one. Said rather than
    /// done in silence: it is a change to devpod's own configuration, made on the
    /// user's behalf, and it decides what every later `up` builds on.
    ProviderRegistered { name: String },
    /// The provider guard could not read devpod's provider list, or could not
    /// register one. A warning and not a refusal: the `up` below runs anyway and
    /// devpod's own diagnostics land on the user's terminal, which is exactly where
    /// this launch stood before the guard existed.
    ProviderGuardFailed(EnsureProviderFailed),

    // --- the ssh-agent this `up` forwards, when there is none to forward
    //
    // Not a Python line. A host with no agent exported -- a fresh desktop before
    // any dotfiles have run -- gives every workspace a container with no SSH key,
    // and nothing said so: the first sign was `git push` inside failing with
    // `Permission denied (publickey)` in a workspace that came up looking fine.
    // Said on the `up` and only on the `up`, beside the dotfiles line and for the
    // same reason: it is a claim about what this create was given.
    /// `SSH_AUTH_SOCK` is unset (`named: None`), or names a path that is not a
    /// socket (`named: Some(path)`), so no agent reaches this workspace. Two facts
    /// in one arm because the advice is the same and the second is rarer.
    NoSshAgent { named: Option<String> },

    // --- what a devcontainer.json asked of this machine and did not get
    //
    // Said from inside the `up`'s own output, as the lock line is, because that is
    // where devpod says it: the refusal arrives in the middle of a build log,
    // names no remedy, and is the last thing the reader sees before the launch
    // ends. dl adds the sentence and creates nothing -- a repo's manifest is the
    // repo's to satisfy, and `$HOME` is not dl's to write into on its behalf.
    /// A host path the repo's devcontainer mounts, which this machine does not
    /// have. devpod names it, so this carries it.
    MountSourceMissing { path: String },
    /// A mount whose source expanded to nothing: a `${localEnv:X}` the manifest
    /// binds and this host does not set. docker names no variable, so neither does
    /// this -- it says where to look instead.
    MountSourceEmpty,
    /// Containers an earlier incarnation of this workspace left behind, removed
    /// before the `up` so it does not trip over their fixed `container_name`.
    /// devpod held no record of the workspace, so nothing still owned them; see
    /// `flows::orphan_containers`.
    LeftoverContainersRemoved {
        workspace_id: String,
        names: NonEmpty<String>,
    },
    /// docker would not list containers, in its own words, so leftovers were not
    /// looked for. The `up` goes ahead, and will name the container it trips over.
    LeftoverContainersNotListed {
        workspace_id: String,
        reason: String,
    },
    /// Leftover containers docker would not remove, in its own words. The `up`
    /// goes ahead, and will name the container it trips over.
    LeftoverContainersNotRemoved {
        workspace_id: String,
        names: NonEmpty<String>,
        reason: String,
    },

    // --- the dotfiles this `up` asked devpod for (devlaunch#560)
    //
    // Neither arm is a Python line: dl read devpod's context, silently forwarded
    // two flags or silently omitted them, and there was no way from the terminal
    // to tell which had happened. That is what turned "the dotfiles never landed"
    // into a fortnight of three plausible causes and no observation to cut between
    // them. Said on the `up` and only on the `up`, because devpod installs
    // dotfiles when it *provisions* a container: an attach that runs no `up` is
    // making no claim about dotfiles either way, and a line there would suggest it
    // was.
    /// This `up` carried `--dotfiles` (and `--dotfiles-script`, when the context
    /// names one), from `devpod context options` and from nowhere else.
    DotfilesForwarded { url: String, script: Option<String> },
    /// devpod's context options name no dotfiles repository, so this `up` asked
    /// for none. Carries nothing: what is absent is the same absence for every
    /// workspace.
    DotfilesNotConfigured,

    // --- the token (gh_auth.py, memoized here)
    /// The host has no GitHub token to forward, and this is why. One per launch
    /// however often the token is asked for — see `HostToken`.
    NoGitHubToken(GhEvent),
    /// The token could not be written to the private file `devpod up` reads it
    /// from, so this workspace opens without a GitHub login. Python distinguishes
    /// "could not create" from "could not write"; `tempfile` does both in one
    /// call, so there is one arm.
    TokenNotStaged { reason: String },
    /// `--claude-profile` named an account and this session forwards no Claude login
    /// at all, because the container's config directory is not the host's to write
    /// into (or no pass has said whose it is).
    ///
    /// A warning rather than a refusal, because the not-forwarding is right: see
    /// `SessionContext::forwarded_claude`. What was wrong was doing it in silence. A
    /// named profile is an explicit instruction, so a launch that cannot carry it out
    /// says so once, here, rather than leaving the user to discover the account from
    /// inside the session. `dl <ws> stop` already prints the same courtesy for the
    /// same flag.
    ClaudeProfileNotForwarded { name: String },
    /// A named profile was bound in, the probe found the bind mounted and
    /// pointed at correctly -- but this container's own uid does not own the
    /// directory, so a refreshed credential has nowhere to land.
    ///
    /// Named for the cause devlaunch can actually see rather than the symptom:
    /// docker has no uid translation for a bind mount, so what ordinarily makes
    /// one writable is the devcontainer spec's `updateRemoteUserUID` (default
    /// `true` on Linux) rewriting the container's user to the host's uid at
    /// creation. A repo that sets it `false`, or pins `containerUser`/
    /// `remoteUser` to a fixed user, is what leaves these two uids apart --
    /// which is the file whoever reads this notice needs to go edit.
    ClaudeProfileMountUidMismatch {
        name: String,
        target: PathBuf,
        container_uid: u32,
        dir_uid: u32,
    },
    /// A named profile was bound in, and the container runs as root over a
    /// directory that root does not own.
    ///
    /// `[ -w ]` is always true for root, so [`Self::ClaudeProfileMountUidMismatch`]
    /// never fires here. But the first refresh rewrites the credential as
    /// `root:root 0600` on the host, and the host's own `claude` can then no
    /// longer read that profile.
    ClaudeProfileMountWrittenAsRoot {
        name: String,
        target: PathBuf,
        dir_uid: u32,
    },
    /// A named profile was bound in, but the probe found a *different* source
    /// mounted at the target than the one this launch asked to bind.
    ///
    /// The mount lands only at container creation, so a container created with
    /// one profile and later launched with `--claude-profile` naming a
    /// different one keeps the first, silently -- `devpod up` cannot land a new
    /// `--mount` on a container that already exists. `recreate` is what moves
    /// it.
    ClaudeProfileMountSwitched {
        name: String,
        requested: PathBuf,
        bound: PathBuf,
    },
    /// This launch named no `--claude-profile`, but the container still holds the
    /// profile bind of the launch that created it.
    ///
    /// A `--mount` lands only at creation and stays until `recreate`, so `claude`
    /// there still runs as the bound account. Without this notice a plain
    /// `dl <ws>` says nothing, and the user believes the flag no longer applies.
    /// `bound` is the source the probe found mounted, or `None` when the probe
    /// did not name it.
    ClaudeProfileStillBound { bound: Option<PathBuf> },
    /// A named profile was bound in as the container's Claude configuration.
    ///
    /// Said because attribution is the failure profiles exist to prevent: this is
    /// the account the agent in there will run as, and the operator asked for it
    /// by name several steps earlier. Said only when `request.naming` says this
    /// call is a create (see `up_under_stage`), because that is the one fact
    /// that tells whether the bind actually lands: devpod re-applies
    /// `--workspace-env` on every `up`, but a `--mount` lands only at creation,
    /// and `ClaudeProfileMount::ensure` alone cannot tell a create from a
    /// restart of a container that already exists.
    ///
    /// `extra_binds` names, in full, every host path a top-level dangling
    /// symlink in this profile also binds in, *read-only*
    /// (see `dangling_symlink_binds`). Those binds are the operator's own
    /// profile reaching outside itself, and a mount nobody is shown is the
    /// defect: this is the one place a launch says which host paths just
    /// became reachable from inside the container. `extra_binds_capped` is set
    /// when more such links existed than the cap allows -- the ones past the
    /// cap are not bound, and this is how that is said rather than left
    /// silent.
    ///
    /// `extra_binds_refused` is set when [`resolve_dangling_symlink_binds`]
    /// resolved no sibling-profiles root *at all* (no home directory, and no
    /// override) and so refused every top-level dangling link outright rather
    /// than emit any of them with no catastrophic-target check applied. Distinct
    /// from an empty `extra_binds` with this `false`, which means the walk ran
    /// and simply found nothing to bind -- this is how "refused" is told apart
    /// from "nothing to bind" rather than the two collapsing into the same
    /// silent empty list.
    ///
    /// `credential_bind` is the one dangling link `extra_binds` never carries:
    /// a top-level symlink literally named [`claude::CREDENTIALS_FILENAME`]
    /// that resolves outside the profile. It gets a bind of its own too, but
    /// read-write rather than read-only -- a refresh writes that file in
    /// place, and excluding it instead leaves a dangling link under the
    /// parent bind that `claude` finds no credential behind. `None` is the
    /// ordinary case, where the credential is a real file the parent bind
    /// already carries -- but it is not the *only* case: a top-level
    /// `.credentials.json` symlink whose resolved path is not valid UTF-8, or
    /// carries a `,` or `=` (the name is fixed at
    /// [`claude::CREDENTIALS_FILENAME`], so only the path can), whose bind
    /// would have landed past [`MAX_DANGLING_SYMLINK_BINDS`], or whose
    /// resolved target lands inside a sibling profile (or another
    /// catastrophic target), is refused by [`resolve_dangling_symlink_binds`]
    /// the same as any other entry and also reads back as `None` here, even
    /// though the credential is not, in any of those cases, a real file
    /// under the parent bind.
    ClaudeProfileBound {
        name: String,
        source: PathBuf,
        extra_binds: Vec<PathBuf>,
        extra_binds_capped: bool,
        extra_binds_refused: bool,
        credential_bind: Option<PathBuf>,
    },
    /// `--claude-profile default` resolved a source that would be catastrophic
    /// to bind whole -- `/`, `$HOME` itself, or the sibling-profiles root
    /// itself -- and refused rather than binding it.
    ///
    /// A named profile's source is always `<profiles_root>/<ProfileName>`
    /// ([`claude::profile_dir`]), never operator-controlled past the leaf, so
    /// it cannot land here. `default`'s source is [`Host::claude_config_dir`]
    /// taken verbatim, so nothing upstream of this check stops
    /// `CLAUDE_CONFIG_DIR=$HOME` (with a `~/.credentials.json` present) from
    /// reaching [`ClaudeProfileMount::Bound`] and mounting the whole home
    /// directory read-write. `claude` still runs with the host's ordinary
    /// forwarded login; only the mount is refused.
    ClaudeProfileSourceUnsafe { name: String, source: PathBuf },
    /// A named profile resolved to a real, credentialed directory, but this call
    /// is not creating the container -- a restart or an attach against one devpod
    /// already knows -- so the mount cannot land.
    ///
    /// Says only what is true regardless of what is already bound: this call did
    /// not bind `name`. It does not say whether the running container already
    /// holds this profile or a different one, because [`ClaudeProfileMount::Bound`]
    /// carries no fact about what is currently mounted -- the probe reports the
    /// bound source path separately, as [`LaunchNotice::ClaudeProfileMountSwitched`]
    /// when it differs from what this call asked for. Switching profiles is a
    /// `recreate`.
    ClaudeProfileMountUnappliable { name: String },

    /// This workspace was provisioned before, but without the codex stage, and this
    /// launch wants codex.
    ///
    /// Said on the fast-attach arm, where a warm launch otherwise provisions
    /// nothing. It costs one round trip, once per workspace: the pass that follows
    /// records codex in the workspace's marker, so the next `dla --codex` on it is
    /// warm again. Distinct from [`Self::SetupPassNeverFinished`] because nothing
    /// went wrong here. The earlier pass did everything it was asked to.
    CodexStageMissing { workspace_id: String },

    /// A Codex credential file is there and yielded no token, on a launch that asked
    /// for codex.
    ///
    /// The one Codex lookup worth saying anything about, which is
    /// [`crate::clients::codex::NoToken`]'s own reasoning: opting out is a choice and
    /// a host that never ran `codex login` is a fact about the host, but an
    /// `auth.json` that cannot be read is a problem the user can fix. Said once, and
    /// the launch continues — the container gets a codex that is not logged in, which
    /// is better than no container. Carries the path and never the contents.
    CodexCredentialUnreadable { path: String },

    // --- the session (dl.py `workspace_ssh`)
    /// dl read the ssh config devpod publishes into and found no alias for this
    /// workspace, so this command gets no pty and interactive programs may exit
    /// immediately.
    NoTerminalAlias {
        workspace_id: String,
        config: PathBuf,
    },
    /// There is no ssh config where dl expects devpod to publish its host
    /// aliases, so no workspace has an alias and no command can get a pty. Named
    /// apart from [`Self::NoTerminalAlias`] because the advice differs, and
    /// differs by being *conditional*: a restart republishes an entry into a
    /// config that exists, and against a config that is not there it helps only
    /// if devpod writes to the same file dl read. When it does not — the
    /// variable differs from the one `devpod up` ran under, or a context option
    /// names a file dl's cache had not seen — a restart publishes somewhere dl
    /// is not looking and the notice comes back. Until devlaunch#421 the two
    /// were the same sentence, and this is the half that shipped — silently, on
    /// every host that sets `DEVPOD_SSH_CONFIG`.
    NoDevpodSshConfig {
        workspace_id: String,
        looked_in: PathBuf,
    },
    /// dl cannot say where devpod would publish an alias, so it cannot look.
    /// Carries nothing: what is missing is the machine's home directory, which is
    /// the same fact for every workspace.
    SshConfigUnlocatable,
    /// The argv of the session about to start, program included.
    SshCommand { argv: Vec<String> },

    // --- the session manager (flows::session_manager)
    /// The container was given what it needs to report an agent to the manager
    /// running this pane, and the socket it reports over is open.
    SessionManagerReady { pane_id: String, socket: String },
    /// It was not, and this is why. The session opens regardless: a status
    /// indicator is not worth a shell.
    SessionManagerUnavailable { reason: String },
    /// devpod itself failed the session; its own diagnostics are already on the
    /// user's stderr.
    DevpodSessionFailed { exit: Exit },
    /// Name the terminal after the workspace about to take it over, as the bytes
    /// to write and nothing else.
    ///
    /// A notice because the *moment* is the whole point -- the title has to land
    /// before the session takes the terminal, and which moment that is only
    /// core's stages know -- and because core writes to no stream, so the writing
    /// is the binary's. It is the one notice that is not a line: what it carries
    /// is an escape sequence, so the renderer that turns notices into sentences
    /// drops it and the sink that prints them writes this one raw.
    TerminalTitle(TerminalTitle),
    /// Name the herdr tab the same thing, which the escape above cannot reach.
    ///
    /// A notice for [`TerminalTitle`]'s reasons and one more. The moment is the
    /// same -- in front of the session that takes the terminal. The stream is not
    /// core's to touch, and neither is the process table: core runs no command it
    /// was not handed a runner for, and this one is deliberately not run through
    /// the runner, because the runner's commands are the launch's and this one is
    /// allowed to fail unnoticed. So the binary spawns it, as the binary writes
    /// the escape.
    ///
    /// Said even when it is [`Off`](HerdrTabRename::Off), so that the sink stays
    /// the only place deciding nothing happens.
    HerdrTab(HerdrTabRename),

    // --- the launch's own arms (dl.py `_run_cli`)
    /// The workspace is already running, so this launch attaches straight to it.
    AlreadyRunningAttaching { workspace_id: String },
    /// dl's own clone for this triple is behind the remote-tracking ref it was
    /// last fetched to, and this launch is not going to move it.
    ///
    /// Said for a triple that resolved to a workspace devpod already has, which is
    /// the shape that misleads: naming a branch implies a claim about that branch,
    /// and the launch makes no git call to back one (devlaunch#560). `ahead` rides
    /// along because a diverged checkout is two facts and "37 behind" alone would
    /// describe somebody's own unpushed commits as staleness.
    ///
    /// Both counts are against a ref of whatever age the last fetch left it, which
    /// is what [`workspace_clone::checkout_freshness`] can answer without a
    /// network call. Nothing here is a claim about the remote now.
    CheckoutBehind {
        workspace_id: String,
        branch: String,
        ahead: u32,
        behind: u32,
    },
    /// devpod holds a record for this workspace and no create result, so an `up`
    /// started and never finished. Its container may well be running.
    CreateNeverFinished { workspace_id: String },
    /// dl's own setup pass over this container began and never finished -- the
    /// launch carrying it was killed. The container is sound; the pass is being run
    /// again before this launch hands over a session.
    SetupPassNeverFinished { workspace_id: String },
    /// `dl <ws> up` found it already running: nothing to build and nothing to
    /// wait for.
    AlreadyRunning { workspace_id: String },
    /// `dl <ws> dotfiles` has to bring the workspace up before it can refresh
    /// anything.
    StartingForDotfiles { workspace_id: String },
    /// A `--devcontainer` choice cannot be honoured: the workspace is already
    /// running, and switching config means recreating it.
    DevcontainerIgnoredRunning { workspace_id: String, spec: String },

    // --- the agents a recreate ends (devlaunch#673, `flows::agent_sessions`)
    /// This `dl` is not in a herdr pane, so it cannot see which agents run in the
    /// workspace, and the recreate ends them with nothing to start them again.
    AgentSessionsUnseen { workspace_id: String },
    /// herdr did not say which panes it has, so the same as
    /// [`Self::AgentSessionsUnseen`].
    AgentSessionsUnanswered { workspace_id: String },
    /// These panes hold an agent in the workspace, and each will be started again
    /// in its pane once the new container is up. Said before the recreate.
    AgentSessionsHeld {
        workspace_id: String,
        panes: Vec<String>,
    },
    /// This pane holds a live agent in the workspace, and herdr saved no line to
    /// start it again. The recreate ends it.
    AgentSessionUnresumable {
        workspace_id: String,
        pane_id: String,
        /// herdr's name for the agent in the pane: `claude`, `codex`, ...
        agent: String,
    },
    /// The agent's line was typed back into its pane.
    AgentSessionRestarted { pane_id: String },
    /// The agent was started again, and herdr did not keep its line, so the next
    /// recreate ends it.
    AgentSessionLineNotKept { pane_id: String },
    /// The agent was started again, and herdr took its line, but dl could not
    /// read herdr's session file back to check that herdr kept it.
    AgentSessionLineUnchecked { pane_id: String },
    /// The workspace is stale and its image is one devpod built on the older
    /// reference, so the recreate removed devpod's tag for it first: devpod
    /// reuses a tag it finds, and builds again only when it is gone.
    DerivedImageRemoved { workspace_id: String, image: String },
    /// The tag could not be removed, so the recreate builds the container from
    /// the older image again and the workspace stays stale.
    DerivedImageKept(DerivedImageKept),
    /// The agent's line could not be typed into its pane; `line` is what to run
    /// there by hand.
    AgentSessionNotRestarted { pane_id: String, line: String },
    /// The agent's pane is the one this `dl` runs in; `line` is what to run there
    /// once this session ends.
    AgentSessionInThisPane { line: String },

    // --- devpod's own lock (devlaunch#600, devlaunch#602)
    /// This launch's `devpod up` is waiting on devpod's workspace lock, which
    /// something else holds, and devpod's acquire has no deadline behind it: the
    /// `up` returns when the holder dies and not before. Said once per launch
    /// however many times devpod repeats its five-second line, and said *while*
    /// the `up` is blocked, because there is no outcome to carry it afterwards.
    ///
    /// `workspace_id` is the id the workspace answers to, or the `up`'s source
    /// where nothing named it: the argument the sweep below is given, either way.
    UpBlockedOnTheLock { workspace_id: String },
    /// What this launch's own sweep of that lock came to (devlaunch#602).
    ///
    /// Said straight after [`UpBlockedOnTheLock`](Self::UpBlockedOnTheLock) and
    /// always, including when the sweep found nothing to take: a launch that
    /// announces a wedge and then goes quiet has told the reader less than one
    /// that never spoke, and the sweep's own finding — that nothing on this host
    /// holds the workspace — is the one that sends them somewhere else to look.
    ///
    /// Carries [`kill::Released`] whole rather than a verdict boiled out of it.
    /// What the sweep came to is [`kill::Release::freed`], derived from both
    /// halves of the value rather than stored beside them, so a notice claiming a
    /// clearance it did not get is not constructible; the pids and command lines
    /// the report names are the same value's, so the sentence and the fact cannot
    /// drift.
    SweptTheLockHolders {
        workspace_id: String,
        released: kill::Released,
    },

    // --- passed through from the layers below
    /// Something one of the storage flows reported on the way through.
    Cache(CacheNotice),
    /// Something a lifecycle flow reported on the way through — in practice
    /// [`LifecycleNotice::AddressingRecordedWorkspace`] (devlaunch#88).
    Lifecycle(LifecycleNotice),
}

/// The launch's channel, as a storage flow's.
///
/// A sink handed down rather than a vector collected and appended: a bare clone of
/// a large repository takes minutes, and the line explaining the wait is worth
/// nothing after it.
fn as_cache<'a>(
    notices: &'a mut dyn Notices<LaunchNotice>,
) -> Wrapped<'a, CacheNotice, LaunchNotice> {
    Wrapped::new(notices, LaunchNotice::Cache)
}

/// The same, as a lifecycle flow's.
fn as_lifecycle<'a>(
    notices: &'a mut dyn Notices<LaunchNotice>,
) -> Wrapped<'a, LifecycleNotice, LaunchNotice> {
    Wrapped::new(notices, from_lifecycle)
}

/// One lifecycle notice in the launch's vocabulary.
///
/// A cache notice that arrived wrapped is unwrapped, so there is one
/// representation of it here rather than two routes to the same fact.
fn from_lifecycle(notice: LifecycleNotice) -> LaunchNotice {
    match notice {
        LifecycleNotice::Cache(cache) => LaunchNotice::Cache(cache),
        other => LaunchNotice::Lifecycle(other),
    }
}

// ===========================================================================
// devpod's context options, cached on disk
// ===========================================================================

/// The devpod context options that have a value set.
///
/// `clients::devpod` deliberately leaves the caching out — it is storage, and it
/// is per-context state — so this is where the TTL and the staleness check live.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ContextOptions(BTreeMap<String, String>);

impl ContextOptions {
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn from_map(options: BTreeMap<String, String>) -> Self {
        Self(options)
    }

    /// The repository `devpod up` installs dotfiles from, if the context sets one.
    pub(crate) fn dotfiles_url(&self) -> Option<&str> {
        self.0.get("DOTFILES_URL").map(String::as_str)
    }

    /// The install script inside that repository, if the context names one.
    pub(crate) fn dotfiles_script(&self) -> Option<&str> {
        self.0.get("DOTFILES_SCRIPT").map(String::as_str)
    }

    /// The ssh config `devpod up` writes host aliases into, if the context names
    /// one. Beaten by `--ssh-config` / `$DEVPOD_SSH_CONFIG`, and beats nothing
    /// but the `~/.ssh/config` default — see [`ssh::config_path`].
    pub(crate) fn ssh_config_path(&self) -> Option<&str> {
        self.0.get("SSH_CONFIG_PATH").map(String::as_str)
    }

    /// The `Include` file `devpod up` writes host aliases into instead, if the
    /// context names one. Beats every other candidate.
    pub(crate) fn ssh_config_include_path(&self) -> Option<&str> {
        self.0.get("SSH_CONFIG_INCLUDE_PATH").map(String::as_str)
    }

    /// What the flags above amount to, as the one line a person can check the
    /// argv against (devlaunch#560).
    ///
    /// Derived from the same two readers [`Self::up_args`] uses rather than from
    /// the argv it built, which is the one thing this must not do: reading the
    /// flags back would make the notice a restatement of the list instead of a
    /// second reading of the same options, and the disagreement worth catching is
    /// exactly a reader that stopped feeding the argv.
    fn dotfiles_notice(&self) -> LaunchNotice {
        match self.dotfiles_url() {
            Some(url) => LaunchNotice::DotfilesForwarded {
                url: url.to_owned(),
                script: self.dotfiles_script().map(str::to_owned),
            },
            None => LaunchNotice::DotfilesNotConfigured,
        }
    }

    /// The `devpod up` flags these options contribute, in Python's order.
    ///
    /// The script is only a flag when there is a repository for it to be a path
    /// *in*: `--dotfiles-script` names a file inside whatever `--dotfiles` cloned,
    /// so alone it asks devpod to run a script in a repository nobody named. That
    /// used to be pushed anyway, which is the one way the argv and
    /// [`Self::dotfiles_notice`] could disagree -- and they are meant to be two
    /// readings of the same options, not a list and a restatement of it.
    fn up_args(&self) -> Vec<String> {
        let mut args = Vec::new();
        let Some(url) = self.dotfiles_url() else {
            return args;
        };
        args.push("--dotfiles".to_owned());
        args.push(url.to_owned());
        if let Some(script) = self.dotfiles_script() {
            args.push("--dotfiles-script".to_owned());
            args.push(script.to_owned());
        }
        args
    }
}

/// The devpod context options, from the disk cache when it can be believed.
///
/// Only an answer devpod actually gave is cached, so a failed or unreadable read
/// costs nothing worse than the uncached behaviour: the empty set.
///
/// The TTL is not the only thing that expires it. These options are *per context*
/// and this is one cache file, so `devpod context use <other>` would otherwise
/// feed the previous context's dotfiles settings to `devpod up` for up to an
/// hour — a wrong answer nobody could connect to a cache they did not know
/// existed. Both switching context and setting an option rewrite devpod's config
/// file, so a cache older than that file is stale whatever its age. One stat, and
/// no round trip to find out.
pub(crate) fn context_options(
    runner: &dyn Runner,
    cache_path: &Path,
    devpod_config: Option<&Path>,
    now: SystemTime,
) -> ContextOptions {
    if let Some(cached) = cached_options(cache_path, devpod_config, now) {
        return cached;
    }
    let Ok(options) = devpod::context_options(runner) else {
        return ContextOptions::default();
    };
    write_options_cache(cache_path, &options);
    ContextOptions(options)
}

/// The context options dl has already cached, and nothing else.
///
/// The sibling of [`context_options`] for the one caller that must not spend a
/// round trip: [`terminal_for`] reads two candidate ssh-config paths out of these
/// on *every* launch, including the warm ones, and `devpod context options` costs
/// 0.4-0.7s (devlaunch#393) against a pty transport worth rather less than that.
/// So a cache miss answers with devpod's defaults rather than asking, and devpod
/// is asked by whoever was going to ask anyway.
pub(crate) fn already_cached_options(host: &Host, now: SystemTime) -> ContextOptions {
    cached_options(
        &host.context_options_cache(),
        host.devpod_config().as_deref(),
        now,
    )
    .unwrap_or_default()
}

/// The cached options, if the cache exists, is young enough, and is newer than
/// devpod's own config file.
///
/// Read typed rather than sniffed (the divergence-row-11 family): Python accepts
/// any JSON object and keeps whatever the values are, so a hand-edited cache with
/// a number in it would reach a `devpod up` flag. A cache that is not
/// `{string: string}` reads here as no cache at all, and devpod is asked.
fn cached_options(
    cache_path: &Path,
    devpod_config: Option<&Path>,
    now: SystemTime,
) -> Option<ContextOptions> {
    let cached_at = std::fs::metadata(cache_path)
        .and_then(|meta| meta.modified())
        .ok()?;
    // No config file to disagree with; the TTL is the whole test.
    let config_changed = devpod_config
        .and_then(|config| std::fs::metadata(config).ok())
        .and_then(|meta| meta.modified().ok())
        .is_some_and(|changed_at| changed_at > cached_at);
    if config_changed {
        return None;
    }
    let age = now.duration_since(cached_at).ok()?;
    if age >= CONTEXT_OPTIONS_TTL {
        return None;
    }
    let text = std::fs::read_to_string(cache_path).ok()?;
    serde_json::from_str::<BTreeMap<String, String>>(&text)
        .ok()
        .map(ContextOptions)
}

/// Remember what devpod said, or say nothing about failing to.
///
/// A cache that cannot be written costs the next launch a round trip and nothing
/// else, which is not worth a word to the user.
fn write_options_cache(cache_path: &Path, options: &BTreeMap<String, String>) {
    let Ok(json) = serde_json::to_string(options) else {
        return;
    };
    if let Some(parent) = cache_path.parent()
        && std::fs::create_dir_all(parent).is_err()
    {
        return;
    }
    // Python writes `<name>.tmp` beside the cache and renames it, so a reader
    // never sees a half-written document.
    let temporary = cache_path.with_extension("tmp");
    if std::fs::write(&temporary, json).is_ok() {
        let _ = std::fs::rename(&temporary, cache_path);
    }
}

// ===========================================================================
// the shared pixi package cache
// ===========================================================================

/// Whether a container can be put on the host's shared pixi package cache.
///
/// Every container's dotfiles install runs `pixi global sync`, and on an empty
/// cache that is 62–113s and 1.2GB of network per container fetching what the
/// last one already fetched. One host directory bound into all of them makes the
/// second container's sync an 18–28s unpack from disk (devlaunch#232).
///
/// A sum rather than an `Option<PathBuf>` beside a warning, because each way of
/// failing names a different directory state and both have to be reportable: the
/// launch survives either way, and a silent degradation here is permanent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PixiCache {
    /// The directory is there; these flags put a container on it.
    Shared { source: PathBuf },
    /// The directory could not be created, so each container downloads its own.
    NotCreated { source: PathBuf, reason: String },
    /// `mkdir` succeeded and the path is not a directory anyway.
    NotADirectory { source: PathBuf },
}

impl PixiCache {
    /// Make sure the shared cache is there, and say what came of it.
    ///
    /// The source directory is created here rather than left to the container
    /// runtime. Runtimes disagree about a bind source that does not exist —
    /// refused outright by some, created as root by others — and a root-owned
    /// directory is one the container cannot write a package into, which is this
    /// feature failing silently and slowly.
    ///
    /// A directory that cannot be created costs the sharing and not the launch,
    /// the same call the launch lock makes: a full disk or a read-only cache home
    /// must not turn an `up` that would have worked into a failure.
    pub(crate) fn ensure(source: PathBuf) -> Self {
        if let Err(error) = std::fs::create_dir_all(&source) {
            return Self::NotCreated {
                reason: error.to_string(),
                source,
            };
        }
        if !source.is_dir() {
            // Belt to the mkdir's braces, and the window it covers is the
            // microseconds between the two calls rather than the wide one that
            // follows: the launch lock and the token both run after this, so a
            // cache home swept during *them* still reaches devpod as a mount
            // source that has gone. Emitting no mount is the right answer in both
            // cases; only the small window is reached here.
            return Self::NotADirectory { source };
        }
        Self::Shared { source }
    }

    /// The `devpod up` flags that put a container on the shared cache.
    ///
    /// Three of them, and the third is not a duplicate of the second: devpod
    /// gives the dotfiles install script an environment of its own, so a variable
    /// set only for the workspace never reaches the `pixi global sync` that is the
    /// whole consumer of this cache.
    pub(crate) fn up_args(&self) -> Vec<String> {
        match self {
            Self::Shared { source } => vec![
                "--mount".to_owned(),
                format!(
                    "type=bind,source={},target={PIXI_CACHE_TARGET}",
                    source.display()
                ),
                "--workspace-env".to_owned(),
                format!("PIXI_CACHE_DIR={PIXI_CACHE_TARGET}"),
                "--dotfiles-script-env".to_owned(),
                format!("PIXI_CACHE_DIR={PIXI_CACHE_TARGET}"),
            ],
            Self::NotCreated { .. } | Self::NotADirectory { .. } => Vec::new(),
        }
    }

    /// The notice this outcome is worth, if any.
    pub(crate) fn notice(&self) -> Option<LaunchNotice> {
        match self {
            Self::Shared { .. } => None,
            Self::NotCreated { source, reason } => Some(LaunchNotice::PixiCacheNotCreated {
                source: source.clone(),
                reason: reason.clone(),
            }),
            Self::NotADirectory { source } => Some(LaunchNotice::PixiCacheNotADirectory {
                source: source.clone(),
            }),
        }
    }
}

// ===========================================================================
// binding a named Claude profile in as the container's configuration
// ===========================================================================

/// Whether this launch binds a Claude profile in as the container's configuration.
///
/// # Why a mount and not only the forwarded token
///
/// [`SessionContext::forwarded_claude`] sends a profile's access token by value,
/// and that token cannot refresh: there is nothing to refresh with and nowhere to
/// persist the result, so a session outliving its expiry asks the operator to log
/// in again. Binding the profile *directory* instead gives Claude Code the same
/// files it has on the host -- the credential, but also `CLAUDE.md`, `agents/`,
/// `skills/`, `hooks/`, `commands/` -- so it refreshes exactly as it does there
/// and the refreshed credential lands back in the profile. Not `.mcp.json`: that
/// lives at a project's root rather than under `CLAUDE_CONFIG_DIR`, so binding a
/// profile does not touch it either way.
///
/// The directory and not `.credentials.json` alone: a refresh rewrites that file,
/// writes like that are ordinarily atomic, and a bind of a file does not survive
/// its source being replaced by rename. A bind of the directory follows the
/// rename.
///
/// # Only when asked
///
/// [`Self::NotAsked`] is the whole of a launch that named no profile, and it
/// emits nothing. Redirecting `CLAUDE_CONFIG_DIR` unconditionally would take a
/// devcontainer's own deliberately-mounted configuration away from it, and break
/// instruction sharing it had set up, for launches that never asked for a
/// profile.
///
/// A sum rather than an `Option<PathBuf>` for [`PixiCache`]'s reason: each way of
/// not binding names a different state, and both a missing directory and an
/// unparsable name are worth reporting through [`crate::clients::claude::resolve_token`]'s
/// own refusals rather than through this type -- this type only decides what
/// `up` can bind, and a launch that cannot bind still has to survive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ClaudeProfileMount {
    /// No `--claude-profile`, so nothing to bind and nothing to redirect.
    ///
    /// Also what `--claude-profile default` falls back to on a host with nothing
    /// under [`Host::claude_config_dir`] worth binding -- no directory at all, or
    /// one with no credential in it. Never `<root>/default/`: [`claude::DEFAULT_PROFILE`]
    /// is the login this host uses anyway, exactly as [`claude::resolve_token`]
    /// treats it, and a directory of that name under the profiles root is not
    /// consulted here either -- see the constant's own doc for why. But `default`
    /// *does* reach [`Self::Bound`] below when there is something to bind: see
    /// [`Self::ensure`].
    NotAsked,
    /// A name [`crate::clients::claude::ProfileName::parse`] rejects.
    NotAName { name: String },
    /// The name is one, but this host resolved no profiles root at all -- no
    /// home directory and no override. Distinct from [`Self::NotAName`]: the
    /// name was never the problem, and saying so would send someone re-typing a
    /// name that was fine.
    NoRoot { name: String },
    /// The name is one and the directory holds no credential -- either it does
    /// not exist, or it exists with nobody having logged in yet.
    Missing { name: String, source: PathBuf },
    /// Bound, and `CLAUDE_CONFIG_DIR` points at it.
    ///
    /// `profiles_root` is the host's own configured root (`Host::claude_profiles_root`),
    /// carried alongside `source` rather than re-derived from it later. D1: a root
    /// re-derived from `source`'s canonicalized *parent* is only correct when `source`
    /// is not itself a symlink; a profile directory symlinked out of the profiles
    /// root (`~/.claude-profiles/bear -> /srv/bear`) canonicalizes to `/srv/bear`,
    /// whose parent is `/srv` -- so a root inferred that way protects `/srv`, never
    /// the real root or `$HOME`, and the catastrophic-target guard in
    /// [`resolve_dangling_symlink_binds`] silently stops guarding anything.
    ///
    /// `default` also reaches this arm, with `source` set to
    /// [`Host::claude_config_dir`] rather than anything under `profiles_root` --
    /// the two are unrelated directories, and `profiles_root` can be `None` here
    /// even though `source` is `Some`, on a host that names a config directory
    /// but resolves no profiles root at all. `resolve_dangling_symlink_binds`
    /// still fails closed on a `None` root -- that host gets the parent bind
    /// and `CLAUDE_CONFIG_DIR`, just none of the extra top-level-symlink binds --
    /// but a `Some` root that simply does not exist yet (the ordinary state for
    /// a host that has never made a named profile) is not folded into that same
    /// refusal: see the doc comment on [`resolve_dangling_symlink_binds`].
    Bound {
        name: String,
        source: PathBuf,
        profiles_root: Option<PathBuf>,
        /// [`Host::home`], carried alongside `profiles_root` for the same reason:
        /// [`resolve_dangling_symlink_binds`]'s catastrophic-target guard needs
        /// it to refuse a top-level symlink that resolves to `$HOME` when the
        /// profile being bound is not itself under `$HOME` -- `default` against
        /// an operator-set `CLAUDE_CONFIG_DIR` outside the home tree is exactly
        /// that case, and neither `ancestor_of_profile` nor `ancestor_of_root`
        /// catches it without this.
        home: Option<PathBuf>,
    },
    /// A named profile resolved a `source` that cannot be bound: `/`, `$HOME`
    /// itself, or the profiles root itself (a profile directory that is a
    /// symlink can reach any of them), or a path devpod's `--mount` spec cannot
    /// carry (not UTF-8, or holding a `,` or `=`). See
    /// [`LaunchNotice::ClaudeProfileSourceUnsafe`].
    UnsafeSource { name: String, source: PathBuf },
}

impl ClaudeProfileMount {
    /// Decide, from the host, what this launch can bind.
    ///
    /// The credential and not just the directory decides [`Self::Bound`]: binding
    /// a profile directory that holds no login would hand the container a
    /// logged-out configuration and call it success, where falling through to
    /// [`Self::Missing`] reaches the refusals
    /// [`crate::clients::claude::resolve_token`] already builds for exactly that.
    ///
    /// `default` is handled before [`claude::profile_dir`] is even asked, and
    /// binds nothing: it names the login this host uses anyway, so the token is
    /// forwarded as before. That is the same rule [`claude::resolve_token`]
    /// applies (its own filter answers `default` without consulting a
    /// directory) and [`claude::profile_name_is_offerable`] applies for the
    /// listing: a directory called `default` under the profiles root is not a
    /// profile, and the host's own configuration directory is never bound.
    pub(crate) fn ensure(host: &Host) -> Self {
        let Some(named) = host.claude.profile.as_deref() else {
            return Self::NotAsked;
        };
        if named == claude::DEFAULT_PROFILE {
            // `default` names the login this host uses anyway, and it reaches this
            // without a typed flag: a stored Herdr `ServerDefault`, a pane that
            // inherits its neighbour's profile, the first row of the agent picker.
            // Binding it would mount the host's live configuration -- its
            // `settings.json` hooks, `.claude.json` MCP servers, transcripts --
            // read-write into every such container, so the container could plant
            // code the host then runs. So `default` keeps the forwarded token, and
            // only a profile someone named binds.
            return Self::NotAsked;
        }
        let source = match claude::profile_dir(host.claude_profiles_root.as_deref(), named) {
            Ok(source) => source,
            Err(claude::ProfileDirProblem::NotAName) => {
                return Self::NotAName {
                    name: named.to_owned(),
                };
            }
            Err(claude::ProfileDirProblem::NoRoot) => {
                return Self::NoRoot {
                    name: named.to_owned(),
                };
            }
        };
        if !claude::has_credential(&source) {
            return Self::Missing {
                name: named.to_owned(),
                source,
            };
        }
        // A profile directory can itself be a symlink; `profile_dir` stops a name
        // from leaving the root, but not a link from pointing at `$HOME` or `/`.
        // And `up_args` writes the source into devpod's comma-separated
        // `--mount` spec, where a `,` or `=` in it would add or rewrite a field.
        if source_is_catastrophic(
            &source,
            host.home.as_deref(),
            host.claude_profiles_root.as_deref(),
        ) || !fits_a_mount_spec(&source)
        {
            return Self::UnsafeSource {
                name: named.to_owned(),
                source,
            };
        }
        Self::Bound {
            name: named.to_owned(),
            source,
            profiles_root: host.claude_profiles_root.clone(),
            home: host.home.clone(),
        }
    }

    /// The `devpod up` flags that bind the profile and point Claude Code at it.
    ///
    /// Two, and the second is not optional: a bind at a path Claude Code does not
    /// read is a directory nothing opens. The mount lands only at creation, so
    /// `creating_container` gates *both* flags together: emitting the env half
    /// without the mount is worse than emitting neither, since it silently
    /// repoints `CLAUDE_CONFIG_DIR` at a directory nothing bound anything into.
    /// The target ([`provision::CLAUDE_CONFIG_TARGET`]) is a constant and the
    /// source is the only half that varies, so switching profiles is a
    /// `recreate`.
    ///
    /// `creating_container` is *implied by* this `up` creating or rebuilding the
    /// container, not equivalent to it: its caller derives it from
    /// `request.naming` and `request.rebuild` alone, which cannot see devpod's
    /// own state. A [`Placement::Known`] with [`ContainerState::NotFound`]
    /// (devpod has a record but no container) under [`Rebuild::Reuse`] is the
    /// known gap -- the following `up` *does* create a container, but the bool
    /// reads `false`, so both flags are withheld and the operator is told
    /// [`LaunchNotice::ClaudeProfileMountUnappliable`] rather than
    /// [`LaunchNotice::ClaudeProfileBound`]. Recoverable with `recreate`, and
    /// identical to the behaviour the old gate had here, so not a regression --
    /// but the next flag gated on this bool would inherit the same gap.
    ///
    /// The opposite mismatch exists too, on the no-profile [`Plan::Creatable`]
    /// route [`Launch::place_creatable`] only asks devpod about when a profile
    /// is requested: `dl /tmp/proj` against a container the first call already
    /// created still yields [`Placement::Creating`], so `creating_container`
    /// reads `true` while nothing is actually created. Harmless today because
    /// `self` is [`Self::NotAsked`] on that route, but the parameter now carries
    /// a general-purpose name and the next thing gated on it would inherit this
    /// same defect rather than only the one above.
    pub(crate) fn up_args(&self, creating_container: bool) -> Vec<String> {
        match self {
            Self::Bound {
                source,
                profiles_root,
                home,
                ..
            } if creating_container => {
                let mut args = vec![
                    "--mount".to_owned(),
                    format!(
                        "type=bind,source={},target={}",
                        source.display(),
                        provision::CLAUDE_CONFIG_TARGET
                    ),
                    "--workspace-env".to_owned(),
                    format!("CLAUDE_CONFIG_DIR={}", provision::CLAUDE_CONFIG_TARGET),
                ];
                args.extend(dangling_symlink_binds(
                    source,
                    profiles_root.as_deref(),
                    home.as_deref(),
                ));
                args
            }
            Self::Bound { .. }
            | Self::NotAsked
            | Self::NotAName { .. }
            | Self::NoRoot { .. }
            | Self::Missing { .. }
            | Self::UnsafeSource { .. } => Vec::new(),
        }
    }
}

/// Whether `path` can sit in a `--mount type=bind,source=...` spec as one
/// field: UTF-8, with no `,` or `=` to split it or start another key.
fn fits_a_mount_spec(path: &Path) -> bool {
    path.to_str()
        .is_some_and(|text| !text.contains(',') && !text.contains('='))
}

/// Whether `source` -- the profile directory a named `--claude-profile` is
/// about to bind whole into a container -- is one this launch must refuse.
///
/// [`claude::profile_dir`] keeps a name inside the profiles root, but the
/// directory it names can be a symlink, and `has_credential` follows it. So a
/// profile linked to `$HOME` with a `.credentials.json` there passes that gate
/// and would otherwise bind the whole of `$HOME` read-write.
///
/// Exact-equality only, after canonicalizing both sides (falling back to the
/// path as given when canonicalization fails, so a target that does not exist
/// is still compared rather than silently passed) -- this is deliberately
/// narrower than [`resolve_dangling_symlink_binds`]'s ancestor checks. Those
/// exist to catch a *symlink* quietly reaching somewhere catastrophic from
/// inside an otherwise-ordinary profile; this exists to catch the *parent
/// bind's own source* being one of a short, named list of directories no
/// profile should ever be. `home` and `profiles_root` are each checked only
/// when known -- `None` names nothing to compare against, not a target to
/// refuse.
fn source_is_catastrophic(
    source: &Path,
    home: Option<&Path>,
    profiles_root: Option<&Path>,
) -> bool {
    let canonical_source = std::fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
    if canonical_source == Path::new("/") {
        return true;
    }
    let catastrophic_targets = [home, profiles_root];
    catastrophic_targets.into_iter().flatten().any(|target| {
        let canonical_target =
            std::fs::canonicalize(target).unwrap_or_else(|_| target.to_path_buf());
        canonical_source == canonical_target
    })
}

/// The extra `--mount` flags a profile's top-level symlinks need, one per link
/// whose target resolves outside the profile.
///
/// A profile is mostly symlinks into a shared location -- `CLAUDE.md`, `agents`,
/// `skills`, `hooks`, `commands`, and the rest -- so that several named profiles
/// can share one set of instructions rather than each keeping its own copy. The
/// parent bind [`ClaudeProfileMount::up_args`] emits puts the profile directory
/// in the container, which puts the *links* there too, dangling: their targets
/// are paths outside the profile that the parent bind never reached. A bind of
/// each link's resolved target at the position the link occupies shadows the
/// link with a real directory, so it is never followed and never dangles.
///
/// It runs *after* the parent mount lands in the argv devpod receives, because
/// a per-link mount is only useful shadowing a link the parent bind already put
/// in place. [`ClaudeProfileMount::up_args`] keeps that order by construction
/// (this is appended, never prepended). Whether devpod *needs* the argv in that
/// order is a separate question this module cannot answer: docker sorts mount
/// points by destination depth before applying them, so it is destination
/// nesting -- the profile at `CLAUDE_CONFIG_TARGET` and a link mount at a path
/// underneath it -- that makes the shadow work, not the order these flags are
/// written in. Whether docker resolves a nested destination *through* the
/// dangling symlink it sits on top of, rather than shadowing it outright, is
/// inherited from `0fbc7ba`'s shipped behaviour and is not verifiable without
/// creating a container; `the_parent_profile_mount_lands_before_any_symlink_mount`
/// pins the argv order this module controls, not that.
///
/// The alternative -- one bind of the shared location's own parent directory,
/// covering every link in one flag -- is deliberately not what this does. That
/// parent is typically `~/.claude`, whose `.credentials.json` belongs to the
/// *default* profile; binding it in would smuggle a second account's login into
/// a container `--claude-profile` was asked to keep it out of. Binding each
/// link's own target instead never reaches that file in the ordinary case,
/// where no top-level entry of a real profile links to it -- and the one entry
/// that would, a top-level symlink literally named
/// [`claude::CREDENTIALS_FILENAME`], is bound read-write below rather than
/// trusted to stay hypothetical (see the next paragraph for why write and not
/// exclude).
///
/// Every one of these is `readonly` except that one. The per-profile credential
/// is the one thing a container legitimately writes back (a refresh), and
/// ordinarily that file lives under the parent bind, never under one of these --
/// but `claude::has_credential` decides `Bound` with `is_file`, which follows a
/// symlink, so a profile whose top-level `.credentials.json` is itself a link
/// out of the profile is still `Bound`. Excluding that one entry by name (as
/// this used to) leaves the parent bind carrying a dangling link: nothing on
/// the host is mounted at that position, `claude` finds no credential and
/// prompts for a fresh login, and nothing above this reports it -- a silent,
/// immediate failure of the very feature the read-write bind exists for. Giving
/// it the same shadowing bind as every other escaping link, but without
/// `readonly`, is what makes refresh-in-place keep working when the credential
/// itself is the thing that escapes. Every other entry stays `readonly`: that
/// costs nothing a refresh needs and shrinks what a workspace can reach on the
/// host to exactly the targets its own profile already links to.
///
/// Only the top level is walked, deliberately: a symlink nested inside `skills/`
/// or similar still dangles, and that is a known, separate gap rather than a
/// promise this covers every layout a profile could have.
///
/// A top-level entry emits nothing here, silently rather than with a warning
/// (a `dl` launch is not the place to relitigate how the operator built their
/// profile), for any of:
/// - it is not a symlink (a real file or directory belongs to the profile
///   itself and the parent bind already carries it);
/// - it is a relative link that resolves to somewhere still inside the profile
///   (again, the parent bind already carries it);
/// - its target does not exist on the host, because binding a missing source is
///   how devpod fails the *entire* launch, and one stale link must not cost a
///   workspace the ability to open at all;
/// - its name, or the resolved target's path, is not representable as UTF-8, or
///   contains a `,` or a `=` -- devpod's `--mount` parser splits on `,` and cuts
///   on `=` with last-occurrence-wins, so either character in an interpolated
///   value lets the entry's own name or path rewrite a neighbouring field of
///   the very mount spec meant to carry it. A name like `agents,source=oops`
///   is a real, reachable filename (POSIX forbids `/` in one, not `,` or `=`)
///   and it wins the whole `source=` field outright; a comma inside the
///   resolved *path* instead truncates that field and passes a stray token to
///   docker. No such name or path has a legitimate use here, so refusing
///   rather than escaping is the honest answer;
/// - its resolved target is neither a regular file nor a directory (a socket,
///   device or FIFO has no legitimate use mounted here); or
/// - its resolved target is an ancestor of (or equal to) the profiles root that
///   holds every profile on this host, `$HOME` included -- a link shaped like
///   that is a mistake, never an intent, and binding it would put every
///   profile, or the whole host filesystem, inside the container. (A link to
///   `/` itself is refused by the same test without a separate case: the
///   profiles root is always an absolute path, so it always starts with `/`,
///   making `/` an ancestor of it by construction.) The same guard also
///   refuses the opposite direction: a resolved target *inside* the profiles
///   root but outside this profile's own tree -- a sibling profile, most
///   likely (`<root>/bear/otter -> <root>/otter`). That target is a
///   descendant of the root rather than an ancestor of it, so `starts_with`
///   the other way round is what catches it; left unguarded, it binds a
///   different account's credential into a container this profile's name
///   was supposed to keep it out of. Nothing about the *ancestor* direction
///   changes here -- both are refused, for the different reasons above; or
///
/// - no profiles root is configured at all -- every top-level link is refused
///   rather than only the ones a resolved root would have caught, because a
///   guard that cannot see the root cannot tell an escaping link from a safe
///   one. A configured root that fails to canonicalize is not this case: the
///   sibling-profile check below is skipped for it, but the walk does not fail
///   closed, and a top-level link is still bound unless another check here
///   catches it.
///
/// [`claude::CREDENTIALS_FILENAME`] is the one name this walk never skips: see
/// above for why it gets a read-write bind instead.
///
/// The count is also capped, at [`MAX_DANGLING_SYMLINK_BINDS`]; past the cap,
/// [`LaunchNotice::ClaudeProfileBound::extra_binds_capped`] is how that is said
/// rather than left silent, because a mount nobody is told about is the actual
/// defect this whole function exists to avoid.
fn dangling_symlink_binds(
    profile: &Path,
    profiles_root: Option<&Path>,
    home: Option<&Path>,
) -> Vec<String> {
    let (binds, _capped, _refused) = resolve_dangling_symlink_binds(profile, profiles_root, home);
    let mut args = Vec::new();
    for bind in binds {
        // The link's own position under the parent bind is the target, so the
        // bind lands on top of the link rather than beside it, and the link is
        // shadowed rather than followed.
        //
        // The one entry that is not `readonly` --
        // `claude::CREDENTIALS_FILENAME` escaping the profile -- binds its
        // target as its own single-*file* bind mount, not a directory. In the
        // ordinary case the credential is a real file inside the profile's
        // parent directory bind, and a refresh that writes a temp file and
        // `rename(2)`s over it lands normally, because a rename inside an
        // already-bound directory is not touching a mount point at all. Over
        // a single-file bind mount like this one, that same rename targets
        // the mount point itself: `rename(2)` onto a bind mount fails with
        // `EBUSY`, and an unlink-plus-recreate fails the same way, `EBUSY`
        // on the unlink -- measured in a user namespace over a file bind
        // mount, neither call silently succeeds and lands nothing on the
        // host. Only a truncate-and-write-in-place refresh is safe over a
        // bind shaped like this. Nothing in this tree establishes which write
        // style `claude` actually uses when it refreshes a credential, and
        // settling it needs a real container -- this is recorded rather than
        // fixed. It affects only this unusual symlinked-credential case; an
        // ordinary real-file credential is covered by the parent directory
        // bind and is unaffected.
        let readonly = if bind.readonly { ",readonly" } else { "" };
        args.push("--mount".to_owned());
        args.push(format!(
            "type=bind,source={},target={}/{}{readonly}",
            bind.resolved.display(),
            provision::CLAUDE_CONFIG_TARGET,
            bind.name,
        ));
    }
    args
}

/// The generous-but-finite limit [`resolve_dangling_symlink_binds`] holds every
/// profile to. 64 is well past any real instructions tree's top level, and
/// finite is what keeps a pathological profile from turning one launch into an
/// unbounded number of `--mount` flags.
const MAX_DANGLING_SYMLINK_BINDS: usize = 64;

/// One top-level symlink [`resolve_dangling_symlink_binds`] has decided is safe
/// and worth binding: its own name, positioned under the parent bind, and the
/// host path it resolves to.
#[derive(Debug)]
struct DanglingSymlinkBind {
    name: String,
    resolved: PathBuf,
    /// Whether this bind carries `,readonly`. False for exactly one entry: a
    /// top-level symlink named [`claude::CREDENTIALS_FILENAME`] whose target
    /// resolves outside the profile. See the doc comment on
    /// [`resolve_dangling_symlink_binds`] for why that one is bound read-write
    /// rather than excluded.
    readonly: bool,
}

/// The extra binds a profile's top-level symlinks need, and whether the cap
/// left any out.
///
/// Shared by [`dangling_symlink_binds`] (turns the binds into argv) and the
/// `up` call site that builds [`LaunchNotice::ClaudeProfileBound`] (turns them
/// into what the operator is shown) -- one walk of the filesystem and one set
/// of safety decisions, read by both rather than duplicated between them.
fn resolve_dangling_symlink_binds(
    profile: &Path,
    profiles_root: Option<&Path>,
    home: Option<&Path>,
) -> (Vec<DanglingSymlinkBind>, bool, bool) {
    // The profile not resolving at all is a state `ClaudeProfileMount::ensure`
    // has already ruled out for `Bound` (it requires a directory holding a
    // credential) -- but this walks a filesystem a moment after that check ran,
    // so treating a surprise failure here as "nothing to add" rather than
    // panicking costs nothing.
    let (Ok(canonical_profile), Ok(entries)) =
        (std::fs::canonicalize(profile), std::fs::read_dir(profile))
    else {
        return (Vec::new(), false, false);
    };
    // D1: the caller's own root (`Host::claude_profiles_root`), canonicalized --
    // never re-derived from `canonical_profile`'s parent. Every profile is
    // `<profiles_root>/<name>` (see `claude::profile_dir`) only when `profile`
    // itself is a real directory; when it is a symlink out of the profiles root
    // (`~/.claude-profiles/bear -> /srv/bear`), `canonical_profile` is
    // `/srv/bear` and its parent is `/srv`, which is not the profiles root at
    // all. Taking the root from the host's own configuration instead means the
    // sibling-profile guard below still protects the real root regardless of
    // what the profile directory itself turns out to be.
    //
    // `None` and "present but does not canonicalize" are NOT the same refusal,
    // and used to be folded together. `None` means no root is configured at
    // all -- no home directory, and no override -- which leaves nothing beyond
    // the profile's own path to check anything against, so this fails CLOSED:
    // every top-level link is refused rather than emitted with no
    // catastrophic-target check applied. But `Bound::profiles_root` being
    // `Some(path)` that fails to canonicalize is the ordinary case for
    // `--claude-profile default` on a host that has simply never made a named
    // profile: `xdg::claude_profiles_root` returns `Ok($HOME/.claude-profiles)`
    // whenever `$HOME` resolves, without checking the directory exists, so
    // `profiles_root` is `Some` on nearly every host and it is the
    // `canonicalize` below that fails. A missing sibling-profiles directory
    // means there are no sibling profiles to protect -- it does not mean the
    // other guards below should stop running, so that case falls through to
    // the walk with `resolved_root` left `None`: the sibling-profile check has
    // nothing to check against and is skipped, but the ancestor-of-the-profile
    // check (which needs no root at all) still runs, still catching `/` and
    // the profile's own tree. `$HOME` is caught separately, by
    // `ancestor_of_home` below -- that check needs only `home` to resolve, not
    // `profiles_root`, which is exactly what a `--claude-profile default`
    // pointed at a `CLAUDE_CONFIG_DIR` outside `$HOME` needs: the profile is
    // not under `$HOME` and the sibling-profiles root may not exist yet, so
    // neither `ancestor_of_profile` nor `ancestor_of_root` would otherwise see
    // a top-level link resolving straight to `$HOME`.
    let Some(profiles_root) = profiles_root else {
        return (Vec::new(), false, true);
    };
    let resolved_root = std::fs::canonicalize(profiles_root).ok();
    // Canonicalized the same way as `profiles_root` above and for the same
    // reason: a `home` that does not resolve (no `$HOME` at all) leaves
    // nothing to compare against and the check below is skipped for it, same
    // as `resolved_root`'s `None` case -- it does not fail the whole walk
    // closed, because the ancestor-of-the-profile and sibling-profile checks
    // are unaffected by whether `$HOME` resolves.
    let resolved_home = home.and_then(|home| std::fs::canonicalize(home).ok());

    // Sorted so the argv is deterministic: `read_dir`'s order is whatever the
    // filesystem happens to hand back, and a test (or a bug report) comparing
    // argv byte-for-byte should not depend on that.
    let mut names: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.file_name())
        .collect();
    names.sort();

    let mut binds = Vec::new();
    let mut capped = false;
    for name in names {
        let link_path = profile.join(&name);
        // `symlink_metadata` does not follow the link, unlike `metadata` -- this
        // is what lets a real directory or file be told apart from a symlink
        // instead of being read as whatever it points at.
        let Ok(meta) = std::fs::symlink_metadata(&link_path) else {
            continue;
        };
        if !meta.file_type().is_symlink() {
            continue;
        }
        // `canonicalize` both resolves the link and confirms the target exists;
        // a target missing on the host answers `Err` here and is skipped, per
        // the doc comment above.
        let Ok(resolved) = std::fs::canonicalize(&link_path) else {
            continue;
        };
        // A link that stays inside the profile (a relative link to a sibling
        // entry, most likely) needs nothing: the parent bind already carries it.
        if resolved.starts_with(&canonical_profile) {
            continue;
        }

        // D1: only a name and a resolved path free of devpod's own `--mount`
        // separators can occupy that spec without one rewriting a field
        // beside it (see the doc comment above). Non-UTF-8 is refused with the
        // same reasoning `to_string_lossy` would otherwise paper over with a
        // replacement character that no longer names the entry it came from.
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if name_str.contains(',') || name_str.contains('=') {
            continue;
        }
        let Some(resolved_str) = resolved.to_str() else {
            continue;
        };
        if resolved_str.contains(',') || resolved_str.contains('=') {
            continue;
        }

        // D2: the credential's position under the parent bind is where a
        // container reads and writes its own login. A real profile keeps it as
        // a real file the parent bind already carries, but nothing enforces
        // that upstream of here -- `claude::has_credential` decides `Bound`
        // with `is_file`, which follows a symlink. So this one entry is not
        // skipped: it gets the same shadowing bind as any other escaping link,
        // but read-write (decided below), so a refresh in place still lands
        // somewhere real instead of finding a dangling link under the parent
        // bind and failing outright.
        let readonly = name_str != claude::CREDENTIALS_FILENAME;

        // D2: only a regular file or a directory has any legitimate use
        // mounted here.
        let Ok(target_meta) = std::fs::metadata(&resolved) else {
            continue;
        };
        if !(target_meta.is_file() || target_meta.is_dir()) {
            continue;
        }

        // D2: refuse catastrophic targets -- an ancestor of (or the whole of)
        // the *profile being bound*, `/` included. A link to `/` itself is
        // caught here too without a separate case: `canonical_profile` is
        // always absolute, so it always `starts_with("/")`. This check needs
        // no resolved root at all, which is exactly why it runs
        // unconditionally rather than only when `resolved_root` is `Some`.
        // It only catches `$HOME` when the profile being bound is itself
        // under `$HOME` -- `canonical_profile.starts_with(&resolved)` is true
        // for `resolved == home` only in that case. A profile that is not
        // under `$HOME` (an operator-set `CLAUDE_CONFIG_DIR` elsewhere) needs
        // `ancestor_of_home` below to catch the same link.
        let ancestor_of_profile = canonical_profile.starts_with(&resolved);

        // Needs only `home` to resolve, independent of `resolved_root` --
        // this is what still catches a top-level `CLAUDE.md -> $HOME` link
        // when the profile being bound sits outside `$HOME` and no
        // `~/.claude-profiles` directory exists yet to canonicalize. Without
        // this, such a link passes `ancestor_of_profile` (the profile is not
        // under `$HOME`) and `ancestor_of_root` (there is no resolved root to
        // be an ancestor of), and the whole of `$HOME` is bound read-only
        // into the container.
        let ancestor_of_home = resolved_home
            .as_deref()
            .is_some_and(|home| home.starts_with(&resolved));

        // The remaining two checks need a resolved sibling-profiles root and
        // are skipped -- not failed closed -- when there is none to check
        // against; see the doc comment above `resolved_root`.
        //
        // An ancestor of (or the whole of) the profiles root, `$HOME`
        // included. Ordinary ancestors of the *profile itself* that are not
        // also ancestors of the profiles root (there are none in practice,
        // since a profile is one level under its root) are deliberately not
        // caught by this: the shared instructions tree a real profile links
        // into legitimately lives somewhere unrelated, like
        // `~/dotfiles/claude`.
        //
        // The other direction is narrower: a target *inside* the profiles
        // root is a threat only when it is inside a *profile*.
        // `resolved.starts_with(&canonical_profile)` above already excluded
        // every target inside *this* profile's own tree, so a target whose
        // first component under the root parses as a [`claude::ProfileName`]
        // is necessarily a sibling account's directory, not this one. Left
        // unguarded, a top-level link shaped like `<root>/bear/otter ->
        // <root>/otter` resolves to a descendant of the root, passes the
        // ancestor-only half of this check, and binds a different account's
        // credential directory into a container this profile's own name was
        // supposed to keep it out of. A dot-prefixed first component
        // (`<root>/.shared/agents`) is deliberately let through instead:
        // `ProfileName::parse` refuses a leading dot, so a dot-directory
        // under the root is, by that same rule, guaranteed not to be another
        // account's profile -- it is the shared-instructions tree every real
        // profile links into, just kept under the root instead of beside it.
        // A non-dot name like `_shared` still refuses, because nothing here
        // can tell it apart from an account.
        let ancestor_of_root = resolved_root
            .as_deref()
            .is_some_and(|root| root.starts_with(&resolved));
        let sibling_profile = resolved_root.as_deref().is_some_and(|root| {
            resolved
                .strip_prefix(root)
                .ok()
                .and_then(|rest| rest.components().next())
                .and_then(|c| c.as_os_str().to_str())
                .is_some_and(|first| claude::ProfileName::parse(first).is_some())
        });
        let catastrophic =
            ancestor_of_profile || ancestor_of_home || ancestor_of_root || sibling_profile;
        if catastrophic {
            continue;
        }

        if binds.len() >= MAX_DANGLING_SYMLINK_BINDS {
            capped = true;
            continue;
        }
        binds.push(DanglingSymlinkBind {
            name: name_str.to_owned(),
            resolved,
            readonly,
        });
    }
    (binds, capped, false)
}

// ===========================================================================
// the host's GitHub token, asked for once per launch
// ===========================================================================

/// The host's GitHub token, resolved at most once for the whole launch.
///
/// Python memoizes `resolve_token` for the life of the process so that a single
/// run handing the token to both `devpod up` and `devpod ssh` unlocks a keyring
/// once and warns once. `clients::gh` deliberately left that out — it is
/// per-command state, the same kind as the memoized `devpod list` — so it lives
/// here, where the thing that makes both calls is.
///
/// The "warns once" half is the same fact: the event is produced by the *first*
/// ask and by no later one, so a launch that forwards the token twice reports one
/// notice rather than two.
#[derive(Debug, Default)]
pub(crate) struct HostToken {
    asked: OnceCell<TokenLookup>,
}

/// What a provisioning pass saw of the container's Claude config directory, held
/// where both ends of the launch can reach it.
///
/// A sibling of [`HostToken`] and for the same structural reason: the two ends
/// never meet. Only a probe inside the container can read that container's mount
/// table, so the pass is the only thing that can learn this; and the session that
/// follows is the only thing that spends it. Between them sit `workspace_up` and
/// every caller of it.
///
/// Deliberately *not* a field on [`Host`]. `Host` is a value -- `Clone`, `Eq`,
/// `Default`, and shared across threads by tests that spawn a scope around it --
/// and interior mutability in it would cost that type its `Sync`. This is an
/// observation about one container, which is not a value the host has.
///
/// Empty until a pass answers. Empty is not [`ClaudeConfig::Ours`]: it forwards no
/// login at all. See [`crate::clients::claude`] for why that is the safe direction.
///
/// Held behind a [`RefCell`] rather than a [`Cell`], since [`ClaudeObservation`]
/// carries [`ClaudeMountFacts`] once a mount's source is known, and `Cell::get`
/// needs `Copy`. `ClaudeObservation` is cheap to clone -- one small struct, at
/// most one short path -- so the cost this pays for the wider payload is nothing
/// a per-launch value notices.
#[derive(Debug, Default)]
pub(crate) struct ClaudeSeen(RefCell<ClaudeObservation>);

impl ClaudeSeen {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    fn set(&self, seen: ClaudeObservation) {
        *self.0.borrow_mut() = seen;
    }

    fn get(&self) -> ClaudeObservation {
        self.0.borrow().clone()
    }
}

/// What a live pass learned about the container's Claude config directory --
/// [`ClaudeConfig`] and [`ClaudeMountFacts`] together, which is what crosses from
/// [`Provision::provision_tools`] into [`ClaudeSeen`]. Kept separate from
/// [`crate::flows::provision::Pass`], which also carries `Provisioning`: that is
/// the pass's own outcome, and this is deliberately narrower.
///
/// `Default` is "nothing observed", the same reading [`ClaudeSeen`] gave an
/// absent [`ClaudeConfig`] before this widened: [`Self::config`] is `None` and
/// [`Self::mount`]'s facts are all `None` too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ClaudeObservation {
    config: Option<ClaudeConfig>,
    mount: ClaudeMountFacts,
}

impl ClaudeObservation {
    /// From a live pass's own two facts.
    fn from_pass(config: Option<ClaudeConfig>, mount: ClaudeMountFacts) -> Self {
        Self { config, mount }
    }

    /// From [`Provision::remembered_claude`], which only ever answers the
    /// ownership question -- a host-side record has no live mount to report, so
    /// every mount fact reads "unknown" here rather than a guessed one.
    fn remembered(config: Option<ClaudeConfig>) -> Self {
        Self {
            config,
            mount: ClaudeMountFacts::default(),
        }
    }

    /// Who owns the container's Claude config directory, as far as this launch
    /// knows.
    pub(crate) fn config(&self) -> Option<ClaudeConfig> {
        self.config
    }

    /// The raw mount facts a `--claude-profile` bind's verification needs.
    pub(crate) fn mount(&self) -> &ClaudeMountFacts {
        &self.mount
    }
}

impl HostToken {
    pub fn new() -> Self {
        Self::default()
    }

    /// The lookup, asking gh only the first time.
    ///
    /// The notice — if the lookup has one to make — is pushed only on the ask that
    /// performed it.
    pub(crate) fn lookup(
        &self,
        runner: &dyn Runner,
        host: &gh::HostEnv,
        notices: &mut dyn Notices<LaunchNotice>,
    ) -> &TokenLookup {
        if let Some(remembered) = self.asked.get() {
            return remembered;
        }
        // Not timed here: `clients::gh` spans the trip at the spawn, which is the
        // only place that can tell an ask that reached gh from one `resolve_token`
        // answered out of the environment.
        let lookup = gh::resolve_token(runner, host);
        if let TokenLookup::Unavailable(event) = &lookup {
            notices.say(LaunchNotice::NoGitHubToken(*event));
        }
        // A second caller racing in loses the value it computed, which is fine:
        // both are answers to the same question, and only one notice was pushed.
        let _ = self.asked.set(lookup);
        self.asked.get().expect("the lookup was just stored")
    }

    /// The token, or nothing to forward.
    pub(crate) fn token(
        &self,
        runner: &dyn Runner,
        host: &gh::HostEnv,
        notices: &mut dyn Notices<LaunchNotice>,
    ) -> Option<&Token> {
        self.lookup(runner, host, notices).token()
    }
}

// ===========================================================================
// the `devpod up` request
// ===========================================================================

/// Which IDE devpod should open, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ide<'a> {
    /// `--ide none`. dl attaches a terminal shell, so devpod's configured default
    /// IDE (usually vscode) must not open a window on every `dl <ws>`.
    NoIde,
    /// `--ide <name>` — `dl <ws> code` asks for vscode.
    Named(&'a str),
}

impl<'a> Ide<'a> {
    /// The word devpod is given. Passed always, never omitted: the default has to
    /// be stated or devpod applies its own.
    pub(crate) fn word(self) -> &'a str {
        match self {
            Self::NoIde => "none",
            Self::Named(name) => name,
        }
    }
}

/// How much of the container this `up` is asking devpod to rebuild.
///
/// A sum rather than Python's `recreate: bool, reset: bool`, which spells four
/// states for three meanings and leaves `--recreate --reset` askable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Rebuild {
    /// Reuse whatever is there — the everyday launch.
    #[default]
    Reuse,
    /// `--recreate`: rebuild the container from the devcontainer config.
    Recreate,
    /// `--reset`: clean slate.
    Reset,
}

impl Rebuild {
    fn flag(self) -> Option<&'static str> {
        match self {
            Self::Reuse => None,
            Self::Recreate => Some("--recreate"),
            Self::Reset => Some("--reset"),
        }
    }
}

/// How devpod is told which workspace this is.
///
/// Python carries `workspace_id` (devpod's `--id`, passed only when creating) and
/// `workspace_identity` (the id it is known by either way) as two independent
/// optionals, then reduces them with `workspace_identity or workspace_id`. Of the
/// four combinations three are meaningful and one — an `--id` with no identity —
/// is unreachable only by the callers' good behaviour. These are the three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Naming<'a> {
    /// A create: `--id <id>` goes to devpod, and that id is also the identity.
    Create { workspace_id: &'a str },
    /// devpod already knows the workspace: no `--id`, and the identity is the id
    /// it answers to.
    Known { workspace_id: &'a str },
    /// Nothing names it. No launch lock to key, no `DEVLAUNCH_WORKSPACE_ID` stamp
    /// and no tools to lend — the caller shapes that reach here are not the
    /// concurrent-launch ones.
    Anonymous,
}

impl<'a> Naming<'a> {
    /// devpod's `--id`, which is passed only when creating.
    fn create_as(self) -> Option<&'a str> {
        match self {
            Self::Create { workspace_id } => Some(workspace_id),
            Self::Known { .. } | Self::Anonymous => None,
        }
    }

    /// The id the workspace is known by, when anything knows it.
    pub fn identity(self) -> Option<&'a str> {
        match self {
            Self::Create { workspace_id } | Self::Known { workspace_id } => Some(workspace_id),
            Self::Anonymous => None,
        }
    }
}

/// Remove the containers a forgotten earlier incarnation of `workspace_id`
/// left, and say so.
///
/// `source` counts as the workspace's clone only when it is the directory
/// devlaunch clones `workspace_id` into, `<clone root>/<owner>/<repo>/<id>`: a
/// local folder is the user's, and a compose project they started there by hand
/// is not a leftover; a repository's directory above the clones holds other
/// workspaces' clones, whose containers are not this one's.
fn sweep_leftovers(
    runner: &dyn Runner,
    host: &Host,
    workspace_id: &str,
    source: &str,
    notices: &mut dyn Notices<LaunchNotice>,
) {
    let source = Path::new(source);
    let clone_root = crate::domain::xdg::clone_root_in(&host.cache_dir);
    let clone =
        crate::domain::xdg::is_clone_of(&clone_root, source, workspace_id).then_some(source);
    match crate::flows::orphan_containers::sweep(
        runner,
        host.devpod_home.as_ref(),
        workspace_id,
        clone,
    ) {
        OrphanSweep::Removed { names, .. } => {
            notices.say(LaunchNotice::LeftoverContainersRemoved {
                workspace_id: workspace_id.to_owned(),
                names,
            })
        }
        OrphanSweep::NotListed { reason } => {
            notices.say(LaunchNotice::LeftoverContainersNotListed {
                workspace_id: workspace_id.to_owned(),
                reason,
            })
        }
        OrphanSweep::NotRemoved { names, reason, .. } => {
            notices.say(LaunchNotice::LeftoverContainersNotRemoved {
                workspace_id: workspace_id.to_owned(),
                names,
                reason,
            });
        }
        OrphanSweep::Nothing | OrphanSweep::NoDocker => {}
    }
}

#[cfg(test)]
mod leftover_tests {
    use devlaunch_test_support::{FakeRunner, Response};

    use super::*;
    use crate::clients::devpod_home::{agent_compose_file, devpod_home_with};

    fn host_with(home: &DevpodHome, cache: &Path) -> Host {
        let mut host = Host::from_process(cache);
        host.devpod_home = Some(home.clone());
        host
    }

    /// A workspace devpod has no record of, about to be created over containers
    /// an older one left: they go before the `up`, and the launch names them. A
    /// container that only names the clone counts, because the clone is dl's.
    #[test]
    fn leftovers_of_a_forgotten_workspace_are_removed_before_the_up() {
        let home = devpod_home_with(&[]);
        let cache = Path::new("/cache/devlaunch");
        let clone = crate::domain::xdg::clone_root_in(cache).join("o/r/ws");
        let fake = FakeRunner::new();
        fake.script(
            ["docker", "ps"],
            Response::stdout(format!(
                "aaa\tdev_ws\t{dir}\t{dir}/a.yml,{agent}\nbbb\tside_ws\t{dir}\t{dir}/b.yml\n",
                dir = clone.join(".devcontainer").display(),
                agent = agent_compose_file(&home, "default", "ws").display(),
            )),
        );
        let mut notices: Vec<LaunchNotice> = Vec::new();

        sweep_leftovers(
            &fake,
            &host_with(&home, cache),
            "ws",
            &clone.display().to_string(),
            &mut notices,
        );

        assert_eq!(
            fake.args_to("docker").last().expect("a removal"),
            &["rm", "--force", "aaa", "bbb"]
        );
        assert_eq!(
            notices,
            [LaunchNotice::LeftoverContainersRemoved {
                workspace_id: "ws".to_owned(),
                names: NonEmpty::of(["dev_ws".to_owned(), "side_ws".to_owned()])
                    .expect("two names"),
            }]
        );
    }

    /// A docker that will not list its containers is said, in its own words,
    /// and nothing is removed.
    #[test]
    fn a_listing_docker_refuses_is_said_in_dockers_words() {
        let home = devpod_home_with(&[]);
        let fake = FakeRunner::new();
        fake.script(["docker", "ps"], Response::failed(1, "daemon is down\n"));
        let mut notices: Vec<LaunchNotice> = Vec::new();

        sweep_leftovers(
            &fake,
            &host_with(&home, Path::new("/cache/devlaunch")),
            "ws",
            "/home/me/ws",
            &mut notices,
        );

        assert_eq!(
            notices,
            [LaunchNotice::LeftoverContainersNotListed {
                workspace_id: "ws".to_owned(),
                reason: "docker ps failed (Code(1)): daemon is down".to_owned(),
            }]
        );
        assert_eq!(fake.args_to("docker").len(), 1, "a listing and no removal");
    }

    /// A docker that will not remove the leftovers is said, with their names
    /// and docker's words.
    #[test]
    fn a_removal_docker_refuses_is_said_in_dockers_words() {
        let home = devpod_home_with(&[]);
        let fake = FakeRunner::new();
        fake.script(
            ["docker", "ps"],
            Response::stdout(format!(
                "aaa\tdev_ws\t/x\t{}\n",
                agent_compose_file(&home, "default", "ws").display()
            )),
        );
        fake.script(["docker", "rm"], Response::failed(1, "daemon said no\n"));
        let mut notices: Vec<LaunchNotice> = Vec::new();

        sweep_leftovers(
            &fake,
            &host_with(&home, Path::new("/cache/devlaunch")),
            "ws",
            "/home/me/ws",
            &mut notices,
        );

        assert_eq!(
            notices,
            [LaunchNotice::LeftoverContainersNotRemoved {
                workspace_id: "ws".to_owned(),
                names: NonEmpty::of(["dev_ws".to_owned()]).expect("one name"),
                reason: "docker rm failed (Code(1)): daemon said no".to_owned(),
            }]
        );
    }

    /// A local folder is the user's directory: a container that names only the
    /// folder, and not devpod's directory for the workspace, is not a leftover.
    #[test]
    fn a_local_folder_is_not_treated_as_a_clone() {
        let home = devpod_home_with(&[]);
        let fake = FakeRunner::new();
        fake.script(
            ["docker", "ps"],
            Response::stdout("aaa\tmy_db\t/home/me/proj\t/home/me/proj/compose.yml\n"),
        );
        let mut notices: Vec<LaunchNotice> = Vec::new();

        sweep_leftovers(
            &fake,
            &host_with(&home, Path::new("/cache/devlaunch")),
            "proj",
            "/home/me/proj",
            &mut notices,
        );

        assert_eq!(fake.args_to("docker").len(), 1, "{:?}", fake.argvs());
        assert!(notices.is_empty());
    }

    /// A repository's directory under the clone root holds every clone of that
    /// repository: launched as a folder, it is not the clone of a workspace named
    /// after its leaf, and the live workspaces' containers under it stay.
    #[test]
    fn a_launch_at_a_clones_parent_leaves_the_clones_containers() {
        let home = devpod_home_with(&[]);
        let cache = Path::new("/cache/devlaunch");
        let repo = crate::domain::xdg::clone_root_in(cache).join("o/r");
        let fake = FakeRunner::new();
        fake.script(
            ["docker", "ps"],
            Response::stdout(format!(
                "aaa\tdev_ws\t{dir}\t{dir}/a.yml\n",
                dir = repo.join("ws/.devcontainer").display(),
            )),
        );
        let mut notices: Vec<LaunchNotice> = Vec::new();

        sweep_leftovers(
            &fake,
            &host_with(&home, cache),
            "r",
            &repo.display().to_string(),
            &mut notices,
        );

        assert_eq!(fake.args_to("docker").len(), 1, "{:?}", fake.argvs());
        assert!(notices.is_empty());
    }
}

/// One `devpod up`, as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct UpRequest<'a> {
    /// What devpod is given positionally: a clone directory on the cold path, a
    /// path or URL for a spec devpod clones itself, a workspace id for one it
    /// already has.
    pub(crate) source: &'a str,
    pub(crate) naming: Naming<'a>,
    pub(crate) ide: Ide<'a>,
    pub(crate) rebuild: Rebuild,
    /// A `devcontainer.json` path from [`spec::resolve_devcontainer_ref`].
    pub(crate) devcontainer: Option<&'a DevcontainerPath>,
    /// The image devpod uses when the repository has no devcontainer config:
    /// `[worktree] fallback_image`, read through [`Host::fallback_image`].
    pub(crate) fallback_image: Option<&'a str>,
}

impl<'a> UpRequest<'a> {
    /// The everyday launch: reuse the container, open no IDE, take the default
    /// devcontainer.
    pub(crate) fn new(source: &'a str, naming: Naming<'a>) -> Self {
        Self {
            source,
            naming,
            ide: Ide::NoIde,
            rebuild: Rebuild::Reuse,
            devcontainer: None,
            fallback_image: None,
        }
    }

    #[must_use]
    pub(crate) fn with_fallback_image(mut self, image: Option<&'a str>) -> Self {
        self.fallback_image = image;
        self
    }

    #[must_use]
    pub(crate) fn with_ide(mut self, ide: Ide<'a>) -> Self {
        self.ide = ide;
        self
    }

    #[must_use]
    pub(crate) fn with_rebuild(mut self, rebuild: Rebuild) -> Self {
        self.rebuild = rebuild;
        self
    }

    #[must_use]
    pub(crate) fn with_devcontainer(mut self, devcontainer: Option<&'a DevcontainerPath>) -> Self {
        self.devcontainer = devcontainer;
        self
    }

    /// Whether this call is here for something a sibling launch cannot have done
    /// for it.
    ///
    /// An IDE to open, a rebuild, a reset and a devcontainer variant are all
    /// requests a running workspace is not the answer to — and the variant
    /// especially, since skipping it would hand the user the default container
    /// while they asked for another one and say nothing about it.
    fn wants_more_than_a_running_workspace(&self) -> bool {
        !matches!(self.ide, Ide::NoIde)
            || !matches!(self.rebuild, Rebuild::Reuse)
            || self.devcontainer.is_some()
    }
}

/// The whole `devpod up` argv tail, in Python's exact order.
///
/// `token` goes last because Python appends it last, inside the launch lock, from
/// the context manager that owns the private file it names.
pub(crate) fn up_args(
    request: &UpRequest<'_>,
    options: &ContextOptions,
    pixi: &PixiCache,
    claude: &ClaudeProfileMount,
    creating_container: bool,
    token: &[String],
) -> Vec<String> {
    let mut args = vec!["up".to_owned(), request.source.to_owned()];
    if let Some(id) = request.naming.create_as() {
        args.push("--id".to_owned());
        args.push(id.to_owned());
        // Only on a create: devpod reads it only when it finds no devcontainer
        // config, and it decides that once, when it creates the workspace.
        if let Some(image) = request.fallback_image {
            args.push("--fallback-image".to_owned());
            args.push(image.to_owned());
        }
    }
    args.push("--ide".to_owned());
    args.push(request.ide.word().to_owned());
    if let Some(devcontainer) = request.devcontainer {
        args.push("--devcontainer-path".to_owned());
        args.push(devcontainer.as_str().to_owned());
    }
    if let Some(identity) = request.naming.identity() {
        args.push("--init-env".to_owned());
        args.push(format!("{WORKSPACE_ID_VAR}={identity}"));
    }
    if let Some(flag) = request.rebuild.flag() {
        args.push(flag.to_owned());
    }
    args.extend(options.up_args());
    args.extend(pixi.up_args());
    args.extend(claude.up_args(creating_container));
    args.extend(token.iter().cloned());
    args
}

// ===========================================================================
// serializing two `up`s of one workspace
// ===========================================================================

/// How this `up` is serialized against a sibling launch of the same workspace.
///
/// wayfinder fires a background `dl <ws> up` the moment a launch is staged, and
/// the human's second enter runs the launch itself seconds later — so two
/// concurrent `devpod up`s of one workspace is an everyday event rather than an
/// edge case, and one devpod does not promise to survive.
///
/// Four arms, and only one of them licenses the state re-check: a launch that
/// *had* to wait knows the world may have changed while it did, where the three
/// that walked in know their earlier reads still stand.
#[derive(Debug)]
pub(crate) enum Serialization {
    /// The lock was free: no sibling was mid-launch.
    WalkedIn {
        /// The flock itself. Never read; dropping it is the release.
        #[allow(dead_code)]
        guard: locks::LockGuard,
    },
    /// A sibling held it, and this launch waited this long.
    Queued {
        /// The flock itself. Never read; dropping it is the release.
        #[allow(dead_code)]
        guard: locks::LockGuard,
        /// Held for the #251 §7 public-API freeze — how long `up` queued, which
        /// the binary will report. Nothing reads it yet.
        #[allow(dead_code)]
        waited: Duration,
    },
    /// Nothing named the workspace, so there was nothing to key a lock on.
    Unkeyed,
    /// The lock file could not be opened. An unwritable cache directory — a
    /// container writing as another uid is a documented occurrence in this very
    /// cache — or a full or read-only disk. Serialization guards against a race
    /// that may not even be happening, so taking the whole command down in front
    /// of a `devpod up` that would have worked is the worse answer.
    Unavailable {
        /// Held for the #251 §7 public-API freeze — why `up` ran unserialized.
        /// Nothing reads it yet.
        #[allow(dead_code)]
        reason: String,
    },
}

impl Serialization {
    /// Whether this launch had to queue behind a sibling — Python's `waited`.
    ///
    /// Held for the #251 §7 public-API freeze — part of `up`. Only tests ask today.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn waited(&self) -> bool {
        matches!(self, Self::Queued { .. })
    }
}

/// Take the per-workspace launch lock, or say why this `up` runs unserialized.
///
/// The lock is held until the returned value is dropped, which is what keeps the
/// tools this launch lends from landing after a sibling's attach: Python holds it
/// across `provision_tools` for the same reason.
pub(crate) fn serialize_launch(
    host: &Host,
    naming: Naming<'_>,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Serialization {
    let Some(identity) = naming.identity() else {
        return Serialization::Unkeyed;
    };
    let lock_path = host.launch_lock_path(identity);
    let held = locks::hold_lock_watching(&lock_path, |_| {
        notices.say(LaunchNotice::WaitingForSiblingLaunch {
            workspace_id: identity.to_owned(),
        });
    });
    match held {
        Ok(guard) => match guard.contention() {
            Contention::WalkedIn => Serialization::WalkedIn { guard },
            Contention::Queued { waited } => {
                // The one measurement only the blocking call can make.
                timing::record("lock wait", waited);
                Serialization::Queued { guard, waited }
            }
        },
        Err(error) => {
            let reason = lock_reason(&error);
            notices.say(LaunchNotice::LaunchLockUnavailable {
                workspace_id: identity.to_owned(),
                reason: reason.clone(),
            });
            Serialization::Unavailable { reason }
        }
    }
}

pub(crate) fn lock_reason(error: &LockError) -> String {
    match error {
        LockError::CreateParent { failure, .. }
        | LockError::Open { failure, .. }
        | LockError::Acquire { failure, .. } => failure.message.clone(),
        // No OS failure to quote: every syscall succeeded and the file kept being
        // replaced anyway. The count is the whole of what there is to say.
        LockError::Superseded { attempts, .. } => {
            format!("the lock file was replaced under this run {attempts} times")
        }
    }
}

// ===========================================================================
// lending the tools in
// ===========================================================================

/// Lending the host's tools into a running container — `tools.provision_tools`.
///
/// A trait rather than a call into [`crate::flows::provision`], for two reasons.
/// The provisioning flow is a milestone of its own (M8) and this one must not
/// wait on it; and it is the one collaborator a launch test wants to *observe*
/// without a container to install into, which is exactly what Python's tests
/// patch.
///
/// It answers *one* thing, and it is not whether the tools landed: whether the pass
/// worked is reported by the pass itself (devlaunch#167/#168) and a launch does not
/// branch on it — the tools are best-effort, and a workspace with no tools is still
/// a workspace. What it answers is [`DevpodMissing`], because that is not a failure
/// of the thing being attempted: Python gives `DevpodNotInstalled` a class its
/// `except OSError` cannot catch, so it travels out of the launch and `main()`
/// renders exit 127 for it. A trait returning `()` could not carry that, and the
/// binary had to keep a `Cell` beside the launch to reconstruct it — after the
/// session Python never reached.
///
/// `occasion` is the one thing the launch knows that the pass cannot work out for
/// itself: whether the container it is about to speak to has just been through a
/// `devpod up` or was already running when this launch arrived. It travels as a
/// parameter rather than as two trait methods because it is not a different
/// operation — every implementation does the same thing with it, and one of them
/// (a host-side verdict cache) is the only reason it is asked at all.
pub trait Provision {
    /// The pass, and what it saw of the container's Claude config directory.
    ///
    /// `Ok(None)` from a pass that could not tell — a trip that did not get
    /// through, a report without the keys, a remembered verdict from before the
    /// marker carried the fact. It is not a synonym for "nobody else owns it": the
    /// caller forwards the host's Claude login only on `Ok(Some(Ours))`.
    fn provision_tools(
        &self,
        runner: &dyn Runner,
        workspace_id: &str,
        occasion: PassOccasion,
        title: Option<&str>,
    ) -> Result<Option<ClaudeConfig>, DevpodMissing>;

    /// What the last pass saw of this workspace's Claude config directory, from the
    /// host's own records and without a round trip.
    ///
    /// Asked on the one path that opens a session without provisioning anything:
    /// attaching to a workspace that is already up and finished creating. That is
    /// the common case, so answering `None` there would leave the credential working
    /// only on the launch that created the workspace -- which is exactly the bug
    /// this found.
    ///
    /// `None` by default, because an implementation with no host-side records has
    /// nothing to remember and no login should be forwarded on a guess.
    fn remembered_claude(&self, _workspace_id: &str) -> Option<ClaudeConfig> {
        None
    }

    /// The raw mount facts the most recent [`Self::provision_tools`] call
    /// observed, alongside the [`ClaudeConfig`] it already returned there -- see
    /// [`ClaudeMountFacts`]. A second question beside `provision_tools` rather
    /// than a wider answer to it, for the reason [`Self::remembered_claude`] is
    /// already a second method and not a wider [`Option`]: `provision_tools`'s
    /// signature is frozen (#251 §7), and this is asked immediately after it and
    /// nowhere else -- which is what keeps a pass's two facts from drifting apart
    /// without a second round trip.
    ///
    /// [`ClaudeMountFacts::default()`] -- "the probe could not say", never "no"
    /// -- for every implementation that never asked, which is every one but the
    /// real pass.
    fn last_claude_mount(&self) -> ClaudeMountFacts {
        ClaudeMountFacts::default()
    }

    /// Whether a setup pass over the container standing now began and never
    /// finished, from the host's own records and without a round trip.
    ///
    /// Asked on the fast-attach arm, which is the one path that opens a session
    /// having provisioned nothing. A `dl` killed between `devpod up` and the end of
    /// its pass leaves a container devpod calls Running *and* finished creating, so
    /// [`CreateRecord`] cannot tell it from a workspace that is ready -- and every
    /// later launch of it takes that same fast path and provisions nothing again.
    ///
    /// **Positive evidence, never the absence of it.** `false` by default, and
    /// `false` for every doubt in the real implementation: a workspace brought up by
    /// VS Code, by a hand-typed `devpod up`, or by a build older than the record has
    /// no record either, and those must go on attaching in one round trip.
    fn pass_never_finished(&self, _workspace_id: &str) -> bool {
        false
    }

    /// Whether this workspace was provisioned without a stage *this* launch needs.
    ///
    /// The other half of [`Self::pass_never_finished`], asked on the same
    /// fast-attach arm and answered from the same records. A pass that ran to
    /// completion can still have skipped a stage, because which stages a pass
    /// carries depends on what the launch that paid for it was doing: a workspace
    /// opened by `dl <ws>` was never given codex, and `dla --codex <ws>` on it is
    /// asking for something no pass has installed.
    ///
    /// **Only ever true for a launch that wants codex**, which is what keeps the
    /// warm path warm. The note on [`Launch::attach`] is the reason that matters:
    /// paying a pass on every fast attach was tried and rejected, because it put
    /// two setup-stage warnings on the hottest path dl has. This asks a question
    /// that is `false` by construction for every launch that is not a codex launch,
    /// so nothing else changes shape.
    ///
    /// `false` by default and for every doubt, exactly as its sibling is: a
    /// workspace with no marker to read is one the pass will visit anyway.
    fn stage_missing_for_this_launch(&self, _workspace_id: &str) -> bool {
        false
    }
}

/// A launch that lends nothing — `DEVLAUNCH_NO_TOOLS`, and every test that is not
/// about provisioning.
/// Held for the #251 §7 public-API freeze — the `up` a caller asks for with
/// nothing lent. Only tests choose it today.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Default)]
pub(crate) struct NoProvisioning;

impl Provision for NoProvisioning {
    /// The occasion is ignored, and that is the whole of what "lends nothing"
    /// means: there is no pass for it to decide anything about.
    fn provision_tools(
        &self,
        _runner: &dyn Runner,
        _workspace_id: &str,
        _occasion: PassOccasion,
        _title: Option<&str>,
    ) -> Result<Option<ClaudeConfig>, DevpodMissing> {
        Ok(None)
    }
}

/// Lending the host's tools into every workspace devlaunch opens — the real
/// [`Provision`], moved out of the `dl` binary by #340.
///
/// The host facts are read once, when the value is built, rather than per pass:
/// a launch can provision twice (a sibling's `up` won the race, then this one's
/// `up` ran) and a switch that changed between them would make one launch two
/// different launches. The verdict cache is built here for the same reason and one
/// more — it is two paths, and resolving either of them a second time is how the
/// pass that *writes* a marker and the pass that *reads* one come to disagree about
/// where markers live.
///
/// `events` is the caller's sink, and it is the only thing that used to keep this
/// type in the binary: the pass streams [`ProvisionEvent`]s *while it runs*, because
/// a cold install moves hundreds of megabytes and a warning about it is worth
/// nothing an hour later. Held behind a [`RefCell`] because [`Provision`] answers
/// through `&self` and a sink is written to; that is a borrow the launch cannot
/// contend with, since one launch makes one pass at a time.
pub struct ToolProvisioning<'e> {
    switches: Switches,
    host: Option<HostLayout>,
    verdicts: VerdictCache,
    events: RefCell<&'e mut dyn Notices<ProvisionEvent>>,
    /// What the most recent live pass saw of the mount, for
    /// [`Provision::last_claude_mount`] to hand back right after
    /// `provision_tools` returns -- see that method's doc for why this is a
    /// second question rather than a wider answer to the first.
    last_claude_mount: RefCell<ClaudeMountFacts>,
}

impl<'e> ToolProvisioning<'e> {
    /// What this host will lend, whether it may, what it remembers, and where its
    /// events go.
    ///
    /// `cache` is the caller's for the reason [`Host::from_process`] takes it: the
    /// caller has already resolved devlaunch's cache directory for everything else,
    /// and a second answer here could disagree with the first.
    pub fn from_env(cache: &Path, events: &'e mut dyn Notices<ProvisionEvent>) -> Self {
        // Located once and handed to both, so the verdict cache and the trust merge
        // read the same devpod records.
        let devpod_home = DevpodHome::locate();
        Self {
            switches: Switches::from_env(),
            // `None` is a machine with no home directory to look in: nothing to
            // lend, rather than nothing to do — the setup pass still runs, because
            // the stages it carries are not tools work.
            host: HostLayout::from_env(devpod_home.clone()),
            // A `None` devpod home here means something else again: no file to
            // check a remembered verdict against, so nothing is ever trusted and
            // every pass travels, exactly as it did before the cache existed.
            verdicts: VerdictCache::under(cache, devpod_home),
            events: RefCell::new(events),
            last_claude_mount: RefCell::new(ClaudeMountFacts::default()),
        }
    }

    /// The same provisioning, with the codex stage decided by what `verb` runs.
    ///
    /// Takes the verb rather than an agent name so that
    /// [`RemoteCommand::agent`] stays crate-private: which programs devlaunch knows
    /// as agents is core's fact (`clients::herdr::AGENT_NAMES`), and a binary that
    /// had to name "codex" itself would be a second copy of that list. A verb with no
    /// command — `up`, `code`, a bare attach — asks for nothing and leaves the switch
    /// at [`provision::CodexSwitch::Skip`].
    pub fn for_verb(self, verb: &LaunchVerb) -> Self {
        let agent = match verb {
            LaunchVerb::Attach { command } => command.as_ref().and_then(RemoteCommand::agent),
            _ => None,
        };
        Self {
            switches: self.switches.for_agent(agent),
            ..self
        }
    }
}

impl Provision for ToolProvisioning<'_> {
    fn provision_tools(
        &self,
        runner: &dyn Runner,
        workspace_id: &str,
        occasion: PassOccasion,
        title: Option<&str>,
    ) -> Result<Option<ClaudeConfig>, DevpodMissing> {
        let provisioned = {
            let mut events = self.events.borrow_mut();
            provision::provision_tools(
                runner,
                workspace_id,
                occasion,
                self.switches,
                title,
                self.host.as_ref(),
                Some(&self.verdicts),
                &mut **events,
            )
        };
        // Every way of coming up empty is an arm of `Provisioning`, and none of them
        // is worth an event beyond the ones above: the workspace is up and the user
        // asked for a session, not for an install. A devpod that has gone missing is
        // the one answer that travels — the launch cannot go on without it, and the
        // launch ends with it.
        //
        // `CachedProvisioned` is silent for the same reason, and deliberately so: it
        // is the arm where a launch did *less* than it used to, and a word about it
        // would put a sentence on the terminal of every prewarm to announce that
        // nothing happened. `DEVLAUNCH_TIMING=1` is where a missing round trip is
        // worth reading, and it shows there as the trip that is not in the list.
        // The Claude fact travels; every arm of `Provisioning` still says nothing.
        provisioned.map(|pass| {
            let _: Provisioning = pass.provisioning;
            *self.last_claude_mount.borrow_mut() = pass.claude_mount().clone();
            pass.claude()
        })
    }

    fn remembered_claude(&self, workspace_id: &str) -> Option<ClaudeConfig> {
        self.verdicts.remembered_claude(workspace_id)
    }

    fn last_claude_mount(&self) -> ClaudeMountFacts {
        self.last_claude_mount.borrow().clone()
    }

    fn pass_never_finished(&self, workspace_id: &str) -> bool {
        self.verdicts.pass_never_finished(workspace_id)
    }

    fn stage_missing_for_this_launch(&self, workspace_id: &str) -> bool {
        // Gated on the codex switch before the cache is read at all, so a launch
        // that is not a codex launch cannot be told to pay a pass by a marker that
        // disagrees for some other reason. `trusted` is the whole question once we
        // are here: it compares the switches a marker was written under against the
        // ones this launch wants, and its own note names this exact case.
        matches!(self.switches.codex, provision::CodexSwitch::Install)
            && !self.verdicts.trusted(workspace_id, self.switches)
    }
}

// ===========================================================================
// `devpod up`
// ===========================================================================

/// What bringing the workspace up turned out to be.
///
/// Python answers with a `CompletedProcess` whose `returncode` is 0 for both of
/// the first two arms, which is what made the prewarm's worth invisible: the one
/// fact a caller needs — did *this* launch pay for the container — is exactly
/// what the return value dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UpOutcome {
    /// `devpod up` ran and succeeded.
    Started,
    /// The sibling this launch waited on had already brought the workspace up, so
    /// re-running `devpod up` would re-walk a whole container lifecycle to arrive
    /// where the workspace already is. Nothing was asked of devpod but the state
    /// re-check the wait bought.
    SkippedSiblingWon,
    /// `devpod up` ran and refused. devpod's own diagnostics are already on the
    /// user's stderr — the call inherits this process's streams, as Python's does.
    Refused { exit: Exit },
}

impl UpOutcome {
    /// Whether the workspace can be attached to.
    ///
    /// Held for the #251 §7 public-API freeze — part of `up`. No caller yet.
    #[allow(dead_code)]
    pub(crate) fn succeeded(self) -> bool {
        !matches!(self, Self::Refused { .. })
    }
}

/// Start or create a workspace.
///
/// One `up` per workspace at a time, serialized over the per-workspace launch
/// lock (see [`serialize_launch`]). The loser waits; and a loser that *had* to
/// wait re-checks the state before doing anything, because the most likely reason
/// for the wait is that the winner just brought this very workspace up. That
/// re-check is one status round trip paid only on contention; the everyday
/// uncontended `up` pays nothing but the flock itself.
///
/// The skip does not apply when the call is there for a side effect the sibling
/// cannot have had — see [`UpRequest::wants_more_than_a_running_workspace`].
///
/// Charged to the `devpod-up` stage, as Python's `@timing.staged("devpod-up")`
/// charges it, and failed only when devpod never ran: a devpod that answered with
/// a refusal completed the stage.
// Eight parameters, one over clippy's line, and the eighth is the reason: a pass
// learns who owns the container's Claude config directory and the session that
// follows spends it, so the slot has to travel with the launch. Bundling these into
// a context struct would gather values with three different lifetimes and one
// `&mut` for the sake of the count.
#[allow(clippy::too_many_arguments)]
pub(crate) fn workspace_up(
    context: &mut CommandContext<'_>,
    host: &Host,
    token: &HostToken,
    claude_seen: &ClaudeSeen,
    provision: &dyn Provision,
    request: &UpRequest<'_>,
    title: Option<&str>,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<UpOutcome, NotRun> {
    timing::stage_result(timing::Stage::DevpodUp, || {
        up_under_stage(
            context,
            host,
            token,
            claude_seen,
            provision,
            request,
            title,
            notices,
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn up_under_stage(
    context: &mut CommandContext<'_>,
    host: &Host,
    token: &HostToken,
    claude_seen: &ClaudeSeen,
    provision: &dyn Provision,
    request: &UpRequest<'_>,
    title: Option<&str>,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<UpOutcome, NotRun> {
    let options = context_options(
        context.runner(),
        &host.context_options_cache(),
        host.devpod_config().as_deref(),
        SystemTime::now(),
    );
    let pixi = PixiCache::ensure(host.pixi_cache_source());
    notices.say_all(pixi.notice());
    let claude_mount = ClaudeProfileMount::ensure(host);

    // Taken here, so the lock covers the state re-check, the `up` and the tools:
    // a launch waiting on a prewarm must not attach before the tools land.
    let serialization = serialize_launch(host, request.naming, notices);

    // The same question the fast-attach arm asks, asked again on the other side of
    // the wait. The sibling this launch waited out is the most likely author of a
    // create that died in its hooks, and it leaves the container *running* — so
    // `is_running` alone would hand the loser exactly the workspace the fast-attach
    // guard exists to refuse, and the wait is what put it here. Re-read rather than
    // carried down from that guard, because the sibling may well have finished
    // successfully while this launch was blocked, and then the skip is right.
    if let Some(identity) = request.naming.identity()
        && serialization.waited()
        && !request.wants_more_than_a_running_workspace()
        && is_running(context.runner(), identity)
        && create_record(host.devpod_home.as_ref(), identity) != CreateRecord::NeverCompleted
    {
        notices.say(LaunchNotice::BroughtUpBySibling {
            workspace_id: identity.to_owned(),
        });
        // Spared the container lifecycle, but only after waiting out the sibling
        // still walking it — the half-won case.
        timing::observe_attach(timing::AttachShape::Partial);
        context.forget_workspaces();
        // The tools are still this call's business. "Running" says the sibling's
        // `devpod up` finished, not that its provisioning did: it may have been
        // interrupted between the two, its `up` may have failed after the
        // container started, or it may have run with the tools switched off where
        // this one does not.
        //
        // A top-up all the same, and what licenses that is not the paragraph above
        // being false but the anchor a verdict is checked against: a sibling whose
        // `up` *completed* rewrote `workspace_result.json` on its way out, which
        // leaves no marker to trust and sends this pass on the wire. So the case a
        // remembered verdict survives is the one where the sibling both completed
        // its `up` and ran its own pass — the prewarm, and the saving this is for.
        //
        // The residual is the sibling that started the container and then died
        // before devpod wrote that file: the stale result still matches, and the
        // hostname nobody set stays unset. Nothing the host can read tells that
        // apart from a container that never stopped.
        //
        // The copy is kept on this arm too, and it is not a tidiness: the sibling
        // this launch waited out may not have been `dl` at all, and `--purge`
        // destroys the cache holding the copies while leaving a foreign workspace's
        // volumes standing (devlaunch#452). It costs one write on a path that has
        // already established the create completed, which is the same condition the
        // copy is written under below. The claim it records is "dl brought this up",
        // never "dl created it".
        host.kept_copies().keep(identity, host.devpod_home.as_ref());
        let seen = provision
            .provision_tools(context.runner(), identity, PassOccasion::TopUp, title)
            .map_err(|DevpodMissing| NotRun::NotInstalled)?;
        claude_seen.set(ClaudeObservation::from_pass(
            seen,
            provision.last_claude_mount(),
        ));
        return Ok(UpOutcome::SkippedSiblingWon);
    }

    // Here rather than at the top of the launch: this is the first line on the path
    // that is about to need a provider, and every arm above it returns without
    // running an `up`. It costs a `devpod provider list` -- about half a second --
    // on the path that is already spending seconds to minutes in `devpod up`, and
    // nothing at all on the fast-attach arm, which never reaches this function.
    ensure_a_provider(context.runner(), notices);

    // Inside the launch lock and in front of the `up`: a workspace devpod holds
    // no record of gets a new compose project, and a container an older one left
    // under a fixed `container_name` makes that project's create fail. The sweep
    // does nothing for a workspace devpod still holds.
    if let Some(identity) = request.naming.identity() {
        sweep_leftovers(context.runner(), host, identity, request.source, notices);
    }

    // Give every workspace the host's gh login, whatever its devcontainer.json
    // does or does not set up for itself. The file is removed when `staged` drops,
    // which is the whole of Python's context manager — including on the path where
    // devpod fails.
    let staged = stage_token(context.runner(), host, token, notices);
    let token_args = staged
        .as_ref()
        .map(StagedToken::up_args)
        .unwrap_or_default();
    // Said here and not in `ClaudeProfileMount::ensure`, because this is the path
    // that creates a container: it is the only place that knows whether the
    // mount actually lands. `ensure` only answers what the host *could* bind --
    // a `--mount` lands only at container creation or a rebuild (devpod offers no
    // way to add one to a container it is merely reusing), so the fact that
    // decides which notice is true -- and, below, which flags are even emitted --
    // is `request.naming` together with `request.rebuild`, not `claude_mount`
    // alone. `Naming::Create` alone used to gate this and missed `recreate`/
    // `reset` against a `Naming::Known` workspace, where the container is rebuilt
    // (and the mount lands) despite carrying no `--id`.
    let creating_container = matches!(request.naming, Naming::Create { .. })
        || !matches!(request.rebuild, Rebuild::Reuse);
    match &claude_mount {
        ClaudeProfileMount::Bound {
            name,
            source,
            profiles_root,
            home,
        } if creating_container => {
            let (extra, extra_binds_capped, extra_binds_refused) =
                resolve_dangling_symlink_binds(source, profiles_root.as_deref(), home.as_deref());
            let mut extra_binds = Vec::new();
            let mut credential_bind = None;
            for bind in extra {
                if bind.readonly {
                    extra_binds.push(bind.resolved);
                } else {
                    credential_bind = Some(bind.resolved);
                }
            }
            notices.say(LaunchNotice::ClaudeProfileBound {
                name: name.clone(),
                source: source.clone(),
                extra_binds,
                extra_binds_capped,
                extra_binds_refused,
                credential_bind,
            });
        }
        ClaudeProfileMount::UnsafeSource { name, source } => {
            notices.say(LaunchNotice::ClaudeProfileSourceUnsafe {
                name: name.clone(),
                source: source.clone(),
            });
        }
        ClaudeProfileMount::Bound { name, .. } => {
            notices.say(LaunchNotice::ClaudeProfileMountUnappliable { name: name.clone() });
        }
        ClaudeProfileMount::NotAsked
        | ClaudeProfileMount::NotAName { .. }
        | ClaudeProfileMount::NoRoot { .. }
        | ClaudeProfileMount::Missing { .. } => {}
    }
    let args = up_args(
        request,
        &options,
        &pixi,
        &claude_mount,
        creating_container,
        &token_args,
    );
    // Said here rather than where the options are read, so the line and the argv
    // cannot disagree: this is the one production site that turns those options
    // into flags, and it is on the far side of every arm that returns without
    // running an `up` at all.
    notices.say(options.dotfiles_notice());
    let agent = HostAgent::of(host);
    notices.say_all(agent.notice());
    // Only on the `up`, and only when there is no agent: this is what
    // `${localEnv:SSH_AUTH_SOCK}` in any devcontainer.json resolves to, and `up` is
    // the one call that resolves a manifest's mounts. It does not touch
    // `host.ssh_auth_sock`, which is the ssh control socket's identity
    // (devlaunch#389) and has to go on naming what the *host* has.
    let env = match &agent {
        HostAgent::Live => EnvSpec::inherited(),
        HostAgent::Absent { .. } => match absent_agent_socket(host) {
            Some(path) => EnvSpec::inherited().and(SSH_AUTH_SOCK_VAR, path.display().to_string()),
            None => EnvSpec::inherited(),
        },
    };

    // This launch is the one paying for the `up`, so no prewarm saved it from
    // anything — whether or not one was fired.
    timing::observe_attach(timing::AttachShape::Miss);
    // A create is what the event log calls a cold launch: devpod did not list
    // this workspace, so this `up` builds it rather than starting it.
    timing::observe_up(
        request.naming.identity(),
        matches!(request.naming, Naming::Create { .. }),
    );
    // The build runs for minutes in the foreground; it leads a process group of
    // its own so a Ctrl-C (or `kill -INT <pid>`) tears the whole build down with
    // `dl` rather than orphaning it holding the launch lock.
    //
    // Watched rather than run blind, for one line. devpod's lock acquire is a
    // blocking `flock` with no deadline, so an `up` behind another process's hold
    // on this workspace -- the usual holder being a `devpod up` that outlived its
    // `dl` -- returns when that holder dies and not before, and nothing downstream
    // of this call can report what the call never returns from. `rm` has watched
    // for the same line since devlaunch#484; the launch was the verb that did not
    // (devlaunch#600). Both of devpod's streams are read, because the line is an
    // `info` and devpod logs those to stdout. Said once: devpod repeats itself
    // every five seconds, and advice on that timer buries itself. The id is the
    // one `kill` wants, which for a workspace nothing named is whatever devpod
    // was handed as the source.
    //
    // And then *cleared*, rather than described (devlaunch#602). Everything the
    // notice used to tell the reader to go and do in another terminal, dl can do
    // from here: `kill` already draws the one distinction that makes it safe, so
    // this reaches the same sweep and carries on. The `up` above is not restarted
    // or abandoned — devpod's acquire is a poll loop behind that five-second line,
    // so the *blocked* `up` takes the flock itself within five seconds of the
    // holder letting go, measured on the host in devlaunch#602. Nothing here waits
    // for that: the sweep returns and the `up` this is watching goes on to build.
    //
    // Said once per launch, and swept on the first line and then again every
    // [`devpod::SWEEP_AGAIN_EVERY`] lines, which is [`devpod::LockWait`]'s count.
    // Not on every line: the sweep reads the process table and spends the
    // escalation's grace, and devpod's line arrives every five seconds for as
    // long as anything is still held. But not only once either: a holder the
    // first sweep spared, because a live `dl` was behind it, is an orphan the
    // moment that `dl` dies, and a launch that never looks again waits on it
    // forever. A later sweep speaks only when it signalled something.
    //
    // The runner is lifted out of `context` first because the closure needs it too
    // — `runner()` hands back a borrow of the command's lifetime rather than of
    // `context`, so the `forget_workspaces` below still has its `&mut`.
    let runner = context.runner();
    // The id `kill` wants, or the `up`'s source where nothing named it, resolved
    // once: it is what the notice reports and what the sweep is aimed at, and two
    // resolutions could aim at a workspace the notice did not name.
    let blocked_on = request
        .naming
        .identity()
        .unwrap_or(request.source)
        .to_owned();
    let mut lock_wait = devpod::LockWait::default();
    let exit = devpod::run_watching_for_silence(
        runner,
        &Call::new(args)
            .leading_its_own_group()
            .whose_output_is_progress()
            .with_env(env)
            .quieting(context.load_warnings().clone()),
        UP_QUIET_REPORT,
        &mut |heard| {
            let line = match heard {
                Heard::Line(line) => line,
                Heard::Quiet(quiet) => {
                    notices.say(LaunchNotice::UpHasGoneQuiet { quiet });
                    return;
                }
            };
            // Before the lock arm, and not behind `said`: these are the failure
            // being watched for, where the lock line is a wait that may resolve.
            if let Some(path) = devpod::names_a_missing_mount_source(line) {
                notices.say(LaunchNotice::MountSourceMissing {
                    path: path.to_owned(),
                });
                return;
            }
            if devpod::says_a_mount_source_was_empty(line) {
                notices.say(LaunchNotice::MountSourceEmpty);
                return;
            }
            let first = match lock_wait.read(line) {
                devpod::LockLine::Nothing => return,
                devpod::LockLine::First => true,
                devpod::LockLine::SweepAgain => false,
            };
            if first {
                notices.say(LaunchNotice::UpBlockedOnTheLock {
                    workspace_id: blocked_on.clone(),
                });
            }
            // The grace period, really spent, as the binary spends it for `kill`:
            // this call site is core's own, and there is no launch-side clock to
            // thread through eight parameters for the sake of two seconds that
            // only elapse when an orphan actually has to be signalled.
            let released = kill::release_the_lock(runner, &blocked_on, &mut std::thread::sleep);
            if first || released.signalled_any() {
                notices.say(LaunchNotice::SweptTheLockHolders {
                    workspace_id: blocked_on.clone(),
                    released,
                });
            }
        },
    )?;
    // `up` creates and starts workspaces, so any snapshot of `devpod list` taken
    // before it is now out of date.
    context.forget_workspaces();

    if !exit.is_success() {
        return Ok(UpOutcome::Refused { exit });
    }
    // Only after a successful `up`: there is no container to install into
    // otherwise. Inside the lock, for the reason it was taken above.
    if let Some(identity) = request.naming.identity() {
        // The tail of a completed `up`, and **before** the pass rather than after
        // it. devpod has just rewritten `workspace_result.json`, which is the one
        // document naming this container's volumes, and the pass below can fail and
        // take the whole launch with it while the container and its volumes stand.
        // A copy written on the other side of that pass would be the one launch
        // whose volumes nothing ever names. See [`crate::flows::kept_copies`].
        host.kept_copies().keep(identity, host.devpod_home.as_ref());
        // A devpod that went missing between the `up` that just worked and the pass
        // that follows it takes the launch with it, as Python's exception does: there
        // is no session to hand over without the binary that opens one.
        //
        // `AfterUp`, so this pass always travels. The `up` above either created the
        // container or started a stopped one, and both rebuild the UTS namespace
        // from the container's config — the hostname stage has to run again before
        // the session reads a prompt, whatever any remembered verdict says about
        // the tools.
        let seen = provision
            .provision_tools(context.runner(), identity, PassOccasion::AfterUp, title)
            .map_err(|DevpodMissing| NotRun::NotInstalled)?;
        claude_seen.set(ClaudeObservation::from_pass(
            seen,
            provision.last_claude_mount(),
        ));
    }
    drop(serialization);
    Ok(UpOutcome::Started)
}

/// Whether an ssh-agent reaches this `up`, and what the host said if not.
///
/// Answered from the value `Host` already carries for the control-socket identity
/// (devlaunch#389) plus one `stat`: a variable that names a path no agent listens
/// on forwards exactly as much as an unset one, and is the state a shell is left
/// in when the agent that set it has died. Not probed with `ssh-add -l`: that is
/// a subprocess with a timeout on the critical path of every `up`, to tell apart
/// "no agent" from "an agent with no keys", which nothing below distinguishes.
#[derive(Clone, Debug, PartialEq, Eq)]
enum HostAgent {
    /// `SSH_AUTH_SOCK` names a socket, so devpod is left to forward it.
    Live,
    /// It names nothing (`named: None`) or nothing that is a socket.
    Absent { named: Option<String> },
}

impl HostAgent {
    fn of(host: &Host) -> Self {
        use std::os::unix::fs::FileTypeExt;
        let Some(named) = host
            .ssh_auth_sock
            .as_deref()
            .filter(|path| !path.is_empty())
        else {
            return Self::Absent { named: None };
        };
        let is_socket = std::fs::metadata(named)
            .map(|meta| meta.file_type().is_socket())
            .unwrap_or(false);
        if is_socket {
            Self::Live
        } else {
            Self::Absent {
                named: Some(named.to_owned()),
            }
        }
    }

    fn notice(&self) -> Option<LaunchNotice> {
        match self {
            Self::Live => None,
            Self::Absent { named } => Some(LaunchNotice::NoSshAgent {
                named: named.clone(),
            }),
        }
    }
}

/// The subdirectory (under [`Host::cache_dir`], or under the fallback's own
/// per-uid directory: see `absent_agent_socket`) that holds nothing but the
/// placeholder agent socket, and never anything else.
///
/// Devpod's `ChownAgentSock` (`pkg/devcontainer/setup/setup.go`) runs
/// unconditionally after every `devpod up` and recursively
/// `Lchown`s everything under `filepath.Dir(SSH_AUTH_SOCK)` to the container's
/// remote user. Before this existed, that directory was the cache root itself,
/// so a placeholder socket at `<cache_dir>/no-agent.sock` made devpod walk and
/// chown the *entire cache* -- every clone, every control socket, the lot. A
/// dedicated directory containing only the placeholder is what keeps that walk
/// to the one file it was always meant to be about. See [`Host::absent_agent_socket`]
/// and the free function `absent_agent_socket` below for the full account.
const AGENT_SOCKET_DIR_NAME: &str = "no-agent-sock";

/// The placeholder agent socket's filename, inside [`AGENT_SOCKET_DIR_NAME`].
const AGENT_SOCKET_FILE_NAME: &str = "no-agent.sock";

/// A path `${localEnv:SSH_AUTH_SOCK}` can resolve to on a host with no agent.
///
/// The mount, not the agent. A devcontainer.json that binds that variable gets an
/// empty source string on a host with nothing exported, and docker refuses the
/// whole run with `field Source must not be empty`: no container, rather than a
/// container with no key. devcontainer manifests have no conditional mounts, so
/// the only place that can be fixed for *every* repo is here, in the environment
/// `dl` hands devpod.
///
/// **This repo's own devcontainer is not one of them, and that is the point.** It
/// binds `${localEnv:HOME}/.ssh/agent.sock`, a path `claude-code/init-host.sh`
/// maintains, precisely because binding the variable refused the create on a host
/// with no agent. That fixed one manifest by editing it; this fixes the ones
/// devlaunch does not own. Neither makes the other redundant, and deleting the
/// host hook on the strength of this function would put every gpg-agent host back
/// on `bind mount source path does not exist`.
///
/// A real socket, bound and then immediately dropped, rather than an empty file.
/// Both satisfy the bind mount; a socket is what the variable claims to name, so
/// ssh inside the container is refused by `connect()` the way it is by any dead
/// agent, instead of failing on the file type. Dropped rather than held, because a
/// listener nothing accepts on would hang a client that a closed one refuses in a
/// syscall. Rust does not unlink a `UnixListener`'s path on drop, which is what
/// leaves the file behind for the mount to find.
///
/// That account was verified as far as `docker create`'s argv and no further, and
/// it stopped one step short of where the real failure was. On a host with no
/// agent, `dl <ws> up` measured:
///
/// ```text
/// warn SSH agent forwarding failed (continuing without agent): dial unix \
///   /home/kinisi/.cache/devlaunch/no-agent.sock: connect: connection refused
/// info container user UID/GID already match local user, skipping update
/// info setting up container
/// warn SSH agent forwarding failed (continuing without agent): dial unix ... \
///   connection refused
/// fatal run agent command failed: exit status 1: Process exited with status 1
/// chown ssh agent sock file: open /proc/1/fdinfo: permission denied
/// ```
///
/// and, on another host, the same bug wearing a different name:
/// `chown ssh agent sock file: lchown /home/vscode/.ssh/known_hosts: read-only
/// file system`. Neither warning is fatal by itself -- forwarding failing and
/// continuing without an agent is the whole point of this placeholder -- but
/// `SetupContainer` in devpod's `pkg/devcontainer/setup/setup.go` calls
/// `ChownAgentSock` unconditionally afterwards regardless of whether forwarding
/// worked, and that function does:
///
/// ```text
/// agentSockFile := os.Getenv("SSH_AUTH_SOCK")
/// copy2.ChownR(filepath.Dir(agentSockFile), user)
/// ```
///
/// `ChownR` (`pkg/copy/copy.go`) is a recursive `filepath.WalkDir` that `Lchown`s
/// every entry it finds. A live agent never hits this: devpod builds its own
/// relay directory holding exactly one socket before forwarding, so the walk is
/// trivial by construction. This placeholder used to sit directly in
/// [`Host::cache_dir`], which made `filepath.Dir` the *whole cache* -- every
/// clone, every control socket -- and the walk failed the moment it reached
/// something the container's remote user cannot `chown` (`/proc/1/fdinfo` when
/// something is bind-mounted from procfs, a read-only mount for `known_hosts`).
/// So the socket's *liveness* was never the defect this needed fixing a second
/// time for; the directory it sits in is, and [`AGENT_SOCKET_DIR_NAME`] (and its
/// per-uid equivalent on the fallback below) is what confines that walk to the
/// one file it was always meant to be about.
///
/// Reused when it is already there: the file carries no state, and re-binding over
/// a live workspace's mount source is worth avoiding.
///
/// Two places are tried, and the second is not tidiness. A unix address holds 104
/// bytes at the smaller of the two platforms dl builds for
/// ([`crate::clients::ssh`] measures this, and pays it the same respect), so a
/// long `XDG_CACHE_HOME` -- a CI scratch directory, a test harness's temp tree --
/// makes the cache path unbindable. The ssh control sockets meet the same limit
/// and answer it by giving up multiplexing, which still opens the session; giving
/// up *here* hands devpod an empty variable again, which is the bug this exists to
/// remove. So the fallback is a short path under the temp directory, keyed by uid
/// so two users on one host cannot collide on it.
///
/// The cache is still tried first, and that ordering is the whole of what keeps
/// `XDG_CACHE_HOME` scoping dl's storage in the ordinary case. The fallback holds
/// no bytes and no secret -- it is a socket nothing listens on -- so a file left in
/// the temp directory is the cheapest thing dl can leave anywhere.
///
/// The fallback needs the same dedicated directory the cache path gets, and for
/// the same `ChownAgentSock` reason documented above -- a socket dropped straight
/// into the temp directory would make `filepath.Dir(SSH_AUTH_SOCK)` *the temp
/// directory itself*, which on the common case of `/tmp` is every other program's
/// scratch files on the host, worse than the bug this whole function exists to
/// fix. So the directory now carries the uid-keying the filename alone used to
/// carry before this change -- `devlaunch-<uid>-agent-sock/no-agent.sock`, with
/// the filename itself fixed rather than uid-keyed -- which still means two
/// users on one host cannot collide on either the directory or the file inside
/// it.
///
/// That directory component has to stay inside the 104-byte budget
/// [`bind_placeholder`] enforces, same as everything else here. Worst case, with a
/// uid at the 32-bit maximum (10 digits) and `/tmp` itself (devpod's own fallback
/// when `TMPDIR` is unset, and the shortest of the temp candidates
/// `osext::temp_dir` tries): `/tmp/devlaunch-4294967295-agent-sock/no-agent.sock`
/// is 5 + 10 + 10 + 11 + 1 + 13 = 50 bytes, plus the NUL `SUN_PATH` already counts
/// -- well clear of 104 even before `osext::temp_dir` picks something shorter.
///
/// `None` only when neither can be bound, and then the launch proceeds exactly as
/// it did before this existed.
fn absent_agent_socket(host: &Host) -> Option<PathBuf> {
    if let Some(path) = bind_placeholder(&host.absent_agent_socket()) {
        return Some(path);
    }
    // SAFETY: `getuid` reads the calling process's real uid. It cannot fail, takes
    // no pointer and touches no memory this process owns.
    let uid = unsafe { libc::getuid() };
    let dir_name = format!("devlaunch-{uid}-agent-sock");
    // `/tmp` by name when the resolved temp directory is itself too deep, which
    // `osext::temp_dir` allows: it honours `TMPDIR` and falls back as far as the
    // *current directory*. A fallback that exists only because a path was too long
    // must not inherit another long path -- that is this fix degrading back into
    // the bug, which is the whole reason there are two candidates.
    let temp = crate::osext::temp_dir()
        .join(&dir_name)
        .join(AGENT_SOCKET_FILE_NAME);
    bind_placeholder(&temp).or_else(|| {
        bind_placeholder(
            &PathBuf::from("/tmp")
                .join(&dir_name)
                .join(AGENT_SOCKET_FILE_NAME),
        )
    })
}

/// One candidate: the socket that is already there, or a newly bound one.
///
/// Three things this does not do, each of which was a defect before it did not.
///
/// **It does not trust a path it did not make, and that now covers the directory
/// as well as the socket.** The reuse check is `symlink_metadata` and an owner
/// test, not `metadata`: the latter follows symlinks, so on a shared host another
/// user could leave a symlink to *their* live agent where the fallback looks, and
/// dl would hand devpod a path that bind-mounts the attacker's agent into the
/// workspace -- where an `ssh-add` loads the user's key into it and a `git push`
/// asks it to authenticate. `/tmp` is world-writable and its sticky bit stops
/// deletion, not creation, so uid-keying the name prevents an accident and
/// nothing else. Anything at the path that is not a socket this user owns is
/// replaced, and the same is true one level up: [`ensure_our_dir`] refuses a
/// parent that already exists as a symlink or as a directory somebody else owns,
/// rather than writing into it, because that directory is exactly what devpod's
/// `ChownAgentSock` walks (see the doc on the free function `absent_agent_socket`)
/// and handing it a path this process does not exclusively own would let another
/// user's files be `chown`d by this launch, or vice versa.
///
/// **It does not accept a path that cannot hold a socket.** A `sockaddr_un` holds
/// 104 bytes at the smaller of dl's two platforms ([`crate::clients::ssh`] measures
/// this), and the bind is the cheapest way to find out -- but a length that cannot
/// work is worth refusing before removing whatever is there for it.
///
/// **It does not leave the path absent, even briefly.** Two `dl` processes at once
/// is ordinary rather than exotic: `dla` spawns a prewarm boot beside its own
/// launch, and wf fires `dl <ws> up` the moment a launch is staged. Both taking
/// `remove` then `bind` means the second unlinks the first's socket, and a
/// `devpod up` that resolves the bind source inside that window is refused with
/// `bind mount source path does not exist`. So the socket is bound under a
/// private name and `rename`d over the path, which either happened or did not --
/// the same move OpenSSH's `muxserver_listen` makes, for the same reason.
fn bind_placeholder(path: &Path) -> Option<PathBuf> {
    if path.as_os_str().len() >= SUN_PATH {
        return None;
    }
    // The directory is settled BEFORE the socket is, and the order is the whole
    // guarantee rather than a tidy-up. `is_our_socket` decides with
    // `symlink_metadata`, which refuses to follow a symlink at the FINAL
    // component and follows every component above it -- so a parent replaced by
    // a symlink leaves a perfectly genuine socket of this user's reachable
    // through it, and a reuse that returned here first would hand devpod a path
    // whose directory is somebody else's. devpod `Lchown`s the whole of
    // `filepath.Dir(SSH_AUTH_SOCK)`, so that is the tree it would walk.
    //
    // Reported by review on #648. The doc above already claimed the parent was
    // refused "the same" as the socket; only the no-socket path actually did it.
    if !ensure_our_dir(path.parent()?) {
        return None;
    }
    if is_our_socket(path) {
        return Some(path.to_owned());
    }
    // SAFETY: as above.
    let staging = path.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&staging);
    let listener = std::os::unix::net::UnixListener::bind(&staging).ok()?;
    drop(listener);
    if std::fs::rename(&staging, path).is_err() {
        let _ = std::fs::remove_file(&staging);
        return None;
    }
    Some(path.to_owned())
}

/// Makes sure `dir` exists and is a plain directory only this user could have
/// put there, without ever trusting one it did not make itself.
///
/// Mirrors [`is_our_socket`]'s refusal to follow a symlink: deciding with
/// `symlink_metadata`, never `metadata`, because a symlinked directory could
/// alias a path another user controls, and this directory is exactly what
/// devpod's `ChownAgentSock` recursively walks and `Lchown`s (see the doc on the
/// free function `absent_agent_socket`). A directory this process did not create
/// and does not own is refused the same way [`bind_placeholder`] refuses a socket
/// it did not make -- left alone, with `false` reported rather than written into
/// or removed. Creating a directory nobody else can then race into is not
/// something this needs to defend beyond the owner check: unlike `/tmp` itself,
/// the parent this is joined under is either dl's own cache dir or a per-uid name
/// under the temp dir, so nothing else is expected to contend for this exact
/// path.
fn ensure_our_dir(dir: &Path) -> bool {
    match std::fs::symlink_metadata(dir) {
        Ok(meta) => {
            use std::os::unix::fs::MetadataExt;
            // SAFETY: as above.
            let uid = unsafe { libc::getuid() };
            meta.is_dir() && meta.uid() == uid
        }
        Err(_) => std::fs::create_dir_all(dir).is_ok(),
    }
}

/// Whether `path` is a socket this user owns, without following a symlink to
/// decide it.
fn is_our_socket(path: &Path) -> bool {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    // SAFETY: `getuid` reads the calling process's real uid. It cannot fail, takes
    // no pointer and touches no memory this process owns.
    let uid = unsafe { libc::getuid() };
    std::fs::symlink_metadata(path)
        .map(|meta| meta.file_type().is_socket() && meta.uid() == uid)
        .unwrap_or(false)
}

/// The `sockaddr_un::sun_path` a bound socket has to fit in, NUL included.
///
/// [`crate::clients::ssh`] names the same number for the same reason: 108 bytes on
/// Linux, 104 on macOS, and the smaller of the two because being wrong is a failed
/// bind rather than a warning.
const SUN_PATH: usize = 104;

/// The provider devpod is given when it has none.
///
/// docker and not a choice: it is the provider devlaunch's own install implies
/// (the container work all happens on the host's daemon), the one every document
/// here assumes, and the one `devpod provider add` needs no arguments for.
const FALLBACK_PROVIDER: &str = "docker";

/// Make sure devpod has a provider before asking it to bring a workspace up.
///
/// Nothing here can fail the launch. The guard exists to turn a first run on a
/// fresh machine from a refusal into a launch; a guard that could itself refuse
/// would have added a way to fail where there was none. So every outcome but
/// "devpod already had one" is a line on the terminal, and the `up` goes ahead to
/// succeed or to produce devpod's own diagnosis of why it cannot.
fn ensure_a_provider(runner: &dyn Runner, notices: &mut dyn Notices<LaunchNotice>) {
    match devpod::ensure_a_provider(runner, FALLBACK_PROVIDER) {
        Ok(ProviderRegistration::AlreadyRegistered) => {}
        Ok(ProviderRegistration::Added) => notices.say(LaunchNotice::ProviderRegistered {
            name: FALLBACK_PROVIDER.to_owned(),
        }),
        Err(failure) => notices.say(LaunchNotice::ProviderGuardFailed(failure)),
    }
}

/// Whether devpod reports this workspace as running.
///
/// Nothing is timed here: [`lifecycle::workspace_state`] opens the `devpod-up`
/// stage and [`crate::clients::devpod`] spans the round trip inside it, so the
/// measurement is already the shape it should be wherever this is called from.
fn is_running(runner: &dyn Runner, workspace_id: &str) -> bool {
    lifecycle::workspace_state(runner, workspace_id, Patience::AsLongAsItTakes)
        .as_ref()
        .is_ok_and(ContainerState::is_running)
}

/// The token in a private file for `devpod up`, or nothing to forward.
fn stage_token(
    runner: &dyn Runner,
    host: &Host,
    token: &HostToken,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Option<StagedToken> {
    let found = token.token(runner, &host.gh, notices)?;
    match StagedToken::stage(found) {
        Ok(staged) => Some(staged),
        Err(error) => {
            // Forwarding a credential is a convenience, so a full or read-only
            // temp directory costs the workspace its gh login and not its launch.
            notices.say(LaunchNotice::TokenNotStaged {
                reason: error.to_string(),
            });
            None
        }
    }
}

// ===========================================================================
// the remote payload
// ===========================================================================

/// Whether a command runs beside a zellij session (#242).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ZellijWrap {
    /// Make sure a session exists first, so an agent has a terminal to open into.
    Beside,
    /// The default: no existing invocation changes meaning at all.
    #[default]
    Off,
}

impl ZellijWrap {
    /// What [`ZELLIJ_VAR`] asks for.
    ///
    /// Read through [`ZellijSwitch::requested`] rather than through this module's
    /// own [`switched_on`], and that is the one place the shape of #151 matters
    /// here: since #391 the same variable also decides whether the container gets a
    /// zellij at all, and a second parse of one signal is how "wrap the command"
    /// and "install the thing being wrapped to" come to disagree — which is exactly
    /// the state that decision deleted, a session setup that fails and a command
    /// that runs anyway. `switched_on` stays for the variables it is the only
    /// reader of.
    pub(crate) fn from_host(host: &Host) -> Self {
        match ZellijSwitch::requested(host.zellij.as_deref()) {
            ZellijSwitch::Install => Self::Beside,
            ZellijSwitch::Skip => Self::Off,
        }
    }
}

/// A command that cannot be made into a shell word.
///
/// Python has no such refusal — `shlex.quote` wraps a NUL and the remote shell
/// mangles it — and an argument that cannot mean what it says is better refused
/// than sent. The same call [`ssh::command_args`] makes about a workdir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnquotableCommand {
    pub command: String,
}

/// `word` as one shell word, or `None` for a word no shell word can be.
///
/// [`shell::quote`] is the spelling — Python's `shlex.quote`, byte for byte — and
/// the refusal is this layer's: a `-- <cmd>` holding a NUL is refused before
/// anything spawns (docs/rust-rewrite-plan.md row 19), where Python quoted it and
/// let the remote shell mangle it.
fn posix_quote(word: &str) -> Option<String> {
    if shell::holds_nul(word) {
        return None;
    }
    Some(shell::quote(word).into_owned())
}

/// The one remote argument both transports deliver.
///
/// `bash -lc <quoted>`, and the login shell is the point: devpod runs `--command`
/// under a non-login, non-interactive `bash -c`, which sources neither
/// `~/.profile` nor `~/.bashrc` — so PATH entries the image adds there (notably
/// `$HOME/.pixi/bin`) are missing and the payload dies with "command not found".
/// An interactive attach gets a login shell, so both paths are wrapped here to
/// have the same PATH. dl launches arbitrary repos, so the parity has to come
/// from the invocation rather than from any particular devcontainer.json.
///
/// Built once and shared by both transports: two copies of this expression would
/// be two chances for the transports to drift, which is the whole failure the
/// single payload exists to have fixed.
/// Whether the payload establishes a Codex login before the command it wraps.
///
/// A function of the agent alone, deliberately, and **not** of whether a token was
/// found: the payload is built before either transport resolves a credential, and
/// making it wait on one would mean threading a secret into the one value that gets
/// quoted into an argv. It does not need to. A launch with no token forwards no
/// variable, `printenv` writes nothing, the login fails, and the `|| true` below
/// leaves codex to report its own unauthenticated state — which is the honest
/// outcome and the same one a container with no login has today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CodexLogin {
    Off,
    Before,
}

impl CodexLogin {
    /// What a launch of `agent` needs in front of it.
    ///
    /// Keyed on [`provision::CODEX_TOOL`]'s spelling, which is the same constant
    /// [`provision::CodexSwitch::for_agent`] reads, so the stage that installs codex
    /// and the payload that logs it in cannot come to disagree about which launches
    /// are codex launches.
    pub(crate) fn from_agent(agent: Option<&str>) -> Self {
        if agent == Some(provision::CODEX_TOOL.command) {
            Self::Before
        } else {
            Self::Off
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RemotePayload(String);

impl RemotePayload {
    /// Wrap `command` for the remote shell.
    pub(crate) fn wrap(
        command: &RemoteCommand,
        zellij: ZellijWrap,
        codex: CodexLogin,
    ) -> Result<Self, UnquotableCommand> {
        // `line()` is where argv becomes one command line, and the only place it
        // does. A `Script` is already one and is passed through untouched.
        let line = command.line();
        // Innermost first: the zellij session has to exist before the command that
        // opens a pane beside it, and the login has to happen before the command
        // that needs it. Both are prefixes, so the order they are applied in is the
        // order they run in, and codex going on last puts it first.
        let inner = with_codex_login(&with_zellij_session(&line, zellij), codex);
        let quoted = posix_quote(&inner).ok_or_else(|| UnquotableCommand {
            command: line.into_owned(),
        })?;
        Ok(Self(format!("bash -lc {quoted}")))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// `command`, preceded by making sure the agent has a terminal to open into.
///
/// **Beside the session, not inside it**, and that is the decision worth reading
/// twice. What the capability needs is only that a session *exists*: `zellij -s
/// <name> action new-pane -- <cmd>` opens a working pane from a command that is in
/// no session at all, with no TTY anywhere. Running the command inside a pane
/// instead would hand its stdin, stdout and exit status to zellij, and all three
/// are contracts dl holds — `dl <ws> -- cmd > file` has to put the command's
/// output in the file, and the session goes to considerable trouble to return the
/// remote program's own status.
///
/// `attach -b` (create detached and return) rather than `attach -c`, because `-c`
/// wants to attach and the command this rides is not on a terminal.
///
/// `|| true`, and the tolerance is load-bearing rather than defensive: a second
/// `zellij attach -b <name>` exits **1** once the session is there, which is the
/// case every launch after the first takes. It also carries the "cost the feature,
/// not the launch" rule to this end — a container where zellij never installed
/// runs the command exactly as it would have, because a missing binary is a 127
/// this swallows like any other.
///
/// Separated by `;` and not `&&` for the same reason: what the payload exits with
/// must be the command's status, never the session setup's.
fn with_zellij_session(command: &str, zellij: ZellijWrap) -> String {
    match zellij {
        ZellijWrap::Off => command.to_owned(),
        ZellijWrap::Beside => {
            // The session name is a constant of safe characters, so quoting it
            // cannot fail and leaves it bare; `shlex.quote` on a literal is what
            // Python spells.
            let name = posix_quote(ZELLIJ_SESSION).unwrap_or_default();
            format!("zellij attach -b {name} >/dev/null 2>&1 || true; {command}")
        }
    }
}

/// `command`, preceded by giving codex the login this session forwarded.
///
/// The file is written here rather than by a `codex login`, because codex has no
/// subcommand that will take an OAuth access token: see
/// [`crate::clients::codex`] for what `--with-access-token` actually wants and why
/// the file dl writes is safe to write. `$CODEX_HOME` is honoured in shell exactly
/// as the host side honours it in Rust.
///
/// **A login made inside the workspace is never overwritten.** The file dl writes
/// carries an empty `tokens.refresh_token` and a real `codex login` writes a
/// populated one, so that string is the test for whose file this is: absent, or
/// dl's, and it is replaced; anyone else's, and it is left exactly as it is. This is
/// the rule [`crate::flows::provision`] already keeps for a mounted Claude config,
/// and the reason it matters is the same. A person who signed a workspace in to a
/// second account meant it.
///
/// Four details carried straight from [`with_zellij_session`], for its reasons:
///
/// - **`;` and not `&&`**, so what the payload exits with is the command's status
///   and never the write's. A codex that runs and asks for a login is a better
///   answer than a dl that exits non-zero having run nothing.
/// - **the whole block redirected**, because `dl <ws> -- codex ... > file` has to
///   put codex's output in the file and nothing else.
/// - **`printenv`, never the value**, so the credential reaches the container in the
///   environment and not in an argv another user on the host could read.
/// - **guarded on the variable being set**, because [`CodexLogin`] is derived from
///   the agent and not from whether a credential was found. A launch with nothing to
///   forward must not write an empty file over a working login.
///
/// `umask 077` in a subshell rather than a `chmod` after the fact: the file holds a
/// credential, and there is no window in which it is world-readable.
fn with_codex_login(command: &str, codex: CodexLogin) -> String {
    match codex {
        CodexLogin::Off => command.to_owned(),
        CodexLogin::Before => {
            let var = codex::AUTH_VAR;
            let home = codex::CONFIG_DIR_VAR;
            let file = codex::AUTH_FILENAME;
            let mark = codex::REDACTED_REFRESH;
            format!(
                "{{ d=\"${{{home}:-$HOME/.codex}}\"; f=\"$d/{file}\"; \
                 if [ -n \"${{{var}:-}}\" ] && {{ [ ! -e \"$f\" ] || \
                 grep -qF '{mark}' \"$f\"; }}; then mkdir -p \"$d\" && \
                 (umask 077; printf %s \"${var}\" > \"$f\"); fi; }} \
                 >/dev/null 2>&1; {command}"
            )
        }
    }
}

// ===========================================================================
// which transport carries the session
// ===========================================================================

/// What dl has to hand a command in the way of a terminal.
///
/// Five arms rather than a bool, because the three middle ones are *reports*: dl
/// is on a terminal and cannot use it, which is worth saying and is not the same
/// as being in CI. They were one arm until devlaunch#421, and that is what let the
/// bug ship: "devpod published no alias for this workspace" and "dl is reading a
/// file devpod never writes" arrived as one sentence about restarting the
/// workspace, which fixes the first and is useless against the second. A state
/// that cannot be told apart cannot be reported, so it is split in the type.
///
/// **Every arm carries the config, including the one that works.** That is not
/// symmetry for its own sake: OpenSSH resolves an alias through `getpwuid`'s
/// `~/.ssh/config` and reads no environment variable, so the file dl found the
/// alias in has to reach the invocation as `-F` or the invocation names a host
/// that does not resolve. `Usable` was the one arm with no path, and the value was
/// therefore dropped at exactly the point it was needed and kept only where it was
/// printed — a `dl <ws> -- <cmd>` that stopped running at all, on the same hosts
/// this split was written for. The path travels with the state instead, so
/// `ssh::command_args` can require it and an invocation with no `-F` is not
/// something this flow can express.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Terminal {
    /// dl is on a terminal and devpod published this workspace's ssh alias in that
    /// config, which is the file OpenSSH has to be told to read.
    Usable { config: PathBuf },
    /// dl read the config devpod publishes into and this workspace has no alias
    /// in it, so there is no way to ask for a pty. The command still runs.
    NoAlias { config: PathBuf },
    /// dl knows which file devpod would publish into and there is nothing it can
    /// read there. Either devpod has never brought a workspace up on this host,
    /// or dl is looking somewhere devpod does not write.
    ConfigMissing { looked_in: PathBuf },
    /// dl cannot say where devpod would publish at all: no `DEVPOD_SSH_CONFIG`, no
    /// context option naming one, and no home directory to hold the default. `dl`
    /// reaches here on a machine with `XDG_CACHE_HOME` set and no home.
    ConfigUnlocatable,
    /// dl is not on a terminal, or the user opted this machine out.
    Absent,
}

/// What dl can give a command on this host, for this workspace.
///
/// `options` is the context options dl has already cached — see
/// [`Host::ssh_config`] for why this must not be the ones devpod would answer
/// with.
pub(crate) fn terminal_for(host: &Host, options: &ContextOptions, workspace_id: &str) -> Terminal {
    if !ssh::terminal_usable(host.no_tty.as_deref(), host.stdin_tty, host.stdout_tty) {
        return Terminal::Absent;
    }
    let Some(config) = host.ssh_config(options) else {
        return Terminal::ConfigUnlocatable;
    };
    match ssh::alias_in(&config, workspace_id) {
        ssh::Alias::Published => Terminal::Usable { config },
        ssh::Alias::WorkspaceAbsent => Terminal::NoAlias { config },
        ssh::Alias::NoConfig => Terminal::ConfigMissing { looked_in: config },
    }
}

/// Which transport carries this session.
///
/// Deliberately the same decision ssh itself makes — use a terminal when there is
/// a terminal to use — so a redirected `dl <ws> -- ls > out.txt` keeps the devpod
/// transport and keeps its output free of escape sequences.
///
/// Each arm that runs a command carries the payload it runs, so a command route
/// with no command cannot be built: the correlation ("there is a command exactly
/// when this is not a bare attach") is the type, not a comment. Collapsed to a
/// payload-free tag, a `DevpodCommand` paired with no payload dispatched an
/// interactive attach that ran nothing and reported nothing, and a `Terminal`
/// paired with no payload panicked an `expect`.
///
/// [`Self::Terminal`] carries the config for the same reason it carries the
/// payload: the invocation needs both, and re-deriving either at the call site is
/// a second lookup that can disagree with the one that made the decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route<'p> {
    /// A bare attach. It stays on devpod whatever the terminal says: devpod
    /// requests a pty for exactly this case, so there is nothing to escape.
    DevpodAttach,
    /// A command under a pty, through the ssh alias `devpod up` published, in the
    /// config the alias was read out of.
    Terminal {
        payload: &'p RemotePayload,
        config: &'p Path,
    },
    /// A command through `devpod ssh --command`, which never asks for a pty.
    DevpodCommand(&'p RemotePayload),
}

/// Route this session, reporting a terminal dl had and could not use.
pub(crate) fn route<'p>(
    command: Option<&'p RemotePayload>,
    terminal: &'p Terminal,
    workspace_id: &str,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Route<'p> {
    let Some(command) = command else {
        return Route::DevpodAttach;
    };
    match terminal {
        Terminal::Usable { config } => Route::Terminal {
            payload: command,
            config,
        },
        Terminal::NoAlias { config } => {
            notices.say(LaunchNotice::NoTerminalAlias {
                workspace_id: workspace_id.to_owned(),
                config: config.clone(),
            });
            Route::DevpodCommand(command)
        }
        Terminal::ConfigMissing { looked_in } => {
            notices.say(LaunchNotice::NoDevpodSshConfig {
                workspace_id: workspace_id.to_owned(),
                looked_in: looked_in.clone(),
            });
            Route::DevpodCommand(command)
        }
        Terminal::ConfigUnlocatable => {
            notices.say(LaunchNotice::SshConfigUnlocatable);
            Route::DevpodCommand(command)
        }
        Terminal::Absent => Route::DevpodCommand(command),
    }
}

// ===========================================================================
// the session
// ===========================================================================

/// How the session ended, and whose ending it is.
///
/// Three arms because there are three different processes a number can come from,
/// and confusing them is the defect this shape exists to have fixed: `dl` used to
/// report devpod's exit code (always 1) for a session that had ended perfectly
/// normally with, say, 130.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    /// OpenSSH ran the remote program and exited with its status. Nothing to
    /// recover: OpenSSH passes the status through, which is the thing devpod loses
    /// by wrapping its `*ssh.ExitError` three times before type-asserting on it,
    /// and the reason this transport needs none of that machinery.
    Terminal { exit: Exit },
    /// `devpod ssh` ran the remote program, which exited with `status` — recovered
    /// from devpod's own report when devpod buried it.
    RemoteExit { status: i32 },
    /// devpod never ran the remote program, or lost it partway.
    DevpodFailed { exit: Exit },
}

impl Session {
    /// The number Python returns for this session.
    ///
    /// A signal is Python's negative `returncode`, kept here so the binary renders
    /// the same exit code rather than inventing 128+n.
    pub fn exit_status(self) -> i32 {
        match self {
            Self::RemoteExit { status } => status,
            Self::Terminal { exit } | Self::DevpodFailed { exit } => match exit {
                Exit::Code(code) => code,
                Exit::Signal(signal) => -signal,
            },
        }
    }
}

/// Why no session could be had at all.
///
/// Every arm is a thing Python raises rather than returns, and the split is the
/// same one: a missing binary travels as a type nothing in between catches, and
/// `main()` renders exit 127 for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionRefused {
    /// devpod never ran — Python's `DevpodNotInstalled` and friends.
    Devpod(NotRun),
    /// OpenSSH never ran. Its own arm rather than devpod's, for the reason Python
    /// gives `SshNotInstalled` its own class: telling someone to install devpod
    /// when devpod is present and working sends them the wrong way.
    Ssh(ssh::NotRun),
    /// The OpenSSH invocation could not be composed safely.
    UnsafeRequest(ssh::UnsafeRequest),
    /// The command could not be made into a shell word.
    Unquotable(UnquotableCommand),
    /// A named Claude profile yielded no token, so the launch stops here.
    ///
    /// **The one credential lookup on this path that refuses rather than shrugging.**
    /// Every other way of having no Claude token leaves the session unforwarded and
    /// says nothing, deliberately: a host that never ran `claude`, a macOS host whose
    /// login is in the keychain, and an opted-out host are all ordinary. A profile is
    /// different because the user named an account *for this launch*, and the two
    /// silent outcomes are both worse than stopping -- forwarding the default login
    /// means working as the wrong identity, and forwarding nothing means an agent that
    /// asks for a login while the account it was told to use sits on disk.
    ///
    /// Carries the name as typed and the directory searched. Neither is a secret: a
    /// profile name is a directory component the user chose, and the path is where a
    /// credential would be rather than anything read out of one.
    ClaudeProfile {
        /// The profile name, as typed.
        name: String,
        /// Which way it failed, because the three want different sentences.
        problem: ClaudeProfileProblem,
    },
}

/// Why a named Claude profile yielded nothing.
///
/// Three arms rather than one string, because the fix differs: one is a rule about the
/// name, one is a host with nowhere to look, and one is a directory with no login in it
/// -- and only the third has somewhere to point at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaudeProfileProblem {
    /// The name could not be a single directory component.
    NotAName,
    /// This host resolves no profiles directory at all: no home directory and no
    /// override. A profile was still typed, so this is a refusal rather than the
    /// ordinary "not logged in".
    NoRoot,
    /// The directory resolved and held no readable credential.
    NoCredential {
        /// The directory searched, which is also the `CLAUDE_CONFIG_DIR` a `claude`
        /// login into this profile would need. Not the credential file: a message
        /// telling somebody to point `CLAUDE_CONFIG_DIR` at a `.json` file would be
        /// wrong, and the directory is the thing they can act on.
        directory: String,
    },
}

/// What a session is opened through.
///
/// The three travel together at every call on this path — a session needs a
/// process to spawn, a host to read the terminal and the switches off, and the
/// one token lookup the launch shares — so they are one parameter rather than
/// three repeated at each of five signatures.
#[derive(Clone, Copy)]
pub(crate) struct SessionContext<'a> {
    pub(crate) runner: &'a dyn Runner,
    pub(crate) host: &'a Host,
    pub(crate) token: &'a HostToken,
    pub(crate) claude_seen: &'a ClaudeSeen,
    /// devpod's warnings the session keeps off the terminal: the command's, from
    /// [`CommandContext::load_warnings`]. See [`Self::quieting`].
    pub(crate) quiet: &'a devpod::LoadWarnings,
}

/// What a session that was not told otherwise keeps quiet: nothing.
static NO_LOAD_WARNINGS: devpod::LoadWarnings = devpod::LoadWarnings::NONE;

impl<'a> SessionContext<'a> {
    pub fn new(
        runner: &'a dyn Runner,
        host: &'a Host,
        token: &'a HostToken,
        claude_seen: &'a ClaudeSeen,
    ) -> Self {
        Self {
            runner,
            host,
            token,
            claude_seen,
            quiet: &NO_LOAD_WARNINGS,
        }
    }

    /// Drop devpod's warnings about the damaged records the command named from
    /// the session's stderr (devlaunch#705).
    #[must_use]
    pub(crate) fn quieting(mut self, warnings: &'a devpod::LoadWarnings) -> Self {
        self.quiet = warnings;
        self
    }

    /// The host's token, asked for at most once across the whole launch.
    fn forwarded_token(&self, notices: &mut dyn Notices<LaunchNotice>) -> Option<&'a Token> {
        self.token.token(self.runner, &self.host.gh, notices)
    }

    /// The host's Claude login, if this container's config directory is its own.
    ///
    /// Resolved per session rather than once per launch, unlike
    /// [`Self::forwarded_token`], and the difference is the cost: that one may spawn
    /// `gh auth token`, this one reads a small file. Reading it again is what makes
    /// a token refreshed on the host reach the next session without a relaunch.
    ///
    /// `Foreign` and `None` both forward nothing. `Foreign` is a repo's own
    /// devcontainer having mounted its Claude config from somewhere, and forwarding
    /// into that would override a credential that can refresh itself with one that
    /// cannot -- Claude Code prefers the variable over the file. `None` is not
    /// knowing, which gets the same answer for the same reason.
    ///
    /// # Why one of the misses is an error and the rest are not
    ///
    /// `Ok(None)` is the ordinary "nothing to forward": no credential file, a macOS
    /// keychain login, `DEVLAUNCH_NO_CLAUDE_TOKEN`, or a mounted config this container
    /// owns rather than the host. None of those is worth a word, and warning about
    /// them would fire on every launch of a host that simply does not use Claude.
    ///
    /// A **named profile** that yields nothing is the exception, and
    /// [`claude::NoToken::ProfileUnreadable`] says why where it is declared: the user
    /// named an account for this launch, so the two silent outcomes are both wrong in
    /// a way that surfaces later and somewhere else.
    ///
    /// Note the order: the `Foreign` check comes first, so a container with its own
    /// mounted Claude config still forwards nothing and still refuses nothing. That is
    /// deliberate and is not this arm's business -- forwarding the host's short-lived
    /// token over a credential that can refresh itself is the case `ClaudeConfig`
    /// exists to prevent, and it is wrong whether or not a profile was named.
    ///
    /// It is not, however, a reason to say nothing. That gate is reached with a profile
    /// named on three ordinary paths -- a `Foreign` mounted config, a workspace
    /// predating the provisioning record, and `DEVLAUNCH_NO_TOOLS` or a probe report
    /// that would not parse, both of which leave `claude_seen` at `None` -- and a
    /// launch that silently ignores an explicit `--claude-profile` is the "wrong
    /// account, discovered later and somewhere else" outcome the refusal below exists
    /// to prevent. So the token stays unforwarded and
    /// [`LaunchNotice::ClaudeProfileNotForwarded`] says so once.
    ///
    /// `ClaudeConfig::Bound` alone is not the end of the story either: it says the
    /// bind landed and pointed `CLAUDE_CONFIG_DIR` at
    /// [`crate::flows::provision::CLAUDE_CONFIG_TARGET`], never whether the mount is
    /// actually usable. A bind is not a guarantee -- see [`claude_profile_mount_notice`]
    /// for the two ways it can still be silently inert, and this arm says nothing at
    /// all when it is not, since there is nothing to forward and nothing that failed
    /// to forward either way.
    fn forwarded_claude(
        &self,
        notices: &mut dyn Notices<LaunchNotice>,
    ) -> Result<Option<claude::Token>, SessionRefused> {
        let seen = self.claude_seen.get();
        match seen.config() {
            Some(ClaudeConfig::Ours) => {}
            Some(ClaudeConfig::Bound) => {
                if let Some(name) = self.host.claude.profile.as_deref() {
                    let requested = match ClaudeProfileMount::ensure(self.host) {
                        ClaudeProfileMount::Bound { source, .. } => Some(source),
                        _ => None,
                    };
                    if let Some(notice) =
                        claude_profile_mount_notice(name, requested.as_deref(), seen.mount())
                    {
                        notices.say(notice);
                    }
                } else {
                    // The bind of an earlier launch stays until `recreate`; a
                    // plain launch cannot drop it, so it says it is there.
                    notices.say(LaunchNotice::ClaudeProfileStillBound {
                        bound: seen.mount().target_source().map(PathBuf::from),
                    });
                }
                return Ok(None);
            }
            Some(ClaudeConfig::Foreign) | None => {
                if let Some(name) = self.host.claude.profile.as_deref() {
                    notices.say(LaunchNotice::ClaudeProfileNotForwarded {
                        name: name.to_owned(),
                    });
                }
                return Ok(None);
            }
        }
        match claude::resolve_token(
            self.host.home.as_deref(),
            self.host.claude_profiles_root.as_deref(),
            &self.host.claude,
        ) {
            claude::TokenLookup::Found(token) => Ok(Some(token)),
            claude::TokenLookup::Missing(claude::NoToken::ProfileUnreadable { name, path }) => {
                // `path` is the credential *file* the client looked for, and empty when
                // no root resolved at all. A message wants the directory: it is what
                // `CLAUDE_CONFIG_DIR` takes, and it is what the user made.
                let problem = match Path::new(&path).parent() {
                    Some(directory) if !path.is_empty() => ClaudeProfileProblem::NoCredential {
                        directory: directory.display().to_string(),
                    },
                    _ => ClaudeProfileProblem::NoRoot,
                };
                Err(SessionRefused::ClaudeProfile { name, problem })
            }
            claude::TokenLookup::Missing(claude::NoToken::ProfileNotAName(name)) => {
                Err(SessionRefused::ClaudeProfile {
                    name,
                    problem: ClaudeProfileProblem::NotAName,
                })
            }
            claude::TokenLookup::Missing(_) => Ok(None),
        }
    }

    /// The Codex token this session should forward, if any.
    ///
    /// Gated on `agent`, and that is the difference from [`Self::forwarded_claude`]
    /// worth reading. The Claude token goes to every session dl opens, because
    /// `claude` is what a bare `dl <ws>` most often ends up running and the shell it
    /// attaches to may start one at any point. A Codex token is forwarded only to a
    /// session that was *asked* to run codex, because nothing in a plain shell will
    /// use it and a credential with no reader is a credential that should not have
    /// travelled.
    ///
    /// No `Result`, unlike its sibling: codex has no profile flag, so there is no
    /// explicit instruction this could fail to carry out and nothing to refuse a
    /// launch over.
    fn forwarded_codex(
        &self,
        agent: Option<&str>,
        notices: &mut dyn Notices<LaunchNotice>,
    ) -> Option<codex::Credential> {
        if agent != Some(provision::CODEX_TOOL.command) {
            return None;
        }
        match codex::resolve_credential(self.host.home.as_deref(), &self.host.codex) {
            codex::CredentialLookup::Found(credential) => Some(credential),
            codex::CredentialLookup::Missing(codex::NoCredential::Unreadable(path)) => {
                notices.say(LaunchNotice::CodexCredentialUnreadable { path });
                None
            }
            codex::CredentialLookup::Missing(_) => None,
        }
    }
}

/// Which notice, if any, a bound Claude profile earns from what the probe
/// actually saw of the mount.
///
/// Called only when `claude_seen`'s [`ClaudeConfig`] already answered
/// [`ClaudeConfig::Bound`] -- the bind landed, and `CLAUDE_CONFIG_DIR` resolved
/// to exactly [`crate::flows::provision::CLAUDE_CONFIG_TARGET`]. Two more things
/// can still be wrong, and neither is visible from that alone:
///
/// - **A different profile is actually mounted there.** The mount lands only at
///   container creation, so a container created with one profile and later
///   launched with `--claude-profile` naming a different one keeps the first,
///   silently -- `devpod up` cannot move a `--mount` on a container that already
///   exists. `requested` is the source this launch asked
///   [`ClaudeProfileMount::ensure`] to bind; `mount.target_source()` is the
///   source the probe actually found there. Only their final path components
///   -- the profile names -- are compared, not the whole path: see the
///   comparison itself for why the whole path is unsound here. The two names
///   differing is the evidence of this, and it is conclusive as far as a
///   name comparison can be; it is not evidence when a profile directory is
///   itself a symlink elsewhere, which is silent rather than guessed at.
/// - **This container's uid cannot write into it.** Docker has no uid
///   translation for a bind mount (measured: docker 29.6.1 rejects `idmap` and
///   `idmap=true` alike on `--mount`); what ordinarily makes one writable is the
///   devcontainer spec's `updateRemoteUserUID` (default `true` on Linux)
///   rewriting the container's user to the host's uid at creation. A repo that
///   turns that off, or pins `containerUser`/`remoteUser` to a fixed user, is
///   what leaves the two uids [`ClaudeMountFacts::container_uid`] and
///   [`ClaudeMountFacts::dir_uid`] apart.
///
/// The switch is checked first: a mount pointed at the wrong profile entirely is
/// the more fundamental problem, and its own uid facts describe whichever
/// profile is actually there rather than the one asked for, which would be a
/// confusing thing to name as the cause.
///
/// `None` on success and on every fact the probe could not resolve -- a mount
/// this cannot back up with evidence is not reported as broken, the same
/// standard [`ClaudeConfig::parse`] itself holds to. `requested` is `None` when
/// [`ClaudeProfileMount::ensure`] itself resolved no source for this launch's
/// request (a bare name past `ProfileName::parse`, no profiles root) -- there is
/// nothing to compare against, so the switch check is skipped rather than
/// guessed.
fn claude_profile_mount_notice(
    name: &str,
    requested: Option<&Path>,
    mount: &ClaudeMountFacts,
) -> Option<LaunchNotice> {
    if let (Some(requested), Some(bound)) = (requested, mount.target_source()) {
        let bound_path = Path::new(bound);
        // `bound` is mountinfo field 4: a mount root in its *source*
        // filesystem's own namespace, not a host pathname. The two agree only
        // when the source lives on the filesystem mounted at `/` -- on a host
        // where it does not (a btrfs subvolume, a separate `/home`
        // partition, an LVM or ZFS dataset), `bound` carries a namespace
        // prefix `requested` never had: `/@home/josh/.claude-profiles/bear`
        // for a request of `/home/josh/.claude-profiles/bear`. Comparing the
        // whole path there flags a perfectly correct first bind as switched.
        //
        // Profile names are unique under the profiles root, so comparing
        // only the final path component -- the profile name -- is sound for
        // the mismatch this notice exists to catch, and it is unaffected by
        // whatever namespace prefix the source filesystem adds.
        //
        // What it still cannot catch: a profile directory that is itself a
        // symlink elsewhere can carry a final component that differs from
        // the requested name on a bind that is in fact correct, or agree on
        // one that is not. Neither `file_name()` returning `None` (an
        // unusual `bound`, such as `/`) is evidence of anything either. In
        // both cases this stays silent rather than guess -- a false "your
        // profile is not what you asked for" is worse than saying nothing,
        // which is the whole lesson of the whole-path comparison this
        // replaces.
        if let (Some(requested_name), Some(bound_name)) =
            (requested.file_name(), bound_path.file_name())
            && requested_name != bound_name
        {
            return Some(LaunchNotice::ClaudeProfileMountSwitched {
                name: name.to_owned(),
                requested: requested.to_path_buf(),
                bound: PathBuf::from(bound),
            });
        }
    }
    if mount.writable() == Some(false)
        && let (Some(container_uid), Some(dir_uid)) = (mount.container_uid(), mount.dir_uid())
    {
        return Some(LaunchNotice::ClaudeProfileMountUidMismatch {
            name: name.to_owned(),
            target: PathBuf::from(provision::CLAUDE_CONFIG_TARGET),
            container_uid,
            dir_uid,
        });
    }
    if let (Some(0), Some(dir_uid)) = (mount.container_uid(), mount.dir_uid())
        && dir_uid != 0
    {
        return Some(LaunchNotice::ClaudeProfileMountWrittenAsRoot {
            name: name.to_owned(),
            target: PathBuf::from(provision::CLAUDE_CONFIG_TARGET),
            dir_uid,
        });
    }
    None
}

/// SSH into a workspace, optionally running a command.
///
/// A command runs through whichever of the two transports can give it what it
/// needs. `devpod ssh --command` never requests a pty, which is fine for `make
/// test` and fatal for anything interactive — `claude` reads the pipe as a
/// non-interactive invocation and exits instead of starting a session. So when dl
/// is itself on a terminal, the command goes to OpenSSH through the host alias
/// devpod published, with `-t`.
///
/// A bare attach is left on devpod: it already gets a pty, being the one case
/// devpod requests one for.
///
/// `workdir` is left unset to land in the `workspaceFolder` from
/// devcontainer.json — devpod falls back to `$HOME` when given a path that does
/// not exist in the container, so never guess one from the workspace id.
pub(crate) fn workspace_ssh(
    session: &SessionContext<'_>,
    workspace_id: &str,
    command: Option<&RemoteCommand>,
    workdir: Option<&str>,
    forward: &mut dyn FnMut(&str),
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<Session, SessionRefused> {
    // Read off the command dl was handed, not the payload: the payload is already
    // wrapped in a `cd` and possibly in zellij, and the question is what program
    // the person asked for. Resolved before the payload rather than after it, which
    // it used to be, because the payload now needs it too — `CodexLogin` is derived
    // from the same answer the session manager is told.
    let agent = command.and_then(RemoteCommand::agent);
    let payload = match command {
        None => None,
        Some(command) => Some(
            RemotePayload::wrap(
                command,
                ZellijWrap::from_host(session.host),
                CodexLogin::from_agent(agent),
            )
            .map_err(SessionRefused::Unquotable)?,
        ),
    };
    // The already-cached options, never a fresh `devpod context options`: this is
    // on the warm path, where that round trip costs more than the pty it decides.
    let options = already_cached_options(session.host, SystemTime::now());
    let terminal = terminal_for(session.host, &options, workspace_id);
    // Container-side reporting, which is the other half of naming the agent and
    // the only half that reaches an agent started *inside* the workspace. Off
    // unless the consent variable is set, and then only inside a manager's pane.
    // Started before the session and stopped after it, whichever transport the
    // session turns out to take.
    // With the line the container hook completes when the agent reports a new
    // session id, so a restart after `/clear` reopens the session in the pane.
    let program = herdr::restore_program(session.host.invoked_as.as_deref());
    let hook_prefix = session.host.agent_resume.as_ref().and_then(|resume| {
        resume.hook_prefix(
            &program,
            workspace_id,
            session.host.claude.profile.as_deref(),
        )
    });
    let relay = herdr::Reporting::resolve(&session.host.herdr)
        .map(|reporting| reporting.with_resume_prefix(hook_prefix))
        .and_then(|reporting| begin_reporting(session, workspace_id, &options, reporting, notices));
    // Both halves of what a manager can be told, and every route gets both. The
    // agent's name used to reach the OpenSSH route alone, which is a route the
    // launch chooses rather than the caller: `dl <ws> -- claude` with no published
    // alias yet, or with its output redirected, is a `devpod ssh` and was silently
    // nameless.
    let visibility = herdr::Visibility {
        agent,
        reporting: relay.as_ref().map(|(reporting, _)| reporting),
    };
    // The argv a restored pane types, reported from here beside the session and
    // never in front of it: herdr takes it only once it has detected the agent in
    // the pane, which it does by reading the transport child this is about to start.
    let resume = session.host.agent_resume.as_ref().and_then(|resume| {
        herdr::ResumeReport::resolve(
            &session.host.herdr,
            session.host.herdr_bin.as_deref(),
            agent,
            resume.argv(
                &program,
                workspace_id,
                session.host.claude.profile.as_deref(),
            ),
        )
    });
    let session_outcome = beside_resume_report(session.runner, resume.as_ref(), || {
        match route(payload.as_ref(), &terminal, workspace_id, notices) {
            Route::Terminal { payload, config } => ssh_with_terminal(
                session,
                workspace_id,
                payload,
                config,
                workdir,
                visibility,
                notices,
            ),
            Route::DevpodAttach => devpod_session(
                session,
                workspace_id,
                None,
                workdir,
                visibility,
                forward,
                notices,
            ),
            Route::DevpodCommand(payload) => devpod_session(
                session,
                workspace_id,
                Some(payload),
                workdir,
                visibility,
                forward,
                notices,
            ),
        }
    });
    // The forward outlives the session by nothing: the socket it carries is only
    // meaningful while an agent is in there to report through it, and an ssh left
    // holding a listen path in a container is the kind of thing that is still
    // there a week later.
    if let Some((_, forward)) = relay {
        forward.stop(session.runner);
    }
    session_outcome
}

/// Report each line typed back into a pane as that pane's line again, and answer
/// the panes whose line nobody saw herdr keep, each with what became of it.
///
/// One thread per pane, because each one waits up to seconds for herdr to see
/// its new agent, and the waits overlap.
fn report_typed_lines_again(
    runner: &dyn Runner,
    manager: &agent_sessions::HerdrPanes,
    held: &agent_sessions::HeldSessions,
    restarted: &[agent_sessions::Restarted],
) -> Vec<(String, agent_sessions::LineKept)> {
    unconfirmed_lines(held, restarted, &|session| {
        agent_sessions::report_again(
            runner,
            manager,
            session,
            &report_seq,
            &read_session_file,
            &|pause| {
                std::thread::sleep(pause);
                true
            },
        )
    })
}

/// The panes among the typed ones whose line `report` did not see kept, each
/// with what `report` came to, one thread per pane.
///
/// A report that panics confirmed nothing, so its pane counts as not kept: the
/// user is told, rather than left to find the agent ended at the next recreate.
fn unconfirmed_lines(
    held: &agent_sessions::HeldSessions,
    restarted: &[agent_sessions::Restarted],
    report: &(dyn Fn(&agent_sessions::HeldSession) -> agent_sessions::LineKept + Sync),
) -> Vec<(String, agent_sessions::LineKept)> {
    let typed: Vec<&agent_sessions::HeldSession> = held
        .sessions
        .iter()
        .filter(|session| {
            restarted.iter().any(|outcome| {
                matches!(outcome, agent_sessions::Restarted::Typed { pane_id } if *pane_id == session.pane_id)
            })
        })
        .collect();
    std::thread::scope(|scope| {
        let reports: Vec<_> = typed
            .iter()
            .map(|session| (session, scope.spawn(move || report(session))))
            .collect();
        reports
            .into_iter()
            .filter_map(|(session, report)| {
                match report.join().unwrap_or(agent_sessions::LineKept::NotKept) {
                    agent_sessions::LineKept::Kept => None,
                    unconfirmed => Some((session.pane_id.clone(), unconfirmed)),
                }
            })
            .collect()
    })
}

/// Run `session` with the resume argv reported beside it, on a thread of its own.
///
/// The report is retried for seconds and the session lasts hours, so the report
/// cannot be in front of the session; and the session blocks this thread, so the
/// report cannot be after it either. It is told to stop when the session ends and
/// is joined then, which costs at most the one herdr call in flight.
fn beside_resume_report<T>(
    runner: &dyn Runner,
    report: Option<&herdr::ResumeReport>,
    session: impl FnOnce() -> T,
) -> T {
    let Some(report) = report else {
        return session();
    };
    let stop = Stop::default();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            session_manager::report_resume(
                runner,
                report,
                &report_seq,
                &read_session_file,
                &|pause| stop.wait(pause),
            )
        });
        let outcome = session();
        stop.now();
        outcome
    })
}

/// The number on a report to herdr: the wall clock in nanoseconds, so a later
/// report always outnumbers an earlier one, and herdr drops the older.
fn report_seq() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos())
}

/// Read herdr's session file, or nothing when it cannot be read.
fn read_session_file(path: &std::path::Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// A flag one thread raises and another sleeps on.
#[derive(Default)]
struct Stop {
    raised: std::sync::Mutex<bool>,
    signal: std::sync::Condvar,
}

impl Stop {
    fn now(&self) {
        *self
            .raised
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = true;
        self.signal.notify_all();
    }

    /// Sleep for `pause` or until raised; `true` when it was not raised.
    fn wait(&self, pause: Duration) -> bool {
        let raised = self
            .raised
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let (raised, _) = self
            .signal
            .wait_timeout_while(raised, pause, |raised| !*raised)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        !*raised
    }
}

/// Prepare the container and open the forward, reporting whichever part failed.
///
/// `None` means no reporting this launch, and it is never fatal: the reason is
/// said and the session opens regardless (`flows::session_manager`).
fn begin_reporting(
    session: &SessionContext<'_>,
    workspace_id: &str,
    options: &ContextOptions,
    reporting: herdr::Reporting,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Option<(herdr::Reporting, session_manager::Forward)> {
    // Which account this session runs as, so the manager's sidebar says so rather than
    // leaving the name of a directory as the only clue. Called even when no profile was
    // named, because a pane is reused and a stale label is worse than none.
    //
    // **First, and before every early return below.** This sat in the `Ready` arm at
    // the bottom, which is one exit out of five: no ssh config, no published alias, a
    // forward that would not start and a container that refused all return `None` from
    // here, and every one of them still opens a session (the notices they raise are
    // never fatal). So a pane that had run `dl ws --claude-profile work` and was reused
    // for a `dl ws2` whose alias devpod had not published yet kept asserting
    // `profile=work` over a session on the default login -- exactly the stale label the
    // clearing exists to prevent, on the paths where clearing never ran.
    //
    // Safe this early because the label is host-side: `report_profile` runs herdr's own
    // binary against a pane id, and needs neither the forward nor a prepared container.
    session_manager::report_profile(
        session.runner,
        &reporting,
        session.host.claude.profile.as_deref(),
    );

    // The alias, resolved without asking whether dl is on a terminal.
    //
    // Deliberately not [`Terminal`], which answers a different question and is
    // `Absent` for a launch whose output is redirected -- the forward does not
    // care about that, and keying it on a terminal is a bug this had. What it
    // needs is the file devpod published the alias into, because the forward is
    // OpenSSH: devpod's own `-R` was measured and hangs for a unix socket, so
    // there is no second way in, and a workspace with no alias has nothing to
    // forward over.
    let config = match session.host.ssh_config(options) {
        None => {
            notices.say(LaunchNotice::SessionManagerUnavailable {
                reason: "dl cannot tell where devpod publishes its ssh aliases, so the \
                         manager's socket cannot be forwarded"
                    .to_owned(),
            });
            return None;
        }
        Some(config) => match ssh::alias_in(&config, workspace_id) {
            ssh::Alias::Published => config,
            ssh::Alias::WorkspaceAbsent | ssh::Alias::NoConfig => {
                notices.say(LaunchNotice::SessionManagerUnavailable {
                    reason: format!(
                        "devpod has published no ssh alias for this workspace in {}, so the \
                         manager's socket cannot be forwarded",
                        config.display()
                    ),
                });
                return None;
            }
        },
    };
    // The forward first, because what `prepare` asks the container includes
    // whether this forward's socket arrived -- and nothing on this end can ask
    // that, since a detached child's stderr goes nowhere and nothing waits for its
    // exit. A refusal from here therefore has a forward to take back down.
    let forward =
        match session_manager::start_forward(session.runner, &config, workspace_id, &reporting) {
            Ok(forward) => forward,
            Err(reason) => {
                notices.say(LaunchNotice::SessionManagerUnavailable { reason });
                return None;
            }
        };
    match session_manager::prepare(session.runner, &config, workspace_id, &reporting) {
        session_manager::Prepared::Ready => {
            notices.say(LaunchNotice::SessionManagerReady {
                pane_id: reporting.pane_id().to_owned(),
                socket: reporting.container_socket(),
            });
            Some((reporting, forward))
        }
        session_manager::Prepared::Refused { reason } => {
            forward.stop(session.runner);
            notices.say(LaunchNotice::SessionManagerUnavailable { reason });
            None
        }
    }
}

/// The devpod transport: `devpod ssh <id> [--workdir <dir>] [--command <payload>]`.
///
/// Attaching to a running workspace skips `devpod up` and its workspace env
/// entirely, so the gh login has to be offered here too. Only the variable name
/// lands in argv; the token travels in devpod's environment.
fn devpod_session(
    session: &SessionContext<'_>,
    workspace_id: &str,
    payload: Option<&RemotePayload>,
    workdir: Option<&str>,
    visibility: herdr::Visibility<'_>,
    forward: &mut dyn FnMut(&str),
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<Session, SessionRefused> {
    let mut args = vec!["ssh".to_owned(), workspace_id.to_owned()];
    if let Some(workdir) = workdir.filter(|dir| !dir.is_empty()) {
        args.push("--workdir".to_owned());
        args.push(workdir.to_owned());
    }
    if let Some(payload) = payload {
        // A command, so devpod asks for no pty, so the *container's* stderr comes
        // back on devpod's stderr with devpod's stream logger wrapped around it.
        // json is how it comes back off again: [`devpod::JSON_LOG_ARGS`] carries
        // the measurement and why `raw` is a trap.
        //
        // Scoped to this arm deliberately. A bare attach (no payload) gets a pty,
        // and under one the container's stderr never touches this stream -- the
        // only thing json would change there is the look of devpod's own warnings
        // to the person sitting in front of them, trading a coloured `warn` tag
        // for nothing. So an interactive `dl <ws>` logs exactly as it did, and the
        // flag goes only where there is something to unwrap.
        //
        // After the workspace id, never before it: `flows::session_manager`'s
        // `workspace_named_by` reads an id out of `devpod ssh <id>` by position,
        // and a flag in front of it would make every session anonymous to the
        // manager. `both_transports_name_the_workspace_they_were_built_for` runs
        // this builder and would catch it, which is the test to look at if this
        // argv is ever reordered.
        args.extend(devpod::JSON_LOG_ARGS.iter().map(|arg| (*arg).to_owned()));
        args.push("--command".to_owned());
        args.push(payload.as_str().to_owned());
    }
    // Resolved before the argv is built, so a refusal costs no process: `?` here
    // leaves devpod unrun rather than spawning a session that would forward the wrong
    // account.
    let claude_token = session.forwarded_claude(notices)?;
    let codex_token = session.forwarded_codex(visibility.agent, notices);
    let forwarding = codex::extend_ssh_forwarding(
        claude::extend_ssh_forwarding(
            gh::ssh_forwarding(session.forwarded_token(notices)),
            claude_token.as_ref(),
        ),
        codex_token.as_ref(),
    );
    args.extend(forwarding.args.iter().cloned());
    // `--set-env` and not `--send-env`: these are the container's own paths for a
    // socket and a binary, which this host's environment does not hold.
    if let Some(reporting) = visibility.reporting {
        args.extend(reporting.devpod_flags());
    }

    // The agent's name goes in this child's *environment* and onto no flag. What
    // reads it is the manager on this host, which walks dl's descendants and reads
    // their `/proc/<pid>/environ`, and this `devpod` is the descendant it finds.
    // Sending it into the container as well would name the agent to a container
    // that is not the one running it.
    let call = Call::new(args)
        .with_env(herdr::inherited_with(forwarding.env, visibility.agent))
        .quieting(session.quiet.clone());
    notices.say(LaunchNotice::SshCommand { argv: call.argv() });

    // Only stderr is read, which under a pty carries devpod's own warnings and
    // nothing else, so devpod's report of how the session ended can be
    // interpreted rather than dumped on the user. Whatever survives the filter
    // goes to `forward` **as the session runs** rather than into a notice: a
    // session lives for hours, and devpod's warning about it is worth nothing an
    // hour late. Python writes these to `sys.stderr` from inside the filter; core
    // writes to nobody's stream, so the sink is the caller's.
    let outcome =
        devpod::session(session.runner, &call, forward).map_err(SessionRefused::Devpod)?;
    Ok(match outcome {
        devpod::SshOutcome::RemoteExit { status } => Session::RemoteExit { status },
        devpod::SshOutcome::DevpodFailed { exit } => {
            notices.say(LaunchNotice::DevpodSessionFailed { exit });
            Session::DevpodFailed { exit }
        }
    })
}

/// The OpenSSH transport: an already-wrapped payload under a pty.
///
/// `config` is the file the alias was found in, and it arrives from
/// [`Route::Terminal`] rather than from a lookup here — the transport must not get
/// a second opinion about which config it is talking about. It reaches ssh as
/// `-F`, because ssh reads neither `$DEVPOD_SSH_CONFIG` nor `$HOME`.
fn ssh_with_terminal(
    session: &SessionContext<'_>,
    workspace_id: &str,
    payload: &RemotePayload,
    config: &Path,
    workdir: Option<&str>,
    visible: herdr::Visibility<'_>,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<Session, SessionRefused> {
    // The agent's name goes on last and reaches only the environment, so the
    // permit list `Reuse::derive` keys the control socket on is the same list the
    // two credentials built (`clients::herdr`). The manager's coordinates, unlike
    // the name, do cross the transport and so do join that list.
    let claude_token = session.forwarded_claude(notices)?;
    let codex_token = session.forwarded_codex(visible.agent, notices);
    let forwarding = herdr::extend_openssh_forwarding(
        codex::extend_openssh_forwarding(
            claude::extend_openssh_forwarding(
                gh::openssh_forwarding(session.forwarded_token(notices)),
                claude_token.as_ref(),
            ),
            codex_token.as_ref(),
        ),
        visible.agent,
    );
    let forwarding = match visible.reporting {
        Some(reporting) => reporting.extend_openssh_forwarding(forwarding),
        None => forwarding,
    };
    // Derived from the permit list that is about to be sent, not from one read
    // again somewhere else: a master filters `SendEnv` against its own list in
    // silence, so the list and the socket it is carried over have to be one fact.
    let reuse = ssh::Reuse::derive(
        &session.host.ssh_control_dir(),
        workspace_id,
        &forwarding.args,
        session.host.ssh_auth_sock.as_deref(),
    );
    let args = ssh::command_args(
        config,
        workspace_id,
        payload.as_str(),
        &forwarding.args,
        workdir,
        &reuse,
    )
    .map_err(SessionRefused::UnsafeRequest)?;
    notices.say(LaunchNotice::SshCommand { argv: args.clone() });
    let exit = {
        let _span = timing::span("ssh");
        ssh::run(session.runner, &args, forwarding.env).map_err(SessionRefused::Ssh)?
    };
    Ok(Session::Terminal { exit })
}

// ===========================================================================
// the dotfiles refresh
// ===========================================================================

/// Whether the user asked for dotfiles to be refreshed when they attach.
///
/// Off unless switched on, and that is the requirement rather than a default
/// (devlaunch#183). devpod applies dotfiles when it *provisions* a workspace, so a
/// long-lived one keeps whatever it was born with until something refreshes it — a
/// real gap, but one whose fix costs a `devpod ssh` round trip measured at ~1.73s
/// of which ~99% is connection setup, plus a git pull, in front of every shell.
/// Charging that to everyone to close a gap most of them do not have is how the
/// first attempt at this failed; the people who want it say so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum DotfilesRefresh {
    Requested,
    #[default]
    Off,
}

impl DotfilesRefresh {
    pub(crate) fn from_host(host: &Host) -> Self {
        if switched_on(host.dotfiles_on_attach.as_deref()) {
            Self::Requested
        } else {
            Self::Off
        }
    }
}

/// The shell command that refreshes dotfiles inside a running workspace.
///
/// `chezmoi update` plus `pixi global sync`, falling back to a full `install.sh`
/// run when chezmoi is not there (a workspace that predates dotfiles setup).
///
/// The retry is what keeps a long-lived workspace reachable by this command at
/// all. `chezmoi update` pulls the source and applies it, but the config it
/// applies *with* was rendered by `chezmoi init` when the workspace was created
/// and is never regenerated. A dotfiles repo that adds a template variable
/// therefore pulls fine and then aborts on every apply — under
/// `missingkey=error`, which a careful repo sets, `map has no entry for key` is
/// fatal — and the workspace is stuck at the revision it had, on the one command
/// whose job is to unstick it. Re-initialising has to come after the pull rather
/// than before it, because the template that learned the new variable arrives
/// *in* that pull; running it as a retry gets the order right without this side
/// having to take `update` apart into its two halves and own git's failure modes.
///
/// It costs a healthy workspace nothing: the first `update` succeeds and the
/// branch is never taken. A retry after some other failure — an unreachable
/// remote — re-renders a config locally, which is cheap, and then fails again
/// with the error that mattered.
///
/// `bound` bounds the whole payload and is what makes the automatic refresh safe
/// to put in front of a shell: every step of this is a network call, and a
/// non-zero exit being tolerated only helps once the command has decided to exit
/// at all. An unreachable remote or a credential prompt is exactly the case where
/// it does not.
///
/// The bound is spent *inside* the container rather than on a host-side subprocess
/// deadline: `timeout` puts the managed command in its own process group and
/// signals the group, so the git or pixi process actually doing the waiting dies
/// with the shell that started it and stops holding the session open — which a
/// host-side kill of the `devpod ssh` client would not achieve.
///
/// Left unbounded for `dl <ws> dotfiles` — typed, in the foreground,
/// interruptible, and sometimes a legitimately slow first `pixi global sync`. A
/// deadline is worth having on the refresh nobody asked for, and is a way to lose
/// work on the one somebody did.
/// ## Why the retry is guarded, and why `init` carries three flags
///
/// The retry exists for one failure: the dotfiles repo grew a template variable
/// that the workspace's `chezmoi.toml` predates, so `update` dies rendering a
/// config that has no entry for it. Re-running `init` regenerates the config and
/// the update goes through.
///
/// It is guarded on the source directory already being a git repository because
/// **`chezmoi init` with no repo argument `git init`s one when it is not**, and
/// that is unrecoverable rather than merely useless: the empty repo has no
/// upstream, so `update` fails with `no tracking information` — forever, because
/// every later refresh now finds a repository and `init` is a no-op. One
/// actionable error (`not a git repository`) is converted into a permanent one,
/// and the diagnosis that would have explained it is destroyed. Reproduced
/// against chezmoi 2.72.
///
/// The guard also restores what the docstring above claims: a failure this retry
/// cannot fix now fails with *the error that mattered*, rather than with whatever
/// the second `chezmoi update` said. And the notice is printed after the guard,
/// so a network failure or a dirty source tree is no longer announced as a config
/// problem.
///
/// `--force` is not "non-interactive" — chezmoi spells it "make all changes
/// without prompting", which is about changes, not about the `prompt*` functions
/// a config template calls. Those need `--promptDefaults`, and its absence is why
/// the retry could not fix its own motivating case: a repo that adds a
/// `promptString` variable makes `init` ask for it, and a refresh with no
/// terminal dies on `could not open a new TTY` while one with a terminal blocks
/// on a question nobody is watching for. `--no-tty` turns the remaining case — a
/// prompt with no default for `--promptDefaults` to return — into a fast error
/// rather than a hang inside the bound.
pub(crate) fn dotfiles_command(dotfiles_url: Option<&str>, bound: Option<Duration>) -> String {
    let fallback = match dotfiles_url {
        Some(url) => {
            // A URL holding a NUL is no URL; an empty word makes the clone fail,
            // which is the safe reading of a context option nothing could use.
            let quoted = posix_quote(url).unwrap_or_else(|| "''".to_owned());
            format!(
                "echo \"chezmoi not found, running full install...\" && \
                 DOTFILES_DIR=$(mktemp -d) && \
                 git clone {quoted} \"$DOTFILES_DIR\" && \
                 cd \"$DOTFILES_DIR\" && bash install.sh && \
                 rm -rf \"$DOTFILES_DIR\" && \
                 echo \"Dotfiles installed successfully\""
            )
        }
        None => "echo \"chezmoi not found and no DOTFILES_URL configured\" && exit 1".to_owned(),
    };
    let update = format!(
        "if command -v chezmoi >/dev/null 2>&1; then \
         echo \"Updating dotfiles...\" && \
         {{ chezmoi update --force || \
            {{ git -C \"$(chezmoi source-path 2>/dev/null)\" rev-parse --git-dir >/dev/null 2>&1 && \
               echo \"Re-initialising the chezmoi config and retrying...\" && \
               chezmoi init --force --promptDefaults --no-tty && \
               chezmoi update --force; }} }} && \
         echo \"Syncing pixi global packages...\" && \
         pixi global sync && \
         echo \"Dotfiles updated successfully\"; \
         else {fallback}; fi"
    );
    match bound {
        None => update,
        Some(bound) => {
            let quoted = posix_quote(&update).unwrap_or_else(|| "''".to_owned());
            format!("timeout {} bash -c {quoted}", bound.as_secs())
        }
    }
}

/// Refresh dotfiles inside a running workspace.
pub(crate) fn dotfiles_update(
    session: &SessionContext<'_>,
    workspace_id: &str,
    bound: Option<Duration>,
    forward: &mut dyn FnMut(&str),
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<Session, SessionRefused> {
    let options = context_options(
        session.runner,
        &session.host.context_options_cache(),
        session.host.devpod_config().as_deref(),
        SystemTime::now(),
    );
    // A script, and named as one: it is composed here with `&&` and `$(...)` in
    // it, so quoting it as argv would run a program whose name is the whole
    // pipeline.
    let command = RemoteCommand::Script(dotfiles_command(options.dotfiles_url(), bound));
    workspace_ssh(
        session,
        workspace_id,
        Some(&command),
        None,
        forward,
        notices,
    )
}

// ===========================================================================
// naming the terminal after the workspace
// ===========================================================================

/// The escape sequence that names a terminal, and the decision to write one.
///
/// `Off` is a real arm rather than an `Option` at the call site so that the two
/// reasons not to write -- opted out, or no terminal to write to -- collapse into
/// one thing the caller cannot forget to check.
///
/// # Why an escape sequence and not a multiplexer command
///
/// Because the escape reaches every multiplexer at once, and a command reaches
/// one. dl writes to the stream it was given; whoever owns that pty parses it.
/// zellij, tmux and byobu-on-tmux all take OSC 2 as the pane title, and a bare
/// terminal takes it as the window title, so one write covers them without dl
/// having to know which of them it is inside. `zellij action rename-tab` would
/// mean detecting zellij, shelling out, and doing nothing for anyone else.
///
/// Two limits are worth stating because they are not dl's to fix:
///
/// - **GNU screen** -- byobu's other backend -- names windows with `ESC k <name>
///   ESC \` and ignores OSC 2. Emitting both sequences would put stray text in
///   any terminal that groks neither, so screen is out of scope rather than
///   half-served.
/// - **In tmux the window name needs `allow-rename on`** (off by default in
///   recent tmux), and the outer title needs `set-titles on`. The *pane* title
///   always takes it. Both are the user's config, not a call dl can make.
///
/// # What the title says
///
/// The name is the placement's ([`Placement::title`]), and it is the workspace with
/// the parts only devpod needs taken off: the four-character suffix, which carries
/// identity and no meaning, and the id's alphabet over the ref, which gives way to
/// the branch as it was typed -- its case, its `_`, its `.` and its `/`, all of
/// which the id has to flatten. `docs/workspaces.md` tabulates what a tab, a listing row and a
/// selector row read for one workspace, and is where that spelling is decided; this
/// comment deliberately does not write it, because a comment nothing checks is the
/// copy that goes stale. [`WorkspaceId::label`]'s own tests carry the worked
/// examples.
///
/// **It is the id, not a second derivation of the spec.** The slugs and the
/// truncation are [`WorkspaceId::label`]'s, which are [`WorkspaceId::value`]'s, so a
/// tab and a listing row still match by eye: the same segments survive in each, cut
/// to the one budget, and slugging the tab's branch half answers the id's readable
/// half whenever the branch was short enough to escape the cut. A tab is read at a
/// glance and a listing row is read deliberately, and what goes is what a glance
/// cannot use.
///
/// It has also been the full spec, `owner/repo@ref`, and the reason that is not what
/// came back is length: [`WorkspaceId::new`] validates the characters of a triple and
/// not its length, so a 200-character ref made a 200-character tab. A label inherits
/// the id's bound instead -- at most
/// [`TARGET_LENGTH`](crate::domain::workspace_id) characters, less the suffix --
/// because devpod refuses a workspace whose name exceeds 48. What stays lost with the
/// owner is the fork: `blooop/devlaunch@main` and a fork of it read alike, since an
/// id has never carried an owner and this is still the id.
///
/// Two of the three arms that never formed a triple -- a path and a URL -- have no
/// ref for an `@` to precede and are titled by id, exactly as before. A bare devpod
/// name was the third and is not one any more. It carries no triple either, but the
/// triple dl made the workspace from is in `metadata.json` beside the id, so the
/// name is looked up rather than parsed back out of the id ([`recorded_label`]).
/// What is still titled by its id there is a workspace no record answers for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TerminalTitle {
    /// Write this, exactly.
    Write(String),
    /// Write nothing.
    Off,
}

impl TerminalTitle {
    /// What this host wants written for *name*.
    ///
    /// *name* is what a person should read, not what devpod is addressed by — see the
    /// type's own docs and [`Placement::title`] for which of the two it is.
    pub(crate) fn from_host(host: &Host, name: &str) -> Self {
        match naming_gate(host, name) {
            Some(text) => Self::Write(format!("\x1b]2;{text}\x07")),
            None => Self::Off,
        }
    }

    /// The bytes to write, or nothing.
    ///
    /// Borrowed rather than cloned: the sink writes it and drops it.
    pub fn osc(&self) -> Option<&str> {
        match self {
            Self::Write(osc) => Some(osc),
            Self::Off => None,
        }
    }
}

/// A name with everything either sink would read as an instruction taken out, or
/// `None` if that leaves nothing worth writing.
///
/// Two sinks, and they do not fear the same characters. The escape this process
/// writes is ended by a control, so controls come out. The container half is
/// assigned into `PS1`, and bash expands `PS1` *again* at every prompt
/// (`promptvars`, on by default), so `$`, a backtick and a backslash come out too:
/// quoting the assignment makes the name text only until the first prompt renders
/// it, and a `$(...)` that survived into the value runs then, in the workspace, at
/// every prompt. One filter for both because the two halves have to be the one
/// string, or the tab changes the moment the first prompt paints.
///
/// A *derived* name holds none of the five, and no longer because the slug took
/// them out: a label spells the branch as it was typed
/// ([`label`](crate::domain::workspace_id::WorkspaceId::label)), so the case, the
/// `_` and the `.` all reach a title now. What keeps the five out is the parse
/// boundary above it. `is_safe_name` admits word characters, dots, slashes and
/// dashes and nothing else, which excludes `$`, a backtick and a backslash
/// outright; the one control it lets through is a trailing newline, and
/// `as_typed` drops that beside the cut. So nothing legitimate is lost here. The
/// filter is for the one arm that titles without deriving an id --
/// `Plan::Existing`'s raw spec -- which this crate never validated. (A path
/// leaf was the second, until it went through devpod's `ToID` rule.) devpod's
/// own name rules would refuse most of what is dangerous here, but that is a
/// guarantee borrowed from another program's
/// validation, which is the difference between a safe title and a title that is
/// safe until devpod loosens a rule. Dropping rather than escaping keeps both
/// sinks with nothing to decide, and there is no escaping that would work for
/// `PS1` anyway: it is re-expanded, not re-parsed, and `\$` renders as `#` for
/// root.
fn sanitize_title(name: &str) -> Option<String> {
    let text: String = name
        .chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '$' | '`' | '\\'))
        .collect();
    let text = text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_owned())
    }
}

/// The one decision behind every name this launch publishes: whether to name
/// anything, and what the name is.
///
/// Both emitters go through here, so neither can be on while the other is off and
/// neither can spell the name differently. That is the same guarantee
/// [`sanitize_title`] already gives dl's escape and the container's `PS1` line --
/// "one filter for both because the two halves have to be the one string" --
/// extended to the third emitter rather than restated beside it.
///
/// `None` covers all three refusals at once: opted out with
/// [`TITLE_DISABLE_VAR`], no terminal on stderr to name, and a name that
/// sanitises away to nothing.
fn naming_gate(host: &Host, name: &str) -> Option<String> {
    if switched_on(host.no_title.as_deref()) || !host.stderr_tty {
        return None;
    }
    sanitize_title(name)
}

/// Name the *herdr tab* after the workspace, which no escape sequence can do.
///
/// # Why this exists when [`TerminalTitle`] already names the terminal
///
/// Because herdr terminates the escape and shows something else. Measured on a
/// live herdr 0.8.2 inside zellij inside kitty: `dl rocker@nb1` left herdr's own
/// record of that pane reading `terminal_title: "rocker@nb1"` -- the OSC arrived,
/// unmangled, and claude in the container did not overwrite it -- while
/// `herdr tab list` reported the tab's label as `4`. A herdr tab label is a field
/// of its own (`custom_name` in herdr's `session.json`), it falls back to the tab
/// *number* when unset, and `herdr tab rename` is the only thing that writes it.
/// herdr publishes no config option that would derive one from a pane title.
///
/// So the name dl already computed sits one field away from the tab strip with
/// nothing to carry it across. This carries it.
///
/// **It is not a reversal of [`TerminalTitle`]'s argument against multiplexer
/// commands.** That argument weighs an escape against a command for the same
/// target and prefers the escape, because the escape reaches every multiplexer
/// and costs no detection. Both halves still hold: the escape is still written,
/// still reaches herdr, and detection here costs an environment lookup rather
/// than a round trip, because herdr exports [`HERDR_TAB_VAR`] into every pane it
/// spawns. What is new is a target the escape cannot address at all.
///
/// # Why the innermost multiplexer is the one that matters
///
/// A stacked terminal gives the escape to whichever multiplexer owns the pty, and
/// that is the innermost one. Under `kitty -> zellij` the escape reached zellij,
/// which took it as the pane title and published `<session> | <pane title>` upward,
/// so the workspace name showed in the outer terminal -- which is what
/// `docs/workspace-tools.md` promises. Insert herdr and the same escape stops at
/// herdr, one layer further in, and the layers that used to display it never see
/// it. Nothing in dl changed; a layer was added. The tab strip herdr draws is then
/// the only place the name can appear, which is where this puts it.
///
/// # Best-effort, always
///
/// A tab label is decoration and a workspace is not. A stale tab id, a herdr
/// server that has since exited, a binary that is not on `PATH` -- none of them
/// may cost the launch anything, so the caller spawns this and ignores what
/// happens, the way the dotfiles refresh is ignored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HerdrTabRename {
    /// Run this, and do not care whether it worked.
    Run {
        /// [`herdr::BIN_VAR`] when herdr exported one, else [`HERDR_BIN_FALLBACK`]
        /// for `PATH` to resolve.
        bin: String,
        /// The value of [`HERDR_TAB_VAR`], passed straight back to herdr. Opaque
        /// to dl: herdr's ids are herdr's to spell (`w8:t7` today), and validating
        /// somebody else's format here would only reject a future one.
        tab_id: String,
        /// The name, from [`naming_gate`] and therefore byte-identical to the one
        /// inside [`TerminalTitle`]'s escape.
        label: String,
    },
    /// Do nothing: not in herdr, or not naming anything.
    Off,
}

impl HerdrTabRename {
    /// What this host wants renamed for *name*, or [`Off`](Self::Off).
    pub(crate) fn from_host(host: &Host, name: &str) -> Self {
        let tab_id = nonblank(host.herdr_tab_id.as_deref());
        match (naming_gate(host, name), tab_id) {
            (Some(label), Some(tab_id)) => Self::Run {
                bin: nonblank(host.herdr_bin.as_deref())
                    .unwrap_or(HERDR_BIN_FALLBACK)
                    .to_owned(),
                tab_id: tab_id.to_owned(),
                label,
            },
            _ => Self::Off,
        }
    }

    /// The command to run, program first, or nothing.
    ///
    /// argv and not a shell string, which is what makes the label safe to pass
    /// through unquoted: there is no shell to re-read it. [`sanitize_title`] has
    /// already removed every control character, and a NUL is the only byte argv
    /// itself cannot carry -- `char::is_control` covers it -- so what survives the
    /// shared filter is exactly what `execve` will take. The `$`, backtick and
    /// backslash that filter also drops are surplus to this sink and dropped
    /// anyway, because one name for the tab and the pane is worth more than three
    /// characters in a repo slug that could never hold them.
    ///
    /// A label that begins with a dash goes over as a bare positional, and **the
    /// `--` that would normally guard it must not be sent**. herdr's `<LABEL>...`
    /// is variadic and joins what it collects, and it collects the separator too:
    /// `herdr tab rename <id> -- devlaunch@nb3` names the tab `-- devlaunch@nb3`.
    /// Measured against herdr 0.8.2, after sending it and reading the tab back.
    ///
    /// So the dash is left to herdr, which takes it as a value today
    /// (`herdr tab rename zz:t999 -odd` answers `tab_not_found`, a socket
    /// refusing a tab rather than a parser refusing a flag). Stripping it here
    /// instead is the one repair not available: it would name the tab something
    /// the escape did not name the pane, which is the whole thing this shares a
    /// filter to prevent.
    pub fn argv(&self) -> Option<Vec<&str>> {
        match self {
            Self::Run { bin, tab_id, label } => Some(vec![bin, "tab", "rename", tab_id, label]),
            Self::Off => None,
        }
    }
}

/// Both names for `name` on this host: the escape and the tab rename, together.
///
/// For a caller that has something to name *before* it has a launch to take the
/// name from. `dla` is the one: with no prompt on the line it opens the prompt
/// editor first and boots the workspace behind it, deliberately, so the minute a
/// container takes to come up and the minute a prompt takes to write are the same
/// minute -- and for the whole of that minute there was no launch yet and so no
/// name, on the tab a person is scanning to find the pane they are typing into.
///
/// **One call returning both, rather than two the caller pairs up.** The invariant
/// this serves is the one [`attach_workspace`]'s caller states: the tab and the pane
/// go through one [`naming_gate`] and one [`sanitize_title`], so they cannot be
/// given different names or disagree about whether to have one.
///
/// What this buys is exact and worth not overstating: **there is no way to ask this
/// host for half of its answer.** It does not make the pair unforgeable -- both
/// enums are `pub` and their variants with them, because the sink in `dl` matches on
/// them, so anything could hand-build a [`TerminalTitle::Write`] with no rename
/// beside it. Making that impossible would mean private variants and constructor
/// functions, which is a different change; nothing needs it, because the only two
/// producers are this function and the launch path above it.
///
/// What an early name and the launch's later one *may* differ in is the name
/// itself, and that is not a violation of the above: both are written as a pair, so
/// the tab and the pane always agree with each other. See [`Placement::title`] for
/// why the launch's is the authoritative one -- a title is a fact about the spec
/// that resolved, and resolving it costs a record lookup and sometimes a
/// `git ls-remote`, neither of which an editor may wait behind.
pub fn names_for(host: &Host, name: &str) -> (TerminalTitle, HerdrTabRename) {
    (
        TerminalTitle::from_host(host, name),
        HerdrTabRename::from_host(host, name),
    )
}

/// The program name a `PATH` lookup is left to resolve when herdr exported no
/// [`herdr::BIN_VAR`].
///
/// A fallback and not the default: reaching it means the pane says it belongs to a
/// herdr tab while saying nothing about which herdr, which is a herdr older than
/// the variable rather than an error.
pub(crate) const HERDR_BIN_FALLBACK: &str = "herdr";

/// *value* with a blank one read as absent.
///
/// An exported-but-empty variable is what a shell leaves behind when something
/// upstream failed to compute it (`export HERDR_BIN_PATH="$(command -v herdr)"`
/// finding nothing), so it means "no answer" and not "a program with no name".
/// Trimmed, because a tab id is compared by herdr and a path is handed to
/// `execve`, and neither wants the whitespace.
fn nonblank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

// ===========================================================================
// the attach
// ===========================================================================

/// Hand the workspace to the user: ssh in, and nothing else.
///
/// One trip, and it is the session. This used to pay a `devpod ssh` of its own in
/// front of the session to name the container — measured at ~1.73s, of which ~99%
/// is connection and process setup — and skip it for a one-shot `dl <ws> -- cmd`
/// that renders no prompt for a hostname to appear in. Naming the container is a
/// stage of the setup pass now, and every entry into Running goes through that
/// pass, so a workspace reached here is already named (devlaunch#167/#168).
///
/// One thing is conditional on top of the session, and only ever off unless asked
/// for: the dotfiles refresh (devlaunch#183). It is skipped for a one-shot
/// `dl <ws> -- cmd` on the same reasoning the hostname round-trip was skipped for
/// years before it moved — that command renders no prompt and sources no
/// interactive shell, so a refresh in front of it buys it nothing and costs it a
/// ~1.7s round trip. That path is the shape wayfinder hands dl for every agent
/// launch.
///
/// In front of the session rather than behind it, because the shell being handed
/// over is the whole point: dotfiles that landed after it started are dotfiles it
/// has already finished sourcing.
pub(crate) fn attach_workspace(
    session: &SessionContext<'_>,
    workspace_id: &str,
    title: TerminalTitle,
    herdr_tab: HerdrTabRename,
    command: Option<&RemoteCommand>,
    forward: &mut dyn FnMut(&str),
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<Session, SessionRefused> {
    // Ready before the attach stage opens: what follows is the session, which
    // lasts as long as somebody works in it and is no part of the start.
    timing::ready(Some(workspace_id));
    timing::stage_result(timing::Stage::Attach, || {
        // First, and unconditionally on the way to every session: the terminal is
        // about to belong to something else, and after that this process may not
        // print again for hours. `Off` is said too, so the sink is what decides
        // nothing rather than the caller deciding twice.
        //
        // Decided by the caller and not here, because what a workspace is *called*
        // is a fact about the spec that was launched and this function is given only
        // an id — see [`Placement::title`].
        notices.say(LaunchNotice::TerminalTitle(title));
        // Then the tab, which the escape cannot reach. Behind the escape because
        // the escape is the one racing a shell prompt; both in front of the
        // refresh, which neither may wait for.
        notices.say(LaunchNotice::HerdrTab(herdr_tab));
        if command.is_none()
            && matches!(
                DotfilesRefresh::from_host(session.host),
                DotfilesRefresh::Requested
            )
        {
            // Best-effort: a refresh that could not even start must not cost the
            // user the shell it was standing in front of.
            let _ = dotfiles_update(
                session,
                workspace_id,
                Some(DOTFILES_ATTACH_TIMEOUT),
                forward,
                notices,
            );
        }
        workspace_ssh(session, workspace_id, command, None, forward, notices)
    })
}

// ===========================================================================
// stage one: what the spec asks for
// ===========================================================================

/// What a raw spec turns out to be, as far as anything can tell without asking
/// devpod.
///
/// The three arms are `_run_cli`'s three resolution branches, and the branches
/// cannot collide: a workspace id never contains `/`, `:` or a path prefix, so
/// whichever arm matches is the only arm that could.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// `owner/repo[@branch]`, the shape `dl` exists to make short. `branch` is
    /// `None` for a bare `owner/repo`, whose default branch has to be named
    /// before anything can derive a workspace id.
    Triple {
        owner: String,
        repo: String,
        branch: Option<String>,
        remote_url: String,
    },
    /// A path or a git source devpod clones itself. devpod is given `source` and
    /// `--id workspace_id`, and **nothing is asked of devpod about it** — that is
    /// Python's behaviour rather than an oversight: everything creatable goes
    /// through `up`, which is idempotent for a workspace devpod already has.
    ///
    /// One narrow exception: [`Launch::place_creatable`] asks devpod `status` for
    /// this route's guessed `workspace_id`, but only when `--claude-profile` was
    /// actually given. That call exists to settle exactly one fact `up`'s
    /// idempotence does not make true on its own -- whether a `--mount` this
    /// launch is about to ask for can land -- and it is skipped for every launch
    /// that named no profile, so the claim above still holds for them.
    Creatable {
        source: String,
        workspace_id: String,
    },
    /// A bare name, which can only be a workspace devpod already has: everything
    /// creatable is a path or a git spec and matched above.
    Existing { name: String },
}

/// Classify a spec, refusing an owner or repo that is not a safe name.
///
/// The owner and repo are checked here, before anything builds a path out of
/// them: `ensure_repo` joins `repos_dir/<owner>/<repo>` and would otherwise act on
/// a traversal first and reject it after — `x/..` resolves to `repos_dir` itself
/// and `../x` leaves it entirely. The branch's own check waits for the
/// [`WorkspaceId`], which is the parse boundary for the triple.
pub fn plan(raw_spec: &str) -> Result<Plan, UnsafeName> {
    let parsed = spec::parse(raw_spec);
    if let WorkspaceSpec::OwnerRepo {
        owner,
        repo,
        branch,
    } = parsed
    {
        validate_ref_name(owner, NamePart::Owner)?;
        validate_ref_name(repo, NamePart::Repo)?;
        return Ok(Plan::Triple {
            remote_url: format!("git@github.com:{owner}/{repo}.git"),
            owner: owner.to_owned(),
            repo: repo.to_owned(),
            branch: branch.map(str::to_owned),
        });
    }
    if parsed.is_path() || parsed.is_git_source() {
        let workspace_id = match spec::identity(raw_spec)? {
            SpecIdentity::Workspace(id) => id,
            SpecIdentity::RepoLabel(label) => label,
            SpecIdentity::PathLeaf(path) => path_spec_id(path),
            SpecIdentity::ExistingName(name) => name.to_owned(),
        };
        return Ok(Plan::Creatable {
            source: parsed.expanded().into_owned(),
            workspace_id,
        });
    }
    Ok(Plan::Existing {
        name: raw_spec.to_owned(),
    })
}

/// The name devpod gives a path spec: the resolved directory's final component,
/// made into the id devpod's own `ToID` makes of it
/// ([`path_workspace_id`]).
///
/// The leaf alone is not an id: devpod refuses an explicit `--id` like
/// `FIC_Interface` before it does anything else.
///
/// Python spells the leaf `Path(spec).expanduser().resolve().name`, and `resolve()`
/// there is non-strict — a directory that is not there yet still yields a name.
/// [`std::fs::canonicalize`] is strict and follows symlinks, so this normalises
/// lexically after expanding `~` and absolutizing: for every path that exists and
/// holds no symlinked component the two agree, and for one that does not exist
/// Python's answer is the lexical one too.
fn path_spec_id(path: &str) -> String {
    let expanded = match path.strip_prefix('~') {
        Some(rest) => match crate::osext::home_dir() {
            Some(home) => home.join(rest.trim_start_matches('/')),
            None => PathBuf::from(path),
        },
        None => PathBuf::from(path),
    };
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("/"))
            .join(expanded)
    };
    let mut components: Vec<std::ffi::OsString> = Vec::new();
    for part in absolute.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                components.pop();
            }
            std::path::Component::Prefix(_) | std::path::Component::RootDir => components.clear(),
            std::path::Component::Normal(name) => components.push(name.to_os_string()),
        }
    }
    components
        .last()
        // The filesystem root has no name, which is what Python's `.name` answers
        // for it: the empty string.
        .map(|name| path_workspace_id(&name.to_string_lossy()))
        .unwrap_or_default()
}

// ===========================================================================
// the cold path's machinery, opened only if it is needed
// ===========================================================================

/// The clone manager and the metadata store, for the arms that need them.
pub struct Cold<'a, 'r> {
    pub clones: &'a WorkspaceCloneManager<'r>,
    pub storage: &'a mut MetadataStorage,
}

/// Why the cold path's machinery could not be opened.
///
/// A sum over the reasons and not a rendered sentence. It used to be
/// `reason: String`, which was the one place the binary's own prose travelled back
/// *through* core — `dl` rendered the words and core quoted them into the launch's
/// refusal — against the crate's own rule that no user-facing English lives here
/// (#251 §5). The arms carry what the reason is; the sentences are the caller's,
/// as they are for [`crate::flows::repo_manager::NotRefreshed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColdRefused {
    /// The records could not be opened: no home directory, an unreadable
    /// `config.toml`, or a `metadata.json` that would not open.
    Startup(StartupError),
    /// This launcher was built with no cold path at all: the caller established
    /// the workspace was warm and lent machinery that refuses on principle (the
    /// crate's own `NoColdPath` is one). Nothing was attempted, and nothing is
    /// wrong with the machine.
    NoColdPath,
}

/// A way to build the cold path's machinery, called only when it is needed.
///
/// **This is devlaunch#145 in the type system.** Building the clone manager reads
/// `config.toml`, loads `metadata.json` under the metadata lock and runs the cache
/// migration — three things that ticket deliberately took off the warm attach
/// path, which is the path a user waits on. A launcher holding a
/// `&mut MetadataStorage` would have paid for all three before it could ask
/// devpod anything, so it holds a *way to get one* instead, and "a warm launch
/// brings none of that up" is a fact about which calls happen rather than a
/// property to be re-tested.
///
/// [`recorded`](Self::recorded) is the one thing a warm launch may ask for, and
/// its docs say what makes it different in kind: it reads the file and takes none
/// of the three.
///
/// It is the same move [`lifecycle::resolve_known_workspace`] makes with its
/// `recorded_id` closure, one level up.
pub trait ColdMachinery<'r> {
    fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused>;

    /// What `metadata.json` already records, for a reader that only wants to look.
    ///
    /// Separate from [`open`](Self::open) because the two cost different things,
    /// and the difference is the whole reason the collision guard
    /// (blooop/devlaunch#438) can run in front of a warm attach at all. `open`
    /// brings the *machinery* up: `config.toml`, the clone manager, and the cache
    /// migration under the metadata lock, which is a subprocess every sibling
    /// launch of the repository would queue behind. This reads the file and stops.
    /// A launch that only has to answer "does some other triple already hold this
    /// id" needs the records and none of the rest.
    ///
    /// **`None` means "nothing recorded", never "something went wrong".** A store
    /// that cannot be found, opened or parsed answers `None` and the launch
    /// proceeds, on [`recorded_id`]'s reading: a lookup that failed must not be
    /// able to stop a command that would otherwise have worked. The guard above it
    /// is a check on a rare accident, and a check that can fail closed turns a rare
    /// accident into a common one.
    fn recorded(&mut self) -> Option<&MetadataStorage>;
}

/// A launcher that must never reach the cold path, for callers that have already
/// established it is warm.
/// Held for the #251 §7 public-API freeze — the `up` of a caller that has
/// established the workspace is warm. Nothing constructs one yet.
#[allow(dead_code)]
#[derive(Debug, Default)]
pub(crate) struct NoColdPath;

impl<'r> ColdMachinery<'r> for NoColdPath {
    fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused> {
        Err(ColdRefused::NoColdPath)
    }

    /// Nothing recorded, which is the truth about a caller that has no records at
    /// all -- and the fail-open answer the collision guard is built to accept.
    fn recorded(&mut self) -> Option<&MetadataStorage> {
        None
    }
}

/// devlaunch's records, opened on the first ask and kept for the rest of the
/// command.
///
/// **The real implementation, and the reason this type exists at all.** Core states
/// the requirement in [`ColdMachinery`] — *a way to get* a clone manager and a
/// metadata store, never the things themselves — so that a warm launch can be shown
/// never to have read `metadata.json`. Something has to hold the other end of that,
/// and until #340 it was a private type inside the `dl` binary: a second consumer
/// could name [`Launch`] and had nothing to hand it that could go cold.
///
/// The open reports once, here, rather than at each call site: a caller that forgot
/// would silently drop what a damaged `metadata.json` has to say, and two callers
/// that both remembered would say it twice. What it reports is
/// [`RecordsNotice`]s into the sink the caller supplied — typed events, said at the
/// moment the open happens. The sentences stay with whoever wrote the sink.
pub struct ColdPath<'r, 'e> {
    runner: &'r dyn Runner,
    said: &'e mut dyn Notices<RecordsNotice>,
    records: Option<Records<'r>>,
    /// `metadata.json` as read by a caller that only wants to look at it.
    ///
    /// A second copy of the store, and deliberately so: loaded without the
    /// migration, without `config.toml` and without the clone manager, which is the
    /// whole point of [`ColdMachinery::recorded`]. Nothing ever writes through it,
    /// and once the real records are open they answer instead, so it can become
    /// neither a second writer nor a stale copy anybody acts on. A few kilobytes,
    /// held for the length of one command.
    looked_at: Option<MetadataStorage>,
}

impl<'r, 'e> ColdPath<'r, 'e> {
    /// A cold path that has not been opened, and will not be until something asks.
    ///
    /// Nothing is read here: no config, no `metadata.json`, no migration. That is
    /// devlaunch#145's whole promise, and it is kept by this constructor doing
    /// nothing.
    pub fn new(runner: &'r dyn Runner, said: &'e mut dyn Notices<RecordsNotice>) -> Self {
        Self {
            runner,
            said,
            records: None,
            looked_at: None,
        }
    }

    /// The records, opening them the first time and reporting what that had to say.
    pub fn records(&mut self) -> Result<&mut Records<'r>, StartupError> {
        if self.records.is_none() {
            let records = records::open_records(self.runner)?;
            self.said.say_all(records.reported.iter().cloned());
            self.records = Some(records);
        }
        Ok(self.records.as_mut().expect("the records were just opened"))
    }
}

impl<'r> ColdMachinery<'r> for ColdPath<'r, '_> {
    fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused> {
        match self.records() {
            Ok(records) => Ok(Cold {
                clones: &records.clones,
                storage: &mut records.storage,
            }),
            Err(refused) => Err(ColdRefused::Startup(refused)),
        }
    }

    /// The records as something to read, without bringing the machinery up.
    ///
    /// The real records answer if this command has already opened them, so a cold
    /// launch reads the file once rather than twice and the guard sees exactly what
    /// the rest of the command will write through. Otherwise it is
    /// [`MetadataStorage::look`]: the file, and none of `open_records`'s config,
    /// clone manager, migration or lock.
    ///
    /// Every failure on the way is `None`, silently. There is no sentence to say
    /// here: a store dl cannot read is reported the moment the command actually
    /// needs it, through the notices [`Self::records`] says, and a *look* that came
    /// up empty is not news -- it is the answer "nothing is recorded against that
    /// id", which is also what a machine with no records at all says.
    fn recorded(&mut self) -> Option<&MetadataStorage> {
        if self.records.is_some() {
            return self.records.as_ref().map(|records| &records.storage);
        }
        if self.looked_at.is_none() {
            self.looked_at = Some(MetadataStorage::look(MetadataStorage::default_path().ok()?));
        }
        self.looked_at.as_ref()
    }
}

// ===========================================================================
// stage two: which workspace, and is it warm
// ===========================================================================

/// Where devpod is pointed, and whether this launch has to create anything.
///
/// The three combinations `_run_cli`'s four correlated locals are ever in. There
/// is no way to build a [`Placement::Known`] with no state, and no way to read a
/// state off a [`Placement::Creating`] — which is what makes "is this launch warm"
/// a question about one value instead of a conjunction over two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placement {
    /// devpod knows this workspace and reported this state. It is addressed by
    /// id, `up` passes no `--id`, and a running one can be attached to straight
    /// away.
    Known {
        workspace_id: String,
        title: String,
        state: ContainerState,
    },
    /// devpod lists this workspace and could not describe it — a provider that is
    /// broken, reconfigured or gone. Addressed by id, `up` passes no `--id`, and
    /// it is never warm.
    ///
    /// Its own arm rather than a [`Placement::Known`] carrying a made-up state:
    /// devpod said nothing about this workspace's container, and inventing
    /// `NotFound` for it would be this module answering a question only devpod can
    /// answer. It is exactly the workspace somebody is about to run
    /// `dl <ws> rm` on, so the arm has to survive to the verb.
    Listed { workspace_id: String, title: String },
    /// This launch may have to create it: `source` is what devpod is given and
    /// `workspace_id` is the `--id`. Nothing has been asked of devpod about it.
    Creating {
        workspace_id: String,
        title: String,
        source: String,
    },
}

impl Placement {
    /// The id every later step addresses.
    pub fn workspace_id(&self) -> &str {
        match self {
            Self::Known { workspace_id, .. }
            | Self::Listed { workspace_id, .. }
            | Self::Creating { workspace_id, .. } => workspace_id,
        }
    }

    /// What to call this workspace where a person reads it -- see
    /// [`TerminalTitle`] for the two shapes it comes in and why.
    ///
    /// Carried beside the id rather than derived from it, because the arm that has
    /// the shorter name is the arm that resolved a triple, and a triple is not
    /// recoverable from an id: the id joins the repo slug and the ref slug with the
    /// same dash both of them may hold, so nothing downstream can tell which dash
    /// the `@` belongs at. Set once, where the placement is built and the triple is
    /// still in hand.
    ///
    /// The arm handed nothing *but* an id gets its triple the only other way there
    /// is, which is to look it up: `metadata.json` stores the triple beside the id
    /// derived from it ([`recorded_label`]). That is still not a parse of the id,
    /// and it is still set here, once.
    pub fn title(&self) -> &str {
        match self {
            Self::Known { title, .. }
            | Self::Listed { title, .. }
            | Self::Creating { title, .. } => title,
        }
    }

    /// What devpod is given positionally.
    pub fn source(&self) -> &str {
        match self {
            Self::Known { workspace_id, .. } | Self::Listed { workspace_id, .. } => workspace_id,
            Self::Creating { source, .. } => source,
        }
    }

    /// How devpod is told which workspace this is.
    pub(crate) fn naming(&self) -> Naming<'_> {
        match self {
            Self::Known { workspace_id, .. } | Self::Listed { workspace_id, .. } => {
                Naming::Known { workspace_id }
            }
            Self::Creating { workspace_id, .. } => Naming::Create { workspace_id },
        }
    }

    /// Whether a launch may attach straight away — Python's
    /// `custom_id is None and known_state == "Running"`.
    pub(crate) fn is_running(&self) -> bool {
        match self {
            Self::Known { state, .. } => state.is_running(),
            // Nothing said it was running, which is not the same as saying it is
            // not — and "attach without an `up`" needs the positive answer.
            Self::Listed { .. } | Self::Creating { .. } => false,
        }
    }
}

/// What asking devpod about a triple settled.
///
/// The warm arm is finished: it carries the [`Placement`] and has read no
/// `metadata.json`. The cold arm carries what the host still has to prepare, and
/// is the only arm that needs the [`ColdMachinery`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    Warm { placement: Placement },
    Cold { workspace: WorkspaceId },
}

/// Which devpod workspace a triple is, asked of devpod first.
///
/// Delegated whole to [`lifecycle::resolve_known_workspace`] — the derived id is a
/// hint, and the record settles it when devpod does not recognise the hint
/// (devlaunch#88). The record is read through a closure that opens the cold
/// machinery, so a devpod that recognises the derived id costs no metadata I/O at
/// all.
///
/// **The name on the tab is this triple's label, on both answers.** Where devpod
/// denied the derived id and the record named another one (devlaunch#88), the id
/// in play is not the one *workspace* derives -- but it is the one the record maps
/// *workspace* to, and the triple is the one the user typed and this crate
/// validated. Neither end of that is hearsay, so there is nothing here to check:
/// see [`recorded_label`], which reaches the same workspace from the other side
/// and reaches the same name.
///
/// Charged to the `devpod-up` stage with a `devpod status` span, for the reason
/// `is_running` gives: the span belongs inside the stage the lifecycle helper
/// opens, and a guard around the call would drop after that stage had closed.
/// A devpod that could not be run at all travels out as [`NotRun`] rather than
/// becoming a cold launch: see [`lifecycle::resolve_known_workspace`] for what a
/// cold launch on a devpod-less host costs.
pub fn resolve_triple(
    context: &mut CommandContext<'_>,
    cold: &mut dyn ColdMachinery<'_>,
    workspace: &WorkspaceId,
    notices: &mut dyn Notices<LaunchNotice>,
    patience: Patience,
) -> Result<Resolution, NotRun> {
    let known = lifecycle::resolve_known_workspace(
        context.runner(),
        workspace,
        || recorded_id(cold, workspace),
        &mut as_lifecycle(notices),
        patience,
    )?;
    Ok(match known {
        KnownWorkspace::Known {
            workspace_id,
            state,
        } => Resolution::Warm {
            placement: Placement::Known {
                title: workspace.label(),
                workspace_id,
                state,
            },
        },
        KnownWorkspace::Unknown { .. } => Resolution::Cold {
            workspace: workspace.clone(),
        },
    })
}

/// [`WorkspaceId::label`] where *workspace* is the triple *workspace_id* derives
/// from, and `None` where it is some other triple's.
///
/// **One caller, and the check is why it may be called at all.**
/// [`Launch::recognised_as`] takes a triple from outside this crate, and the
/// picker's triple is a reading rather than a record: `dl/src/select.rs` takes the
/// owner and repo off the cache directory layout and the branch off the clone's
/// live `HEAD`, which a `git switch` inside the container moves. A triple that no
/// longer derives the id it was offered for is evidence that has gone stale, and
/// the workspace falls through to [`recorded_label`], which reads what dl wrote
/// down when it made the workspace.
///
/// A name that *came from* the records is not held to this, because a record is
/// not a guess about which workspace it is: see [`recorded_label`].
fn label_if_derived(workspace_id: &str, workspace: &WorkspaceId) -> Option<String> {
    (workspace.value() == workspace_id).then(|| workspace.label())
}

/// What to call a workspace that was reached by its id, asked of the records.
///
/// A bare name carries no triple, so [`Plan::Existing`] had nothing
/// to render and every launch through it titled the tab with the id it was handed:
/// `devlaunch-herdr-title2-tg2z`, no `@`, the branch slugged and the suffix on the
/// end. That is not a rare shape. The herdr pane shell re-enters as
/// `dl <workspace_id>` for every pane opened beside a session
/// ([`session_manager::pane_destination`](crate::flows::session_manager)), so a tab
/// the first pane had named `devlaunch@herdr_title2` was renamed back to the id by
/// the second (blooop/devlaunch#632).
///
/// **The triple is not recoverable from the id, and does not have to be.** A repo
/// slug holds dashes of its own, so `my-repo@main` and `my@repo-main` are one id
/// read two ways, which is why [`Placement::title`] carries the name beside the id
/// rather than deriving one from the other. But [`WorktreeInfo`] already stores the
/// triple beside the id derived from it -- the same records [`colliding_record`]
/// reads -- so the id does not have to be parsed. It is looked up, by
/// [`MetadataStorage::worktree_for_workspace_id`].
///
/// **The record that holds this id is this workspace, whatever its triple derives
/// now.** A tab is a name for the workspace rather than a rendering of the id it
/// was addressed by, and the record is the authority on what the workspace is: it
/// is the file dl wrote when it made it. So a workspace recorded under an older id
/// scheme (devlaunch#88) reads `devlaunch@main` on the tab where its `dl --ls` row
/// reads `devlaunch-main-legacy` -- the tab says what it is, the row says what it
/// is called, and names need not be unique. What stays refused is a record that
/// does not hold this id at all: the id its triple derives is a *second* devpod
/// workspace, which devpod may hold directly and this record says nothing about,
/// so it must not name that one. Which fields hold an id is
/// [`stored_as`](crate::domain::metadata::stored_as), the two arms [`holds_id`]
/// shares with the lookup.
///
/// `None` where the record's own triple will not parse back into a
/// [`WorkspaceId`], which a hand-edited or Python-era `metadata.json` can hold:
/// there is no label to derive, and the id the launch was addressed by is still a
/// name the tab can carry.
///
/// Reads the records and not the machinery, so a warm attach still brings up no
/// clone manager, no `config.toml` and no migration (devlaunch#145) -- see
/// [`ColdMachinery::recorded`], which is also why a store that cannot be read
/// answers `None` here and leaves the launch titled by its id, exactly as it was.
fn recorded_label(cold: &mut dyn ColdMachinery<'_>, workspace_id: &str) -> Option<String> {
    label_in(cold.recorded()?, workspace_id)
}

/// The same answer as [`recorded_label`], for a caller that has a cache directory
/// and no launch.
///
/// **`dla` is the caller, and the window it covers is the one nothing else can.**
/// `dla <spec>` with no prompt on the line opens the prompt editor and boots the
/// workspace behind it, so it names the terminal and the herdr tab itself, up
/// front, from the spec read syntactically (`dl::name_before_launch`). The launch
/// that would say [`recorded_label`]'s answer has not happened yet and does not
/// for as long as the typing plus the boot takes -- an entire `devpod up` for a
/// cold workspace. A bare id named the tab `devlaunch-herdr-title2-tg2z` and held
/// it there for all of it, which is the string blooop/devlaunch#632 was reported
/// as. This is how that caller reaches the derivation instead of growing a second
/// copy of it: one function, so the name in front of the launch and the name the
/// launch gives cannot disagree.
///
/// The cache directory is a parameter for [`Host::from_process`]'s reason -- the
/// binary has already resolved it, and a second answer here could disagree with
/// the first -- and it is the whole of what this reads: [`MetadataStorage::look`],
/// which takes no lock, runs no migration and writes nothing, on the file
/// [`MetadataStorage::path_in`] names under it. A store that is missing, damaged
/// or holds no record of this id answers `None`, and the caller keeps the id,
/// exactly as before.
#[must_use]
pub fn recorded_label_in(cache_dir: &Path, workspace_id: &str) -> Option<String> {
    label_in(
        &MetadataStorage::look(MetadataStorage::path_in(cache_dir)),
        workspace_id,
    )
}

/// [`WorkspaceId::label`] of the record *records* holds for *workspace_id*.
///
/// The derivation itself, spelled once for the two ways of getting the records:
/// [`recorded_label`] is handed them by a launch that may already have them open,
/// and [`recorded_label_in`] reads the file. Which store answered is not a
/// difference the name can depend on.
fn label_in(records: &MetadataStorage, workspace_id: &str) -> Option<String> {
    let record = records.worktree_for_workspace_id(workspace_id)?;
    Some(
        WorkspaceId::new(&record.owner, &record.repo, &record.branch)
            .ok()?
            .label(),
    )
}

/// The workspaces a tab name was given to, read backwards out of the records.
///
/// [`label_in`] the other way round. A launch names the herdr tab and the pane
/// after the record (`devlaunch@main`), and that name outlives the session: the
/// tab is closed, the container is still running, and the name is the one thing
/// the person still has in their head. `dl rmt` typed in that tab reads the name,
/// and this is how it finds the workspace behind it.
///
/// **Only ids `listed` admits come back**, and which of a record's two ids is
/// asked first is [`stored_as`]'s order reversed on purpose: `devpod_workspace_id`
/// is the name devpod was actually given, so it is the one a listing holds. A
/// record nothing lists is a workspace deleted months ago -- `metadata.json` is
/// append-mostly -- and must not turn a tab name into an id devpod has never
/// heard of.
///
/// **More than one answer is an answer.** Names need not be unique: two owners'
/// forks of one repo on one branch carry the same label, and so do two records of
/// one triple under different id schemes. The caller refuses rather than picks,
/// because the verb this serves, `rmt`, deletes.
#[must_use]
pub fn recorded_ids_labelled(
    records: &MetadataStorage,
    label: &str,
    listed: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut ids: Vec<String> = records
        .list_worktrees(crate::domain::metadata::WorktreeFilter::All)
        .into_iter()
        .filter(|record| {
            WorkspaceId::new(&record.owner, &record.repo, &record.branch)
                .is_ok_and(|workspace| workspace.label() == label)
        })
        .filter_map(|record| {
            record
                .devpod_workspace_id
                .iter()
                .chain(std::iter::once(&record.workspace_id))
                .find(|id| listed(id))
                .cloned()
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids
}

/// The devpod workspace id `metadata.json` holds for a triple, if any.
///
/// A store that cannot be opened answers `None`, which is Python's reading: a
/// lookup that failed must not be able to stop a command that would otherwise
/// have worked.
fn recorded_id(cold: &mut dyn ColdMachinery<'_>, workspace: &WorkspaceId) -> Option<String> {
    let opened = cold.open().ok()?;
    lifecycle::recorded_devpod_workspace_id(
        opened.storage,
        workspace.owner(),
        workspace.repo(),
        workspace.git_ref(),
    )
}

/// The triple that already holds this launch's derived id, if a different one does.
///
/// **The failure this closes is silence.** A workspace id is one hashed suffix
/// away from being injective ([`SUFFIX_LENGTH`](crate::domain::workspace_id)), and
/// two triples that do collide share both of the things the id names: the clone
/// directory `<repos_dir>/<owner>/<repo>/<id>` and the devpod workspace, whose
/// names are global rather than scoped by repository. So the second launch opens
/// the first one's checkout, having said nothing, and a later `dl <ws> rm` on
/// either deletes a clone the other still claims. That is the hazard
/// [`migration::migrate_record`](crate::flows::migration) already refuses to walk
/// into at migration time; this is the same refusal at launch time.
///
/// **The scan is local.** [`WorktreeInfo`] stores the triple beside the id derived
/// from it, so the answer is in the records dl already keeps and costs no round
/// trip, no devpod call and no new stored state.
///
/// Three ways a record can hold the id, and each names a resource that would
/// actually be shared:
///
/// - its `workspace_id` is the id, so the clone directory is one directory;
/// - its `devpod_workspace_id` is the id, so the container is one container;
/// - its triple *derives* the id, which is the collision itself. This is the arm
///   that catches a record whose clone has not been migrated onto its derived name
///   yet, and the arm that gives the fail-open rule below something to protect.
///
/// **A record that cannot be parsed back into a [`WorkspaceId`] is skipped, not
/// failed on.** The old derivation coerced unsafe refs instead of rejecting them,
/// so a stored branch is not necessarily a legal ref, and the migration reports
/// such records as `unusable` rather than stopping. A guard that refused every
/// launch on the machine because one old record will not parse would be worse than
/// the collision it is looking for.
///
/// **"A different triple" means [`Identity`](crate::domain::workspace_id::Identity),
/// not a different pair of strings.**
/// `NVIDIA/cuda-samples@main` and `nvidia/cuda-samples@main` derive one id
/// deliberately -- GitHub's owners and repos are case-insensitive, and
/// [`identity_of`] is the rule that makes both spellings one workspace instead of
/// one repository cloned twice. Comparing the raw strings here would read the
/// second spelling as an intruder holding the first one's id and refuse it, with a
/// message telling the reader to rename a branch when both branches are `main`.
/// Since the comparison and the derivation have to agree, they read the same rule.
fn colliding_record(
    cold: &mut dyn ColdMachinery<'_>,
    workspace: &WorkspaceId,
) -> Option<(String, String, String)> {
    let mine = workspace.identity();
    let storage = cold.recorded()?;
    storage
        .worktrees()
        .values()
        .find(|record| {
            identity_of(&record.owner, &record.repo, &record.branch) != mine
                && holds_id(record, workspace)
        })
        .map(|record| {
            (
                record.owner.clone(),
                record.repo.clone(),
                record.branch.clone(),
            )
        })
}

/// Whether *record* occupies the id *workspace* derives -- see
/// [`colliding_record`] for the three arms and why each of them is a resource and
/// not a coincidence.
///
/// Takes the triple rather than the rendered id, because the third arm re-derives
/// from the *record's* triple and compares: handing this an id from somewhere
/// other than the triple in play would answer a question nobody asked.
fn holds_id(record: &WorktreeInfo, workspace: &WorkspaceId) -> bool {
    let derived = workspace.value();
    stored_as(record, derived)
        || WorkspaceId::new(&record.owner, &record.repo, &record.branch)
            .is_ok_and(|derivable| derivable.value() == derived)
}

/// The default branch a bare `owner/repo` means.
///
/// One extra repo-lock cycle, and it is deliberate rather than an oversight:
/// folding it into the cold scope means holding the repo lock across the
/// fast-attach `devpod status` — a subprocess every sibling launch of this
/// repository would then queue behind — to save one uncontended flock
/// (devlaunch#200). Only the branch *name* crosses the gap, and the collapsed
/// scope's first act re-verifies clone-if-missing under its own lock.
pub(crate) fn name_default_branch(
    cold: &mut dyn ColdMachinery<'_>,
    owner: &str,
    repo: &str,
    remote_url: &str,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<String, BranchNotNamed> {
    let opened = cold.open().map_err(BranchNotNamed::Cold)?;
    let said = &mut as_cache(notices);
    let repos = opened.clones.repo_manager();
    match repos.ensure_repo(opened.storage, owner, repo, remote_url, said) {
        Ok(_) => Ok(repos.get_default_branch(opened.storage, owner, repo, said)),
        Err(error) => Err(BranchNotNamed::Repository(error)),
    }
}

/// Why a bare `owner/repo` could not be turned into a triple.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BranchNotNamed {
    Cold(ColdRefused),
    /// The bare-clone cache could not be brought up for this repository. Carries the
    /// cache's own refusal: this is the line a mistyped repository name ends at, and
    /// what a reader needs from it is git's own words.
    Repository(EnsureRepoError),
}

// ===========================================================================
// stage three: the host's own work
// ===========================================================================

/// Why a cold launch's host-side preparation could not finish.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotPrepared {
    Cold(ColdRefused),
    /// The clone, the fetch, the branch or the workspace clone failed. Named by
    /// the workspace being prepared, because one report covers what three used to:
    /// all of them fail out of the one call, and "which repo, which branch" is
    /// what the old per-step messages carried and the user still needs.
    ///
    /// Carries the preparation's own refusal, whose arms name the step: which of the
    /// five it was, and what git or the OS said about it.
    Preparation(PrepareColdError),
}

/// Everything a cold launch needs on the host, under one repo lock.
///
/// Delegated whole to [`WorkspaceCloneManager::prepare_cold`]: the lock-ordering
/// doctrine stays where it is enforced, and nothing here knows which locks that
/// takes — which is exactly why the scope is not opened at this layer
/// (devlaunch#200).
pub(crate) fn prepare(
    cold: &mut dyn ColdMachinery<'_>,
    workspace: &WorkspaceId,
    remote_url: &str,
    from: Option<&str>,
    notices: &mut dyn Notices<LaunchNotice>,
) -> Result<Placement, NotPrepared> {
    let opened = cold.open().map_err(NotPrepared::Cold)?;
    let prepared = opened.clones.prepare_cold_from(
        opened.storage,
        workspace.owner(),
        workspace.repo(),
        workspace.git_ref(),
        from,
        remote_url,
        &mut as_cache(notices),
    );
    match prepared {
        Ok(prepared) => Ok(Placement::Creating {
            workspace_id: workspace.value().to_owned(),
            title: workspace.label(),
            source: prepared.path.to_string_lossy().into_owned(),
        }),
        Err(error) => Err(NotPrepared::Preparation(error)),
    }
}

// ===========================================================================
// the whole launch
// ===========================================================================

/// What the workspace is asked to run, and in which of the two senses.
///
/// One `bash -lc <line>` carries both, so by the time it reaches the transport the
/// difference is gone -- and it is exactly the difference that decides whether a
/// space in the text is a separator or a character. Splitting the type is what
/// stops the two from being handed to each other: `dl <ws> -- claude 'fix the bug'`
/// is [`Argv`](RemoteCommand::Argv) and must not be reparsed, while the dotfiles
/// pass composes a real script with `&&` and `$(...)` in it and must not be quoted.
///
/// Both used to arrive as `Option<String>`, and the join lived in `dl`. That is how
/// blooop/devlaunch#591 happened: the argv side was rejoined with plain spaces, so
/// the remote shell got back every separator the host's shell had already consumed
/// -- quoted arguments re-split, a `#` truncated the line, and a `$(...)` ran. The
/// quoting moved in here with the type, so there is one place that turns either
/// sense into a line and no caller that can pick the wrong one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RemoteCommand {
    /// The command and its arguments, one word each, as the caller's own shell
    /// left them. Every word is quoted on the way out, so a word is a word.
    Argv(NonEmpty<String>),
    /// A shell script, run as written. The caller composed the syntax and means it.
    Script(String),
}

#[cfg(test)]
impl RemoteCommand {
    /// Argv from words, for the tests that model `dl <ws> -- <cmd>`.
    ///
    /// A panic on the empty slice rather than an `Option`: a test that asks for a
    /// command with no words has asked the wrong question, and `NonEmpty` is the
    /// production answer to that case.
    pub(crate) fn argv(words: &[&str]) -> Self {
        Self::Argv(NonEmpty::of(words.iter().map(|word| (*word).to_owned())).expect("a command"))
    }
}

impl RemoteCommand {
    /// The one command line, in whichever sense this is.
    pub fn line(&self) -> Cow<'_, str> {
        match self {
            Self::Argv(words) => Cow::Owned(shell::join(words.iter().map(String::as_str))),
            Self::Script(script) => Cow::Borrowed(script),
        }
    }

    /// The program this starts, for a session manager that wants to name it.
    ///
    /// Exact for [`Argv`](RemoteCommand::Argv), where the words are already split
    /// and the program is simply the first one that is not an assignment prefix. A
    /// [`Script`](RemoteCommand::Script) has to be guessed at by
    /// [`herdr::agent_in`], which splits on whitespace and is wrong for a quoted
    /// program name -- but a script is the caller's own syntax and there is nothing
    /// better to do with it.
    pub(crate) fn agent(&self) -> Option<&'static str> {
        match self {
            Self::Argv(words) => words
                .iter()
                .find(|word| !herdr::is_assignment(word))
                .and_then(|program| herdr::agent_named(program)),
            Self::Script(script) => herdr::agent_in(script),
        }
    }
}

/// What `dl <spec> <verb>` asks for.
///
/// One arm per shape `_run_cli` dispatches to on this path. `stop`, `rm` and the
/// cache-wide commands are [`lifecycle`]'s and have no arm here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchVerb {
    /// `dl <spec>` and `dl <spec> -- <cmd>`: bring it up if it is not up, then
    /// attach. The default, and the shape wayfinder hands dl for every agent
    /// launch.
    Attach { command: Option<RemoteCommand> },
    /// `dl <spec> up`: the warm half of a launch, for callers that want the
    /// container ready before a user arrives. Idempotent and quiet when already up.
    Up,
    /// `dl <spec> code`: bring it up with the IDE open, and do not attach.
    Code,
    /// `dl <spec> recreate`: rebuild the container, then attach.
    Recreate,
    /// `dl --refresh-stale`: rebuild the container and start its held agents
    /// again, as `recreate` does, and attach nothing. It runs unattended, after a
    /// daily pull, where there is nobody to hand a session to.
    RecreateUnattended,
    /// `dl <spec> reset`: clean slate, then attach.
    Reset,
    /// `dl <spec> restart`: stop and start without rebuilding, then attach.
    Restart,
    /// `dl <spec> dotfiles`: make sure it is running, then refresh the dotfiles.
    Dotfiles,
}

impl LaunchVerb {
    /// What this verb asks devpod to rebuild.
    fn rebuild(&self) -> Rebuild {
        match self {
            Self::Recreate | Self::RecreateUnattended => Rebuild::Recreate,
            Self::Reset => Rebuild::Reset,
            Self::Attach { .. } | Self::Up | Self::Code | Self::Restart | Self::Dotfiles => {
                Rebuild::Reuse
            }
        }
    }

    /// Which IDE this verb opens.
    fn ide(&self) -> Ide<'static> {
        match self {
            Self::Code => Ide::Named("vscode"),
            Self::Attach { .. }
            | Self::Up
            | Self::Recreate
            | Self::RecreateUnattended
            | Self::Reset
            | Self::Restart
            | Self::Dotfiles => Ide::NoIde,
        }
    }

    /// The command the session runs, if this verb ends in a session.
    fn command(&self) -> Option<&RemoteCommand> {
        match self {
            Self::Attach { command } => command.as_ref(),
            Self::Recreate | Self::Reset | Self::Restart => None,
            Self::Up | Self::Code | Self::Dotfiles | Self::RecreateUnattended => None,
        }
    }

    /// Whether a `devpod up` this verb *refused* still warms the completion cache.
    ///
    /// `dl.py` 4779/4788 asks for the refresh before it reads the return code for
    /// these two, and returns on the failure first for every other verb. Reproduced
    /// rather than tidied, because the difference is observable: a background child
    /// either ran or it did not.
    fn warms_the_cache_when_up_refuses(&self) -> bool {
        matches!(self, Self::Up | Self::Code)
    }

    /// Whether this verb rebuilds the container in place: `recreate`, and the
    /// unattended recreate `dl --refresh-stale` runs.
    fn is_recreate(&self) -> bool {
        matches!(self, Self::Recreate | Self::RecreateUnattended)
    }

    /// Whether nobody is there to read a notice or take a session: the recreate
    /// `dl --refresh-stale` runs after a daily pull.
    fn is_unattended(&self) -> bool {
        matches!(self, Self::RecreateUnattended)
    }

    /// Whether this verb hands the user a session at the end.
    fn attaches(&self) -> bool {
        matches!(
            self,
            Self::Attach { .. } | Self::Recreate | Self::Reset | Self::Restart
        )
    }
}

/// How a launch ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Launched {
    /// A session ran, and its ending is whose the exit code is.
    Session(Session),
    /// The workspace is up and this verb was not asked to attach — `dl <ws> up`,
    /// `dl <ws> code`.
    Ready,
    /// `dl <ws> up` found it already running: nothing to build and nothing to wait
    /// for.
    AlreadyRunning,
    /// Something refused before a session could be handed over. Rendered as one
    /// line and exit 1.
    Refused(LaunchRefusal),
}

/// Why a launch will not go ahead. Every arm is one `logging.error` in `_run_cli`
/// followed by `return 1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchRefusal {
    /// The spec is not one a workspace can be named from.
    UnsafeSpec(UnsafeName),
    /// A bare name devpod cannot describe *and* does not list. Both answers are
    /// needed: `status` consults the provider while `list` reads devpod's own
    /// records, so a workspace whose provider is broken, reconfigured or gone
    /// still lists and cannot be described — and that is precisely the workspace
    /// somebody is about to run `dl <ws> rm` on.
    UnknownWorkspace { name: String },
    /// Two triples derive one workspace id, and the other one got here first.
    ///
    /// Refused rather than attached to, for [`colliding_record`]'s reason: the id
    /// names both the clone directory and the devpod workspace, so going ahead
    /// hands this launch the *other* triple's checkout without saying so, and
    /// leaves a later `dl <ws> rm` able to delete work neither user knows is
    /// shared. Both triples and the id they share are carried, because the only
    /// way past it is to rename one of the two branches.
    IdCollision {
        /// The id both triples derive.
        workspace_id: String,
        owner: String,
        repo: String,
        branch: String,
        /// The triple `metadata.json` already records against `workspace_id`.
        recorded_owner: String,
        recorded_repo: String,
        recorded_branch: String,
    },
    /// An unattended recreate of a stale workspace whose image devpod built, and
    /// devpod's tag for it could not be removed. The recreate would build the
    /// container from the older image again, so it does not run.
    DerivedImageKept(DerivedImageKept),
    /// A bare `owner/repo` whose default branch could not be named.
    BranchNotNamed {
        owner: String,
        repo: String,
        error: BranchNotNamed,
    },
    /// The host-side preparation failed.
    NotPrepared {
        owner: String,
        repo: String,
        branch: String,
        error: NotPrepared,
    },
    /// `devpod up` refused. devpod has already said why on the user's stderr.
    ///
    /// `workspace_id` is carried for the renderer's sake and not for the exit
    /// code, which is `exit` alone. dl runs the `up` as a passthrough, so devpod's
    /// own sentence is the whole of what a reader gets and dl never sees its text;
    /// the id is the one thing dl knows about the failure that devpod's sentence
    /// does not spell out, and one failure mode is decided by it -- see
    /// [`devpod::reads_as_arm`].
    UpRefused { workspace_id: String, exit: Exit },
    /// The stop half of a `restart` refused, so nothing was started.
    StopRefused { exit: Exit },
    /// No session could be composed or handed over.
    NoSession(SessionRefused),
}

/// Why a launch could not even be attempted.
///
/// The class `main()` handles rather than `_run_cli`: a missing binary and an
/// unreadable listing both travel as types nothing in between catches. The exit
/// codes are the binary's — 127 for the two missing-binary arms, 1 for the
/// unreadable listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchAborted {
    DevpodNotRun(NotRun),
    SshNotRun(ssh::NotRun),
    ListingUnreadable(ListingUnreadable),
}

/// One launch, and everything it needs.
///
/// A value the binary makes one of per command, for the reason
/// [`CommandContext`] is one. It holds the notice *sink*, so no stage can lose half
/// of them by forgetting to thread a channel through — and so every one of them is
/// said at the moment it happens rather than when the launch is over. That matters
/// for exactly the lines whose job is to explain a wait: `Cloning repository …` in
/// front of a three-minute clone, and `Workspace X is already running, attaching...`
/// in front of the shell it is about to hand over.
pub struct Launch<'a, 'r, 'l> {
    context: &'a mut CommandContext<'r>,
    refresh: &'a mut Refresh<'l>,
    cold: &'a mut dyn ColdMachinery<'r>,
    provision: &'a dyn Provision,
    host: &'a Host,
    /// Where devpod's own session diagnostics go, as they happen. The binary's
    /// stderr in production; core writes to nobody's stream.
    forward: &'a mut dyn FnMut(&str),
    token: HostToken,
    /// What this launch's provisioning pass saw of the container's Claude config
    /// directory. Written by the pass, read by the session it hands over to.
    claude_seen: ClaudeSeen,
    /// Where this launch's notices go, as they happen. A `Vec` in a test that wants
    /// the sequence, the binary's printer in production.
    notices: &'a mut dyn Notices<LaunchNotice>,
    /// What the caller already knows this workspace is, for a launch that names it
    /// by id. See [`Self::recognised_as`].
    recognised: Option<WorkspaceId>,
    /// `--from <base>`, for this launch and no other. See [`Self::from_ref`].
    from: Option<String>,
}

impl<'a, 'r, 'l> Launch<'a, 'r, 'l> {
    pub fn new(
        context: &'a mut CommandContext<'r>,
        refresh: &'a mut Refresh<'l>,
        cold: &'a mut dyn ColdMachinery<'r>,
        provision: &'a dyn Provision,
        host: &'a Host,
        forward: &'a mut dyn FnMut(&str),
        notices: &'a mut dyn Notices<LaunchNotice>,
    ) -> Self {
        Self {
            context,
            refresh,
            cold,
            provision,
            host,
            forward,
            token: HostToken::new(),
            claude_seen: ClaudeSeen::new(),
            notices,
            recognised: None,
            from: None,
        }
    }

    /// The triple a caller has already recovered for the workspace it is about to
    /// name by id.
    ///
    /// **The picker is the caller this exists for**, and it is the only one. It
    /// hands back a workspace id, so a launch from it takes the bare-name arm and
    /// has no triple of its own -- but the picker had one a moment earlier, read
    /// out of the cache layout and the clone's `HEAD` to draw the row it was picked
    /// from. Without it, `dl` with no arguments, which is how a workspace is
    /// reopened, titles the tab `devlaunch-main-3j1t` where
    /// `dl blooop/devlaunch@main` titles it `devlaunch@main`, and the two names pile
    /// up in the profile a line each.
    ///
    /// It changes **only what the workspace is called**. Nothing here reaches
    /// devpod, the clone or the records: the launch is still the bare-name arm, one
    /// `devpod status` and no more, and a caller that passes a triple for the wrong
    /// workspace gets a differently-titled tab and nothing else. That is what makes
    /// this safe to take from a caller at all, and it is why the check on it lives
    /// in [`label_if_derived`] rather than out there: the picker carries evidence,
    /// core reaches the verdict, and a `HEAD` that has moved since the workspace
    /// was made is refused here. It is the one triple in this module still asked to
    /// prove itself, because it is the one that was read off a live checkout rather
    /// than written down.
    ///
    /// `None` is the default and the answer for every other arm.
    #[must_use]
    pub fn recognised_as(mut self, workspace: Option<WorkspaceId>) -> Self {
        self.recognised = workspace;
        self
    }

    /// `--from <base>`: cut a new branch from `base` instead of the default
    /// branch.
    ///
    /// Per launch, like [`Host::with_claude_profile`] and unlike
    /// `--devcontainer`: a base describes an event that happened once, not what
    /// the workspace *is*, so it rides this one call and is never read back off
    /// a record. Cuts a branch only on [`Launch::place_triple`]'s cold arm; a
    /// launch that resolves warm has no branch left to cut and is refused, the
    /// same refusal the cold arm gives a branch that already exists.
    #[must_use]
    pub fn from_ref(mut self, base: Option<String>) -> Self {
        self.from = base;
        self
    }

    /// Run one launch.
    pub fn run(
        &mut self,
        raw_spec: &str,
        verb: &LaunchVerb,
        devcontainer: Option<&DevcontainerPath>,
    ) -> Result<Launched, LaunchAborted> {
        let placement = match self.place(raw_spec)? {
            Ok(placement) => placement,
            Err(refusal) => return Ok(Launched::Refused(refusal)),
        };
        self.carry_out(raw_spec, verb, devcontainer, placement)
    }

    /// Stages one to three: spec to [`Placement`].
    fn place(&mut self, raw_spec: &str) -> Result<Result<Placement, LaunchRefusal>, LaunchAborted> {
        let planned = match plan(raw_spec) {
            Ok(planned) => planned,
            Err(unsafe_name) => return Ok(Err(LaunchRefusal::UnsafeSpec(unsafe_name))),
        };
        match planned {
            Plan::Creatable {
                source,
                workspace_id,
            } => Ok(Ok(self.place_creatable(source, workspace_id))),
            Plan::Existing { name } => self.place_existing(name),
            Plan::Triple {
                owner,
                repo,
                branch,
                remote_url,
            } => self.place_triple(owner, repo, branch, remote_url),
        }
    }

    /// A path or a git source: [`Plan::Creatable`]'s placement, with the one
    /// exception its own doc names.
    ///
    /// Devpod is asked `status` for the guessed `workspace_id` -- exactly the call
    /// [`Self::place_existing`] already pays for a bare name -- but only when
    /// `--claude-profile` was actually requested. Unscoped, this would cost every
    /// launch down this route a round trip devpod's idempotent `up` never needed;
    /// scoped to the one case a wrong guess here is actually dangerous (D2-A: a
    /// second `dl ./path --claude-profile x` against a container the first call
    /// already created, where `Naming::Create` alone would claim a `--mount` is
    /// about to land into a container that is not being created at all), it costs
    /// nothing on every other launch.
    ///
    /// `default` is one of the names this scopes to, not an exception to it:
    /// [`ClaudeProfileMount::ensure`] can bind `default` a real directory (the
    /// unnamed login's own config) exactly as it binds a name, so a second `dl
    /// ./path --claude-profile default` is exactly the D2-A case above. Any
    /// `--claude-profile` at all pays the round trip; only *no* `--claude-profile`
    /// skips it.
    ///
    /// A devpod that recognises the id is addressed exactly as
    /// [`Self::place_existing`] addresses a bare name: [`Placement::Known`], no
    /// `--id`, and the mount gate this exists for reads it correctly. A devpod
    /// that does not -- including one this call could not reach at all -- falls
    /// through to [`Placement::Creating`] unchanged: that failure means only
    /// "nothing to correct," since a workspace `up` cannot create is refused by
    /// `up` itself, on the same path this had before.
    ///
    /// The promotion is not free of side effects elsewhere: [`Placement::is_running`]
    /// answers hard-`false` for [`Placement::Creating`] but reads the real state
    /// for [`Placement::Known`], so promoting an already-running container onto
    /// this route takes the fast-attach path and runs no `devpod up` at all. On
    /// that path `claude_seen` is never set, so `forwarded_claude` finds `None`
    /// and emits [`LaunchNotice::ClaudeProfileNotForwarded`] rather than
    /// forwarding the profile's token, where the pre-promotion route would have
    /// provisioned and forwarded it. Accepted: it is byte-for-byte what
    /// `place_existing` already does for a bare name, and the operator is told
    /// rather than left silent.
    fn place_creatable(&mut self, source: String, workspace_id: String) -> Placement {
        let profile_requested = self.host.claude.profile.is_some();
        if profile_requested
            && let Ok(state) = lifecycle::workspace_state(
                self.context.runner(),
                &workspace_id,
                Patience::AsLongAsItTakes,
            )
        {
            return Placement::Known {
                title: workspace_id.clone(),
                workspace_id,
                state,
            };
        }
        Placement::Creating {
            title: workspace_id.clone(),
            workspace_id,
            source,
        }
    }

    /// A bare name: it can only be a workspace devpod already has.
    fn place_existing(
        &mut self,
        name: String,
    ) -> Result<Result<Placement, LaunchRefusal>, LaunchAborted> {
        let state =
            lifecycle::workspace_state(self.context.runner(), &name, Patience::AsLongAsItTakes);
        if let Ok(state) = state {
            return Ok(Ok(Placement::Known {
                title: self.recognised_title(&name),
                workspace_id: name,
                state,
            }));
        }
        // `status` failing is not the same as the workspace not existing, and the
        // difference decides whether the user can clean it up — so the listing
        // gets the final word. It costs a round trip only on the failure path,
        // where a second one is not what is wrong.
        let listed = self
            .context
            .workspaces()
            .map_err(LaunchAborted::ListingUnreadable)?;
        if listed.iter().any(|workspace| workspace.id == name) {
            return Ok(Ok(Placement::Listed {
                title: self.recognised_title(&name),
                workspace_id: name,
            }));
        }
        Ok(Err(LaunchRefusal::UnknownWorkspace { name }))
    }

    /// `owner/repo[@branch]`: the arm with a cold path behind it.
    fn place_triple(
        &mut self,
        owner: String,
        repo: String,
        branch: Option<String>,
        remote_url: String,
    ) -> Result<Result<Placement, LaunchRefusal>, LaunchAborted> {
        let branch = match branch {
            Some(branch) => branch,
            None => {
                match name_default_branch(self.cold, &owner, &repo, &remote_url, &mut *self.notices)
                {
                    Ok(branch) => branch,
                    Err(error) => {
                        return Ok(Err(LaunchRefusal::BranchNotNamed { owner, repo, error }));
                    }
                }
            }
        };
        // Constructing the WorkspaceId is the parse boundary: an unsafe owner,
        // repo or ref is rejected here, before it can name a container, a
        // directory or a git command. Nothing downstream re-checks it, because
        // holding the WorkspaceId is the evidence.
        let workspace = match WorkspaceId::new(&owner, &repo, &branch) {
            Ok(workspace) => workspace,
            Err(unsafe_name) => return Ok(Err(LaunchRefusal::UnsafeSpec(unsafe_name))),
        };
        // Before devpod is asked anything and before the cold path can build a
        // directory: an id two triples derive is not an id either of them may be
        // launched under, and the damage is done by the *attach*, so a guard behind
        // the status call would fire after the wrong container was already picked.
        // Reads the records and not the machinery, which is what keeps this off
        // devlaunch#145's bill -- see `ColdMachinery::recorded`.
        if let Some((recorded_owner, recorded_repo, recorded_branch)) =
            colliding_record(self.cold, &workspace)
        {
            return Ok(Err(LaunchRefusal::IdCollision {
                workspace_id: workspace.value().to_owned(),
                owner,
                repo,
                branch,
                recorded_owner,
                recorded_repo,
                recorded_branch,
            }));
        }
        // A devpod that could not be run ends the launch here, before the clone:
        // it is the probe Python raises `DevpodNotInstalled` out of.
        let resolved = resolve_triple(
            self.context,
            self.cold,
            &workspace,
            &mut *self.notices,
            Patience::AsLongAsItTakes,
        )
        .map_err(LaunchAborted::DevpodNotRun)?;
        match resolved {
            // A workspace that exists has its branch already: `--from` has no
            // branch left to cut, and opening it anyway would look as if the base
            // had been honoured. The same refusal the cold arm gives a branch that
            // already exists.
            Resolution::Warm { .. } if self.from.is_some() => Ok(Err(LaunchRefusal::NotPrepared {
                owner,
                repo,
                error: NotPrepared::Preparation(PrepareColdError::Branch(
                    EnsureBranchError::BranchAlreadyExists {
                        branch: branch.clone(),
                    },
                )),
                branch,
            })),
            Resolution::Warm { placement } => {
                self.say_how_the_checkout_stands(&placement, &workspace);
                Ok(Ok(placement))
            }
            Resolution::Cold { workspace } => {
                match prepare(
                    self.cold,
                    &workspace,
                    &remote_url,
                    self.from.as_deref(),
                    &mut *self.notices,
                ) {
                    Ok(placement) => Ok(Ok(placement)),
                    Err(error) => Ok(Err(LaunchRefusal::NotPrepared {
                        owner,
                        repo,
                        branch,
                        error,
                    })),
                }
            }
        }
    }

    /// Say how dl's clone for this triple stands, on the arm where nothing else
    /// will.
    ///
    /// **The gap this closes.** A launch that resolves warm returns the placement
    /// and runs no git: no fetch, no checkout, no ref update, whatever verb
    /// follows. `reset` rides the same arm — its `--reset` is devpod's flag, and
    /// devpod removes the *source* only for a git-sourced workspace, where dl
    /// hands it a local folder — so a container can be rebuilt over and over from
    /// a checkout that never moves. Everything about that is deliberate and
    /// documented (devlaunch#144, `docs/workspaces.md`); what was missing is that
    /// the terminal said none of it at the moment somebody was about to conclude
    /// something inside the container (devlaunch#560).
    ///
    /// **Two shapes stay silent, and it is not an omission.** A bare workspace
    /// name never reaches here: [`Plan::Existing`] carries the raw spec and no
    /// triple, so there is no clone path to derive and no branch to name. The
    /// records may hold a triple for it ([`recorded_label`]) and that changes
    /// nothing here on purpose: a name on a tab is a rendering, where a freshness
    /// report is a claim about a directory, and the two are not owed the same
    /// evidence. And a
    /// warm resolution that devpod answered under an id `metadata.json` recorded
    /// rather than the one this triple derives (devlaunch#88) is left alone as
    /// well, because the clone directory is a function of the derived id: reading
    /// one for a workspace addressed by another id would report a directory that
    /// may not be the container's source at all. The recorded path is
    /// [`WorkspaceCloneManager::resolve_clone_path`]'s answer and reading it means
    /// opening the store, which this arm may not do (devlaunch#145).
    ///
    /// Nothing is read but the clone, so the cold machinery stays down here as it
    /// does everywhere else on this arm.
    fn say_how_the_checkout_stands(&mut self, placement: &Placement, workspace: &WorkspaceId) {
        if placement.workspace_id() != workspace.value() {
            return;
        }
        let repos_dir = crate::domain::xdg::clone_root_in(&self.host.cache_dir);
        let Some(stands) =
            workspace_clone::checkout_freshness(self.context.runner(), &repos_dir, workspace)
        else {
            return;
        };
        // Only "behind" is worth a line. A checkout that agrees with its ref is the
        // ordinary case and a hot attach has to stay quiet; one that is only ahead
        // is somebody's own work, which they put there.
        if stands.behind == 0 {
            return;
        }
        self.notices.say(LaunchNotice::CheckoutBehind {
            workspace_id: workspace.value().to_owned(),
            branch: workspace.git_ref().to_owned(),
            ahead: stands.ahead,
            behind: stands.behind,
        });
    }

    /// Stages four and five: `devpod up` and the session.
    fn carry_out(
        &mut self,
        raw_spec: &str,
        verb: &LaunchVerb,
        devcontainer: Option<&DevcontainerPath>,
        placement: Placement,
    ) -> Result<Launched, LaunchAborted> {
        match verb {
            LaunchVerb::Dotfiles => self.run_dotfiles(&placement),
            LaunchVerb::Up => self.run_up_verb(&placement, devcontainer),
            LaunchVerb::Restart => self.run_restart(verb, devcontainer, &placement),
            LaunchVerb::Attach { .. } => self.run_attach(raw_spec, verb, devcontainer, &placement),
            LaunchVerb::Code
            | LaunchVerb::Recreate
            | LaunchVerb::RecreateUnattended
            | LaunchVerb::Reset => self.run_rebuild(verb, devcontainer, &placement),
        }
    }

    /// `dl <ws>` and `dl <ws> -- cmd`, including the fast-attach arm.
    fn run_attach(
        &mut self,
        raw_spec: &str,
        verb: &LaunchVerb,
        devcontainer: Option<&DevcontainerPath>,
        placement: &Placement,
    ) -> Result<Launched, LaunchAborted> {
        // A running container is not on its own evidence that there is something
        // to attach to. A create that died in its lifecycle hooks leaves one up
        // with `devpod status` still answering `Running`, and devpod records no
        // remote user for it — so an attach lands as root, in a container whose
        // setup never ran, and fails on whatever the remote user's PATH was
        // supposed to hold.
        //
        // Asked only of a workspace that is running, and only `NeverCompleted`
        // acted on. Both halves are about not saying anything a caller cannot use:
        // a launch that was going to `up` anyway is not told the create is
        // unfinished, since `up` is what it was doing, and a host whose devpod
        // records will not read attaches exactly as it did before.
        if placement.is_running() {
            match create_record(self.host.devpod_home.as_ref(), placement.workspace_id()) {
                CreateRecord::NeverCompleted => {
                    self.notices.say(LaunchNotice::CreateNeverFinished {
                        workspace_id: placement.workspace_id().to_owned(),
                    });
                }
                CreateRecord::Completed | CreateRecord::Unknown => {
                    // Whatever brought this workspace up finished before this launch
                    // asked: nothing to build and nothing to wait for. If a prewarm was
                    // fired for it, this is what a prewarm that paid off looks like.
                    timing::observe_attach(timing::AttachShape::Hit);
                    self.notices.say(LaunchNotice::AlreadyRunningAttaching {
                        workspace_id: placement.workspace_id().to_owned(),
                    });
                    if devcontainer.is_some() {
                        self.notices.say(LaunchNotice::DevcontainerIgnoredRunning {
                            workspace_id: placement.workspace_id().to_owned(),
                            spec: raw_spec.to_owned(),
                        });
                    }
                    // Before the session, because the session is what the missing
                    // tools are missing *from*: a shell handed over first would be
                    // the one that goes looking for a `claude` the interrupted pass
                    // never installed.
                    self.finish_the_interrupted_pass(placement)?;
                    let session = self.attach(placement, verb.command());
                    self.forced_refresh();
                    return session;
                }
            }
        }
        if let Some(refused) = self.bring_up(verb, devcontainer, placement)? {
            return Ok(Launched::Refused(refused));
        }
        let session = self.attach(placement, verb.command());
        // This path may have created the workspace, so the refresh has to happen
        // now that it exists.
        self.forced_refresh();
        session
    }

    /// `dl <ws> code`, `recreate`, `reset`, and the unattended recreate.
    fn run_rebuild(
        &mut self,
        verb: &LaunchVerb,
        devcontainer: Option<&DevcontainerPath>,
        placement: &Placement,
    ) -> Result<Launched, LaunchAborted> {
        if verb.is_recreate()
            && let Some(refused) = self.drop_derived_image(placement.workspace_id(), verb)
        {
            return Ok(Launched::Refused(refused));
        }
        // Only a recreate: `code` keeps the container when nothing changed, and a
        // `reset` drops the volumes, so neither is the case this is for.
        let held = if verb.is_recreate() && placement.is_running() {
            self.hold_agent_sessions(placement.workspace_id(), verb)
        } else {
            None
        };
        let up = self.bring_up(verb, devcontainer, placement);
        // `Blocked` comes only from the OS refusing to start `devpod up`, so the old
        // container and its agents still run. `NotInstalled` is not here: it also
        // stands for a devpod gone after an `up` that did recreate, and a refusal
        // is a devpod that ran and may have removed the container before failing.
        let untouched = matches!(up, Err(LaunchAborted::DevpodNotRun(NotRun::Blocked(_))));
        if let Some((manager, held)) = held.filter(|_| !untouched) {
            if matches!(up, Ok(None)) {
                self.restart_agent_sessions(&manager, &held);
            } else {
                self.hand_back_agent_sessions(&held);
            }
        }
        if let Some(refused) = up? {
            return Ok(Launched::Refused(refused));
        }
        if !verb.attaches() {
            self.forced_refresh();
            return Ok(Launched::Ready);
        }
        let session = self.attach(placement, verb.command());
        self.forced_refresh();
        session
    }

    /// Remove the tag devpod built a stale workspace's image under, so that the
    /// recreate builds it again from the newer reference (devlaunch#673).
    ///
    /// devpod names that tag by a hash of the config, not of the reference, and
    /// reuses a tag it finds: without this a recreate leaves the workspace on the
    /// older image. Nothing to do for a workspace that is current, or whose
    /// container was made from the reference itself. When the tag stays, a
    /// recreate the user asked for goes ahead with a notice; an unattended one is
    /// refused, because it would recreate the workspace on every run and never
    /// make it current.
    fn drop_derived_image(
        &mut self,
        workspace_id: &str,
        verb: &LaunchVerb,
    ) -> Option<LaunchRefusal> {
        let stale = crate::flows::stale_images::stale_images(
            self.context.runner(),
            self.host.devpod_home.as_ref(),
            [workspace_id],
        );
        let image = stale.of(workspace_id)?.derived_image()?.to_owned();
        let why = match docker::untag_image(self.context.runner(), &image) {
            docker::Answer::Ran { exit, .. } if exit.is_success() => {
                self.notices.say(LaunchNotice::DerivedImageRemoved {
                    workspace_id: workspace_id.to_owned(),
                    image,
                });
                return None;
            }
            docker::Answer::Ran { stderr, .. } => stderr.trim().to_owned(),
            docker::Answer::NotInstalled => "docker was not found".to_owned(),
            docker::Answer::NotStarted(failure) => {
                format!("docker did not start ({:?})", failure.kind)
            }
        };
        let kept = DerivedImageKept {
            workspace_id: workspace_id.to_owned(),
            image,
            why,
        };
        if verb.is_unattended() {
            return Some(LaunchRefusal::DerivedImageKept(kept));
        }
        self.notices.say(LaunchNotice::DerivedImageKept(kept));
        None
    }

    /// Find the agents a recreate of `workspace_id` is about to end, and say what
    /// will become of each (devlaunch#673).
    ///
    /// Every way this cannot find them is a notice. The recreate goes ahead.
    fn hold_agent_sessions(
        &mut self,
        workspace_id: &str,
        verb: &LaunchVerb,
    ) -> Option<(agent_sessions::HerdrPanes, agent_sessions::HeldSessions)> {
        let workspace_id = workspace_id.to_owned();
        let Some(manager) = agent_sessions::HerdrPanes::from_host(self.host) else {
            // Outside herdr the unattended recreate warns of nothing: `dl
            // --refresh-stale` recreates there only a container it saw no Claude in.
            if !verb.is_unattended() {
                self.notices
                    .say(LaunchNotice::AgentSessionsUnseen { workspace_id });
            }
            return None;
        };
        let Some(held) = agent_sessions::collect(
            self.context.runner(),
            &manager,
            &workspace_id,
            &read_session_file,
        ) else {
            self.notices
                .say(LaunchNotice::AgentSessionsUnanswered { workspace_id });
            return None;
        };
        for pane in &held.unresumable {
            self.notices.say(LaunchNotice::AgentSessionUnresumable {
                workspace_id: workspace_id.clone(),
                pane_id: pane.pane_id.clone(),
                agent: pane.agent.clone(),
            });
        }
        if !held.sessions.is_empty() {
            self.notices.say(LaunchNotice::AgentSessionsHeld {
                workspace_id,
                panes: held
                    .sessions
                    .iter()
                    .map(|session| session.pane_id.clone())
                    .collect(),
            });
        }
        Some((manager, held))
    }

    /// When the recreate's `up` did not finish, hand each held agent's line to
    /// the user to run by hand.
    fn hand_back_agent_sessions(&mut self, held: &agent_sessions::HeldSessions) {
        for session in &held.sessions {
            self.notices.say(LaunchNotice::AgentSessionNotRestarted {
                pane_id: session.pane_id.clone(),
                line: session.shell_line(),
            });
        }
    }

    /// Start each held agent again in its pane, after the recreate's `up` finished.
    fn restart_agent_sessions(
        &mut self,
        manager: &agent_sessions::HerdrPanes,
        held: &agent_sessions::HeldSessions,
    ) {
        let restarted =
            agent_sessions::restart(self.context.runner(), manager, held, &std::thread::sleep);
        let unconfirmed =
            report_typed_lines_again(self.context.runner(), manager, held, &restarted);
        for outcome in restarted {
            self.notices.say(match outcome {
                agent_sessions::Restarted::Typed { pane_id } => {
                    match unconfirmed.iter().find(|(pane, _)| *pane == pane_id) {
                        Some((_, agent_sessions::LineKept::Unchecked)) => {
                            LaunchNotice::AgentSessionLineUnchecked { pane_id }
                        }
                        Some(_) => LaunchNotice::AgentSessionLineNotKept { pane_id },
                        None => LaunchNotice::AgentSessionRestarted { pane_id },
                    }
                }
                agent_sessions::Restarted::NotTyped { pane_id, line } => {
                    LaunchNotice::AgentSessionNotRestarted { pane_id, line }
                }
                agent_sessions::Restarted::OwnPane { line, .. } => {
                    LaunchNotice::AgentSessionInThisPane { line }
                }
            });
        }
    }

    /// `dl <ws> restart`: stop and start without rebuilding.
    fn run_restart(
        &mut self,
        verb: &LaunchVerb,
        devcontainer: Option<&DevcontainerPath>,
        placement: &Placement,
    ) -> Result<Launched, LaunchAborted> {
        let stopped =
            lifecycle::workspace_stop(self.context, self.refresh, placement.workspace_id())
                .map_err(LaunchAborted::DevpodNotRun)?;
        if let StopOutcome::DevpodRefused { exit } = stopped {
            return Ok(Launched::Refused(LaunchRefusal::StopRefused { exit }));
        }
        if let Some(refused) = self.bring_up(verb, devcontainer, placement)? {
            return Ok(Launched::Refused(refused));
        }
        let session = self.attach(placement, verb.command());
        // `workspace_stop` already asked for a refresh on the way through; the
        // once-per-command latch is what keeps this from being a second one.
        self.forced_refresh();
        session
    }

    /// `dl <ws> up`: bring it up and stop there.
    fn run_up_verb(
        &mut self,
        placement: &Placement,
        devcontainer: Option<&DevcontainerPath>,
    ) -> Result<Launched, LaunchAborted> {
        // The same question the attach arm asks, for the same reason: a create that
        // died in its hooks leaves the container up, so `Running` is a reading the
        // finished and the abandoned both produce. `up` is the worst verb to answer
        // "already running" for the second one -- it is the command a user reaches
        // for to fix a workspace, and the documented recovery would be the one path
        // that declines to run.
        if placement.is_running()
            && create_record(self.host.devpod_home.as_ref(), placement.workspace_id())
                != CreateRecord::NeverCompleted
        {
            self.notices.say(LaunchNotice::AlreadyRunning {
                workspace_id: placement.workspace_id().to_owned(),
            });
            // Still top up the tools: `up` is one of the two verbs named as how a
            // workspace that missed provisioning gets it, and returning here
            // without them would make the documented recovery the one path that
            // cannot recover.
            //
            // The top-up, and the one this cache was built for: `dl <ws> up` is the
            // prewarm, run repeatedly against a workspace that is already up, and
            // the round trip it pays here is the whole of what it costs.
            let seen = self
                .provision
                .provision_tools(
                    self.context.runner(),
                    placement.workspace_id(),
                    PassOccasion::TopUp,
                    self.container_title(placement.title()).as_deref(),
                )
                .map_err(|DevpodMissing| LaunchAborted::DevpodNotRun(NotRun::NotInstalled))?;
            self.claude_seen.set(ClaudeObservation::from_pass(
                seen,
                self.provision.last_claude_mount(),
            ));
            return Ok(Launched::AlreadyRunning);
        }
        if let Some(refused) = self.bring_up(&LaunchVerb::Up, devcontainer, placement)? {
            return Ok(Launched::Refused(refused));
        }
        self.forced_refresh();
        Ok(Launched::Ready)
    }

    /// `dl <ws> dotfiles`: make sure it is running first.
    ///
    /// The `up` this may do passes **no identity**, because Python's call passes
    /// only `workspace_id=custom_id` — so for a workspace devpod already knows
    /// there is no launch lock, no `DEVLAUNCH_WORKSPACE_ID` stamp and no tools.
    /// Kept as it is: this is the one caller shape [`Naming::Anonymous`] exists
    /// for, and changing it here would be a behaviour change wearing a port's
    /// clothes.
    ///
    /// The `Placement::Creating` -> `Naming::Create` versus `Placement::Known` /
    /// `Placement::Listed` -> `Naming::Anonymous` split below carries the same
    /// caveat [`Self::place_creatable`]'s doc names for its own promotion: a
    /// `Placement::Known` reached here (whether devpod always knew it, or
    /// `place_creatable` promoted it because a profile was requested) asks
    /// devpod nothing about `--id` and, once the container is already running,
    /// needs no `up` at all -- so the mount can never land on this path either,
    /// and a requested profile is reported unforwarded rather than bound.
    fn run_dotfiles(&mut self, placement: &Placement) -> Result<Launched, LaunchAborted> {
        let running = lifecycle::workspace_state(
            self.context.runner(),
            placement.workspace_id(),
            Patience::AsLongAsItTakes,
        )
        .as_ref()
        .is_ok_and(ContainerState::is_running);
        if !running {
            self.notices.say(LaunchNotice::StartingForDotfiles {
                workspace_id: placement.workspace_id().to_owned(),
            });
            let naming = match placement {
                Placement::Creating { workspace_id, .. } => Naming::Create { workspace_id },
                Placement::Known { .. } | Placement::Listed { .. } => Naming::Anonymous,
            };
            let fallback_image = self.host.fallback_image.for_up(naming);
            let request = UpRequest::new(placement.source(), naming)
                .with_fallback_image(fallback_image.as_deref());
            let title = self.container_title(placement.title());
            let outcome = workspace_up(
                self.context,
                self.host,
                &self.token,
                &self.claude_seen,
                self.provision,
                &request,
                title.as_deref(),
                &mut *self.notices,
            )
            .map_err(LaunchAborted::DevpodNotRun)?;
            if let UpOutcome::Refused { exit } = outcome {
                return Ok(Launched::Refused(LaunchRefusal::UpRefused {
                    workspace_id: placement.workspace_id().to_owned(),
                    exit,
                }));
            }
        }
        let session = SessionContext::new(
            self.context.runner(),
            self.host,
            &self.token,
            &self.claude_seen,
        )
        .quieting(self.context.load_warnings());
        let refreshed = dotfiles_update(
            &session,
            placement.workspace_id(),
            None,
            self.forward,
            &mut *self.notices,
        );
        Ok(Launched::Session(self.session(refreshed)?))
    }

    /// `devpod up` for this verb, or the refusal it produced.
    fn bring_up(
        &mut self,
        verb: &LaunchVerb,
        devcontainer: Option<&DevcontainerPath>,
        placement: &Placement,
    ) -> Result<Option<LaunchRefusal>, LaunchAborted> {
        let fallback_image = self.host.fallback_image.for_up(placement.naming());
        let request = UpRequest::new(placement.source(), placement.naming())
            .with_fallback_image(fallback_image.as_deref())
            .with_ide(verb.ide())
            .with_rebuild(verb.rebuild())
            .with_devcontainer(devcontainer);
        let title = self.container_title(placement.title());
        let outcome = workspace_up(
            self.context,
            self.host,
            &self.token,
            &self.claude_seen,
            self.provision,
            &request,
            title.as_deref(),
            &mut *self.notices,
        )
        .map_err(LaunchAborted::DevpodNotRun)?;
        let refused = match outcome {
            UpOutcome::Started | UpOutcome::SkippedSiblingWon => None,
            UpOutcome::Refused { exit } => Some(LaunchRefusal::UpRefused {
                workspace_id: placement.workspace_id().to_owned(),
                exit,
            }),
        };
        // Asked here rather than by whoever renders the refusal, because *when* it is
        // asked is Python's control flow rather than a rendering decision: for `up`
        // and `code` the refresh happens before the return code is read
        // ([`LaunchVerb::warms_the_cache_when_up_refuses`]), so a refused `up` still
        // warms the cache. The once-per-command latch keeps the successful path from
        // asking twice.
        if refused.is_some() && verb.warms_the_cache_when_up_refuses() {
            self.forced_refresh();
        }
        Ok(refused)
    }

    /// Run the setup pass again when the last one over this container was cut
    /// short, and do nothing at all otherwise.
    ///
    /// The fast-attach arm's whole worth is that it opens a session in one round
    /// trip, so this asks the host's records and not the container: a workspace with
    /// no interrupted pass behind it -- which is every workspace but the one this is
    /// for -- pays a file read and nothing else.
    ///
    /// [`PassOccasion::TopUp`] because the container never stopped, which is that
    /// arm's definition. It does not mean fewer stages run: the occasion decides
    /// only whether a remembered verdict may excuse the trip, and there is no
    /// verdict here -- the pass that would have written one is the pass that was
    /// interrupted.
    fn finish_the_interrupted_pass(&mut self, placement: &Placement) -> Result<(), LaunchAborted> {
        // Two reasons a warm attach pays a pass, and they are worth telling apart on
        // the terminal: one is a `dl` that died mid-pass, the other is a workspace
        // that was provisioned perfectly well for a launch that wanted less than
        // this one does.
        let interrupted = self.provision.pass_never_finished(placement.workspace_id());
        let incomplete = self
            .provision
            .stage_missing_for_this_launch(placement.workspace_id());
        if !interrupted && !incomplete {
            return Ok(());
        }
        self.notices.say(if interrupted {
            LaunchNotice::SetupPassNeverFinished {
                workspace_id: placement.workspace_id().to_owned(),
            }
        } else {
            LaunchNotice::CodexStageMissing {
                workspace_id: placement.workspace_id().to_owned(),
            }
        });
        let seen = self
            .provision
            .provision_tools(
                self.context.runner(),
                placement.workspace_id(),
                PassOccasion::TopUp,
                self.container_title(placement.title()).as_deref(),
            )
            .map_err(|DevpodMissing| LaunchAborted::DevpodNotRun(NotRun::NotInstalled))?;
        self.claude_seen.set(ClaudeObservation::from_pass(
            seen,
            self.provision.last_claude_mount(),
        ));
        Ok(())
    }

    fn attach(
        &mut self,
        placement: &Placement,
        command: Option<&RemoteCommand>,
    ) -> Result<Launched, LaunchAborted> {
        // A warm attach runs no pass, so nothing has observed this container's Claude
        // config directory during this launch. The host's own records stand in, and
        // they are consulted only when the launch itself learned nothing: a pass that
        // just ran is always the better answer.
        //
        // No records and no pass means no login forwarded, which is a real limit and
        // the least bad of three. Paying a pass here to find out was tried: it puts
        // two setup-stage warnings on the terminal of every first attach, on the
        // hottest path dl has, and a dla test caught it. Forwarding anyway was the
        // other option, and it would override a mounted credential that can refresh
        // itself, on every warm attach, for as long as no pass ran.
        //
        // So a workspace created by this build carries an answer from the pass that
        // created it and never reaches this at all. A workspace that predates it
        // acquires one on its next `up`, `restart` or `recreate`.
        if self.claude_seen.get().config().is_none() {
            self.claude_seen.set(ClaudeObservation::remembered(
                self.provision.remembered_claude(placement.workspace_id()),
            ));
        }
        // Both names, from the one `placement.title()` and the one gate behind it,
        // so the tab and the pane cannot be given different answers.
        let title = TerminalTitle::from_host(self.host, placement.title());
        let herdr_tab = HerdrTabRename::from_host(self.host, placement.title());
        let context = SessionContext::new(
            self.context.runner(),
            self.host,
            &self.token,
            &self.claude_seen,
        )
        .quieting(self.context.load_warnings());
        let session = attach_workspace(
            &context,
            placement.workspace_id(),
            title,
            herdr_tab,
            command,
            self.forward,
            &mut *self.notices,
        );
        match session {
            Ok(session) => Ok(Launched::Session(session)),
            Err(SessionRefused::Devpod(not_run)) => Err(LaunchAborted::DevpodNotRun(not_run)),
            Err(SessionRefused::Ssh(not_run)) => Err(LaunchAborted::SshNotRun(not_run)),
            Err(other) => Ok(Launched::Refused(LaunchRefusal::NoSession(other))),
        }
    }

    /// What to call *workspace_id*, on the arm that was handed nothing else.
    ///
    /// Two sources of a triple, and only one of them is hearsay.
    /// [`Self::recognised_as`] is the picker's: it read the owner and repo out of
    /// the cache layout and the branch out of the clone's `HEAD` a moment ago, and
    /// that evidence is live enough to be stale, which is what
    /// [`label_if_derived`] checks -- the last such check in this module. The
    /// records are [`recorded_label`]'s, and answer for every other way of reaching
    /// a workspace by id -- a name typed by hand, and the pane herdr opens beside a
    /// session, which is `dl <workspace_id>` and nothing else
    /// (blooop/devlaunch#632). A record is not evidence *about* a workspace, it is
    /// the file dl wrote when it made one, so it names it outright.
    ///
    /// **The picker first, and the order is not arbitrary.** It decides which
    /// source pays, not which answer wins: the picker's triple is in hand, and
    /// reaching past it to read a file would be work for an answer already held.
    /// The two disagree only where `HEAD` has moved or the workspace predates the
    /// current id scheme, and in both of those the records are the better answer,
    /// which is the direction the fall-through already runs.
    ///
    /// A picker whose `HEAD` has moved falls through to the records rather than to
    /// the id: the record is what the workspace was made from, where `HEAD` is what
    /// is checked out inside it now.
    ///
    /// The id itself when neither answers, which is what this arm always said.
    fn recognised_title(&mut self, workspace_id: &str) -> String {
        self.recognised
            .as_ref()
            .and_then(|workspace| label_if_derived(workspace_id, workspace))
            .or_else(|| recorded_label(self.cold, workspace_id))
            .unwrap_or_else(|| workspace_id.to_owned())
    }

    /// The name a shell in this container should keep putting on the terminal, or
    /// `None` when there is none worth installing.
    ///
    /// [`Placement::title`], which is what the escape dl writes at the handover
    /// carries too. Both have to be the one string or the tab changes the moment the
    /// first prompt paints: dl writes its escape once, and this line repaints at
    /// every prompt after it.
    ///
    /// **A workspace has to reach the same name however it was reached, and that is
    /// a property of the placement rather than of this function.** The line is
    /// written under a mark hashed from its own text
    /// ([`profile_prepend`](crate::flows::provision)), so a name that varies for one
    /// workspace does not replace the line, it appends a second one, and the last
    /// append is what every prompt then obeys. Every launch that resolves a triple
    /// derives the label from that triple, so those agree; a launch handed an id
    /// looks the triple up in the records and derives the same label from the same
    /// triple ([`recorded_label`]), so those agree with them.
    ///
    /// What is left is a launch by id the records did not answer, on a workspace
    /// opened *both* ways -- once as `blooop/devlaunch@main` and once as `dl
    /// devlaunch-main-3j1t`. That writes two lines and keeps whichever came last.
    ///
    /// **A missing record is not the only way in.** The obvious one is a workspace
    /// dl has **no record of**: one devpod created, or one whose record went with a
    /// cache that was cleared. The other is a store that could not be read for that
    /// one launch, because [`ColdMachinery::recorded`] answers `None` to "nothing
    /// recorded" and "could not read" alike, and deliberately -- a lookup that
    /// failed must not be able to stop a command that would otherwise have worked.
    /// So a single unreadable read is enough, on a workspace whose record is
    /// perfectly good, and it does not heal: the line is written under a mark hashed
    /// from its own text, so the next launch that reads the store fine finds *its*
    /// line already in the profile, appends nothing, and leaves the id line the last
    /// one. It is the price of the `@`, and it is bounded at one extra line and a
    /// tab named by the id instead of the label. What it is not bounded by is the
    /// workspace having lost its record.
    ///
    /// Filtered by [`sanitize_title`], the same way the escape is, because the two
    /// halves must not disagree about what a name may hold. A label and a *derived*
    /// id both hold nothing to filter -- [`slug`](crate::domain::workspace_id::slug)
    /// leaves only lowercase alphanumerics and dashes, and the label adds one `@` --
    /// but two arms reach here with a string this crate never validated: a bare
    /// devpod name and a path leaf.
    ///
    /// `DEVLAUNCH_NO_TITLE` still decides it, so one variable governs the whole
    /// feature rather than part of it. Three pieces now, not two: the escape this
    /// process writes, the `PS1` line every prompt repaints, and the export that
    /// stops claude renaming the pane between prompts. Somebody who turned dl's
    /// naming off did not ask for claude's titling to go too, and nothing in a
    /// container would tell them why it had.
    ///
    /// `stderr_tty` is deliberately *not* consulted, where
    /// [`TerminalTitle::from_host`] does consult it. That flag answers "is there a
    /// terminal to write to right now", which is the right question for one escape
    /// this process is about to emit and the wrong one for a line installed in a
    /// profile: `dl <ws> up` is a prewarm with its output redirected, and the
    /// interactive session that arrives later is the one the line is for.
    fn container_title(&self, title: &str) -> Option<String> {
        if switched_on(self.host.no_title.as_deref()) {
            return None;
        }
        sanitize_title(title)
    }

    /// A session outcome, with the two never-ran arms lifted to [`LaunchAborted`].
    fn session(
        &mut self,
        outcome: Result<Session, SessionRefused>,
    ) -> Result<Session, LaunchAborted> {
        match outcome {
            Ok(session) => Ok(session),
            Err(SessionRefused::Devpod(not_run)) => Err(LaunchAborted::DevpodNotRun(not_run)),
            Err(SessionRefused::Ssh(not_run)) => Err(LaunchAborted::SshNotRun(not_run)),
            // A payload that cannot be quoted is not a session that failed; the
            // dotfiles command is built here and is always quotable, so this is
            // unreachable in practice and reported rather than panicked on.
            Err(_) => Ok(Session::DevpodFailed {
                exit: Exit::Code(1),
            }),
        }
    }

    /// This command changed what the completion cache describes, so the cache is
    /// wrong however recently it was written.
    fn forced_refresh(&mut self) {
        self.refresh
            .ask(self.context.runner(), RefreshReason::Forced);
    }
}

// ===========================================================================
// tests
// ===========================================================================

#[cfg(test)]
mod tests {
    //! The launch, pinned stage by stage.
    //!
    //! Python's pins for this flow are spread over six files and every one of them
    //! drives `main()` with `subprocess.run` patched, because that is the only
    //! seam Python has. Here the stages are functions, so most of these are about
    //! one stage; the sequences that were only visible from `main()` — the spawn
    //! chains, the repo-lock cycle counts per launch shape — are pinned through
    //! [`Launch::run`], which is the same composition without the process.

    use super::*;

    use std::sync::{Mutex, PoisonError};

    use devlaunch_test_support::{FakeRunner, Response, WorkspaceState};

    use crate::clients::git::Git;
    use crate::domain::config::WorktreeConfig;
    use crate::domain::model::WorktreeInfo;
    use crate::flows::launch_locks::LAUNCH_LOCK_DIR;
    use crate::flows::lifecycle::SelfInvocation;
    use crate::flows::repo_manager::tests::as_strs;
    use crate::flows::workspace_clone::GitLfs;

    // ------------------------------------------------------------ the scene

    /// A cache directory and the collaborators over it.
    struct Scene {
        dir: tempfile::TempDir,
        runner: FakeRunner,
        host: Host,
        /// See [`timing::exclusive`]. Last field, so it is dropped last.
        _serialized: timing::Exclusive,
    }

    impl Scene {
        /// A host with no terminal, no gh login, and a scratch cache.
        ///
        /// Takes [`timing::exclusive`], because the registry is process-global and
        /// a test that runs launch code either measures it or records into whatever
        /// a concurrent test installed. Holding it here rather than per test is
        /// what makes it impossible to forget.
        fn new() -> Self {
            let serialized = timing::exclusive();
            let dir = tempfile::tempdir().expect("a scratch cache");
            let host = Host {
                // Opted out, so nothing in these tests spawns `gh` unless it says
                // it means to.
                gh: gh::HostEnv {
                    disable: Some("1".to_owned()),
                    ..gh::HostEnv::default()
                },
                cache_dir: dir.path().to_path_buf(),
                devpod_home: Some(DevpodHome::at(dir.path().join("devpod"))),
                ..Host::default()
            };
            Self {
                dir,
                runner: FakeRunner::new(),
                host,
                _serialized: serialized,
            }
        }

        /// A host on a terminal, with devpod's alias published for `workspace_ids`.
        ///
        /// Published where `$DEVPOD_SSH_CONFIG` names, because that is the shape
        /// this repo's own scratch convention, `test/conftest.py` and
        /// `scripts/bench_launch.py` all create — and the shape dl silently lost
        /// the pty transport on until devlaunch#421.
        fn on_a_terminal(mut self, workspace_ids: &[&str]) -> Self {
            let config = self.dir.path().join("ssh-config");
            let text: String = workspace_ids
                .iter()
                .map(|id| format!("# DevPod Start {id}.devpod\nHost {id}.devpod\n"))
                .collect();
            std::fs::write(&config, text).expect("an ssh config");
            self.host.stdin_tty = true;
            self.host.stdout_tty = true;
            self.host.devpod_ssh_config = Some(config.display().to_string());
            // No `~/.ssh/config` under it: devpod writes to the file above and
            // nowhere else, so a home that had one would hide the regression.
            self.host.home = Some(self.dir.path().join("home"));
            self
        }

        /// A host on a terminal whose only ssh config is the `~/.ssh/config`
        /// devpod falls back to when nothing names another.
        fn on_a_terminal_with_a_home_config(mut self, workspace_ids: &[&str]) -> Self {
            self = self.on_a_terminal(workspace_ids);
            let published = self
                .host
                .devpod_ssh_config
                .take()
                .expect("on_a_terminal named one");
            let home_config = self.dir.path().join("home").join(".ssh").join("config");
            std::fs::create_dir_all(home_config.parent().expect("a parent"))
                .expect("a scratch .ssh");
            std::fs::rename(&published, &home_config).expect("the config moves");
            self
        }

        fn with_running(self, workspace_id: &str) -> Self {
            self.runner
                .add_workspace(workspace_id, WorkspaceState::Running);
            self
        }

        /// A host that was told to forward a named Claude profile.
        ///
        /// `logged_in` is the whole point of the switch: a profile directory that
        /// exists with no `.credentials.json` in it is the ordinary state right after
        /// something created one, and it is the state a typo produces too.
        fn naming_a_claude_profile(mut self, name: &str, logged_in: bool) -> Self {
            let root = self.dir.path().join("claude-profiles");
            let profile = root.join(name);
            std::fs::create_dir_all(&profile).expect("a profile directory");
            if logged_in {
                // `not-a-real-token` and not a realistic `sk-ant-...`, matching what
                // the rest of this repo's fixtures use. A literal shaped like an
                // Anthropic key is flagged by the secret scanner on every pull request
                // that carries it, and a fixture is not worth a standing false positive
                // -- `Token::parse` accepts any flat ASCII string, so the shape buys
                // the test nothing.
                std::fs::write(
                    profile.join(".credentials.json"),
                    r#"{"claudeAiOauth":{"accessToken":"not-a-real-token-from-the-profile"}}"#,
                )
                .expect("a credential");
            }
            self.host.claude_profiles_root = Some(root);
            self.host.claude.profile = Some(name.to_owned());
            self
        }

        fn with_stopped(self, workspace_id: &str) -> Self {
            self.runner
                .add_workspace(workspace_id, WorkspaceState::Stopped);
            self
        }

        /// devpod's record for a workspace whose create *finished*: the record and
        /// the result beside it, which is what devpod writes on its way out of a
        /// successful `up`.
        fn with_create_completed(self, workspace_id: &str) -> Self {
            let home = self.devpod_home();
            self.write_record(workspace_id);
            std::fs::write(home.result("default", workspace_id), "{}").expect("a create result");
            self
        }

        /// devpod's record for a workspace whose create finished, carrying what
        /// devpod substituted into the devcontainer.
        ///
        /// The shape is devpod's own — `SubstitutionContext` beside
        /// `ContainerDetails` and `MergedConfig` — because the copy this launch
        /// keeps is a read of exactly this document and nothing else.
        fn with_substitutions(
            self,
            workspace_id: &str,
            folder: &str,
            devcontainer_id: &str,
        ) -> Self {
            let home = self.devpod_home();
            self.write_record(workspace_id);
            std::fs::write(
                home.result("default", workspace_id),
                serde_json::json!({
                    "ContainerDetails": { "Config": { "Image": "vsc-repo-main-ab12-uid" } },
                    "MergedConfig": {},
                    "SubstitutionContext": {
                        "LocalWorkspaceFolder": folder,
                        "DevContainerID": devcontainer_id,
                    },
                })
                .to_string(),
            )
            .expect("a create result");
            self
        }

        /// devpod's record for a workspace whose container runs an image devpod
        /// built, `proj-8260d:devpod-9409`, on an older `ghcr.io/o/img:latest`,
        /// and docker's answers that make it stale.
        fn with_stale_derived_image(self, workspace_id: &str) -> Self {
            let home = self.devpod_home();
            self.write_record(workspace_id);
            std::fs::write(
                home.result("default", workspace_id),
                serde_json::json!({
                    "ContainerDetails": {
                        "ID": "c1",
                        "Config": { "Image": "proj-8260d:devpod-9409" },
                    },
                    "MergedConfig": { "image": "ghcr.io/o/img:latest" },
                })
                .to_string(),
            )
            .expect("a create result");
            let format = |kind: &str, format: &str| {
                ["docker", "inspect", "--type", kind, "--format", format].map(str::to_owned)
            };
            self.runner.script(
                format("container", "{{.Id}} {{.Image}}"),
                Response::stdout("c1 sha256:derived\n"),
            );
            let image = format("image", "{{.Id}} {{.Created}} {{json .RootFS.Layers}}");
            let mut derived = image.to_vec();
            derived.push("sha256:derived".to_owned());
            self.runner.script(
                derived,
                Response::stdout("sha256:derived 2026-10-01T00:00:00Z [\"l1\",\"f1\"]\n"),
            );
            let mut reference = image.to_vec();
            reference.push("ghcr.io/o/img:latest".to_owned());
            self.runner.script(
                reference,
                Response::stdout("sha256:base2 2026-10-05T00:00:00Z [\"l2\"]\n"),
            );
            self
        }

        /// devpod's record for a workspace whose create *aborted*: the record, and
        /// no result beside it. A `postCreateCommand` that exits non-zero leaves
        /// exactly this, with the container still up.
        fn with_create_aborted(self, workspace_id: &str) -> Self {
            self.write_record(workspace_id);
            self
        }

        fn devpod_home(&self) -> &DevpodHome {
            self.host
                .devpod_home
                .as_ref()
                .expect("a scratch devpod home")
        }

        /// The `workspace.json` devpod writes on its way *in*, at whatever path
        /// `clients::devpod_home` says it goes — asked rather than rebuilt, so this
        /// fixture cannot go on passing after devpod moves its layout.
        fn write_record(&self, workspace_id: &str) {
            let record = self.devpod_home().record("default", workspace_id);
            std::fs::create_dir_all(record.parent().expect("a devpod record directory"))
                .expect("a devpod record directory");
            std::fs::write(record, "{}").expect("a workspace record");
        }

        fn cache_dir(&self) -> &Path {
            self.dir.path()
        }

        /// Every devpod invocation, without the leading `devpod`, in order — the
        /// shape the Python `test_devpod_spawn_counts` asserted before it retired
        /// with the Python tree (#267). The spawn counts it gated on are gated
        /// here now, by the assertions in this module that read this list.
        fn devpod_commands(&self) -> Vec<Vec<String>> {
            self.runner.args_to("devpod")
        }

        fn devpod_heads(&self) -> Vec<Vec<String>> {
            self.devpod_commands()
                .into_iter()
                .map(|argv| argv.into_iter().take(2).collect())
                .collect()
        }
    }

    /// The cold machinery over a real cache on disk.
    struct RealCold<'r> {
        clones: WorkspaceCloneManager<'r>,
        storage: MetadataStorage,
        opens: std::cell::Cell<usize>,
    }

    impl<'r> RealCold<'r> {
        fn new(cache_dir: &Path, git: Git<'r>) -> Self {
            let config = WorktreeConfig::defaults();
            let (storage, _) = MetadataStorage::open(cache_dir.join("metadata.json"))
                .expect("a fresh store opens");
            Self {
                clones: WorkspaceCloneManager::new(
                    crate::domain::xdg::clone_root_in(cache_dir),
                    Duration::from_secs(config.fetch_interval),
                    git,
                    // The LFS fork is a separate concern, pinned in
                    // workspace_clone.rs; every launch here has no git-lfs.
                    GitLfs::NotInstalled,
                ),
                storage,
                opens: std::cell::Cell::new(0),
            }
        }
    }

    impl<'r> ColdMachinery<'r> for RealCold<'r> {
        fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused> {
            self.opens.set(self.opens.get() + 1);
            Ok(Cold {
                clones: &self.clones,
                storage: &mut self.storage,
            })
        }

        /// The same store, read rather than opened -- and not counted as an open,
        /// because it is not one: the collision guard reads the file and the
        /// machinery stays down. `opens` is what the #145 assertions are written
        /// against, so counting a look would make them assert something else.
        fn recorded(&mut self) -> Option<&MetadataStorage> {
            Some(&self.storage)
        }
    }

    /// A cold path that fails the test if anything opens it.
    ///
    /// This is how devlaunch#145 is observed: a warm launch must not read
    /// `metadata.json`, and the way to say that here is that the thing which reads
    /// it is never even built.
    struct NeverCold;

    impl<'r> ColdMachinery<'r> for NeverCold {
        fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused> {
            panic!("a warm launch opened the cold path");
        }

        /// Nothing recorded, which is the truth about a scene with no store behind
        /// it -- and not a panic, because looking is exactly what a warm launch is
        /// now allowed to do. The panic above still says what it said: the clone
        /// manager, `config.toml` and the migration stay off this path.
        fn recorded(&mut self) -> Option<&MetadataStorage> {
            None
        }
    }

    /// A cold path with real records that cannot be *read*.
    ///
    /// The fail-open case, and the reason it needs a stub of its own: a store dl
    /// cannot open, parse or find is common enough (a fresh machine, a half-written
    /// file, a cache on a filesystem that went away) that a guard which stopped the
    /// launch over it would break far more launches than the collision it is
    /// watching for ever will. So the records here hold a collision and the look
    /// answers `None` anyway.
    struct UnreadableRecords<'r>(RealCold<'r>);

    impl<'r> ColdMachinery<'r> for UnreadableRecords<'r> {
        fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused> {
            self.0.open()
        }

        fn recorded(&mut self) -> Option<&MetadataStorage> {
            None
        }
    }

    /// A cold path whose `metadata.json` will not open, refusing exactly as
    /// [`ColdPath`] does when [`records::open_records`] hands it a
    /// [`StartupError`].
    struct MetadataWillNotOpen;

    /// The refusal a real `MetadataStorage::open` produces when the directory it
    /// needs cannot be created, spelled once so the tests below compare against the
    /// same value the arm is built from.
    fn metadata_refusal() -> crate::domain::metadata::MetadataError {
        crate::domain::metadata::MetadataError::CreateDir {
            path: PathBuf::from("/cache/devlaunch"),
            failure: crate::domain::metadata::OsFailure {
                kind: std::io::ErrorKind::NotADirectory,
                message: "Not a directory (os error 20)".to_owned(),
            },
        }
    }

    impl<'r> ColdMachinery<'r> for MetadataWillNotOpen {
        fn open(&mut self) -> Result<Cold<'_, 'r>, ColdRefused> {
            Err(ColdRefused::Startup(StartupError::Metadata(
                metadata_refusal(),
            )))
        }

        /// A store that will not open has nothing to show a reader either, and
        /// answers so rather than refusing: the collision guard treats "could not
        /// read" as "no collision", which is what keeps a broken cache from
        /// stopping every launch on the machine.
        fn recorded(&mut self) -> Option<&MetadataStorage> {
            None
        }
    }

    /// Records which workspaces had tools lent to them, on which occasion, and under
    /// what name the container was told to title a terminal.
    ///
    /// All three in one list rather than three, because they are asserted
    /// separately: most tests here are about *whether* a path provisions at all,
    /// only the ones about the pass's cost care which occasion it named, and only
    /// the title tests care about the third. One list is what keeps a test from
    /// reading them out of step with each other.
    #[derive(Debug, Default)]
    struct RecordingProvision {
        passes: Mutex<Vec<(String, PassOccasion, Option<String>)>>,
        /// A devpod that goes missing when the pass is asked for, which is the one
        /// thing a pass can answer.
        lost_devpod: bool,
        /// What the pass reports having seen of the container's Claude config
        /// directory. `None` by default, which is what every test that is not about
        /// the Claude login wants: nothing forwarded.
        claude_seen: Option<ClaudeConfig>,
        /// What the host's records say about a workspace no pass ran for, which is
        /// what `dl`'s real implementation reads out of its verdict cache.
        claude_remembered: Option<ClaudeConfig>,
        /// The mount facts the same pass observed, alongside `claude_seen` --
        /// unknown by default, like every fact [`ClaudeMountFacts`] carries.
        claude_mount: ClaudeMountFacts,
        /// Whether the host's records say the last pass over this container was cut
        /// short. Read from the same cache the field above is.
        pass_never_finished: bool,
    }

    impl RecordingProvision {
        fn passes(&self) -> Vec<(String, PassOccasion, Option<String>)> {
            self.passes
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        }

        fn provisioned(&self) -> Vec<String> {
            self.passes()
                .into_iter()
                .map(|(workspace_id, _, _)| workspace_id)
                .collect()
        }

        fn occasions(&self) -> Vec<PassOccasion> {
            self.passes()
                .into_iter()
                .map(|(_, occasion, _)| occasion)
                .collect()
        }

        /// What each pass was told to have the container's shells title a terminal.
        fn titles(&self) -> Vec<Option<String>> {
            self.passes()
                .into_iter()
                .map(|(_, _, title)| title)
                .collect()
        }
    }

    impl Provision for RecordingProvision {
        fn provision_tools(
            &self,
            _runner: &dyn Runner,
            workspace_id: &str,
            occasion: PassOccasion,
            title: Option<&str>,
        ) -> Result<Option<ClaudeConfig>, DevpodMissing> {
            self.passes
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((workspace_id.to_owned(), occasion, title.map(str::to_owned)));
            if self.lost_devpod {
                return Err(DevpodMissing);
            }
            Ok(self.claude_seen)
        }

        fn remembered_claude(&self, _workspace_id: &str) -> Option<ClaudeConfig> {
            self.claude_remembered
        }

        fn last_claude_mount(&self) -> ClaudeMountFacts {
            self.claude_mount.clone()
        }

        fn pass_never_finished(&self, _workspace_id: &str) -> bool {
            self.pass_never_finished
        }
    }

    fn no_notices() -> Vec<LaunchNotice> {
        Vec::new()
    }
    /// A sink that drops devpod's own session chatter, for the tests that are not
    /// about it. A plain `fn` pointer, because that is an `FnMut(&str)` a struct
    /// can hold by value and hand out as `&mut dyn FnMut(&str)`.
    fn nowhere(_line: &str) {}

    /// [`attach_workspace`] with the chatter thrown away.
    ///
    /// Titles the workspace after its id, which is what the bare-name arm falls back
    /// to: these tests call the attach directly with a name and nothing else, so
    /// there is no picker triple and no records for [`Launch::recognised_title`] to
    /// prefer. The launch-level tests are where the resolved form is pinned.
    fn attaching(
        scene: &Scene,
        token: &HostToken,
        workspace_id: &str,
        command: Option<&RemoteCommand>,
        notices: &mut Vec<LaunchNotice>,
    ) -> Result<Session, SessionRefused> {
        let claude_seen = ClaudeSeen::new();
        let session = SessionContext::new(&scene.runner, &scene.host, token, &claude_seen);
        let title = TerminalTitle::from_host(&scene.host, workspace_id);
        let herdr_tab = HerdrTabRename::from_host(&scene.host, workspace_id);
        attach_workspace(
            &session,
            workspace_id,
            title,
            herdr_tab,
            command,
            &mut nowhere,
            notices,
        )
    }

    /// Backdate `path`'s modification time by `by`.
    fn aged(path: &Path, by: Duration) {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .expect("the file to backdate");
        let was = file
            .metadata()
            .expect("its metadata")
            .modified()
            .expect("an mtime");
        file.set_modified(was - by).expect("a backdated mtime");
    }

    // -------------------------------------------------- the launch lock path

    #[test]
    fn the_launch_lock_is_keyed_by_workspace_and_not_by_repo() {
        // Two nodes of one repo launch at once by design (one branch, one
        // container each) — a repo-keyed lock would serialize them for nothing.
        let scene = Scene::new();

        let one = scene.host.launch_lock_path("wayfinder-16-abc");
        let two = scene.host.launch_lock_path("wayfinder-17-def");

        assert_ne!(one, two);
        assert_eq!(one.parent(), two.parent());
    }

    #[test]
    fn the_launch_lock_lives_outside_the_repo_cache() {
        // The cache's walkers read every directory under repos/ as a repo, and
        // these locks are also taken for workspaces that have no clone there at
        // all (paths, URLs).
        let scene = Scene::new();

        let path = scene.host.launch_lock_path("myws");

        assert!(
            !path.components().any(|part| part.as_os_str() == "repos"),
            "{path:?}"
        );
        assert!(path.starts_with(scene.cache_dir()), "{path:?}");
        assert_eq!(
            path.file_name().map(std::ffi::OsStr::to_string_lossy),
            Some("myws.lock".into())
        );
    }

    #[test]
    fn an_up_with_no_identity_takes_no_lock() {
        // Nothing to key it on. The caller shapes that reach here are not the
        // concurrent-launch ones.
        let scene = Scene::new();
        let mut notices = no_notices();

        let serialization = serialize_launch(&scene.host, Naming::Anonymous, &mut notices);

        assert!(matches!(serialization, Serialization::Unkeyed));
        assert_eq!(notices, no_notices());
        assert!(!scene.cache_dir().join(LAUNCH_LOCK_DIR).exists());
    }

    #[test]
    fn a_second_launch_of_one_workspace_queues_behind_the_first() {
        // flock is per open file description, so two acquisitions conflict even
        // inside one process — which is what lets this pin the serialization
        // without subprocesses.
        let scene = Scene::new();
        let mut first = no_notices();
        let held = serialize_launch(
            &scene.host,
            Naming::Known {
                workspace_id: "myws",
            },
            &mut first,
        );
        assert!(matches!(held, Serialization::WalkedIn { .. }));
        assert_eq!(first, no_notices(), "walking in is silent");

        let waiter = std::thread::scope(|scope| {
            let waiting = scope.spawn(|| {
                let mut notices = no_notices();
                let serialization = serialize_launch(
                    &scene.host,
                    Naming::Known {
                        workspace_id: "myws",
                    },
                    &mut notices,
                );
                (serialization.waited(), notices)
            });
            std::thread::sleep(Duration::from_millis(30));
            drop(held);
            waiting.join().expect("the waiter finished")
        });

        assert!(waiter.0, "the second launch had to queue");
        assert_eq!(
            waiter.1,
            vec![LaunchNotice::WaitingForSiblingLaunch {
                workspace_id: "myws".to_owned()
            }],
            "and it said so before it blocked"
        );
    }

    #[test]
    fn a_launch_of_another_workspace_never_queues() {
        let scene = Scene::new();
        let mut notices = no_notices();
        let _held = serialize_launch(
            &scene.host,
            Naming::Known {
                workspace_id: "one",
            },
            &mut notices,
        );

        let other = serialize_launch(
            &scene.host,
            Naming::Known {
                workspace_id: "two",
            },
            &mut notices,
        );

        assert!(matches!(other, Serialization::WalkedIn { .. }));
    }

    #[test]
    fn a_lock_file_that_cannot_be_opened_is_survivable() {
        // A container writing as another uid is a documented occurrence in this
        // cache, and a full or read-only disk lands here too.
        let scene = Scene::new();
        // A plain file where the lock directory has to go: creating the parent
        // fails, and so would the open.
        std::fs::write(scene.cache_dir().join(LAUNCH_LOCK_DIR), "not a directory")
            .expect("the obstruction");
        let mut notices = no_notices();

        let serialization = serialize_launch(
            &scene.host,
            Naming::Known {
                workspace_id: "myws",
            },
            &mut notices,
        );

        assert!(
            matches!(serialization, Serialization::Unavailable { .. }),
            "{serialization:?}"
        );
        assert!(!serialization.waited(), "an unavailable lock never waited");
        assert!(matches!(
            notices.as_slice(),
            [LaunchNotice::LaunchLockUnavailable { workspace_id, .. }] if workspace_id == "myws"
        ));
    }

    // ------------------------------------------------------- a contended up

    /// Run `workspace_up` with the launch lock already held by a sibling, which
    /// is what makes the call contended.
    fn contended_up<P: Provision + Sync>(
        scene: &Scene,
        request: &UpRequest<'_>,
        provision: &P,
    ) -> (Result<UpOutcome, NotRun>, Vec<LaunchNotice>) {
        let mut notices = no_notices();
        let mut sibling = no_notices();
        let held = serialize_launch(&scene.host, request.naming, &mut sibling);
        assert!(matches!(held, Serialization::WalkedIn { .. }));
        let outcome = std::thread::scope(|scope| {
            let launching = scope.spawn(|| {
                let mut context = CommandContext::new(&scene.runner);
                let token = HostToken::new();
                let mut inner = no_notices();
                let outcome = workspace_up(
                    &mut context,
                    &scene.host,
                    &token,
                    &ClaudeSeen::new(),
                    provision,
                    request,
                    None,
                    &mut inner,
                );
                (outcome, inner)
            });
            std::thread::sleep(Duration::from_millis(30));
            drop(held);
            launching.join().expect("the launch finished")
        });
        notices.extend(outcome.1);
        (outcome.0, notices)
    }

    #[test]
    fn a_contended_up_of_a_running_workspace_runs_no_up_at_all() {
        // The prewarm won the race, so the launch has nothing left to do but
        // succeed — `devpod up` here would re-walk a whole container lifecycle to
        // arrive where the workspace already is.
        let scene = Scene::new().with_running("myws");
        let provision = RecordingProvision::default();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let (outcome, notices) = contended_up(&scene, &request, &provision);

        assert_eq!(outcome, Ok(UpOutcome::SkippedSiblingWon));
        assert!(
            !scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "{:?}",
            scene.devpod_commands()
        );
        assert!(notices.contains(&LaunchNotice::BroughtUpBySibling {
            workspace_id: "myws".to_owned()
        }));
    }

    /// The skip above reads `Running` and stops there, which is the one reading a
    /// died-in-its-hooks create also produces. So the sibling worth skipping for
    /// and the sibling worth *not* skipping for look identical from `devpod
    /// status`, and the wait is what makes the second one likely: whatever this
    /// launch queued behind is the process whose create just failed.
    ///
    /// Without this, the guard on the fast-attach arm is reachable around: launch
    /// A's create dies leaving the container up, launch B waits out A's lock, sees
    /// `Running`, skips its own `up` and attaches — as root, into the container A
    /// never finished. Exactly the bug, one lock contention away.
    #[test]
    fn a_contended_up_does_not_skip_for_a_sibling_whose_create_died() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_aborted("myws");
        let provision = RecordingProvision::default();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let (outcome, notices) = contended_up(&scene, &request, &provision);

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "the loser must run the `up` the winner never finished: {:?}",
            scene.devpod_commands()
        );
        assert!(
            !notices.contains(&LaunchNotice::BroughtUpBySibling {
                workspace_id: "myws".to_owned()
            }),
            "a sibling that never finished brought nothing up"
        );
    }

    /// The other side, so the check above cannot be satisfied by never skipping:
    /// a sibling that *did* finish is still skipped for, and that skip is the
    /// whole point of the wait.
    #[test]
    fn a_contended_up_still_skips_for_a_sibling_whose_create_finished() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_completed("myws");
        let provision = RecordingProvision::default();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let (outcome, notices) = contended_up(&scene, &request, &provision);

        assert_eq!(outcome, Ok(UpOutcome::SkippedSiblingWon));
        assert!(
            !scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "{:?}",
            scene.devpod_commands()
        );
        assert!(notices.contains(&LaunchNotice::BroughtUpBySibling {
            workspace_id: "myws".to_owned()
        }));
    }

    #[test]
    fn the_skipped_up_still_makes_sure_the_tools_are_there() {
        // "Running" says the sibling's `devpod up` returned, not that its install
        // did: the sibling can be interrupted between the two (the flock dies with
        // the process), its `up` can fail after the container has started, or it
        // can have run with the tools switched off where this one did not.
        let scene = Scene::new().with_running("myws");
        let provision = RecordingProvision::default();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let (outcome, _) = contended_up(&scene, &request, &provision);

        assert_eq!(outcome, Ok(UpOutcome::SkippedSiblingWon));
        assert_eq!(provision.provisioned(), vec!["myws".to_owned()]);
        // A top-up, and nothing on this path may say otherwise: no `devpod up` was
        // run here, so nothing restarted the container and its hostname is the one
        // the sibling's `up` set. That is what lets the pass be answered from the
        // host's own records rather than from a round trip.
        assert_eq!(provision.occasions(), vec![PassOccasion::TopUp]);
    }

    #[test]
    fn a_contended_up_of_a_stopped_workspace_is_still_brought_up() {
        // Waiting is not evidence the sibling succeeded: a prewarm that failed, or
        // that only got as far as creating a stopped workspace, leaves the launch
        // exactly the work it came to do.
        let scene = Scene::new().with_stopped("myws");
        let provision = RecordingProvision::default();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let (outcome, _) = contended_up(&scene, &request, &provision);

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(
            scene
                .devpod_commands()
                .iter()
                .filter(|argv| argv.first().map(String::as_str) == Some("up"))
                .count(),
            1
        );
        assert_eq!(provision.provisioned(), vec!["myws".to_owned()]);
    }

    #[test]
    fn a_side_effect_the_sibling_cannot_have_had_is_never_skipped() {
        // An IDE to open, a container to rebuild from scratch, a different
        // devcontainer variant: a running workspace is not the answer to any of
        // these. The variant is the one that would be silent about it — a prewarm
        // brings up the default container, a human then asks for
        // `--devcontainer robot` and waits on the lock; skipping there would
        // attach them to the default and never say so.
        let variant = spec::resolve_devcontainer_ref("robot").expect("a variant");
        let cases: [UpRequest<'_>; 4] = [
            UpRequest::new(
                "owner/repo",
                Naming::Create {
                    workspace_id: "myws",
                },
            )
            .with_ide(Ide::Named("vscode")),
            UpRequest::new(
                "owner/repo",
                Naming::Create {
                    workspace_id: "myws",
                },
            )
            .with_rebuild(Rebuild::Recreate),
            UpRequest::new(
                "owner/repo",
                Naming::Create {
                    workspace_id: "myws",
                },
            )
            .with_rebuild(Rebuild::Reset),
            UpRequest::new(
                "owner/repo",
                Naming::Create {
                    workspace_id: "myws",
                },
            )
            .with_devcontainer(Some(&variant)),
        ];

        for request in &cases {
            let scene = Scene::new().with_running("myws");
            let provision = RecordingProvision::default();

            let (outcome, _) = contended_up(&scene, request, &provision);

            assert_eq!(outcome, Ok(UpOutcome::Started), "{request:?}");
            assert_eq!(
                scene
                    .devpod_commands()
                    .iter()
                    .filter(|argv| argv.first().map(String::as_str) == Some("up"))
                    .count(),
                1,
                "{request:?}"
            );
        }
    }

    #[test]
    fn an_uncontended_up_never_asks_for_the_state() {
        // No sibling ran, so nothing can have changed under this process — the
        // re-check would be a round trip bought with no question to answer.
        let scene = Scene::new().with_running("myws");
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            !scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("status")),
            "{:?}",
            scene.devpod_commands()
        );
    }

    #[test]
    fn an_up_whose_lock_could_not_be_taken_still_happens() {
        // Serialization guards a race that may not be happening; an errno failure
        // in front of a `devpod up` that would have worked is the worse answer.
        let scene = Scene::new();
        std::fs::write(scene.cache_dir().join(LAUNCH_LOCK_DIR), "not a directory")
            .expect("the obstruction");
        let provision = RecordingProvision::default();
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &provision,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(provision.provisioned(), vec!["myws".to_owned()]);
    }

    /// devpod's lock line as it reaches stderr: the stable half `says_it_is_blocked`
    /// matches, and the source location that moves between devpod releases.
    const BLOCKED_ON_THE_LOCK: &str = "info Trying to lock workspace, seems like another process \
                                       is running that blocks this workspace \
                                       machine_client.go:311\n";

    /// One `up` of `myws`, with devpod answering `response` to it, and every
    /// notice the launch said on the way.
    fn up_answered(response: Response) -> (Result<UpOutcome, NotRun>, Vec<LaunchNotice>) {
        let scene = Scene::new();
        scene.runner.script(["devpod", "up"], response);
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );
        (outcome, notices)
    }

    fn blocked_notices(notices: &[LaunchNotice]) -> usize {
        notices
            .iter()
            .filter(|notice| matches!(notice, LaunchNotice::UpBlockedOnTheLock { .. }))
            .count()
    }

    /// An `up` that devpod parks on its workspace lock says so while it is parked
    /// (devlaunch#600). `rm` has said this since devlaunch#484, through the same
    /// stderr watch; the launch spawned its `up` as a plain passthrough and read
    /// nothing, so a launch behind an orphaned `devpod up` sat silent on every
    /// verb that brings a workspace up. The notice carries the id `kill` wants.
    #[test]
    fn an_up_blocked_on_the_workspace_lock_says_so_while_it_is_blocked() {
        let (outcome, notices) = up_answered(Response::exited(0).and_stderr(BLOCKED_ON_THE_LOCK));

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            notices.contains(&LaunchNotice::UpBlockedOnTheLock {
                workspace_id: "myws".to_owned(),
            }),
            "{notices:?}"
        );
    }

    /// And once, however long devpod goes on saying it: the line repeats every
    /// five seconds for as long as the holder lives, and advice repeated on that
    /// timer buries itself under the log it is advice about.
    #[test]
    fn an_up_that_stays_blocked_says_it_once() {
        let repeated = format!("{BLOCKED_ON_THE_LOCK}{BLOCKED_ON_THE_LOCK}{BLOCKED_ON_THE_LOCK}");

        let (outcome, notices) = up_answered(Response::exited(0).and_stderr(repeated));

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(blocked_notices(&notices), 1, "{notices:?}");
    }

    /// The watch changes what dl *says* and nothing about how the launch ends: an
    /// `up` that was blocked and then refused is still devpod's refusal, with
    /// devpod's exit, exactly as it was through the passthrough.
    #[test]
    fn an_up_that_was_blocked_and_then_refused_still_ends_as_devpod_did() {
        let (outcome, notices) = up_answered(Response::exited(1).and_stderr(BLOCKED_ON_THE_LOCK));

        assert_eq!(
            outcome,
            Ok(UpOutcome::Refused {
                exit: Exit::Code(1)
            })
        );
        assert_eq!(blocked_notices(&notices), 1, "{notices:?}");
    }

    /// devpod's logger splits by level: `info` goes to **stdout**, only `error`
    /// and `fatal` to stderr, and the lock line is an `info`. A watch on stderr
    /// alone never fires against a real devpod, which is how this fix's first cut
    /// behaved when run against the very orphan devlaunch#600 reports.
    #[test]
    fn an_up_blocked_on_the_workspace_lock_says_so_when_devpod_logs_it_on_stdout() {
        let (outcome, notices) = up_answered(Response::exited(0).and_stdout(BLOCKED_ON_THE_LOCK));

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(blocked_notices(&notices), 1, "{notices:?}");
    }

    /// The issue's own orphan, as `ps` prints it: reparented to init, naming the
    /// workspace this launch is trying to bring up.
    const AN_ORPHAN_HOLDING_MYWS: &str = "    1       0 /sbin/init\n\
                                          732721       1 devpod up myws --ide none\n";

    /// What one blocked `up` did, beyond what it said.
    struct Blocked {
        notices: Vec<LaunchNotice>,
        /// Every `kill` the launch ran, in order.
        signals: Vec<Vec<String>>,
        /// How many times it read the host's process table.
        tables_read: usize,
    }

    /// One `up` of `myws` that devpod parks on its workspace lock, against a host
    /// whose process table is `table`.
    fn up_blocked_against(table: &str) -> Blocked {
        up_blocked_for_lines(table, 1)
    }

    /// The same, with devpod saying its lock line `lines` times before it gets
    /// the lock.
    fn up_blocked_for_lines(table: &str, lines: usize) -> Blocked {
        up_blocked_through(&[table], lines)
    }

    /// The same, against a host whose process table reads `tables` in turn.
    fn up_blocked_through(tables: &[&str], lines: usize) -> Blocked {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "up"],
            Response::exited(0).and_stdout(BLOCKED_ON_THE_LOCK.repeat(lines)),
        );
        let runner = TablesInTurn::new(&scene.runner, tables);
        let mut context = CommandContext::new(&runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        Blocked {
            notices,
            signals: scene.runner.args_to("kill"),
            tables_read: runner.tables_read(),
        }
    }

    /// A runner that answers `ps` with `tables` in turn, the last one for every
    /// read after it, and hands every other spawn to `rest`.
    struct TablesInTurn<'a> {
        rest: &'a FakeRunner,
        tables: Vec<FakeRunner>,
        read: Mutex<usize>,
    }

    impl<'a> TablesInTurn<'a> {
        fn new(rest: &'a FakeRunner, tables: &[&str]) -> Self {
            assert!(!tables.is_empty(), "at least one table to answer with");
            Self {
                rest,
                tables: tables
                    .iter()
                    .map(|table| FakeRunner::new().with_script(["ps"], Response::stdout(*table)))
                    .collect(),
                read: Mutex::new(0),
            }
        }

        fn tables_read(&self) -> usize {
            *self.read.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl Runner for TablesInTurn<'_> {
        fn capture(&self, spec: &SpawnSpec) -> Outcome<CapturedText> {
            if spec.program() != "ps" {
                return self.rest.capture(spec);
            }
            let mut read = self.read.lock().unwrap_or_else(PoisonError::into_inner);
            let table = &self.tables[(*read).min(self.tables.len() - 1)];
            *read += 1;
            table.capture(spec)
        }

        fn passthrough(&self, spec: &SpawnSpec) -> Outcome {
            self.rest.passthrough(spec)
        }

        fn session(&self, spec: &SpawnSpec, on_stderr_line: &mut dyn FnMut(&str)) -> Outcome {
            self.rest.session(spec, on_stderr_line)
        }

        fn watched(&self, spec: &SpawnSpec, on_line: &mut dyn FnMut(&str)) -> Outcome {
            self.rest.watched(spec, on_line)
        }

        fn detach(&self, what: &Invocation) -> DetachOutcome {
            self.rest.detach(what)
        }
    }

    /// Every release the launch reported.
    fn releases(notices: &[LaunchNotice]) -> Vec<&kill::Released> {
        notices
            .iter()
            .filter_map(|notice| match notice {
                LaunchNotice::SweptTheLockHolders { released, .. } => Some(released),
                _ => None,
            })
            .collect()
    }

    /// The bar devlaunch#602 sets, at this seam: a launch that finds devpod's lock
    /// held by an orphan **clears it** rather than describing it. Before this, the
    /// launch said the right thing and then waited for as long as the orphan
    /// lived, which for an init-reparented process is until the machine reboots.
    ///
    /// The `up` itself is neither restarted nor abandoned: devpod's acquire polls
    /// behind its five-second line, so the blocked `up` takes the flock within
    /// five seconds of the orphan letting go. Nothing here has to re-run it.
    #[test]
    fn an_up_blocked_on_the_workspace_lock_sweeps_the_orphan_holding_it() {
        let blocked = up_blocked_against(AN_ORPHAN_HOLDING_MYWS);

        assert_eq!(
            blocked.signals.first().map(Vec::as_slice),
            Some(["-TERM".to_owned(), "732721".to_owned()].as_slice()),
            "the launch signalled the orphan holding its workspace: {:?}",
            blocked.signals,
        );
        assert_eq!(
            releases(&blocked.notices).len(),
            1,
            "the launch reported what its sweep did: {:?}",
            blocked.notices,
        );
    }

    /// And the notice that used to be the whole answer is still said first: the
    /// reader is told devpod is blocked before they are told what dl did about
    /// it, because the sweep costs a process-table read and a grace period and a
    /// silent terminal through it is what devlaunch#600 was opened about.
    #[test]
    fn an_up_blocked_on_the_workspace_lock_says_so_before_it_sweeps() {
        let blocked = up_blocked_against(AN_ORPHAN_HOLDING_MYWS);

        let said: Vec<&LaunchNotice> = blocked
            .notices
            .iter()
            .filter(|notice| {
                matches!(
                    notice,
                    LaunchNotice::UpBlockedOnTheLock { .. }
                        | LaunchNotice::SweptTheLockHolders { .. }
                )
            })
            .collect();
        assert!(
            matches!(
                said.as_slice(),
                [
                    LaunchNotice::UpBlockedOnTheLock { .. },
                    LaunchNotice::SweptTheLockHolders { .. }
                ]
            ),
            "the block is announced, then its sweep: {said:?}",
        );
    }

    /// The one thing this must never do. Somebody else's `devpod up`, with a live
    /// `dl` behind it, is a build mid-flight: killing it takes a workspace away
    /// from whoever asked for it, and the launch waits instead — which is exactly
    /// what devlaunch#601 already did for this case and is right for it.
    #[test]
    fn an_up_blocked_behind_somebody_elses_live_build_sweeps_nothing_and_waits() {
        let blocked = up_blocked_against(
            "    1       0 /sbin/init\n 5000       1 dl myws\n 5001    5000 devpod up myws\n",
        );

        assert!(
            blocked.signals.is_empty(),
            "a live build must not be signalled by a launch that wants its lock: {:?}",
            blocked.signals,
        );
        // One reading, and the assertion is that there was one at all: "nothing
        // was signalled" is also what a launch that never swept would look like
        // from the outside, and the two mean opposite things.
        assert_eq!(
            blocked.tables_read, 1,
            "the sweep ran and spared the build, rather than never running",
        );
        let reported = releases(&blocked.notices);
        let [released] = reported.as_slice() else {
            panic!("one release was reported: {:?}", blocked.notices);
        };
        let kill::Released::Swept(release) = released else {
            panic!("the sweep ran: {released:?}");
        };
        assert!(
            matches!(release.freed(), kill::Freed::Nothing { .. }),
            "{release:?}"
        );
        assert!(
            release.holding.any_attended(),
            "the build is reported as the live holder it is: {release:?}",
        );
    }

    /// A wait that goes on is swept again, once a minute of devpod's lines. A
    /// holder the first sweep spared because a live `dl` was behind it becomes an
    /// orphan the moment that `dl` dies, and a launch that swept only once would
    /// then wait on it for good. The repeat says nothing when it took nothing: the
    /// first sweep's finding has already been said.
    #[test]
    fn an_up_that_stays_blocked_sweeps_again_and_repeats_no_finding() {
        let lines = 1 + usize::try_from(devpod::SWEEP_AGAIN_EVERY).expect("a small count");
        let blocked = up_blocked_for_lines(
            "    1       0 /sbin/init\n 5000       1 dl myws\n 5001    5000 devpod up myws\n",
            lines,
        );

        assert_eq!(
            blocked.tables_read, 2,
            "the launch swept on the first lock line and once more a minute later",
        );
        assert!(blocked.signals.is_empty(), "{:?}", blocked.signals);
        assert_eq!(
            blocked_notices(&blocked.notices),
            1,
            "{:?}",
            blocked.notices
        );
        assert_eq!(
            releases(&blocked.notices).len(),
            1,
            "a repeat that took nothing is not said: {:?}",
            blocked.notices,
        );
    }

    /// A holder the first sweep spared, because a live `dl` was behind it, is an
    /// orphan once that `dl` dies. The later sweep that takes it is said, because
    /// this time the sweep did something.
    #[test]
    fn an_up_whose_spared_holder_is_orphaned_later_reports_the_later_sweep() {
        let lines = 1 + usize::try_from(devpod::SWEEP_AGAIN_EVERY).expect("a small count");

        let blocked = up_blocked_through(
            &[
                "    1       0 /sbin/init\n 5000       1 dl myws\n 5001    5000 devpod up myws\n",
                "    1       0 /sbin/init\n 5001       1 devpod up myws\n",
                "    1       0 /sbin/init\n",
            ],
            lines,
        );

        assert_eq!(
            blocked.signals.first().map(Vec::as_slice),
            Some(["-TERM".to_owned(), "5001".to_owned()].as_slice()),
            "the second sweep signalled the holder its `dl` left behind: {:?}",
            blocked.signals,
        );
        let reported = releases(&blocked.notices);
        let [kill::Released::Swept(spared), kill::Released::Swept(taken)] = reported.as_slice()
        else {
            panic!(
                "the first sweep, then the sweep that took something: {:?}",
                blocked.notices
            );
        };
        assert!(spared.signalled.is_empty(), "{spared:?}");
        assert!(
            matches!(taken.freed(), kill::Freed::Entirely { .. }),
            "{taken:?}"
        );
    }

    /// The launch's own `devpod up` is not something holding the workspace: it is
    /// the process *waiting* for it. It names the workspace in its own argv and
    /// its parent is this live `dl`, so the sweep's own reading finds it, calls it
    /// attended and — before devlaunch#602's second pass — reported it as a live
    /// holder to wait for. Measured on a host: a launch behind a lock nothing
    /// could clear told the reader
    ///
    /// > bencher-nb1-8vqa is held by work somebody is still waiting on, which dl
    /// > will not interrupt -- 667824 (devpod up bencher-nb1-8vqa ...)
    ///
    /// naming the reader's own launch. It also made two of the report's arms dead:
    /// with an attended holder always present, `any_attended` never went false, so
    /// "nothing on this host is holding it" and "signalled and could not stop
    /// them" were unreachable in production while passing their own tests.
    ///
    /// The table here is the shape of that host: `ps` showing a `devpod up` whose
    /// parent is this process, which is what the launch passes as its own.
    #[test]
    fn a_launch_does_not_count_its_own_blocked_up_among_the_holders() {
        let table = format!(
            "    1       0 /sbin/init\n{:>7} {:>7} devpod up myws --ide none\n",
            4711,
            std::process::id(),
        );

        let blocked = up_blocked_against(&table);

        assert!(
            blocked.signals.is_empty(),
            "a launch must never signal its own up: {:?}",
            blocked.signals,
        );
        let reported = releases(&blocked.notices);
        let [kill::Released::Swept(release)] = reported.as_slice() else {
            panic!("one sweep was reported: {:?}", blocked.notices);
        };
        assert_eq!(
            release.holding,
            kill::Holding::Free,
            "the launch's own up was reported as holding the workspace it waits for",
        );
    }

    /// Not on every line devpod repeats. The sweep reads the process table and
    /// spends the escalation's grace, so a sweep on devpod's five-second timer
    /// would spend the whole of a long wait signalling things it had already
    /// signalled. Three lines is well inside one [`devpod::SWEEP_AGAIN_EVERY`],
    /// so they get one sweep.
    #[test]
    fn an_up_that_stays_blocked_sweeps_once() {
        let scene = Scene::new();
        let repeated = format!("{BLOCKED_ON_THE_LOCK}{BLOCKED_ON_THE_LOCK}{BLOCKED_ON_THE_LOCK}");
        scene
            .runner
            .script(["devpod", "up"], Response::exited(0).and_stdout(repeated));
        scene.runner.script(
            ["ps"],
            Response::stdout("    1       0 /sbin/init\n".to_owned()),
        );
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(blocked_notices(&notices), 1, "{notices:?}");
        assert_eq!(releases(&notices).len(), 1, "{notices:?}");
    }

    /// An `up` that was never blocked never reads the host's process table. The
    /// sweep is reached from devpod's line and from nothing else, so the ordinary
    /// launch pays neither the `ps` nor the risk of signalling anything.
    #[test]
    fn an_up_that_is_not_blocked_never_reads_the_process_table() {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "up"],
            Response::exited(0).and_stderr("info creating devcontainer up.go:581\n"),
        );
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            scene.runner.calls_to("ps").is_empty(),
            "an unblocked launch read the process table",
        );
        assert!(releases(&notices).is_empty(), "{notices:?}");
    }

    /// A host that cannot be read has not established that nothing holds the
    /// workspace. The launch says so and goes on waiting, rather than reporting a
    /// sweep that never happened.
    #[test]
    fn an_up_blocked_on_a_host_with_no_ps_reports_that_it_could_not_look() {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "up"],
            Response::exited(0).and_stdout(BLOCKED_ON_THE_LOCK),
        );
        scene.runner.script_missing("ps");
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            matches!(
                releases(&notices).as_slice(),
                [kill::Released::Unavailable(_)]
            ),
            "{notices:?}",
        );
    }

    /// Every other line devpod writes during an `up` is the build's, and is not
    /// this notice.
    #[test]
    fn an_up_that_is_not_blocked_says_nothing_about_the_lock() {
        let (outcome, notices) =
            up_answered(Response::exited(0).and_stderr("info creating devcontainer up.go:581\n"));

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(blocked_notices(&notices), 0, "{notices:?}");
    }

    #[test]
    fn the_pass_after_an_up_is_told_the_container_just_restarted() {
        // The half of the scope that cannot be skipped, pinned at the call site
        // that decides it. `sudo hostname` is a stage of the pass and the name it sets
        // lives in the container's UTS namespace, which docker rebuilds from the
        // container's config on every start -- so the pass following *this* launch's
        // own `devpod up` has work to do whatever the host remembers about the
        // tools, and `AfterUp` is how it is told so.
        let scene = Scene::new();
        let provision = RecordingProvision::default();
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &provision,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(provision.occasions(), vec![PassOccasion::AfterUp]);
    }

    /// The first `dl` on a fresh machine. devpod ships with no provider and
    /// devlaunch's install adds none, so without this guard the `up` below dies in
    /// devpod with "no default provider found", which is the onboarding report this
    /// guard was written for.
    #[test]
    fn an_up_on_a_devpod_with_no_provider_registers_one_first() {
        let scene = Scene::new();
        scene
            .runner
            .script(["devpod", "provider", "list"], Response::stdout("{}"));
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut said = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            said.contains(&LaunchNotice::ProviderRegistered {
                name: "docker".to_owned()
            }),
            "{said:?}"
        );
        // And in that order: a provider registered after the `up` it was for is a
        // provider registered too late.
        let verbs: Vec<String> = scene
            .devpod_commands()
            .into_iter()
            .filter_map(|argv| argv.into_iter().next())
            .filter(|verb| verb == "provider" || verb == "up")
            .collect();
        assert_eq!(
            verbs,
            // The list, the add it decided on, and then the `up` they were for.
            vec![
                "provider".to_owned(),
                "provider".to_owned(),
                "up".to_owned()
            ]
        );
    }

    /// A machine somebody has configured is left as they configured it. `devpod
    /// provider add` makes what it adds the default, so a guard that fired here
    /// would move every future launch onto docker without being asked.
    #[test]
    fn an_up_on_a_devpod_that_has_a_provider_adds_none() {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "provider", "list"],
            Response::stdout(r#"{"kubernetes":{"config":{"name":"kubernetes"}}}"#),
        );
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut said = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            !scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("provider")
                    && argv.get(1).map(String::as_str) == Some("add")),
            "a provider was added over a configured devpod"
        );
        assert!(
            !said
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::ProviderRegistered { .. })),
            "{said:?}"
        );
    }

    /// What the `up` call's environment says `SSH_AUTH_SOCK` is, or `None` when it
    /// leaves the host's alone.
    fn agent_named_to_devpod(scene: &Scene) -> Option<String> {
        scene
            .runner
            .calls()
            .iter()
            .find(|call| call.args().first().map(String::as_str) == Some("up"))
            .expect("an up")
            .invocation()
            .env
            .entries
            .get("SSH_AUTH_SOCK")
            .cloned()
    }

    /// The general half of the fix, and the reason it is here rather than in one
    /// repo's devcontainer.json: a manifest that binds `${localEnv:SSH_AUTH_SOCK}`
    /// gets an empty source on a host with nothing exported, and docker refuses
    /// the whole run with `field Source must not be empty`. Manifests have no
    /// conditional mounts, so the environment dl hands devpod is the only place
    /// this can be answered for every repo at once.
    #[test]
    fn an_up_with_no_agent_names_a_socket_devpod_can_bind() {
        let scene = Scene::new();
        assert_eq!(
            scene.host.ssh_auth_sock, None,
            "the scene is a host with no agent"
        );
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );
        assert_eq!(outcome, Ok(UpOutcome::Started));

        let named = agent_named_to_devpod(&scene).expect("SSH_AUTH_SOCK was set for devpod");
        let path = PathBuf::from(&named);
        assert!(
            path.starts_with(scene.cache_dir()),
            "{named} is outside the cache"
        );
        // A source docker can bind, which is the whole point, and a socket rather
        // than a file so ssh inside is refused rather than confused.
        use std::os::unix::fs::FileTypeExt;
        assert!(
            std::fs::metadata(&path)
                .expect("the placeholder exists")
                .file_type()
                .is_socket(),
            "{named} is not a socket"
        );
        // Nothing is listening: a connect is refused in a syscall, where a held
        // listener would have hung the client instead.
        assert!(
            std::os::unix::net::UnixStream::connect(&path).is_err(),
            "something is accepting on the placeholder"
        );
        // The regression this whole change exists to fix: devpod's
        // `ChownAgentSock` recursively `Lchown`s `filepath.Dir(SSH_AUTH_SOCK)`,
        // unconditionally, after every `devpod up`. Before the socket got its own
        // directory, that walk was rooted at the cache dir itself -- every clone,
        // every control socket. It must not be, and the directory it *is* rooted
        // at must hold nothing devpod did not put there and nothing else either.
        let dir = path.parent().expect("the socket has a parent");
        assert_ne!(
            dir,
            scene.cache_dir(),
            "the placeholder's directory is the cache root -- devpod would chown the whole cache"
        );
        let siblings: Vec<_> = std::fs::read_dir(dir)
            .expect("the placeholder's directory is readable")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(
            siblings,
            vec![std::ffi::OsString::from(AGENT_SOCKET_FILE_NAME)],
            "the placeholder's directory holds something devpod would also chown: {siblings:?}"
        );
    }

    /// A host that has an agent is left exactly as it is: devpod inherits the
    /// variable and forwards the real thing.
    #[test]
    fn an_up_with_an_agent_leaves_the_environment_alone() {
        let mut scene = Scene::new();
        let live = scene.dir.path().join("agent");
        let _listener = std::os::unix::net::UnixListener::bind(&live).expect("a socket");
        scene.host.ssh_auth_sock = Some(live.display().to_string());
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let _ = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(agent_named_to_devpod(&scene), None);
        assert!(
            !scene.host.absent_agent_socket().exists(),
            "a placeholder was made for a host that has an agent"
        );
    }

    /// A variable left pointing at a dead agent is the same case as none at all,
    /// and it is the one a shell is left in when the agent it started has gone.
    #[test]
    fn an_up_whose_agent_variable_is_stale_is_given_the_placeholder() {
        let mut scene = Scene::new();
        scene.host.ssh_auth_sock = Some(scene.dir.path().join("gone").display().to_string());
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let _ = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(
            agent_named_to_devpod(&scene).map(PathBuf::from),
            Some(scene.host.absent_agent_socket())
        );
    }

    /// A socket another user left where the fallback looks is not reused. It is
    /// the fallback that is exposed, because `/tmp` is world-writable and its
    /// sticky bit stops deletion rather than creation -- so a socket there may
    /// have been put there by somebody else, and `metadata` following a symlink
    /// to their live agent is how a workspace ends up bind-mounting it: an
    /// `ssh-add` inside then loads this user's key into an agent they do not own.
    #[test]
    fn a_socket_this_user_does_not_own_is_not_reused() {
        let dir = tempfile::tempdir().expect("a scratch dir");
        let theirs = dir.path().join("theirs.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&theirs).expect("their agent");
        let path = dir.path().join("ours.sock");
        std::os::unix::fs::symlink(&theirs, &path).expect("their symlink");
        // Following the link, this looks like a perfectly good socket.
        assert!(
            std::fs::metadata(&path)
                .map(|m| std::os::unix::fs::FileTypeExt::is_socket(&m.file_type()))
                .unwrap_or(false)
        );

        assert!(
            !is_our_socket(&path),
            "a symlink to another socket was accepted"
        );

        // And the placeholder replaces it rather than handing devpod the link.
        let bound = bind_placeholder(&path).expect("a placeholder");
        assert_eq!(bound, path);
        assert!(
            !std::fs::symlink_metadata(&path)
                .expect("it exists")
                .is_symlink(),
            "the symlink survived"
        );
        assert!(theirs.exists(), "the other user's socket was destroyed");
    }

    /// A symlinked directory where the placeholder's own directory should be is
    /// refused rather than written into, the same way a symlinked socket is: the
    /// directory is what devpod recursively chowns, so trusting one this process
    /// did not make would let another user's tree be walked, or vice versa.
    #[test]
    fn a_directory_this_user_does_not_own_is_not_written_into() {
        let dir = tempfile::tempdir().expect("a scratch dir");
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).expect("their directory");
        let aliased = dir.path().join(AGENT_SOCKET_DIR_NAME);
        std::os::unix::fs::symlink(&elsewhere, &aliased).expect("a symlinked directory");

        assert!(
            !ensure_our_dir(&aliased),
            "a symlinked directory was accepted as ours"
        );
        assert_eq!(
            bind_placeholder(&aliased.join(AGENT_SOCKET_FILE_NAME)),
            None
        );
        assert!(
            std::fs::read_dir(&elsewhere)
                .expect("readable")
                .next()
                .is_none(),
            "something was written into a directory this process does not own"
        );
    }

    /// The same refusal when the socket is already there to be REUSED, which the
    /// check above it used to return before.
    ///
    /// This is the case that makes the ordering load-bearing rather than tidy.
    /// `is_our_socket` only declines to follow a symlink at the last component,
    /// so a genuine socket of this user's, reached through a symlinked parent,
    /// passes it: the reuse returns a path whose DIRECTORY belongs to whoever
    /// made the link, and devpod recursively chowns exactly that directory.
    #[test]
    fn an_existing_socket_under_a_directory_this_user_does_not_own_is_not_reused() {
        let dir = tempfile::tempdir().expect("a scratch dir");
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).expect("their directory");

        // A real socket, bound by this process, so it is ours by every test
        // `is_our_socket` makes -- the point being that the socket is fine and
        // the directory is not.
        let theirs = elsewhere.join(AGENT_SOCKET_FILE_NAME);
        drop(std::os::unix::net::UnixListener::bind(&theirs).expect("a socket"));

        let aliased = dir.path().join(AGENT_SOCKET_DIR_NAME);
        std::os::unix::fs::symlink(&elsewhere, &aliased).expect("a symlinked directory");
        let through_the_link = aliased.join(AGENT_SOCKET_FILE_NAME);
        assert!(
            is_our_socket(&through_the_link),
            "the socket itself is this user's, which is what makes this a trap"
        );

        assert_eq!(
            bind_placeholder(&through_the_link),
            None,
            "a socket under a directory this process does not own was handed to devpod"
        );
    }

    /// A path too long to hold a socket is refused before anything at it is
    /// removed, rather than after the bind fails.
    #[test]
    fn a_path_too_long_for_a_socket_is_refused_without_touching_it() {
        let dir = tempfile::tempdir().expect("a scratch dir");
        let deep = dir.path().join("f".repeat(60)).join("g".repeat(60));
        std::fs::create_dir_all(&deep).expect("a deep dir");
        let path = deep.join("no-agent.sock");
        assert!(
            path.as_os_str().len() >= SUN_PATH,
            "the fixture is not long enough"
        );

        assert_eq!(bind_placeholder(&path), None);
        assert!(!path.exists(), "a refused candidate left something behind");
    }

    /// The path is never absent, even for the instant between removing what was
    /// there and binding. Two dl processes at once is ordinary -- dla spawns a
    /// prewarm beside its own launch -- and a `devpod up` that resolves the bind
    /// source in that window is refused with `bind source path does not exist`.
    #[test]
    fn rebinding_over_a_stale_placeholder_never_leaves_the_path_absent() {
        let dir = tempfile::tempdir().expect("a scratch dir");
        let path = dir.path().join("no-agent.sock");
        // Something that is not a socket, so the reuse check declines it and the
        // rebinding path is the one taken.
        std::fs::write(&path, b"not a socket").expect("a file in the way");

        let bound = bind_placeholder(&path).expect("a placeholder");

        assert_eq!(bound, path);
        assert!(is_our_socket(&path), "the path does not hold our socket");
        // The staging name is gone: a rename moved it, it was not left beside.
        let strays: Vec<_> = std::fs::read_dir(dir.path())
            .expect("readable")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name != "no-agent.sock")
            .collect();
        assert!(strays.is_empty(), "staging files left behind: {strays:?}");
    }

    /// A cache too deep to bind a socket in still gets one. Found the hard way: a
    /// scratch `XDG_CACHE_HOME` 126 bytes deep made the bind fail with
    /// `AF_UNIX path too long`, the guard returned `None`, and the launch failed
    /// exactly as it had before the guard existed -- a fix that degrades back into
    /// the bug it fixes, and silently. A unix address holds 104 bytes at the
    /// smaller of dl's two platforms, which a CI scratch directory clears easily.
    #[test]
    fn a_cache_too_deep_for_a_socket_falls_back_to_a_short_path() {
        let mut scene = Scene::new();
        // Deep enough that the cache path alone overruns `sun_path`.
        let deep = scene.dir.path().join("d".repeat(60)).join("e".repeat(60));
        std::fs::create_dir_all(&deep).expect("a deep cache");
        scene.host.cache_dir = deep;
        assert!(
            std::os::unix::net::UnixListener::bind(scene.host.absent_agent_socket()).is_err(),
            "the fixture is not deep enough to exercise the fallback"
        );

        let path = absent_agent_socket(&scene.host).expect("a placeholder all the same");

        use std::os::unix::fs::FileTypeExt;
        assert!(
            std::fs::metadata(&path)
                .expect("it exists")
                .file_type()
                .is_socket(),
            "{} is not a socket",
            path.display()
        );
        assert!(
            !path.starts_with(&scene.host.cache_dir),
            "the fallback is still inside the cache it could not bind in"
        );
        // The same regression as the cache path's: the fallback's directory must
        // be its own, not the whole of the temp directory devpod would otherwise
        // recursively chown.
        let dir = path.parent().expect("the socket has a parent");
        assert_ne!(
            dir,
            crate::osext::temp_dir(),
            "the fallback's directory is the temp directory itself"
        );
        assert_ne!(
            dir,
            std::path::Path::new("/tmp"),
            "the fallback's directory is /tmp itself"
        );
        let siblings: Vec<_> = std::fs::read_dir(dir)
            .expect("the fallback's directory is readable")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect();
        assert_eq!(
            siblings,
            vec![std::ffi::OsString::from(AGENT_SOCKET_FILE_NAME)],
            "the fallback's directory holds something devpod would also chown: {siblings:?}"
        );
        // The arithmetic the doc on `absent_agent_socket` claims: uid-keyed
        // directory plus filename still clears `SUN_PATH` even at `/tmp`, the
        // shortest candidate `osext::temp_dir` tries.
        // SAFETY: `getuid` reads the calling process's real uid. It cannot fail.
        let uid = unsafe { libc::getuid() };
        let worst_case = PathBuf::from("/tmp")
            .join(format!("devlaunch-{uid}-agent-sock"))
            .join(AGENT_SOCKET_FILE_NAME);
        assert!(
            worst_case.as_os_str().len() < SUN_PATH,
            "{} does not fit sun_path even for this host's uid",
            worst_case.display()
        );
    }

    /// The placeholder carries no state, so a second launch reuses the one that is
    /// there rather than re-binding over a source a live workspace is mounted from.
    #[test]
    fn the_placeholder_survives_a_second_launch_unrebound() {
        let scene = Scene::new();
        use std::os::unix::fs::MetadataExt;
        let first = absent_agent_socket(&scene.host).expect("a placeholder");
        let inode = std::fs::metadata(&first).expect("it exists").ino();
        let second = absent_agent_socket(&scene.host).expect("a placeholder");
        assert_eq!(first, second);
        assert_eq!(
            std::fs::metadata(&second).expect("it exists").ino(),
            inode,
            "the placeholder was re-bound"
        );
    }

    /// devpod's refusal arrives in the middle of its build log and names no
    /// remedy, so dl says what it means while the reader is still looking at it.
    /// Watched from the `up`'s own output, which is why this drives a scripted
    /// devpod rather than asserting on the matcher alone.
    #[test]
    fn a_devcontainer_asking_for_a_path_this_host_lacks_is_named() {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "up"],
            Response::failed(1, "").and_stdout(
                "devcontainer up: runner run container: bind mount source path does not exist \
                 /home/dev/.config/gh\n",
            ),
        );
        let mut context = CommandContext::new(&scene.runner);
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut said = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &HostToken::new(),
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );

        assert!(
            matches!(outcome, Ok(UpOutcome::Refused { .. })),
            "{outcome:?}"
        );
        assert!(
            said.contains(&LaunchNotice::MountSourceMissing {
                path: "/home/dev/.config/gh".to_owned()
            }),
            "{said:?}"
        );
    }

    /// The fresh-machine host: nothing exported, so the workspace gets no key and
    /// the `up` says so, beside the dotfiles line.
    #[test]
    fn an_up_with_no_agent_exported_says_so() {
        let scene = Scene::new();
        assert_eq!(
            scene.host.ssh_auth_sock, None,
            "the scene is a host with no agent"
        );
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut said = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            said.contains(&LaunchNotice::NoSshAgent { named: None }),
            "{said:?}"
        );
    }

    /// A variable that names a live socket is an agent, and there is nothing to
    /// say. A variable that names anything else is not, and the line names the
    /// path so the reader can see what their shell is pointing at.
    #[test]
    fn an_up_with_an_agent_says_nothing_and_a_dead_path_names_it() {
        let mut scene = Scene::new();
        let live = scene.dir.path().join("agent");
        let _listener = std::os::unix::net::UnixListener::bind(&live).expect("a socket");
        scene.host.ssh_auth_sock = Some(live.display().to_string());
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut said = Vec::new();
        let _ = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );
        assert!(
            !said
                .iter()
                .any(|n| matches!(n, LaunchNotice::NoSshAgent { .. })),
            "{said:?}"
        );

        let dead = scene.dir.path().join("gone");
        scene.host.ssh_auth_sock = Some(dead.display().to_string());
        let mut context = CommandContext::new(&scene.runner);
        let mut said = Vec::new();
        let _ = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );
        assert!(
            said.contains(&LaunchNotice::NoSshAgent {
                named: Some(dead.display().to_string())
            }),
            "{said:?}"
        );
    }

    /// The guard cannot fail a launch. A devpod whose provider list is unreadable
    /// leaves the `up` exactly where it stood before the guard existed: it runs,
    /// and devpod says for itself whether it can.
    #[test]
    fn a_provider_guard_that_failed_still_lets_the_up_run() {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "provider", "list"],
            Response::failed(1, "boom\n"),
        );
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut said = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut said,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            said.iter()
                .any(|notice| matches!(notice, LaunchNotice::ProviderGuardFailed(_))),
            "{said:?}"
        );
    }

    #[test]
    fn a_devpod_up_that_refuses_lends_no_tools() {
        // There is no container to install into.
        let scene = Scene::new();
        scene
            .runner
            .script(["devpod", "up"], Response::failed(1, "no such provider\n"));
        let provision = RecordingProvision::default();
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &provision,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(
            outcome,
            Ok(UpOutcome::Refused {
                exit: Exit::Code(1)
            })
        );
        assert_eq!(provision.provisioned(), Vec::<String>::new());
    }

    #[test]
    fn a_devpod_that_is_not_installed_is_not_an_up_that_refused() {
        let scene = Scene::new();
        scene.runner.script_missing("devpod");
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Err(NotRun::NotInstalled));
    }

    // ----------------------------------------- the copy of the volume names

    /// A pass that reports what devlaunch's kept copy said at the moment it ran.
    ///
    /// The ordering is the whole of what this seam is about, and a test that only
    /// looked at the cache afterwards could not tell "written before the pass" from
    /// "written after it". This can: the pass reads the copy from inside itself.
    struct CopyWatchingProvision {
        copies: KeptCopies,
        seen: Mutex<Vec<Option<Vec<String>>>>,
    }

    impl CopyWatchingProvision {
        fn over(cache_dir: &Path) -> Self {
            Self {
                copies: KeptCopies::under(cache_dir),
                seen: Mutex::new(Vec::new()),
            }
        }

        /// What the copy said on each pass, in order.
        fn seen(&self) -> Vec<Option<Vec<String>>> {
            self.seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        }
    }

    impl Provision for CopyWatchingProvision {
        fn provision_tools(
            &self,
            _runner: &dyn Runner,
            workspace_id: &str,
            _occasion: PassOccasion,
            _title: Option<&str>,
        ) -> Result<Option<ClaudeConfig>, DevpodMissing> {
            let named = self
                .copies
                .volumes(workspace_id)
                .map(|names| names.iter().cloned().collect());
            self.seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(named);
            Ok(None)
        }

        fn remembered_claude(&self, _workspace_id: &str) -> Option<ClaudeConfig> {
            None
        }
    }

    /// The names in the copy this cache holds for `workspace_id`.
    fn copied_volumes(cache_dir: &Path, workspace_id: &str) -> Option<Vec<String>> {
        KeptCopies::under(cache_dir)
            .volumes(workspace_id)
            .map(|names| names.iter().cloned().collect())
    }

    /// **Before the provisioning pass, not after it.** Provisioning can fail and
    /// take the launch with it while the container and its volumes stand, and a
    /// copy written on the other side of that would be the one launch whose volumes
    /// nothing ever names.
    #[test]
    fn a_completed_up_copies_the_volume_names_before_the_provisioning_pass() {
        let scene = Scene::new().with_substitutions("myws", "/repos/o/r/repo-main-ab12", "abcdef");
        let provision = CopyWatchingProvision::over(scene.cache_dir());
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &provision,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(
            provision.seen(),
            vec![Some(vec![
                "repo-main-ab12-pixi".to_owned(),
                "dind-var-lib-docker-abcdef".to_owned(),
            ])],
            "the copy has to be there by the time the pass runs"
        );
    }

    /// The other arm of the same `up`, and it is not optional: the sibling this
    /// launch waited out may not have been `dl` at all, and `--purge` would
    /// otherwise destroy a foreign workspace's copy while leaving its volumes
    /// standing (devlaunch#452). The copy claims "dl brought this up", never "dl
    /// created it".
    #[test]
    fn a_sibling_that_won_the_race_still_leaves_this_launch_a_copy() {
        let scene = Scene::new().with_running("myws").with_substitutions(
            "myws",
            "/repos/o/r/repo-main-ab12",
            "abcdef",
        );
        let provision = CopyWatchingProvision::over(scene.cache_dir());
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let (outcome, _) = contended_up(&scene, &request, &provision);

        assert_eq!(outcome, Ok(UpOutcome::SkippedSiblingWon));
        assert_eq!(
            provision.seen(),
            vec![Some(vec![
                "repo-main-ab12-pixi".to_owned(),
                "dind-var-lib-docker-abcdef".to_owned(),
            ])]
        );
    }

    /// An `up` devpod refused is not a completed `up`, so there is nothing devpod
    /// wrote for this launch to copy. Whatever the cache already held is left
    /// exactly as it was.
    #[test]
    fn an_up_devpod_refused_copies_nothing() {
        let scene = Scene::new();
        scene
            .runner
            .script(["devpod", "up"], Response::failed(1, "no such provider\n"));
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );

        assert!(
            matches!(outcome, Ok(UpOutcome::Refused { .. })),
            "{outcome:?}"
        );
        assert_eq!(copied_volumes(scene.cache_dir(), "myws"), None);
    }

    /// An `up` that finished without devpod recording a create result names
    /// nothing, and this is where that case arrives: a create that died in its
    /// lifecycle hooks. No copy, and the launch is otherwise untouched.
    #[test]
    fn an_up_devpod_recorded_nothing_for_copies_nothing() {
        let scene = Scene::new();
        let provision = CopyWatchingProvision::over(scene.cache_dir());
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &provision,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(provision.seen(), vec![None]);
        assert_eq!(copied_volumes(scene.cache_dir(), "myws"), None);
    }

    // --------------------------------------------------------- the up argv

    #[test]
    fn the_whole_up_argv_is_what_dl_hands_devpod() {
        // Pinned whole rather than by membership, so a flag added at this seam has
        // to be added here too — which is what happened for the shared pixi cache
        // (devlaunch#232).
        let scene = Scene::new();
        let pixi = PixiCache::ensure(scene.host.pixi_cache_source());
        let request = UpRequest::new(
            "brand-new",
            Naming::Create {
                workspace_id: "brand-new",
            },
        )
        .with_fallback_image(Some("example.com/fallback:1"));

        let args = up_args(
            &request,
            &ContextOptions::default(),
            &pixi,
            &ClaudeProfileMount::NotAsked,
            true,
            &[],
        );

        assert_eq!(
            args,
            vec![
                "up".to_owned(),
                "brand-new".to_owned(),
                "--id".to_owned(),
                "brand-new".to_owned(),
                "--fallback-image".to_owned(),
                "example.com/fallback:1".to_owned(),
                "--ide".to_owned(),
                "none".to_owned(),
                "--init-env".to_owned(),
                "DEVLAUNCH_WORKSPACE_ID=brand-new".to_owned(),
                "--mount".to_owned(),
                format!(
                    "type=bind,source={},target=/var/tmp/devlaunch-pixi",
                    scene.host.pixi_cache_source().display()
                ),
                "--workspace-env".to_owned(),
                "PIXI_CACHE_DIR=/var/tmp/devlaunch-pixi".to_owned(),
                "--dotfiles-script-env".to_owned(),
                "PIXI_CACHE_DIR=/var/tmp/devlaunch-pixi".to_owned(),
            ]
        );
    }

    #[test]
    fn a_workspace_devpod_already_knows_gets_no_fallback_image() {
        // devpod reads the fallback only when it finds no devcontainer config, and
        // that is decided once, at the create. On a later `up` the flag would say
        // nothing, so the argv does not carry it (devlaunch#706).
        let request = UpRequest::new(
            "myws",
            Naming::Known {
                workspace_id: "myws",
            },
        )
        .with_fallback_image(Some("example.com/fallback:1"));

        let args = up_args(
            &request,
            &ContextOptions::default(),
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &ClaudeProfileMount::NotAsked,
            false,
            &[],
        );

        assert!(
            !args.iter().any(|arg| arg == "--fallback-image"),
            "{args:?}"
        );
    }

    #[test]
    fn a_workspace_devpod_already_knows_gets_no_id_flag() {
        // `--id` is passed only when creating; devpod would refuse it for a
        // workspace it already has.
        let request = UpRequest::new(
            "myws",
            Naming::Known {
                workspace_id: "myws",
            },
        );

        let args = up_args(
            &request,
            &ContextOptions::default(),
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &ClaudeProfileMount::NotAsked,
            true,
            &[],
        );

        assert_eq!(
            args,
            vec![
                "up".to_owned(),
                "myws".to_owned(),
                "--ide".to_owned(),
                "none".to_owned(),
                "--init-env".to_owned(),
                "DEVLAUNCH_WORKSPACE_ID=myws".to_owned(),
            ]
        );
    }

    #[test]
    fn an_anonymous_up_stamps_no_workspace_id() {
        // Nothing names it, so there is nothing for a host-side
        // `initializeCommand` to be told.
        let request = UpRequest::new("owner/repo", Naming::Anonymous);

        let args = up_args(
            &request,
            &ContextOptions::default(),
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &ClaudeProfileMount::NotAsked,
            true,
            &[],
        );

        assert_eq!(
            args,
            vec![
                "up".to_owned(),
                "owner/repo".to_owned(),
                "--ide".to_owned(),
                "none".to_owned(),
            ]
        );
        assert_eq!(request.naming.identity(), None);
        assert_eq!(request.naming.create_as(), None);
    }

    #[test]
    fn the_ide_is_always_stated_and_defaults_to_none() {
        // dl attaches a terminal shell, so devpod's configured default IDE must
        // not open a window on every `dl <ws>`.
        let bare = UpRequest::new("myws", Naming::Anonymous);
        let coded = bare.with_ide(Ide::Named("vscode"));

        assert_eq!(bare.ide.word(), "none");
        assert_eq!(coded.ide.word(), "vscode");
    }

    #[test]
    fn a_rebuild_is_one_flag_and_never_two() {
        let nothing = PixiCache::NotADirectory {
            source: PathBuf::from("/nope"),
        };
        let of = |rebuild| {
            up_args(
                &UpRequest::new("myws", Naming::Anonymous).with_rebuild(rebuild),
                &ContextOptions::default(),
                &nothing,
                &ClaudeProfileMount::NotAsked,
                true,
                &[],
            )
        };

        assert!(!of(Rebuild::Reuse).iter().any(|arg| arg.starts_with("--re")));
        assert_eq!(
            of(Rebuild::Recreate).last().map(String::as_str),
            Some("--recreate")
        );
        assert_eq!(
            of(Rebuild::Reset).last().map(String::as_str),
            Some("--reset")
        );
    }

    #[test]
    fn the_dotfiles_the_context_configures_reach_the_up() {
        let options = ContextOptions::from_map(BTreeMap::from([
            ("DOTFILES_URL".to_owned(), "https://example/dots".to_owned()),
            ("DOTFILES_SCRIPT".to_owned(), "install.sh".to_owned()),
            // An option dl does not read reaches no flag.
            ("SOMETHING_ELSE".to_owned(), "1".to_owned()),
        ]));

        let args = up_args(
            &UpRequest::new("myws", Naming::Anonymous),
            &options,
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &ClaudeProfileMount::NotAsked,
            true,
            &[],
        );

        assert_eq!(
            args,
            vec![
                "up".to_owned(),
                "myws".to_owned(),
                "--ide".to_owned(),
                "none".to_owned(),
                "--dotfiles".to_owned(),
                "https://example/dots".to_owned(),
                "--dotfiles-script".to_owned(),
                "install.sh".to_owned(),
            ]
        );
    }

    /// A script with no repository to run it from is not a dotfiles setting.
    ///
    /// The notice and the argv are two readings of the same options, which is the
    /// whole point of deriving the notice from the readers rather than from the
    /// list. They disagreed here: `up_args` pushed `--dotfiles-script` on
    /// `DOTFILES_SCRIPT` alone, while `dotfiles_notice` looked only at
    /// `DOTFILES_URL` and said "none set ... so this up asked for none".
    #[test]
    fn a_script_with_no_dotfiles_repository_reaches_no_flag() {
        let options = ContextOptions::from_map(BTreeMap::from([(
            "DOTFILES_SCRIPT".to_owned(),
            "install.sh".to_owned(),
        )]));

        let args = up_args(
            &UpRequest::new("myws", Naming::Anonymous),
            &options,
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &ClaudeProfileMount::NotAsked,
            true,
            &[],
        );

        assert!(
            !args.iter().any(|arg| arg == "--dotfiles-script"),
            "{args:?}"
        );
        assert_eq!(
            options.dotfiles_notice(),
            LaunchNotice::DotfilesNotConfigured,
            "and the notice says the same thing the argv does"
        );
    }

    #[test]
    fn a_devcontainer_variant_becomes_a_path_flag() {
        let variant = spec::resolve_devcontainer_ref("robot").expect("a variant");

        let args = up_args(
            &UpRequest::new("myws", Naming::Anonymous).with_devcontainer(Some(&variant)),
            &ContextOptions::default(),
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &ClaudeProfileMount::NotAsked,
            true,
            &[],
        );

        assert_eq!(
            args,
            vec![
                "up".to_owned(),
                "myws".to_owned(),
                "--ide".to_owned(),
                "none".to_owned(),
                "--devcontainer-path".to_owned(),
                ".devcontainer/robot/devcontainer.json".to_owned(),
            ]
        );
    }

    // ------------------------------------------------- the shared pixi cache

    #[test]
    fn the_shared_pixi_cache_is_created_and_bound() {
        let scene = Scene::new();

        let pixi = PixiCache::ensure(scene.host.pixi_cache_source());

        assert!(matches!(pixi, PixiCache::Shared { .. }));
        assert!(scene.host.pixi_cache_source().is_dir());
        assert_eq!(pixi.notice(), None);
    }

    #[test]
    fn a_pixi_cache_that_cannot_be_created_costs_the_sharing_and_not_the_launch() {
        let scene = Scene::new();
        std::fs::write(scene.host.pixi_cache_source(), "a file in the way")
            .expect("the obstruction");

        let pixi = PixiCache::ensure(scene.host.pixi_cache_source());

        assert!(matches!(pixi, PixiCache::NotCreated { .. }), "{pixi:?}");
        assert_eq!(pixi.up_args(), Vec::<String>::new());
        assert!(matches!(
            pixi.notice(),
            Some(LaunchNotice::PixiCacheNotCreated { .. })
        ));
    }

    #[test]
    fn the_mount_target_is_outside_every_home_directory() {
        // devlaunch#240: a bind target whose parent the image does not ship is
        // created by the runtime as root, so pointing this into `~/.cache` handed
        // containers a root-owned home cache.
        assert_eq!(PIXI_CACHE_TARGET, "/var/tmp/devlaunch-pixi");
    }

    // --------------------------------------- binding a named Claude profile

    #[test]
    fn a_launch_that_names_no_profile_binds_nothing() {
        // The whole of the conservative default. Redirecting `CLAUDE_CONFIG_DIR`
        // for a launch that asked for no profile would take a devcontainer's own
        // mounted configuration away from it, and break instruction sharing it
        // had set up, for nothing anyone requested.
        let scene = Scene::new();
        let mount = ClaudeProfileMount::ensure(&scene.host);
        assert_eq!(mount, ClaudeProfileMount::NotAsked);
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[test]
    fn claude_profile_default_binds_nothing_and_keeps_forwarding() {
        // `default` reaches `ensure` without a typed flag (a stored Herdr
        // `ServerDefault`, an inherited pane profile, the picker's first row).
        // Binding it would mount the host's live configuration read-write, so
        // the container could write hooks the host then runs. It binds nothing,
        // whether the credential sits in the host's config directory or in a
        // `<root>/default/` that is not a profile.
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));
        let trap = scene.dir.path().join("claude-profiles").join("default");
        std::fs::create_dir_all(&trap).expect("the trap directory");
        std::fs::write(trap.join(".credentials.json"), "{}").expect("a credential");
        let config = scene.dir.path().join("unnamed-config");
        std::fs::create_dir_all(&config).expect("the config directory");
        std::fs::write(config.join(".credentials.json"), "{}").expect("a credential");
        scene.host.claude_config_dir = Some(config);
        scene.host.claude.profile = Some("default".to_owned());

        let mount = ClaudeProfileMount::ensure(&scene.host);
        assert_eq!(mount, ClaudeProfileMount::NotAsked);
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[cfg(unix)]
    #[test]
    fn a_named_profile_that_links_to_home_is_refused_not_bound() {
        // `profile_dir` keeps a name inside the root, but the directory it names
        // can be a symlink to `$HOME`, which would bind the whole home read-write.
        let mut scene = Scene::new();
        let home = scene.dir.path().join("home");
        std::fs::create_dir_all(&home).expect("the home directory");
        std::fs::write(home.join(".credentials.json"), "{}").expect("a credential in $HOME");
        let root = scene.dir.path().join("claude-profiles");
        std::fs::create_dir_all(&root).expect("the profiles root");
        std::os::unix::fs::symlink(&home, root.join("work")).expect("the link");
        scene.host.home = Some(home);
        scene.host.claude_profiles_root = Some(root.clone());
        scene.host.claude.profile = Some("work".to_owned());

        let mount = ClaudeProfileMount::ensure(&scene.host);
        assert!(
            matches!(mount, ClaudeProfileMount::UnsafeSource { ref name, .. } if name == "work"),
            "{mount:?}"
        );
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[test]
    fn a_profile_path_with_a_comma_is_refused_not_split_into_mount_options() {
        // `up_args` writes the source into `type=bind,source=...,target=...`. A
        // `,` in it would end the field there and let the rest set an option.
        let mut scene = Scene::new();
        let root = scene.dir.path().join("profiles,readonly=false");
        let work = root.join("work");
        std::fs::create_dir_all(&work).expect("the profile");
        std::fs::write(work.join(".credentials.json"), "{}").expect("a credential");
        scene.host.claude_profiles_root = Some(root);
        scene.host.claude.profile = Some("work".to_owned());

        let mount = ClaudeProfileMount::ensure(&scene.host);
        assert!(
            matches!(mount, ClaudeProfileMount::UnsafeSource { ref name, .. } if name == "work"),
            "{mount:?}"
        );
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[test]
    fn a_valid_name_on_a_host_with_no_profiles_root_is_not_reported_as_a_bad_name() {
        // The mislabelled arm: `ensure` used to answer `NotAName` both for a name
        // `ProfileName::parse` rejects and for a host that resolved no profiles root
        // at all, which tells someone with a perfectly good name that their name was
        // the problem. `NoRoot` is the honest answer for the second cause.
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = None;
        scene.host.claude.profile = Some("bear".to_owned());

        let mount = ClaudeProfileMount::ensure(&scene.host);

        assert_eq!(
            mount,
            ClaudeProfileMount::NoRoot {
                name: "bear".to_owned(),
            }
        );
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[test]
    fn a_named_profile_with_a_credential_is_bound_and_the_config_dir_points_at_it() {
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));
        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");

        let mut host = scene.host.clone();
        host.claude.profile = Some("bear".to_owned());

        let mount = ClaudeProfileMount::ensure(&host);
        assert!(
            matches!(mount, ClaudeProfileMount::Bound { .. }),
            "{mount:?}"
        );
        // Both flags, and the second is the load-bearing one: a bind at a path
        // Claude Code does not read is a directory nothing opens.
        assert_eq!(
            mount.up_args(true),
            vec![
                "--mount".to_owned(),
                format!(
                    "type=bind,source={},target={}",
                    profile.display(),
                    provision::CLAUDE_CONFIG_TARGET
                ),
                "--workspace-env".to_owned(),
                format!("CLAUDE_CONFIG_DIR={}", provision::CLAUDE_CONFIG_TARGET),
            ]
        );
    }

    /// A profile shaped like the plan's motivating case: several top-level
    /// entries symlinked into a shared instructions tree outside the profile,
    /// one relative link staying inside the profile, one dangling-target link,
    /// and the credential itself, which is always a real file.
    struct SymlinkedProfile {
        profile: PathBuf,
        shared_agents: PathBuf,
    }

    fn a_profile_with_dangling_symlinks(scene: &Scene) -> SymlinkedProfile {
        let shared = scene.dir.path().join("shared-claude-instructions");
        let shared_agents = shared.join("agents");
        std::fs::create_dir_all(&shared_agents).expect("the shared agents directory");
        std::fs::write(shared.join("CLAUDE.md"), "instructions").expect("the shared file");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");

        // Dangles: an absolute link to a directory outside the profile.
        std::os::unix::fs::symlink(&shared_agents, profile.join("agents"))
            .expect("the agents link");
        // Dangles: an absolute link to a file outside the profile.
        std::os::unix::fs::symlink(shared.join("CLAUDE.md"), profile.join("CLAUDE.md"))
            .expect("the CLAUDE.md link");
        // Does not dangle: relative, and stays inside the profile.
        std::os::unix::fs::symlink(".credentials.json", profile.join("local"))
            .expect("a relative link inside the profile");
        // Does not dangle because there is nothing to bind: the target is gone.
        std::os::unix::fs::symlink(shared.join("gone"), profile.join("gone"))
            .expect("a dangling-target link");

        SymlinkedProfile {
            profile,
            shared_agents,
        }
    }

    fn bound_mount_for(profile: &Path) -> ClaudeProfileMount {
        ClaudeProfileMount::Bound {
            name: "bear".to_owned(),
            source: profile.to_path_buf(),
            profiles_root: profile.parent().map(Path::to_path_buf),
            home: None,
        }
    }

    #[test]
    fn a_dangling_top_level_symlink_gets_its_own_readonly_mount() {
        let scene = Scene::new();
        let fixture = a_profile_with_dangling_symlinks(&scene);

        let args = bound_mount_for(&fixture.profile).up_args(true);

        let expected = format!(
            "type=bind,source={},target={}/agents,readonly",
            fixture.shared_agents.display(),
            provision::CLAUDE_CONFIG_TARGET,
        );
        assert!(
            args.contains(&expected),
            "expected an agents mount in {args:?}"
        );
    }

    #[test]
    fn a_relative_symlink_that_stays_inside_the_profile_emits_nothing() {
        let scene = Scene::new();
        let fixture = a_profile_with_dangling_symlinks(&scene);

        let args = bound_mount_for(&fixture.profile).up_args(true);

        assert!(
            !args.iter().any(|arg| arg.contains("/local,")),
            "a relative in-profile link must not get its own mount: {args:?}"
        );
    }

    #[test]
    fn a_symlink_whose_target_is_missing_on_the_host_emits_nothing() {
        let scene = Scene::new();
        let fixture = a_profile_with_dangling_symlinks(&scene);

        let args = bound_mount_for(&fixture.profile).up_args(true);

        assert!(
            !args.iter().any(|arg| arg.contains("/gone,")),
            "binding a missing source fails the whole devpod launch: {args:?}"
        );
    }

    #[test]
    fn a_real_file_in_the_profile_emits_nothing() {
        let scene = Scene::new();
        let fixture = a_profile_with_dangling_symlinks(&scene);

        let args = bound_mount_for(&fixture.profile).up_args(true);

        assert!(
            !args.iter().any(|arg| arg.contains(".credentials.json,")),
            ".credentials.json is a real file the parent bind already carries: {args:?}"
        );
    }

    #[test]
    fn the_parent_profile_mount_lands_before_any_symlink_mount() {
        // Order, not membership: nested binds apply in the order they are given,
        // so a per-link mount only works landing after the parent mount that put
        // the dangling link there in the first place.
        let scene = Scene::new();
        let fixture = a_profile_with_dangling_symlinks(&scene);

        let args = bound_mount_for(&fixture.profile).up_args(true);

        let parent_index = args
            .iter()
            .position(|arg| arg == "--mount")
            .expect("the parent mount flag");
        let parent_value = &args[parent_index + 1];
        assert!(
            !parent_value.contains("readonly"),
            "the parent bind must stay writable for credential refresh: {parent_value}"
        );

        let first_link_index = args
            .iter()
            .position(|arg| arg.contains("readonly"))
            .expect("at least one dangling link in this fixture");
        assert!(
            first_link_index > parent_index,
            "the parent mount ({parent_index}) must precede every link mount \
             (first at {first_link_index}): {args:?}"
        );
    }

    #[test]
    fn the_credential_mount_is_never_readonly() {
        // devlaunch's D2: excluding a symlinked `.credentials.json` by name
        // used to leave the parent bind carrying a dangling link -- nothing on
        // the host was mounted at that position, so `claude` found no
        // credential and prompted for a fresh login while the launch notice
        // still claimed a bound account. Binding it like any other escaping
        // link, but read-write, is what keeps refresh-in-place working when
        // the credential itself is the thing that escapes. A profile where
        // the credential *is* a top-level symlink pointing outside the
        // profile is the shape that exercises this: it must get its own bind,
        // and that bind must never be `readonly`.
        let scene = Scene::new();
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");
        std::fs::write(shared.join(".credentials.json"), "{}").expect("the real credential");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::os::unix::fs::symlink(
            shared.join(".credentials.json"),
            profile.join(".credentials.json"),
        )
        .expect("a credential symlink pointing outside the profile");

        let args = bound_mount_for(&profile).up_args(true);

        let mut ever = false;
        for arg in &args {
            if arg.contains(".credentials.json") && arg.starts_with("type=bind") {
                ever = true;
                assert!(
                    !arg.contains("readonly"),
                    "the credential mount must stay writable for refresh: {arg}"
                );
                assert!(
                    arg.contains(&format!(
                        "source={}",
                        shared.join(".credentials.json").display()
                    )),
                    "the credential bind must point at its resolved target: {arg}"
                );
            }
        }
        assert!(
            ever,
            "a symlinked credential must get its own read-write bind rather than being \
             left to a now-dangling parent mount: {args:?}"
        );
    }

    #[test]
    fn a_symlinked_profile_emits_no_extra_mounts_when_this_up_creates_no_container() {
        // `up_args`' pairing invariant is one decision gating everything a bound
        // profile emits, and that must include the per-link mounts: emitting them
        // on a restart that lands no new container would name a bind devpod is
        // never asked to make.
        let scene = Scene::new();
        let fixture = a_profile_with_dangling_symlinks(&scene);

        let args = bound_mount_for(&fixture.profile).up_args(false);

        assert_eq!(args, Vec::<String>::new());
    }

    #[test]
    fn a_link_name_carrying_devpods_mount_separators_is_refused_rather_than_bound() {
        // devpod's `--mount` parser splits on `,` and cuts on `=` with
        // last-occurrence-wins, so a top-level entry named e.g.
        // `agents,source=oops` would let the injected `source=` token win over
        // the real one and rewrite this bind's own source -- a POSIX filename
        // cannot itself contain `/`, but neither the parser's confusion nor the
        // harm depends on one; the value after `source=` need only be a path
        // *devpod* goes on to resolve, and a real filesystem accepts a comma
        // and an equals sign in a filename just as readily as letters. There
        // is no legitimate use for such a name, so it must be skipped rather
        // than escaped.
        let scene = Scene::new();
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&shared, profile.join("agents,source=oops"))
            .expect("the injection-shaped link");

        let args = bound_mount_for(&profile).up_args(true);

        assert!(
            !args.iter().any(|arg| arg.contains("source=oops")),
            "an injected source token must never reach devpod's argv: {args:?}"
        );
    }

    #[test]
    fn a_shared_tree_path_containing_a_comma_is_refused_rather_than_truncated() {
        // The same parser cuts the mount spec on every `,`, so a resolved
        // target whose own path contains one truncates the source and passes
        // a stray token through to docker rather than the path anyone meant.
        let scene = Scene::new();
        let shared = scene.dir.path().join("shared,instructions");
        std::fs::create_dir_all(&shared).expect("the comma-bearing shared directory");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&shared, profile.join("agents")).expect("the link");

        let args = bound_mount_for(&profile).up_args(true);

        assert!(
            !args.iter().any(|arg| arg.contains("shared,instructions")),
            "a comma-bearing path must never be interpolated unescaped: {args:?}"
        );
    }

    #[test]
    fn a_non_utf8_link_name_is_refused_rather_than_replaced() {
        // `to_string_lossy` would turn a non-UTF-8 name into one carrying
        // U+FFFD, which then no longer names the entry it came from -- so with
        // D1's validation in place it is natural to skip such a name outright
        // rather than mint a mount for a name that does not really exist.
        use std::os::unix::ffi::OsStrExt;

        let scene = Scene::new();
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        let bad_name = std::ffi::OsStr::from_bytes(b"agents-\xff\xfe");
        std::os::unix::fs::symlink(&shared, profile.join(bad_name)).expect("the odd-named link");

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, profile.parent(), None);

        assert!(
            binds.is_empty(),
            "a non-UTF-8 name must not produce a bind: {binds:?}"
        );
    }

    #[test]
    fn a_symlink_to_a_socket_is_refused() {
        // Sockets, devices and FIFOs have no legitimate use bound in here --
        // only "exists" gated this before, and that let anything through.
        let scene = Scene::new();
        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");

        let socket_path = scene.dir.path().join("odd.sock");
        let _listener =
            std::os::unix::net::UnixListener::bind(&socket_path).expect("a unix socket");
        std::os::unix::fs::symlink(&socket_path, profile.join("agents"))
            .expect("a link to the socket");

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, profile.parent(), None);

        assert!(
            binds.is_empty(),
            "a socket must never be bound in: {binds:?}"
        );
    }

    #[test]
    fn a_symlink_to_the_filesystem_root_is_refused() {
        let scene = Scene::new();
        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink("/", profile.join("agents")).expect("a link to root");

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, profile.parent(), None);

        assert!(
            binds.is_empty(),
            "a link to `/` must never be bound in: {binds:?}"
        );
    }

    #[test]
    fn with_a_root_that_does_not_resolve_a_link_to_root_is_still_refused_by_ancestor_of_profile() {
        // D1(a): `a_symlink_to_the_filesystem_root_is_refused` above passes the
        // profile's own parent as `profiles_root`, so its `/` link is caught by
        // `ancestor_of_root` -- every path `starts_with("/")`, so `/` is always
        // an ancestor of a root that resolves -- not by `ancestor_of_profile`.
        // Deleting `ancestor_of_profile` from the `catastrophic` disjunction
        // leaves that test green. Passing `None` outright would not isolate
        // the check either: a `None` `profiles_root` hits the fail-closed
        // early return above the walk and never reaches `catastrophic` at
        // all. So this passes a `Some` root that does not exist (the ordinary
        // `--claude-profile default` state), which reaches the walk with
        // `resolved_root` left `None` -- `ancestor_of_root` and
        // `sibling_profile` (both `is_some_and` on `resolved_root`) cannot
        // fire, and only `ancestor_of_profile` stands between a `/` link and
        // a container walking the whole host filesystem.
        let scene = Scene::new();
        let profile = scene.dir.path().join("dot-claude");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink("/", profile.join("agents")).expect("a link to root");

        let nonexistent_root = scene.dir.path().join("claude-profiles");
        assert!(
            !nonexistent_root.exists(),
            "the profiles root must genuinely not exist for this scenario"
        );

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, Some(&nonexistent_root), None);

        assert!(
            binds.is_empty(),
            "a link to `/` must never be bound in, even with no resolved profiles root: \
             {binds:?}"
        );
    }

    #[test]
    fn with_a_root_that_does_not_resolve_a_link_to_the_profiles_own_ancestor_is_still_refused() {
        // D1(a): the profile's own ancestor, distinct from both `/` and the
        // profiles root -- which is `Some` but does not resolve here, same as
        // the previous test, so this reaches the walk rather than the
        // fail-closed early return. Only `ancestor_of_profile` can catch it:
        // `ancestor_of_root` and `sibling_profile` are both skipped when
        // `resolved_root` is `None`.
        let scene = Scene::new();
        let grandparent = scene.dir.path().join("srv");
        let profile = grandparent.join("claude").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&grandparent, profile.join("agents"))
            .expect("a link to an ancestor of the profile itself");

        let nonexistent_root = scene.dir.path().join("claude-profiles");
        assert!(
            !nonexistent_root.exists(),
            "the profiles root must genuinely not exist for this scenario"
        );

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, Some(&nonexistent_root), None);

        assert!(
            binds.is_empty(),
            "a link to an ancestor of the profile itself must never be bound in: {binds:?}"
        );
    }

    #[test]
    fn a_link_to_home_is_refused_even_when_the_profile_sits_outside_home() {
        // D1(b): the confirmed security regression. The profile lives outside
        // `$HOME` (an operator-set `CLAUDE_CONFIG_DIR`, stood in for here by a
        // directory beside the scene's stand-in `$HOME` rather than under it)
        // and the profiles root is `Some` but does not resolve (the ordinary
        // state for a host that has never made a named profile), so neither
        // `ancestor_of_profile` (the profile is not under `$HOME`) nor
        // `ancestor_of_root`/`sibling_profile` (no resolved root) can catch a
        // top-level link straight to `$HOME`. Only `ancestor_of_home`, fed by
        // the `home` parameter threaded in for exactly this, stands here.
        // Before that threading this call returned a bind for this same
        // input -- the whole of `$HOME` mounted read-only into the container.
        let scene = Scene::new();
        let home = scene.dir.path().join("home");
        std::fs::create_dir_all(&home).expect("the stand-in $HOME");
        let profile = scene.dir.path().join("srv").join("claudecfg");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&home, profile.join("CLAUDE.md")).expect("a link to $HOME");

        let nonexistent_root = home.join(".claude-profiles");
        assert!(
            !nonexistent_root.exists(),
            "the profiles root must genuinely not exist for this scenario"
        );

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, Some(&nonexistent_root), Some(&home));

        assert!(
            binds.is_empty(),
            "a link to $HOME must never be bound in, even when the profile sits outside \
             $HOME and no profiles root resolves: {binds:?}"
        );
    }

    #[test]
    fn a_symlink_to_an_ancestor_of_the_profiles_root_is_refused() {
        // devlaunch's D1: the profile directory itself is a symlink to a real
        // directory in a *second, unrelated* tempdir
        // (`<profiles_root>/bear -> <elsewhere>/bear`), so the two trees share
        // no ancestor short of the filesystem root. A guard that re-derived
        // the profiles root from `canonicalize(profile)`'s parent would land
        // on `<elsewhere>`, which shares nothing with the real root -- so it
        // would never catch a link back to the real root's own parent
        // (`$HOME`, stood in for by the scene's own tempdir). Passing the
        // host's own `profiles_root` explicitly is what keeps the guard aimed
        // at the right directory regardless of where the profile itself
        // resolves to.
        let scene = Scene::new();
        let elsewhere = tempfile::tempdir().expect("a second, unrelated tempdir");
        let profiles_root = scene.dir.path().join("claude-profiles");
        std::fs::create_dir_all(&profiles_root).expect("the profiles root");
        let real_profile = elsewhere.path().join("bear");
        std::fs::create_dir_all(&real_profile).expect("the real profile directory");
        std::fs::write(real_profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(scene.dir.path(), real_profile.join("agents"))
            .expect("a link to an ancestor of the profiles root");
        let profile = profiles_root.join("bear");
        std::os::unix::fs::symlink(&real_profile, &profile)
            .expect("the profile directory itself, symlinked out of the profiles root");

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, Some(&profiles_root), None);

        assert!(
            binds.is_empty(),
            "a link to an ancestor of the profiles root must never be bound in: {binds:?}"
        );
    }

    #[test]
    fn a_symlink_to_the_profiles_root_itself_is_refused() {
        // devlaunch's D1, as above: the profile directory is a symlink into a
        // second, unrelated tempdir, so only the host's own `profiles_root`
        // (passed explicitly) still names the real root once the profile is
        // canonicalized somewhere else entirely.
        let scene = Scene::new();
        let elsewhere = tempfile::tempdir().expect("a second, unrelated tempdir");
        let profiles_root = scene.dir.path().join("claude-profiles");
        std::fs::create_dir_all(&profiles_root).expect("the profiles root");
        let real_profile = elsewhere.path().join("bear");
        std::fs::create_dir_all(&real_profile).expect("the real profile directory");
        std::fs::write(real_profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&profiles_root, real_profile.join("agents"))
            .expect("a link to the profiles root itself, which would expose every profile");
        let profile = profiles_root.join("bear");
        std::os::unix::fs::symlink(&real_profile, &profile)
            .expect("the profile directory itself, symlinked out of the profiles root");

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, Some(&profiles_root), None);

        assert!(
            binds.is_empty(),
            "a link to the profiles root itself must never be bound in: {binds:?}"
        );
    }

    #[test]
    fn a_symlink_to_a_sibling_profile_is_refused_but_a_dot_dir_under_the_root_is_not() {
        // The threat the old ancestor-only check missed entirely: a top-level
        // link shaped like `<root>/bear/otter -> <root>/otter` resolves to a
        // DESCENDANT of the profiles root, not an ancestor of it, so
        // `root.starts_with(&resolved)` alone never catches it. Left
        // unguarded, this profile ("bear") would come out binding a
        // different account's own profile directory -- credential included
        // -- into the container read-only. `otter` is a real profile with
        // its own `.credentials.json`, not a stand-in, so this pins the
        // exact scenario the sibling-profile hole exposes.
        //
        // Both halves are asserted in the same fixture so an over-broad fix
        // -- refusing everything under the root, sibling or not -- fails
        // this test as loudly as no fix at all: `.shared` is a dot-directory
        // under the root, which `ProfileName::parse` refuses outright, so by
        // this tree's own rule it can never be mistaken for another
        // account's profile. It is the shared-instructions layout a real
        // profile legitimately uses, and it must still be bound.
        let scene = Scene::new();
        let profiles_root = scene.dir.path().join("claude-profiles");
        std::fs::create_dir_all(&profiles_root).expect("the profiles root");

        let otter = profiles_root.join("otter");
        std::fs::create_dir_all(&otter).expect("the sibling profile directory");
        std::fs::write(otter.join(".credentials.json"), "{\"otter\":true}")
            .expect("the sibling's own credential");

        let shared = profiles_root.join(".shared");
        std::fs::create_dir_all(shared.join("agents")).expect("the shared instructions tree");

        let profile = profiles_root.join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{\"bear\":true}")
            .expect("this profile's own credential");
        std::os::unix::fs::symlink(&otter, profile.join("otter"))
            .expect("a top-level link straight to the sibling profile");
        std::os::unix::fs::symlink(shared.join("agents"), profile.join("agents"))
            .expect("a top-level link to the dot-directory's shared instructions");

        let (binds, _capped, _refused) =
            resolve_dangling_symlink_binds(&profile, Some(&profiles_root), None);

        assert!(
            !binds.iter().any(|bind| bind.name == "otter"),
            "a link to a sibling profile must never be bound in: {binds:?}"
        );
        assert!(
            binds
                .iter()
                .any(|bind| bind.name == "agents" && bind.readonly),
            "a link to a dot-directory under the root must still be bound: {binds:?}"
        );
    }

    #[test]
    fn with_no_profiles_root_known_every_escaping_link_is_refused() {
        // The guard fails CLOSED when it cannot see the profiles root,
        // rather than falling open the way `is_some_and` on an absent root
        // used to -- an ordinary escaping link (the shared-instructions
        // pattern every real profile uses) must still come out refused, not
        // waved through for lack of a root to check it against.
        let scene = Scene::new();
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&shared, profile.join("agents"))
            .expect("an ordinary escaping link");

        let (binds, capped, refused) = resolve_dangling_symlink_binds(&profile, None, None);

        assert!(
            binds.is_empty(),
            "with no profiles root known, nothing may be bound in: {binds:?}"
        );
        assert!(!capped, "refusing for lack of a root is not the cap firing");
        assert!(
            refused,
            "refusing for lack of a root must be reported, not read back the same as \
             'nothing to bind'"
        );
    }

    #[test]
    fn a_profiles_root_that_does_not_exist_still_binds_an_escaping_link() {
        // The confirmed defect: `Bound::profiles_root` is `Some` on nearly
        // every host (`xdg::claude_profiles_root` never checks the directory
        // exists), so it is `canonicalize` that fails, not the `Option`
        // itself -- and that used to be folded into the same fail-closed
        // refusal as a genuinely unknown root, silently dropping every extra
        // bind `--claude-profile default` needs on a host that has simply
        // never made a named profile. A root that does not exist yet must
        // still let an escaping link through, because there are no sibling
        // profiles under it to protect.
        let scene = Scene::new();
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");

        let profile = scene.dir.path().join("dot-claude");
        std::fs::create_dir_all(&profile)
            .expect("the profile directory (stands in for `~/.claude`)");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        std::os::unix::fs::symlink(&shared, profile.join("agents"))
            .expect("an ordinary escaping link");

        let nonexistent_root = scene.dir.path().join("claude-profiles");
        assert!(
            !nonexistent_root.exists(),
            "the profiles root must genuinely not exist for this scenario"
        );

        let (binds, capped, refused) =
            resolve_dangling_symlink_binds(&profile, Some(&nonexistent_root), None);

        assert!(
            binds
                .iter()
                .any(|bind| bind.name == "agents" && bind.readonly),
            "a nonexistent profiles root must not refuse an ordinary escaping link: {binds:?}"
        );
        assert!(!capped);
        assert!(
            !refused,
            "a configured root that simply does not exist yet is not the same refusal as \
             no root being known at all"
        );
    }

    #[test]
    fn past_the_cap_extra_links_are_left_out_and_the_cap_is_announced() {
        let scene = Scene::new();
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");

        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        for i in 0..MAX_DANGLING_SYMLINK_BINDS + 1 {
            let target = shared.join(format!("target-{i}"));
            std::fs::create_dir_all(&target).expect("a shared target");
            std::os::unix::fs::symlink(&target, profile.join(format!("link-{i:03}")))
                .expect("a link past the cap");
        }

        let (binds, capped, _refused) =
            resolve_dangling_symlink_binds(&profile, profile.parent(), None);

        assert_eq!(binds.len(), MAX_DANGLING_SYMLINK_BINDS);
        assert!(capped, "more links existed than the cap allows");
    }

    #[test]
    fn a_bound_profiles_extra_binds_are_named_in_the_notice() {
        // D2's actual defect: a mount the operator never sees. The notice must
        // carry every extra bind's resolved source path, not merely the
        // profile's own.
        let scene = Scene::new().naming_a_claude_profile("bear", true);
        let profile = scene
            .host
            .claude_profiles_root
            .clone()
            .unwrap()
            .join("bear");
        let shared = scene.dir.path().join("shared-claude-instructions");
        std::fs::create_dir_all(&shared).expect("the shared directory");
        std::os::unix::fs::symlink(&shared, profile.join("agents")).expect("the link");
        scene.runner.script(["devpod", "up"], Response::exited(0));

        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "myws",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        let bound = notices
            .iter()
            .find_map(|notice| match notice {
                LaunchNotice::ClaudeProfileBound { extra_binds, .. } => Some(extra_binds.clone()),
                _ => None,
            })
            .expect("a ClaudeProfileBound notice");
        assert_eq!(bound, vec![shared.clone()], "{notices:?}");
    }

    #[test]
    fn a_profile_directory_with_no_credential_binds_nothing() {
        // The launch survives, as it does for a pixi cache that could not be
        // made: a missing login costs the binding, and `resolve_token`'s own
        // refusal is what reports the name to the operator -- this type does not
        // get to fail a launch on its own.
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));
        let profile = scene.dir.path().join("claude-profiles").join("absent");

        let mut host = scene.host.clone();
        host.claude.profile = Some("absent".to_owned());

        let mount = ClaudeProfileMount::ensure(&host);
        assert_eq!(
            mount,
            ClaudeProfileMount::Missing {
                name: "absent".to_owned(),
                source: profile,
            }
        );
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[test]
    fn a_name_that_could_not_be_a_directory_binds_nothing() {
        // `ProfileName::parse` is the one gate on what a profile may be called,
        // and a path traversal reaching a `--mount` source is the reason it
        // exists. Refused here by asking it rather than by a second rule.
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));

        let mut host = scene.host.clone();
        host.claude.profile = Some("../../etc".to_owned());

        let mount = ClaudeProfileMount::ensure(&host);
        assert_eq!(
            mount,
            ClaudeProfileMount::NotAName {
                name: "../../etc".to_owned(),
            }
        );
        assert_eq!(mount.up_args(true), Vec::<String>::new());
    }

    #[test]
    fn a_bound_profile_reaches_the_up_argv_and_is_announced() {
        // Pinned end to end, the way the shared pixi cache is above: a flag added
        // at the `up_args` seam has to be added here too. Full equality, not
        // `contains`: membership cannot catch two flags emitted in the wrong
        // order or a flag whose value was lost, and the test's own name promised
        // "and is announced" while the body asked the notice nothing -- which is
        // how D2 (the notice fired on every `up`, not only on a create) got
        // through. The second half of this test is the "announced" it names.
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));
        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        scene.host.claude.profile = Some("bear".to_owned());

        let mount = ClaudeProfileMount::ensure(&scene.host);
        let args = up_args(
            &UpRequest::new("myws", Naming::Anonymous),
            &ContextOptions::default(),
            &PixiCache::NotADirectory {
                source: PathBuf::from("/nope"),
            },
            &mount,
            true,
            &[],
        );

        assert_eq!(
            args,
            vec![
                "up".to_owned(),
                "myws".to_owned(),
                "--ide".to_owned(),
                "none".to_owned(),
                "--mount".to_owned(),
                format!(
                    "type=bind,source={},target={}",
                    profile.display(),
                    provision::CLAUDE_CONFIG_TARGET
                ),
                "--workspace-env".to_owned(),
                format!("CLAUDE_CONFIG_DIR={}", provision::CLAUDE_CONFIG_TARGET),
            ]
        );

        // And the notice: only when this `up` is the one that creates the
        // container, which `Naming::Create` is what says.
        scene.runner.script(["devpod", "up"], Response::exited(0));
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            notices.contains(&LaunchNotice::ClaudeProfileBound {
                name: "bear".to_owned(),
                source: profile,
                extra_binds: Vec::new(),
                extra_binds_capped: false,
                extra_binds_refused: false,
                credential_bind: None,
            }),
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_profile_is_not_announced_bound_against_a_container_that_already_exists() {
        // devlaunch's D2: `devpod up` against a workspace it already knows never
        // creates anything, so a `--mount` cannot land -- `ClaudeProfileMount::ensure`
        // alone cannot see that, only `Naming::Known` here can. The claim
        // "is now the container's Claude configuration" must not be made.
        let scene = Scene::new().naming_a_claude_profile("bear", true);
        scene.runner.script(["devpod", "up"], Response::exited(0));

        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "myws",
            Naming::Known {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            !notices
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::ClaudeProfileBound { .. })),
            "{notices:?}"
        );
        assert!(
            notices.contains(&LaunchNotice::ClaudeProfileMountUnappliable {
                name: "bear".to_owned(),
            }),
            "{notices:?}"
        );
    }

    #[test]
    fn a_known_workspace_up_with_reuse_emits_neither_claude_flag() {
        // devlaunch's D3: the env half used to be composed independently of
        // `Naming`/`Rebuild`, so a `Naming::Known` `up` -- the everyday `dl <ws>`
        // against a container that already exists -- still passed
        // `--workspace-env CLAUDE_CONFIG_DIR=...` even though the sibling
        // `--mount` could not land. That silently repointed Claude Code's
        // configuration directory at nothing devpod bound. The governing
        // invariant this pins: the two flags land together or not at all.
        let mut scene = Scene::new();
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));
        let profile = scene.dir.path().join("claude-profiles").join("bear");
        std::fs::create_dir_all(&profile).expect("the profile directory");
        std::fs::write(profile.join(".credentials.json"), "{}").expect("a credential");
        scene.host.claude.profile = Some("bear".to_owned());
        scene.runner.script(["devpod", "up"], Response::exited(0));

        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "myws",
            Naming::Known {
                workspace_id: "myws",
            },
        );
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        assert!(
            !up.iter()
                .any(|arg| arg.contains(&profile.display().to_string())),
            "no --mount for the profile: {up:?}"
        );
        assert!(
            !up.iter().any(|arg| arg.contains(&format!(
                "CLAUDE_CONFIG_DIR={}",
                provision::CLAUDE_CONFIG_TARGET
            ))),
            "the env half must not land without the mount half: {up:?}"
        );
    }

    #[test]
    fn a_recreate_binds_the_profile_even_though_naming_carries_no_id() {
        // devlaunch's D2-B: `--recreate`/`--reset` rebuild the container even
        // against a `Naming::Known` workspace (no `--id`, because devpod already
        // knows it) -- so the mount *does* land, but the old gate read only
        // `Naming::Create` and missed `request.rebuild` entirely. That told the
        // operator `ClaudeProfileMountUnappliable`, whose own text says "a
        // `recreate` is what binds it", on the very call that just recreated it
        // -- and never said `ClaudeProfileBound` for a recreate at all.
        let scene = Scene::new().naming_a_claude_profile("bear", true);
        let profile = scene.dir.path().join("claude-profiles").join("bear");
        scene.runner.script(["devpod", "up"], Response::exited(0));

        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "myws",
            Naming::Known {
                workspace_id: "myws",
            },
        )
        .with_rebuild(Rebuild::Recreate);
        let mut notices = Vec::new();

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut notices,
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert!(
            notices.contains(&LaunchNotice::ClaudeProfileBound {
                name: "bear".to_owned(),
                source: profile.clone(),
                extra_binds: Vec::new(),
                extra_binds_capped: false,
                extra_binds_refused: false,
                credential_bind: None,
            }),
            "{notices:?}"
        );
        assert!(
            !notices
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::ClaudeProfileMountUnappliable { .. })),
            "{notices:?}"
        );
        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        assert!(
            up.iter()
                .any(|arg| arg.contains(&format!("type=bind,source={}", profile.display()))),
            "no --mount for the profile's source path: {up:?}"
        );
        assert!(
            up.iter().any(|arg| arg
                == &format!("CLAUDE_CONFIG_DIR={}", provision::CLAUDE_CONFIG_TARGET)),
            "no CLAUDE_CONFIG_DIR pointed at the mount target: {up:?}"
        );
    }

    #[test]
    fn a_second_creatable_launch_does_not_claim_a_mount_landed_against_an_existing_container() {
        // devlaunch's D2-A: `Plan::Creatable` used to become `Placement::Creating`
        // unconditionally, asking devpod nothing -- so a *second*
        // `dl <path> --claude-profile x` against a container the first call
        // already created still carried `Naming::Create`, and the notice claimed
        // a bind that could not land into a container that already exists.
        // `Launch::place_creatable` asks devpod `status` for this route's guessed
        // id now, but only because a profile was actually requested here.
        let workspace_id = "a-project";
        let scene = Scene::new()
            .with_stopped(workspace_id)
            .naming_a_claude_profile("bear", true);
        scene.runner.script(["devpod", "up"], Response::exited(0));

        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let path = format!("/tmp/{workspace_id}");
        let launched = launch.run(&path, &LaunchVerb::Attach { command: None }, None);

        assert!(launched.is_ok(), "{launched:?}");
        drop(launch);
        assert!(
            !parts
                .said
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::ClaudeProfileBound { .. })),
            "{:?}",
            parts.said
        );
        assert!(
            parts
                .said
                .contains(&LaunchNotice::ClaudeProfileMountUnappliable {
                    name: "bear".to_owned(),
                }),
            "{:?}",
            parts.said
        );
    }

    // ----------------------------------------------- devpod's context options

    #[test]
    fn the_options_are_asked_for_once_and_then_read_from_disk() {
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "context", "options"],
            Response::stdout(r#"{"DOTFILES_URL": {"value": "https://example/dots"}}"#),
        );
        let cache = scene.host.context_options_cache();

        let first = context_options(&scene.runner, &cache, None, SystemTime::now());
        let second = context_options(&scene.runner, &cache, None, SystemTime::now());

        assert_eq!(first.dotfiles_url(), Some("https://example/dots"));
        assert_eq!(second, first);
        assert_eq!(
            scene
                .devpod_commands()
                .iter()
                .filter(|argv| argv.first().map(String::as_str) == Some("context"))
                .count(),
            1
        );
    }

    #[test]
    fn a_cache_older_than_the_ttl_is_asked_again() {
        let scene = Scene::new();
        let cache = scene.host.context_options_cache();
        std::fs::write(&cache, r#"{"DOTFILES_URL":"https://stale/dots"}"#).expect("a cache");

        let options = context_options(
            &scene.runner,
            &cache,
            None,
            SystemTime::now() + CONTEXT_OPTIONS_TTL + Duration::from_secs(1),
        );

        assert_eq!(options, ContextOptions::default());
        assert_eq!(
            scene.devpod_heads(),
            vec![vec!["context".to_owned(), "options".to_owned()]]
        );
    }

    #[test]
    fn a_cache_older_than_devpods_own_config_is_stale_whatever_its_age() {
        // These options are *per context*, and this is one cache file, so
        // `devpod context use <other>` would otherwise feed the previous
        // context's dotfiles settings to `devpod up` for up to an hour.
        let scene = Scene::new();
        let cache = scene.host.context_options_cache();
        std::fs::write(&cache, r#"{"DOTFILES_URL":"https://stale/dots"}"#).expect("a cache");
        // Aged by hand rather than by sleeping: two writes in one millisecond can
        // land on one filesystem timestamp, and what this pins is the comparison.
        aged(&cache, Duration::from_secs(10));
        let config = scene.host.devpod_config().expect("a devpod home");
        std::fs::create_dir_all(config.parent().expect("a parent")).expect("devpod's home");
        std::fs::write(&config, "contexts: {}\n").expect("devpod's config");

        let options = context_options(&scene.runner, &cache, Some(&config), SystemTime::now());

        assert_eq!(options, ContextOptions::default());
        assert_eq!(
            scene.devpod_heads(),
            vec![vec!["context".to_owned(), "options".to_owned()]]
        );
    }

    #[test]
    fn no_config_file_to_disagree_with_leaves_the_ttl_as_the_whole_test() {
        let scene = Scene::new();
        let cache = scene.host.context_options_cache();
        std::fs::write(&cache, r#"{"DOTFILES_URL":"https://cached/dots"}"#).expect("a cache");

        let options = context_options(
            &scene.runner,
            &cache,
            Some(&scene.cache_dir().join("no-such-config.yaml")),
            SystemTime::now(),
        );

        assert_eq!(options.dotfiles_url(), Some("https://cached/dots"));
        assert_eq!(scene.devpod_commands(), Vec::<Vec<String>>::new());
    }

    #[test]
    fn a_cache_that_is_not_a_map_of_strings_reads_as_no_cache_at_all() {
        // Divergence from Python, which keeps whatever the values are: a
        // hand-edited cache holding a number would otherwise reach a `devpod up`
        // flag. Parse-don't-validate at the boundary.
        let scene = Scene::new();
        let cache = scene.host.context_options_cache();
        for junk in ["not json", "[]", r#"{"DOTFILES_URL": 7}"#] {
            std::fs::write(&cache, junk).expect("a cache");
            scene.runner.forget_calls();

            let options = context_options(&scene.runner, &cache, None, SystemTime::now());

            assert_eq!(options, ContextOptions::default(), "{junk:?}");
            assert_eq!(
                scene.devpod_heads(),
                vec![vec!["context".to_owned(), "options".to_owned()]],
                "{junk:?}"
            );
        }
    }

    #[test]
    fn only_an_answer_devpod_gave_is_cached() {
        // A failed or unreadable read costs nothing worse than the uncached
        // behaviour: the empty set, asked again next time.
        let scene = Scene::new();
        scene.runner.script(
            ["devpod", "context", "options"],
            Response::failed(1, "no context\n"),
        );
        let cache = scene.host.context_options_cache();

        let options = context_options(&scene.runner, &cache, None, SystemTime::now());

        assert_eq!(options, ContextOptions::default());
        assert!(!cache.exists(), "nothing was remembered");
    }

    // ----------------------------------------------------- the remote payload

    #[test]
    fn a_command_is_wrapped_for_a_login_shell() {
        // devpod runs `--command` under a non-login, non-interactive `bash -c`,
        // which sources neither ~/.profile nor ~/.bashrc.
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["echo", "hi"]),
            ZellijWrap::Off,
            CodexLogin::Off,
        )
        .expect("quotable");

        assert_eq!(payload.as_str(), "bash -lc 'echo hi'");
    }

    #[test]
    fn a_quoted_prompt_reaches_the_agent_intact() {
        // `dla repo fix the bug` becomes one quoted argument; it must stay one.
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["claude", "fix the bug"]),
            ZellijWrap::Off,
            CodexLogin::Off,
        )
        .expect("quotable");

        assert_eq!(
            payload.as_str(),
            r#"bash -lc 'claude '"'"'fix the bug'"'"''"#
        );
    }

    #[test]
    fn the_zellij_wrap_ensures_a_session_beside_the_command() {
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["echo", "hi"]),
            ZellijWrap::Beside,
            CodexLogin::Off,
        )
        .expect("quotable");

        assert_eq!(
            payload.as_str(),
            "bash -lc 'zellij attach -b devlaunch >/dev/null 2>&1 || true; echo hi'"
        );
    }

    /// The login is a prefix on the one agent that needs it, and on nothing else.
    #[test]
    fn only_a_codex_payload_carries_a_login() {
        let codex = RemotePayload::wrap(
            &RemoteCommand::argv(&["codex", "--yolo"]),
            ZellijWrap::Off,
            CodexLogin::from_agent(Some("codex")),
        )
        .expect("quotable");
        // The write, the guard that keeps it off somebody else's login, and the
        // command it precedes. Asserted by part rather than as one string: the
        // payload is a shell block, and a test that pinned it whole would fail on
        // every reformatting without saying anything about behaviour.
        for part in [
            crate::clients::codex::AUTH_VAR,
            crate::clients::codex::AUTH_FILENAME,
            crate::clients::codex::REDACTED_REFRESH,
            "umask 077",
            "; codex --yolo",
        ] {
            assert!(codex.as_str().contains(part), "{part}: {codex:?}");
        }

        for other in [None, Some("claude"), Some("gemini")] {
            let payload = RemotePayload::wrap(
                &RemoteCommand::argv(&["claude"]),
                ZellijWrap::Off,
                CodexLogin::from_agent(other),
            )
            .expect("quotable");
            assert_eq!(payload.as_str(), "bash -lc claude", "{other:?}");
        }
    }

    /// What the payload exits with must be the command's status and never the
    /// write's, which is why the two are joined by `;` and not `&&`. The same rule
    /// `with_zellij_session` keeps, and the reason `dl <ws> -- codex` can be trusted
    /// in a script.
    #[test]
    fn a_failed_write_does_not_become_the_commands_status() {
        let payload = with_codex_login("codex --yolo", CodexLogin::Before);
        assert!(payload.ends_with("; codex --yolo"), "{payload}");
        assert!(
            payload.contains(">/dev/null 2>&1; codex --yolo"),
            "{payload}"
        );
    }

    /// The credential reaches the container in the environment and must not be
    /// interpolated into a command line, where another user on the host could read
    /// it out of the argv. `printenv` on the variable is what keeps that true.
    #[test]
    fn the_write_names_the_variable_and_never_a_value() {
        let payload = with_codex_login("codex", CodexLogin::Before);
        let var = crate::clients::codex::AUTH_VAR;
        assert!(
            payload.contains(&format!("printf %s \"${var}\"")),
            "{payload}"
        );
    }

    /// A launch with nothing to forward must not write an empty file over a login
    /// somebody made inside the workspace, so the write is guarded on the variable
    /// being set as well as on whose file is there.
    #[test]
    fn a_launch_with_no_credential_writes_nothing() {
        let payload = with_codex_login("codex", CodexLogin::Before);
        let var = crate::clients::codex::AUTH_VAR;
        assert!(
            payload.contains(&format!("[ -n \"${{{var}:-}}\" ]")),
            "{payload}"
        );
    }

    /// A login made in the workspace by hand is left alone: the file dl writes is
    /// marked by its empty refresh token, and only that file or no file is replaced.
    #[test]
    fn a_login_made_inside_the_workspace_is_not_overwritten() {
        let payload = with_codex_login("codex", CodexLogin::Before);
        let mark = crate::clients::codex::REDACTED_REFRESH;
        assert!(payload.contains(&format!("grep -qF '{mark}'")), "{payload}");
        assert!(payload.contains("[ ! -e "), "{payload}");
    }

    /// A codex launch in a zellij-wrapped session gets both, in the order they have
    /// to run in: the login is in place, then the session exists, then the command.
    #[test]
    fn a_codex_launch_beside_zellij_gets_both_prefixes_in_order() {
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["codex"]),
            ZellijWrap::Beside,
            CodexLogin::Before,
        )
        .expect("quotable");
        let line = payload.as_str();
        let login = line
            .find(crate::clients::codex::AUTH_FILENAME)
            .expect("a login");
        let zellij = line.find("zellij attach").expect("a session");
        assert!(login < zellij, "{line}");
    }

    #[test]
    fn the_stage_and_the_login_agree_on_which_launches_are_codex() {
        // Two derivations of one fact, so a launch cannot be given a codex that is
        // never logged in, or a login with no codex to receive it.
        for agent in [None, Some("claude"), Some("codex"), Some("gemini")] {
            let installs = matches!(
                crate::flows::provision::CodexSwitch::for_agent(agent),
                crate::flows::provision::CodexSwitch::Install
            );
            let logs_in = matches!(CodexLogin::from_agent(agent), CodexLogin::Before);
            assert_eq!(installs, logs_in, "{agent:?}");
        }
    }

    #[test]
    fn the_zellij_switch_reads_the_same_denials_as_the_others() {
        // A variable exported empty is what an unset variable looks like to a
        // shell that mentions it, and `=0` is what someone who once turned it on
        // writes to turn it back off.
        //
        // The values are the literal
        // `provision::tests::the_wrap_and_the_stage_read_one_signal` walks, imported
        // rather than repeated so the two tests cannot come to walk different lists:
        // this pins what the wrap reads, that pins that the stage reads the same.
        for denial in crate::flows::provision::ZELLIJ_DENIALS {
            let host = Host {
                zellij: Some(denial.to_owned()),
                ..Host::default()
            };
            assert_eq!(ZellijWrap::from_host(&host), ZellijWrap::Off, "{denial:?}");
        }
        for consent in crate::flows::provision::ZELLIJ_CONSENTS {
            let host = Host {
                zellij: Some(consent.to_owned()),
                ..Host::default()
            };
            assert_eq!(
                ZellijWrap::from_host(&host),
                ZellijWrap::Beside,
                "{consent:?}"
            );
        }
        assert_eq!(ZellijWrap::from_host(&Host::default()), ZellijWrap::Off);
    }

    // ---------------------------------------------------- the terminal title

    /// A host with a terminal on stderr and no opinion about titles.
    fn titling() -> Host {
        Host {
            stderr_tty: true,
            ..Host::default()
        }
    }

    #[test]
    fn the_terminal_is_named_after_the_workspace_with_osc_2() {
        // OSC 2 and BEL-terminated, which is the pair every multiplexer in scope
        // reads: zellij and tmux take it as the pane title, a bare terminal as the
        // window title. The id and nothing else -- no `dl ` prefix, because a tab
        // bar's columns are the scarce thing being spent here.
        let title = TerminalTitle::from_host(&titling(), "devlaunch-main-3j1t");

        assert_eq!(title.osc(), Some("\x1b]2;devlaunch-main-3j1t\x07"));
    }

    #[test]
    fn no_terminal_on_stderr_means_no_title() {
        // The guard is stderr and not stdout because stderr is the stream written
        // to. `dl <ws> -- make test > log` keeps its terminal and still gets named;
        // a run whose stderr is a pipe would only be writing escapes into somebody
        // else's capture.
        let piped = Host {
            stderr_tty: false,
            ..Host::default()
        };

        assert_eq!(
            TerminalTitle::from_host(&piped, "devlaunch-main-3j1t"),
            TerminalTitle::Off
        );
    }

    #[test]
    fn the_title_switch_reads_the_same_denials_as_the_others() {
        // A "no" variable, so consent is the default and this is the only one of
        // the family whose *absence* means on. The vocabulary is still shared:
        // `DEVLAUNCH_NO_TITLE=0` is what somebody who once turned it off writes to
        // turn it back on.
        for denial in ["", "0", "false", "no", "FALSE", " no "] {
            let host = Host {
                no_title: Some(denial.to_owned()),
                ..titling()
            };
            assert!(host_titles(&host), "{denial:?}");
        }
        for consent in ["1", "yes", "true"] {
            let host = Host {
                no_title: Some(consent.to_owned()),
                ..titling()
            };
            assert!(!host_titles(&host), "{consent:?}");
        }
        assert!(host_titles(&titling()), "unset names the terminal");
    }

    /// Whether this host would write a title at all.
    fn host_titles(host: &Host) -> bool {
        TerminalTitle::from_host(host, "devlaunch-main-3j1t")
            .osc()
            .is_some()
    }

    #[test]
    fn a_spec_cannot_smuggle_a_second_escape_into_the_title() {
        // `Plan::Existing` carries the raw spec through unvalidated -- devpod is
        // what eventually refuses a name it does not have -- and the title is
        // written before the session that would do the refusing. So the controls
        // come out here, or a `dl $'x\x1b]2;...'` writes its own title after dl's.
        let title = TerminalTitle::from_host(&titling(), "ws\x1b]2;pwned\x07x\nrest");

        assert_eq!(title.osc(), Some("\x1b]2;ws]2;pwnedxrest\x07"));
        // DEL and the 8-bit String Terminator, the other two ways to end an OSC.
        // `char::is_control` is the Cc category and covers both, which is why the
        // filter does not name them.
        assert_eq!(
            TerminalTitle::from_host(&titling(), "ws\x7fx\u{9c}y").osc(),
            Some("\x1b]2;wsxy\x07")
        );
    }

    #[test]
    fn a_name_cannot_smuggle_a_command_into_the_prompt_that_repaints_it() {
        // The container half of the title is assigned into `PS1`, and bash expands
        // `PS1` again at every prompt -- `promptvars`, on by default -- so quoting
        // the assignment makes the name text only until the first prompt renders it.
        // `$`, a backtick and a backslash are what that render acts on, and the two
        // arms that title after a bare devpod name or a path leaf never had them
        // refused. A derived id holds none of the three, so nothing legitimate is
        // lost by dropping them at the same boundary the controls go.
        assert_eq!(
            sanitize_title("ws$(id)`id`\\u"),
            Some("ws(id)idu".to_owned())
        );
        // The whole point: what survives cannot be re-read as an instruction.
        let filtered = sanitize_title("$(touch /tmp/pwned)").expect("a title");
        assert!(!filtered.contains(['$', '`', '\\']), "{filtered}");
    }

    #[test]
    fn a_name_that_is_nothing_but_controls_is_no_title_at_all() {
        // Sanitising down to the empty string must not write `ESC ] 2 ; BEL`, which
        // would blank the terminal's name rather than leave it alone.
        assert_eq!(
            TerminalTitle::from_host(&titling(), "\x1b\x07 \n"),
            TerminalTitle::Off
        );
    }

    // ------------------------------------------------------- the herdr tab

    #[test]
    fn a_herdr_pane_gets_its_tab_named_as_well_as_its_title() {
        // Measured on a live herdr 0.8.2: `dl rocker@nb1` in a herdr pane left the
        // pane's `terminal_title` reading `rocker@nb1` -- the OSC arrived, intact --
        // while `herdr tab list` still reported that tab's label as `4`. A tab label
        // is a field of its own (`custom_name` in herdr's session.json), and no
        // escape sequence addresses it; `herdr tab rename` is the only thing that
        // does. So the escape names the pane and this names the tab, and the two are
        // the same name.
        let host = Host {
            herdr_tab_id: Some("w8:t7".to_owned()),
            ..titling()
        };

        assert_eq!(
            HerdrTabRename::from_host(&host, "rocker@nb1").argv(),
            Some(vec!["herdr", "tab", "rename", "w8:t7", "rocker@nb1"])
        );
    }

    #[test]
    fn the_herdr_that_spawned_this_pane_is_the_one_asked_to_rename_the_tab() {
        // `HERDR_BIN_PATH` beside the tab id, and both are herdr's own exports. The
        // socket a rename lands on belongs to the server that spawned this pane, so
        // the binary that server shipped is the one that speaks its protocol -- and
        // a herdr installed per-environment (pixi here) need not be the `herdr` a
        // bare `PATH` lookup would find, or need not be on `PATH` at all.
        let host = Host {
            herdr_tab_id: Some("w8:tB".to_owned()),
            herdr_bin: Some("/opt/pixi/envs/herdr/bin/herdr".to_owned()),
            ..titling()
        };

        assert_eq!(
            HerdrTabRename::from_host(&host, "devlaunch@nb3").argv(),
            Some(vec![
                "/opt/pixi/envs/herdr/bin/herdr",
                "tab",
                "rename",
                "w8:tB",
                "devlaunch@nb3"
            ])
        );
    }

    #[test]
    fn a_label_starting_with_a_dash_is_sent_bare_because_the_separator_would_be_named() {
        // `sanitize_title` keeps a leading dash. It takes out the controls the
        // escape fears and the three characters `PS1` would re-expand, and a dash
        // is none of them -- and the arm that titles without deriving an id,
        // `Plan::Existing`'s raw spec, is exactly where one arrives from. (A path
        // leaf no longer does: `dl ./-odd` is named `odd`, as devpod names it.)
        //
        // The reflex is to guard it with `--`, and that is the bug rather than the
        // fix. herdr's `<LABEL>...` is variadic and joins everything it collects,
        // separator included: sending `-- devlaunch@nb3` to herdr 0.8.2 and reading
        // the tab back gives the label `-- devlaunch@nb3`. Measured, not reasoned
        // -- `tab rename <id> -- normal` returns `tab_not_found` like any other
        // call, so the argument parses and only the resulting name is wrong, which
        // is invisible to anything short of looking at the tab.
        //
        // Stripping the dash instead is the one repair that is not available: the
        // tab would be named something the escape did not name the pane.
        let host = Host {
            herdr_tab_id: Some("w8:t7".to_owned()),
            ..titling()
        };

        assert_eq!(
            HerdrTabRename::from_host(&host, "-odd").argv(),
            Some(vec!["herdr", "tab", "rename", "w8:t7", "-odd"]),
            "a separator here would be joined into the label by herdr"
        );
    }

    #[test]
    fn a_pane_outside_herdr_has_no_tab_to_name_and_asks_for_nothing() {
        // The whole stage is one environment lookup that usually finds nothing, and
        // finding nothing must cost a launch no process. This is the arm every
        // launch on a machine without herdr takes.
        assert_eq!(
            HerdrTabRename::from_host(&titling(), "devlaunch@nb3"),
            HerdrTabRename::Off
        );
    }

    #[test]
    fn an_exported_but_empty_tab_id_is_not_a_tab() {
        // What a shell leaves behind when something upstream failed to compute it.
        // Handing `""` to `herdr tab rename` would be asking to rename a tab that
        // cannot exist, so it reads as absent rather than as a target.
        for blank in ["", "   "] {
            let host = Host {
                herdr_tab_id: Some(blank.to_owned()),
                ..titling()
            };
            assert_eq!(
                HerdrTabRename::from_host(&host, "devlaunch@nb3"),
                HerdrTabRename::Off,
                "{blank:?}"
            );
        }
    }

    /// A host in a herdr pane, with a terminal, and no opinion about titles.
    fn herding() -> Host {
        Host {
            herdr_tab_id: Some("w8:tB".to_owned()),
            ..titling()
        }
    }

    #[test]
    fn names_for_hands_back_a_pair_that_cannot_disagree() {
        // The reason it returns both rather than exposing two constructors: a caller
        // outside this module could otherwise ask for a title without a rename, and
        // the "tab and pane are never given different answers" invariant would be
        // one call site's discipline instead of a property.
        let (title, tab) = names_for(&herding(), "rocker@nb1");
        assert_eq!(
            title.osc(),
            Some("\x1b]2;rocker@nb1\x07"),
            "the escape names it"
        );
        assert_eq!(
            tab.argv(),
            Some(vec!["herdr", "tab", "rename", "w8:tB", "rocker@nb1"]),
            "and the rename names it the same"
        );

        // Both off together, through the one gate, under each way of having no name.
        for host in [
            Host {
                no_title: Some("1".to_owned()),
                ..herding()
            },
            Host {
                stderr_tty: false,
                ..herding()
            },
        ] {
            let (title, tab) = names_for(&host, "rocker@nb1");
            assert_eq!(title, TerminalTitle::Off);
            assert_eq!(tab, HerdrTabRename::Off);
        }

        // A host that is not in herdr still gets its escape: the tab is the half
        // that needs a tab id, and the pair is not all-or-nothing across *targets*.
        let (title, tab) = names_for(&titling(), "rocker@nb1");
        assert!(title.osc().is_some());
        assert_eq!(tab, HerdrTabRename::Off);
    }

    #[test]
    fn the_title_switch_takes_the_herdr_tab_with_it() {
        // One feature and not three. `DEVLAUNCH_NO_TITLE=1` is how somebody says
        // "do not name my terminal after the workspace", and a tab strip that kept
        // saying it would be the same feature ignoring the same switch. Off for the
        // same reason the container's `PS1` line is off: they share `naming_gate`,
        // so this cannot drift from the escape's own answer.
        let opted_out = Host {
            no_title: Some("1".to_owned()),
            ..herding()
        };

        assert_eq!(
            HerdrTabRename::from_host(&opted_out, "x"),
            HerdrTabRename::Off
        );
        // And the shared gate means the two are never in disagreement about it.
        assert_eq!(
            TerminalTitle::from_host(&opted_out, "x"),
            TerminalTitle::Off
        );
    }

    #[test]
    fn no_terminal_on_stderr_means_no_tab_name_either() {
        // `dl <ws> -- cmd` in a pipeline is a run nobody is watching a tab bar for,
        // and the tty check is the existing way that is said. Sharing it keeps one
        // answer to "is there a terminal worth naming" rather than two.
        let piped = Host {
            stderr_tty: false,
            ..herding()
        };

        assert_eq!(HerdrTabRename::from_host(&piped, "x"), HerdrTabRename::Off);
    }

    #[test]
    fn the_tab_and_the_pane_are_given_the_one_name() {
        // The guarantee the whole shape exists for, and the one a reader of a tab
        // bar notices the absence of: a tab reading one thing while the pane inside
        // it reads another is worse than a tab reading its number.
        //
        // Asserted on a name that the shared filter actually changes, so this would
        // catch a second sanitiser as well as a second derivation. Controls come out
        // for the escape's sake and `$` for `PS1`'s; argv needs neither, and takes
        // them anyway, because one name is worth more than three characters no
        // derived workspace id can hold.
        let raw = "ws$(id)\x1b]2;pwned\x07@main";

        let tab = HerdrTabRename::from_host(&herding(), raw);
        let label = match &tab {
            HerdrTabRename::Run { label, .. } => label.clone(),
            HerdrTabRename::Off => panic!("a herdr pane with a terminal names its tab"),
        };
        let osc = TerminalTitle::from_host(&herding(), raw)
            .osc()
            .expect("the same host writes an escape")
            .to_owned();

        assert_eq!(osc, format!("\x1b]2;{label}\x07"));
        // Spelled out once, so a change to the filter has to be looked at rather
        // than just re-derived on both sides of an equality.
        assert_eq!(label, "ws(id)]2;pwned@main");
    }

    #[test]
    fn a_command_no_remote_shell_could_be_given_is_refused() {
        // A NUL cannot survive a shell word, so there is no payload to build.
        // Python has no such refusal — `shlex.quote` wraps it and the remote shell
        // mangles it.
        //
        // The refusal survives the argv split, which is the part worth asserting:
        // `shell::join` quotes the offending word rather than rejecting it, so the
        // NUL is still there when `posix_quote` looks at the whole line and still
        // stops the launch. What the error carries is that composed line, which for
        // argv is the quoted form -- there is no single string the caller gave, and
        // the line is the thing that actually could not be made a word.
        assert_eq!(
            RemotePayload::wrap(
                &RemoteCommand::argv(&["echo", "\0hi"]),
                ZellijWrap::Off,
                CodexLogin::Off
            ),
            Err(UnquotableCommand {
                command: "echo '\0hi'".to_owned()
            })
        );
    }

    // ------------------------------------------------------ which transport

    /// `terminal_for` with no context options cached, which is every host that
    /// has not run a `devpod up` through dl this hour.
    fn terminal_here(host: &Host, workspace_id: &str) -> Terminal {
        terminal_for(host, &ContextOptions::default(), workspace_id)
    }

    /// The file `on_a_terminal` published the aliases into.
    fn published_config(host: &Host) -> PathBuf {
        PathBuf::from(
            host.devpod_ssh_config
                .clone()
                .expect("on_a_terminal named one"),
        )
    }

    #[test]
    fn the_config_devpod_ssh_config_names_is_where_dl_looks_for_the_alias() {
        // The shipped bug (devlaunch#421), stated where a user would meet it:
        // `devpod up` publishes into `$DEVPOD_SSH_CONFIG` and creates no
        // `~/.ssh/config` at all, and dl answered `NoAlias`, dropped to the
        // transport with no pty, and blamed the workspace for it. Red on
        // origin/main: `Host::from_process` never read that variable and
        // `config_path()` was `~/.ssh/config` and nothing else.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        assert!(
            !scene.dir.path().join("home").join(".ssh").exists(),
            "the point of the test is that there is no ~/.ssh/config to find"
        );

        assert_eq!(
            terminal_here(&scene.host, "myws"),
            Terminal::Usable {
                config: published_config(&scene.host)
            }
        );
    }

    #[test]
    fn the_usable_state_carries_the_config_the_alias_was_found_in() {
        // The second half of devlaunch#421, and the reason `Usable` has a field.
        // Finding the alias and being able to *use* it stopped being one fact the
        // moment dl looked anywhere but `~/.ssh/config`: OpenSSH resolves an alias
        // through `getpwuid`'s config and reads no environment, so the path has to
        // reach the invocation. It reached nothing, because `Usable` was the one
        // arm that dropped it -- and `dl <ws> -- <cmd>` at a terminal exited 255
        // with `Could not resolve hostname` instead of running.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let published = published_config(&scene.host);

        let Terminal::Usable { config } = terminal_here(&scene.host, "myws") else {
            panic!("the alias is published, so this is Usable");
        };

        assert_eq!(config, published);
        // And it is the file the alias is actually in, not merely a path.
        assert_eq!(ssh::alias_in(&config, "myws"), ssh::Alias::Published);
    }

    #[test]
    fn the_home_default_is_still_where_dl_looks_when_nothing_names_a_config() {
        // devpod's own fallback, and the only case dl handled before.
        let scene = Scene::new().on_a_terminal_with_a_home_config(&["myws"]);

        assert_eq!(scene.host.devpod_ssh_config, None);
        assert_eq!(
            terminal_here(&scene.host, "myws"),
            Terminal::Usable {
                config: scene.dir.path().join("home").join(".ssh").join("config")
            }
        );
    }

    #[test]
    fn a_cached_context_option_names_the_config_and_no_round_trip_pays_for_it() {
        // The context options carry two of devpod's four candidate paths. That
        // reading them cannot cost a warm launch a `devpod context options`
        // (0.4-0.7s, devlaunch#393 — more than the pty transport is worth) is
        // settled by the signature rather than by an assertion: `terminal_for`
        // takes no `Runner`, so it has nothing to ask devpod with. What is left
        // for a test is that the two options are honoured at all, and in devpod's
        // order — `ssh::config_path`'s tests hold the order.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let named = scene
            .host
            .devpod_ssh_config
            .clone()
            .expect("on_a_terminal named one");
        let by_option = Host {
            devpod_ssh_config: None,
            ..scene.host.clone()
        };
        let options = ContextOptions::from_map(BTreeMap::from([(
            "SSH_CONFIG_PATH".to_owned(),
            named.clone(),
        )]));

        assert_eq!(
            terminal_for(&by_option, &options, "myws"),
            Terminal::Usable {
                config: PathBuf::from(&named)
            },
            "the SSH_CONFIG_PATH context option is a place devpod publishes"
        );
        assert_eq!(
            terminal_for(
                &by_option,
                &ContextOptions::from_map(BTreeMap::from([(
                    "SSH_CONFIG_INCLUDE_PATH".to_owned(),
                    named.clone()
                )])),
                "myws"
            ),
            Terminal::Usable {
                config: PathBuf::from(&named)
            },
            "and so is SSH_CONFIG_INCLUDE_PATH"
        );
    }

    #[test]
    fn the_ssh_config_is_read_from_the_cache_and_never_asked_for() {
        // The whole warm-path budget of the lookup: one cache file, no subprocess.
        // Written by whichever launch was going to ask devpod anyway, read here —
        // and `already_cached_options` takes no `Runner` either, so "never asked
        // for" is a fact about the signature and this is what it buys.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let named = scene
            .host
            .devpod_ssh_config
            .clone()
            .expect("on_a_terminal named one");
        let host = Host {
            devpod_ssh_config: None,
            ..scene.host.clone()
        };
        write_options_cache(
            &host.context_options_cache(),
            &BTreeMap::from([("SSH_CONFIG_PATH".to_owned(), named.clone())]),
        );

        let options = already_cached_options(&host, SystemTime::now());

        assert!(options.ssh_config_path().is_some());
        assert_eq!(
            terminal_for(&host, &options, "myws"),
            Terminal::Usable {
                config: PathBuf::from(&named)
            }
        );
    }

    #[test]
    fn a_terminal_and_an_alias_route_a_command_through_openssh() {
        // The regression: an interactive payload must not go through `--command`.
        // And the route carries the config with the payload, because the argv it
        // becomes needs both: re-deriving the path on the far side of `route` is
        // a second lookup that can disagree with the one that chose the transport.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let published = published_config(&scene.host);

        let terminal = terminal_here(&scene.host, "myws");
        assert_eq!(
            terminal,
            Terminal::Usable {
                config: published.clone()
            }
        );
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["claude"]),
            ZellijWrap::Off,
            CodexLogin::Off,
        )
        .expect("quotable");
        assert_eq!(
            route(Some(&payload), &terminal, "myws", &mut no_notices()),
            Route::Terminal {
                payload: &payload,
                config: &published
            }
        );
    }

    #[test]
    fn no_terminal_keeps_the_devpod_transport() {
        // Piped output must stay clean, so no pty and no escape sequences.
        let scene = Scene::new();

        assert_eq!(terminal_here(&scene.host, "myws"), Terminal::Absent);
    }

    #[test]
    fn the_tty_opt_out_forces_the_devpod_transport() {
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let opted_out = Host {
            no_tty: Some("1".to_owned()),
            ..scene.host.clone()
        };

        assert_eq!(terminal_here(&opted_out, "myws"), Terminal::Absent);
    }

    #[test]
    fn a_missing_host_alias_falls_back_and_says_which_config_it_read() {
        // A workspace devpod never wrote an alias for still has to run the command.
        let scene = Scene::new().on_a_terminal(&["some-other-workspace"]);
        let config = PathBuf::from(
            scene
                .host
                .devpod_ssh_config
                .clone()
                .expect("on_a_terminal named one"),
        );
        let mut notices = no_notices();

        let terminal = terminal_here(&scene.host, "myws");
        assert_eq!(
            terminal,
            Terminal::NoAlias {
                config: config.clone()
            }
        );
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["claude"]),
            ZellijWrap::Off,
            CodexLogin::Off,
        )
        .expect("quotable");
        assert_eq!(
            route(Some(&payload), &terminal, "myws", &mut notices),
            Route::DevpodCommand(&payload)
        );
        assert_eq!(
            notices,
            vec![LaunchNotice::NoTerminalAlias {
                workspace_id: "myws".to_owned(),
                config
            }]
        );
    }

    #[test]
    fn no_config_at_all_is_its_own_state_and_names_where_dl_looked() {
        // The other half of the devlaunch#421 split. "devpod published nothing for
        // this workspace" and "dl is reading a file devpod never writes" used to
        // be one `NoAlias`, so the fix dl suggested — restart the workspace —
        // could not distinguish the case it fixes from the case it cannot touch.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let never_written = scene.dir.path().join("elsewhere").join("ssh_config");
        let host = Host {
            devpod_ssh_config: Some(never_written.display().to_string()),
            ..scene.host.clone()
        };
        let mut notices = no_notices();

        let terminal = terminal_here(&host, "myws");
        assert_eq!(
            terminal,
            Terminal::ConfigMissing {
                looked_in: never_written.clone()
            }
        );
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["claude"]),
            ZellijWrap::Off,
            CodexLogin::Off,
        )
        .expect("quotable");
        assert_eq!(
            route(Some(&payload), &terminal, "myws", &mut notices),
            Route::DevpodCommand(&payload)
        );
        assert_eq!(
            notices,
            vec![LaunchNotice::NoDevpodSshConfig {
                workspace_id: "myws".to_owned(),
                looked_in: never_written
            }]
        );
    }

    #[test]
    fn nowhere_to_look_is_its_own_state_too() {
        // Reachable: `XDG_CACHE_HOME` set and no home directory is a machine dl
        // runs on, and there is then no path to name in a notice at all.
        let scene = Scene::new().on_a_terminal(&["myws"]);
        let host = Host {
            devpod_ssh_config: None,
            home: None,
            ..scene.host.clone()
        };
        let mut notices = no_notices();

        let terminal = terminal_here(&host, "myws");
        assert_eq!(terminal, Terminal::ConfigUnlocatable);
        let payload = RemotePayload::wrap(
            &RemoteCommand::argv(&["claude"]),
            ZellijWrap::Off,
            CodexLogin::Off,
        )
        .expect("quotable");
        assert_eq!(
            route(Some(&payload), &terminal, "myws", &mut notices),
            Route::DevpodCommand(&payload)
        );
        assert_eq!(notices, vec![LaunchNotice::SshConfigUnlocatable]);
    }

    #[test]
    fn a_bare_attach_stays_on_devpod_however_good_the_terminal_is() {
        // `dl <ws>` with no command already gets a pty from devpod, which is the
        // one case devpod requests one for.
        let mut notices = no_notices();

        for terminal in [
            Terminal::Usable {
                config: PathBuf::from("/scratch/ssh_config"),
            },
            Terminal::NoAlias {
                config: PathBuf::from("/scratch/ssh_config"),
            },
            Terminal::ConfigMissing {
                looked_in: PathBuf::from("/scratch/ssh_config"),
            },
            Terminal::ConfigUnlocatable,
            Terminal::Absent,
        ] {
            assert_eq!(
                route(None, &terminal, "myws", &mut notices),
                Route::DevpodAttach,
                "{terminal:?}"
            );
        }
        assert_eq!(notices, no_notices(), "and nothing to report either");
    }

    // --------------------------------------------------------- the session

    /// One session over `scene`: what it ended as, what it reported, and what
    /// devpod said on its own stderr along the way.
    /// A scratch home holding a Claude credential, and the `Host` that points at it.
    fn with_claude_login(mut scene: Scene, token: &str) -> (Scene, tempfile::TempDir) {
        let home = tempfile::tempdir().expect("a scratch home");
        std::fs::create_dir_all(home.path().join(".claude")).expect("a config dir");
        std::fs::write(
            home.path().join(".claude/.credentials.json"),
            format!(r#"{{"claudeAiOauth":{{"accessToken":"{token}"}}}}"#),
        )
        .expect("a credential");
        scene.host.home = Some(home.path().to_path_buf());
        (scene, home)
    }

    /// [`a_session`], with the Claude config ownership the pass would have observed.
    fn a_session_seeing(
        scene: &Scene,
        command: Option<&RemoteCommand>,
        seen: Option<ClaudeConfig>,
    ) -> Vec<String> {
        let token = HostToken::new();
        let mut notices = no_notices();
        let mut said = Vec::new();
        let claude_seen = ClaudeSeen::new();
        claude_seen.set(ClaudeObservation::remembered(seen));
        let context = SessionContext::new(&scene.runner, &scene.host, &token, &claude_seen);
        let _ = workspace_ssh(
            &context,
            "myws",
            command,
            None,
            &mut |line| said.push(line.to_owned()),
            &mut notices,
        );
        scene
            .runner
            .calls_to("devpod")
            .into_iter()
            .find(|call| call.args().first().map(String::as_str) == Some("ssh"))
            .map(|call| {
                let mut argv = call.argv();
                // The value, so a test can assert it is *not* in argv and *is* in the
                // environment, without two helpers.
                argv.push(format!(
                    "env:{}",
                    call.invocation()
                        .env
                        .entries
                        .get(claude::TOKEN_VAR)
                        .cloned()
                        .unwrap_or_default()
                ));
                argv
            })
            .expect("a session")
    }

    #[test]
    fn a_container_whose_claude_config_is_its_own_gets_the_hosts_login() {
        // The reported bug, in one assertion: `dl kinisi-robotics/team-tracker` has no
        // devcontainer, so nothing mounts ~/.claude, so nothing carried a credential
        // and `claude` asked for a fresh login on every launch.
        let (scene, _home) =
            with_claude_login(Scene::new().with_running("myws"), "not-a-real-token");
        let argv = a_session_seeing(&scene, None, Some(ClaudeConfig::Ours));
        assert!(argv.contains(&claude::TOKEN_VAR.to_owned()), "{argv:?}");
        assert!(
            argv.contains(&"env:not-a-real-token".to_owned()),
            "{argv:?}"
        );
    }

    #[test]
    fn the_value_never_reaches_argv() {
        // The discipline this shares with the gh token: `ps` shows which variable is
        // being sent and never what is in it.
        let (scene, _home) =
            with_claude_login(Scene::new().with_running("myws"), "not-a-real-secret-token");
        let argv = a_session_seeing(&scene, None, Some(ClaudeConfig::Ours));
        assert!(
            !argv
                .iter()
                .filter(|arg| !arg.starts_with("env:"))
                .any(|arg| arg.contains("secret")),
            "{argv:?}"
        );
    }

    #[test]
    fn a_container_that_mounted_the_hosts_claude_config_is_left_alone() {
        // A repo whose own devcontainer bind-mounts ~/.claude has a credential that
        // can refresh itself. Claude Code prefers the variable over the file, so
        // forwarding here would *replace* that with a short-lived token -- worse than
        // doing nothing, in the one case devlaunch has nothing to add.
        let (scene, _home) =
            with_claude_login(Scene::new().with_running("myws"), "not-a-real-token");
        let argv = a_session_seeing(&scene, None, Some(ClaudeConfig::Foreign));
        assert!(!argv.contains(&claude::TOKEN_VAR.to_owned()), "{argv:?}");
        assert!(argv.contains(&"env:".to_owned()), "{argv:?}");
    }

    #[test]
    fn a_pass_that_learned_nothing_forwards_nothing() {
        // `None` is not `Ours`. A probe that could not answer is not evidence that the
        // directory is the container's.
        let (scene, _home) =
            with_claude_login(Scene::new().with_running("myws"), "not-a-real-token");
        let argv = a_session_seeing(&scene, None, None);
        assert!(!argv.contains(&claude::TOKEN_VAR.to_owned()), "{argv:?}");
    }

    #[test]
    fn the_opt_out_reaches_a_workspace_with_no_login_rather_than_failing() {
        // DEVLAUNCH_NO_CLAUDE_TOKEN=1 is a choice, and the session still opens.
        let (mut scene, _home) =
            with_claude_login(Scene::new().with_running("myws"), "not-a-real-token");
        scene.host.claude = claude::HostEnv {
            disable: Some("1".to_owned()),
            ..claude::HostEnv::default()
        };
        let argv = a_session_seeing(&scene, None, Some(ClaudeConfig::Ours));
        assert!(!argv.contains(&claude::TOKEN_VAR.to_owned()), "{argv:?}");
    }

    #[test]
    fn a_host_that_never_logged_in_still_opens_the_session() {
        // No credential file at all: the macOS case and the never-ran-claude case. The
        // workspace opens, with no Claude login and no failure.
        let mut scene = Scene::new().with_running("myws");
        let home = tempfile::tempdir().expect("a scratch home");
        scene.host.home = Some(home.path().to_path_buf());
        let argv = a_session_seeing(&scene, None, Some(ClaudeConfig::Ours));
        assert!(!argv.contains(&claude::TOKEN_VAR.to_owned()), "{argv:?}");
        assert!(argv.contains(&"ssh".to_owned()), "{argv:?}");
    }

    fn a_session(
        scene: &Scene,
        command: Option<&RemoteCommand>,
    ) -> (
        Result<Session, SessionRefused>,
        Vec<LaunchNotice>,
        Vec<String>,
    ) {
        let token = HostToken::new();
        let mut notices = no_notices();
        let mut said = Vec::new();
        let claude_seen = ClaudeSeen::new();
        let context = SessionContext::new(&scene.runner, &scene.host, &token, &claude_seen);
        let session = workspace_ssh(
            &context,
            "myws",
            command,
            None,
            &mut |line| said.push(line.to_owned()),
            &mut notices,
        );
        (session, notices, said)
    }

    /// A session on a container whose Claude config is its own.
    ///
    /// [`ClaudeSeen`] starts empty and empty forwards nothing, so a test that wants to
    /// watch the credential path at all has to say a pass answered. That is not a
    /// convenience: it is the same reason the refusal cannot fire before provisioning
    /// has looked, and a helper that hid it would let a test pass while asserting
    /// nothing.
    fn a_session_on_our_own_claude(
        scene: &Scene,
        command: Option<&RemoteCommand>,
    ) -> Result<Session, SessionRefused> {
        let token = HostToken::new();
        let mut notices = no_notices();
        let claude_seen = ClaudeSeen::new();
        claude_seen.set(ClaudeObservation::remembered(Some(ClaudeConfig::Ours)));
        let context = SessionContext::new(&scene.runner, &scene.host, &token, &claude_seen);
        workspace_ssh(&context, "myws", command, None, &mut |_| {}, &mut notices)
    }

    /// A session opened with a profile named and a config directory that is not ours.
    ///
    /// Parameterised on `claude_seen` because the gate reads the same for both of its
    /// non-`Ours` values, and each is reachable on an ordinary launch: `Foreign` is a
    /// repo whose devcontainer mounts its own Claude config, `None` is a workspace
    /// that predates the provisioning record, `DEVLAUNCH_NO_TOOLS`, or a probe report
    /// that would not parse.
    ///
    /// `mount` is what a `--claude-profile` mount's own verification reads: unknown
    /// ([`ClaudeMountFacts::default`]) for every test above that is not about the
    /// mount at all, and a specific set of facts for the ones that are.
    fn a_session_on_someone_elses_claude(
        scene: &Scene,
        seen: Option<ClaudeConfig>,
        mount: ClaudeMountFacts,
    ) -> (Result<Session, SessionRefused>, Vec<LaunchNotice>) {
        let token = HostToken::new();
        let mut notices = Vec::new();
        let claude_seen = ClaudeSeen::new();
        claude_seen.set(ClaudeObservation::from_pass(seen, mount));
        let context = SessionContext::new(&scene.runner, &scene.host, &token, &claude_seen);
        let opened = workspace_ssh(
            &context,
            "myws",
            Some(&RemoteCommand::argv(&["claude"])),
            None,
            &mut |_| {},
            &mut notices,
        );
        (opened, notices)
    }

    #[test]
    fn a_named_profile_that_cannot_be_forwarded_is_said_rather_than_dropped() {
        // The gate on `claude_seen` sits above the profile arm, deliberately: not
        // forwarding the host's short-lived token over a credential that can refresh
        // itself is the case `ClaudeConfig` exists to prevent, and it is right whether
        // or not a profile was named. Doing it in silence was not. `--claude-profile
        // work` against a config directory that is not ours opened a session as
        // whatever account that directory holds and reported nothing, which is the
        // "wrong account, found out later and somewhere else" outcome the refusal one
        // branch down exists to prevent.
        //
        // `Bound` sits in the same list for the opposite reason: it is the one
        // non-`Ours` arm where the profile *was* carried -- the mount refreshes in
        // place -- so it is the negative case proving the notice is not said on
        // every non-`Ours` launch, only on the ones that actually dropped it.
        for (seen, expect_notice) in [
            (Some(ClaudeConfig::Foreign), true),
            (None, true),
            (Some(ClaudeConfig::Bound), false),
        ] {
            let scene = Scene::new()
                .on_a_terminal(&["myws"])
                .with_running("myws")
                // Logged in, so nothing here turns on the credential being absent:
                // the profile is good and still cannot be carried.
                .naming_a_claude_profile("work", true);

            let (opened, notices) =
                a_session_on_someone_elses_claude(&scene, seen, ClaudeMountFacts::default());

            // Still a session, and still no token: the silence was the defect, not the
            // decision.
            assert!(opened.is_ok(), "{seen:?}: {opened:?}");
            let said: Vec<_> = notices
                .iter()
                .filter_map(|notice| match notice {
                    LaunchNotice::ClaudeProfileNotForwarded { name } => Some(name.as_str()),
                    _ => None,
                })
                .collect();
            let expected: &[&str] = if expect_notice { &["work"] } else { &[] };
            assert_eq!(said, expected, "{seen:?}: {notices:?}");
        }
    }

    #[test]
    fn a_launch_that_named_no_profile_stays_quiet_about_a_foreign_config() {
        // The other half, and the reason the notice is gated on the flag: a host that
        // simply does not use Claude, or a repo that mounts its own config, must not
        // earn a warning on every launch. Only an explicit instruction that cannot be
        // carried out is worth a word.
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");

        let (opened, notices) = a_session_on_someone_elses_claude(
            &scene,
            Some(ClaudeConfig::Foreign),
            ClaudeMountFacts::default(),
        );

        assert!(opened.is_ok(), "{opened:?}");
        assert!(
            !notices
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::ClaudeProfileNotForwarded { .. })),
            "{notices:?}"
        );
    }

    // =======================================================================
    // a bound mount's own verification: what the probe saw of it decides
    // whether the operator hears anything more, once `ClaudeConfig::Bound`
    // has already established the bind landed and pointed at the target.
    // =======================================================================

    /// Only the notices [`claude_profile_mount_notice`] can produce, in order --
    /// `workspace_ssh` says plenty else along the way (an `SshCommand` among
    /// them), and none of that is this table's business.
    fn claude_profile_mount_notices(notices: &[LaunchNotice]) -> Vec<LaunchNotice> {
        notices
            .iter()
            .filter(|notice| {
                matches!(
                    notice,
                    LaunchNotice::ClaudeProfileNotForwarded { .. }
                        | LaunchNotice::ClaudeProfileMountUidMismatch { .. }
                        | LaunchNotice::ClaudeProfileMountWrittenAsRoot { .. }
                        | LaunchNotice::ClaudeProfileMountSwitched { .. }
                        | LaunchNotice::ClaudeProfileStillBound { .. }
                )
            })
            .cloned()
            .collect()
    }

    #[test]
    fn a_launch_that_named_no_profile_says_which_profile_is_still_bound() {
        // A `--mount` lands only at creation, so a container created with
        // `--claude-profile bear` keeps that bind on every later plain `dl <ws>`.
        // Saying nothing there lets the user believe the flag no longer applies.
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");
        let bear = PathBuf::from("/home/someone/.claude-profiles/bear");
        let mount = ClaudeMountFacts::synthetic(
            Some(true),
            Some(bear.to_str().expect("a utf-8 fixture path")),
            Some(true),
            Some(1000),
            Some(1000),
        );
        let (opened, notices) =
            a_session_on_someone_elses_claude(&scene, Some(ClaudeConfig::Bound), mount);
        assert!(opened.is_ok(), "{opened:?}");
        assert_eq!(
            claude_profile_mount_notices(&notices),
            vec![LaunchNotice::ClaudeProfileStillBound { bound: Some(bear) }],
            "{notices:?}"
        );

        // The probe may not name the source (a memoized verdict carries only
        // `Bound`). The notice still goes out, without a path.
        let (_, notices) = a_session_on_someone_elses_claude(
            &scene,
            Some(ClaudeConfig::Bound),
            ClaudeMountFacts::default(),
        );
        assert_eq!(
            claude_profile_mount_notices(&notices),
            vec![LaunchNotice::ClaudeProfileStillBound { bound: None }],
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_mount_the_probe_confirms_is_working_gets_no_notice_at_all() {
        // Mounted, pointed at the right source, and writable: the mount is doing
        // its job, so nothing more is worth saying.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", true);
        let source = scene
            .host
            .claude_profiles_root
            .clone()
            .unwrap()
            .join("work");
        let mount = ClaudeMountFacts::synthetic(
            Some(true),
            Some(source.to_str().expect("a utf-8 fixture path")),
            Some(true),
            Some(1000),
            Some(1000),
        );
        let (opened, notices) =
            a_session_on_someone_elses_claude(&scene, Some(ClaudeConfig::Bound), mount);
        assert!(opened.is_ok(), "{opened:?}");
        assert!(
            claude_profile_mount_notices(&notices).is_empty(),
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_mount_the_containers_uid_cannot_write_names_both_uids_and_the_devcontainer() {
        // Mounted and pointed at the right source, but not writable -- and the
        // probe can name why, because it saw both uids.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", true);
        let source = scene
            .host
            .claude_profiles_root
            .clone()
            .unwrap()
            .join("work");
        let mount = ClaudeMountFacts::synthetic(
            Some(true),
            Some(source.to_str().expect("a utf-8 fixture path")),
            Some(false),
            Some(1000),
            Some(1001),
        );
        let (opened, notices) =
            a_session_on_someone_elses_claude(&scene, Some(ClaudeConfig::Bound), mount);
        assert!(opened.is_ok(), "{opened:?}");
        assert_eq!(
            claude_profile_mount_notices(&notices),
            vec![LaunchNotice::ClaudeProfileMountUidMismatch {
                name: "work".to_owned(),
                target: PathBuf::from(provision::CLAUDE_CONFIG_TARGET),
                container_uid: 1000,
                dir_uid: 1001,
            }],
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_mount_in_a_root_container_says_a_refresh_would_take_the_file_from_the_host() {
        // Root passes `[ -w ]` on any directory, so the uid-mismatch notice stays
        // silent, but a refresh would leave the host credential `root:root 0600`.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", true);
        let source = scene
            .host
            .claude_profiles_root
            .clone()
            .unwrap()
            .join("work");
        let mount = ClaudeMountFacts::synthetic(
            Some(true),
            Some(source.to_str().expect("a utf-8 fixture path")),
            Some(true),
            Some(0),
            Some(1000),
        );
        let (opened, notices) =
            a_session_on_someone_elses_claude(&scene, Some(ClaudeConfig::Bound), mount);
        assert!(opened.is_ok(), "{opened:?}");
        assert_eq!(
            claude_profile_mount_notices(&notices),
            vec![LaunchNotice::ClaudeProfileMountWrittenAsRoot {
                name: "work".to_owned(),
                target: PathBuf::from(provision::CLAUDE_CONFIG_TARGET),
                dir_uid: 1000,
            }],
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_mount_of_a_different_profile_names_the_source_actually_mounted() {
        // a container created with one profile and later launched with
        // `--claude-profile` naming a different one keeps the first, silently,
        // because `devpod up` cannot move a `--mount` on a container that already
        // exists. `ClaudeConfig::Bound` alone cannot tell this apart from a
        // genuinely correct bind -- the effective directory is
        // `CLAUDE_CONFIG_TARGET` either way -- but the probe's own view of *which*
        // source is mounted there can.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("otter", true);
        let root = scene.host.claude_profiles_root.clone().unwrap();
        std::fs::create_dir_all(root.join("bear")).expect("a sibling profile directory");
        let bear = root.join("bear");
        let mount = ClaudeMountFacts::synthetic(
            Some(true),
            Some(bear.to_str().expect("a utf-8 fixture path")),
            Some(true),
            Some(1000),
            Some(1000),
        );
        let (opened, notices) =
            a_session_on_someone_elses_claude(&scene, Some(ClaudeConfig::Bound), mount);
        assert!(opened.is_ok(), "{opened:?}");
        assert_eq!(
            claude_profile_mount_notices(&notices),
            vec![LaunchNotice::ClaudeProfileMountSwitched {
                name: "otter".to_owned(),
                requested: root.join("otter"),
                bound: bear,
            }],
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_mount_on_a_non_root_source_filesystem_gets_no_false_switch_notice() {
        // mountinfo field 4 is a path in the *source* filesystem's
        // own namespace, not a host pathname. On a host where the profiles
        // root lives on a mounted subvolume or a separate filesystem (btrfs
        // subvolumes are the Arch/openSUSE default, and a dedicated `/home`
        // partition, LVM or ZFS dataset behave the same way), field 4 carries
        // that filesystem's own root as a prefix -- e.g. `/@home/...` -- even
        // on a bind that is exactly the one requested. Comparing whole paths
        // flags this as switched; comparing only the final path component
        // (the profile name) does not. This fixture fails against the old
        // whole-path comparison.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", true);
        let source = scene
            .host
            .claude_profiles_root
            .clone()
            .unwrap()
            .join("work");
        let namespaced = format!("/@home{}", source.to_str().expect("a utf-8 fixture path"));
        let mount = ClaudeMountFacts::synthetic(
            Some(true),
            Some(namespaced.as_str()),
            Some(true),
            Some(1000),
            Some(1000),
        );
        let (opened, notices) =
            a_session_on_someone_elses_claude(&scene, Some(ClaudeConfig::Bound), mount);
        assert!(opened.is_ok(), "{opened:?}");
        assert!(
            claude_profile_mount_notices(&notices).is_empty(),
            "{notices:?}"
        );
    }

    #[test]
    fn a_bound_mount_with_unknown_facts_never_guesses_a_cause() {
        // The probe answered nothing at all -- `DEVLAUNCH_NO_TOOLS`, a trip that
        // never got through, or a build that predates these keys. Every fact
        // reads unknown, and the outcome must stay silent: a cause this cannot
        // back up with evidence is not asserted, the same standard
        // `ClaudeConfig::parse` itself holds to.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", true);
        let (opened, notices) = a_session_on_someone_elses_claude(
            &scene,
            Some(ClaudeConfig::Bound),
            ClaudeMountFacts::default(),
        );
        assert!(opened.is_ok(), "{opened:?}");
        assert!(
            claude_profile_mount_notices(&notices).is_empty(),
            "{notices:?}"
        );
    }

    /// A Scene whose pane reports to a session manager, and which resolves no ssh
    /// alias, so `begin_reporting` takes one of its four early returns.
    ///
    /// The five herdr variables are what `Reporting::resolve` asks for; the `Scene`
    /// leaves `ssh_config` unset, which is the "no ssh config" arm.
    fn reporting_in_a_pane(mut scene: Scene) -> Scene {
        scene.host.herdr = crate::clients::herdr::HostEnv {
            enabled: Some("1".to_owned()),
            in_pane: Some("1".to_owned()),
            pane_id: Some("w1:p3".to_owned()),
            socket: Some("/run/herdr.sock".to_owned()),
            binary: Some("/opt/herdr/bin/herdr".to_owned()),
        };
        scene
    }

    /// A Scene in a herdr pane that has not consented to container reporting, with
    /// `dla`'s resume line handed over.
    fn in_a_pane_resuming(mut scene: Scene, line: &[&str]) -> Scene {
        scene.host.herdr = crate::clients::herdr::HostEnv {
            in_pane: Some("1".to_owned()),
            pane_id: Some("w1:p3".to_owned()),
            socket: Some("/nonexistent/herdr.sock".to_owned()),
            ..crate::clients::herdr::HostEnv::default()
        };
        scene.host.herdr_bin = Some("/opt/herdr/bin/herdr".to_owned());
        scene.host.agent_resume =
            herdr::AgentResume::new(line.iter().map(|word| (*word).to_owned()).collect(), None);
        scene
    }

    fn resume_reports(scene: &Scene) -> Vec<Vec<String>> {
        scene
            .runner
            .args_to("/opt/herdr/bin/herdr")
            .into_iter()
            .filter(|args| {
                args.get(1)
                    .is_some_and(|verb| verb == "report-agent-session")
            })
            .collect()
    }

    /// The wiring: a launch in a pane reports the line a restored pane types.
    #[test]
    fn an_agent_launched_in_a_pane_tells_herdr_how_to_start_it_again() {
        let scene = in_a_pane_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &["claude", "--resume", "u-1"],
        );

        let _ = a_session(
            &scene,
            Some(&RemoteCommand::argv(&[
                "claude",
                "--session-id",
                "u-1",
                "hi",
            ])),
        );

        let reports = resume_reports(&scene);
        let report = reports.first().expect("a resume report");
        assert_eq!(report[2], "w1:p3");
        let argv_at = report
            .iter()
            .position(|word| word == "--")
            .expect("an argv")
            + 1;
        assert_eq!(
            report[argv_at..],
            ["dl", "myws", "--", "claude", "--resume", "u-1"]
        );
    }

    /// A dev build resumes under itself: the line names the `dl` this process was
    /// started as, by file name, so `dl-next` does not come back as the released `dl`
    /// (devlaunch#677). Both lines: the one reported now and the hook's prefix.
    #[test]
    fn a_resume_line_names_the_dl_that_was_run() {
        let mut scene = in_a_pane_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &["claude", "--resume", "u-1"],
        );
        scene.host.invoked_as = Some("/home/u/.local/bin/dl-next".to_owned());
        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));
        let reports = resume_reports(&scene);
        let report = reports.first().expect("a resume report");
        let argv_at = report
            .iter()
            .position(|word| word == "--")
            .expect("an argv")
            + 1;
        assert_eq!(
            report[argv_at..],
            ["dl-next", "myws", "--", "claude", "--resume", "u-1"]
        );

        let line = ["claude", "--resume", "u-1"];
        let by_id: &[&str] = &["claude", "--resume"];
        let mut scene = consenting_and_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &line,
            Some(by_id),
        );
        scene.host.invoked_as = Some("dla-next".to_owned());
        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));
        assert_eq!(
            coordinated_ssh(&scene)
                .env
                .entries
                .get(herdr::RESUME_PREFIX_VAR)
                .map(String::as_str),
            Some("dl-next myws -- claude --resume")
        );
    }

    /// Nothing to resume without a command that is an agent, or outside a pane.
    #[test]
    fn a_launch_that_starts_no_agent_or_is_in_no_pane_reports_nothing() {
        let scene = in_a_pane_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &["claude", "--resume", "u-1"],
        );
        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["make", "test"])));
        assert_eq!(resume_reports(&scene), Vec::<Vec<String>>::new());

        let mut scene = in_a_pane_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &["claude", "--resume", "u-1"],
        );
        scene.host.herdr.in_pane = None;
        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));
        assert_eq!(resume_reports(&scene), Vec::<Vec<String>>::new());
    }

    /// The scene's fake, holding the session open until herdr has had `reports`
    /// resume reports, and answering the first one `resume_not_accepted`.
    ///
    /// The session is what stops the report beside it, so a session that ended at
    /// once would never let the report reach its second try.
    use crate::runner::{CapturedText, DetachOutcome, Invocation, Outcome, SpawnSpec};

    struct OpenUntilReported<'a> {
        fake: &'a FakeRunner,
        reports: usize,
        seen: Mutex<usize>,
        signal: std::sync::Condvar,
    }

    impl<'a> OpenUntilReported<'a> {
        const HERDR: &'static str = "/opt/herdr/bin/herdr";

        fn new(fake: &'a FakeRunner, reports: usize) -> Self {
            fake.script(
                [Self::HERDR, "pane", "report-agent-session"],
                Response::failed(
                    1,
                    r#"{"error":{"code":"resume_not_accepted","message":"report its state first"}}"#,
                ),
            );
            Self {
                fake,
                reports,
                seen: Mutex::new(0),
                signal: std::sync::Condvar::new(),
            }
        }

        /// Hold a session until the reports are in, or give up after five seconds.
        fn hold(&self, spec: &SpawnSpec) {
            if spec.program() == Self::HERDR {
                return;
            }
            let seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
            let _ = self
                .signal
                .wait_timeout_while(seen, Duration::from_secs(5), |seen| *seen < self.reports)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    impl Runner for OpenUntilReported<'_> {
        fn capture(&self, spec: &SpawnSpec) -> Outcome<CapturedText> {
            let outcome = self.fake.capture(spec);
            if spec.program() == Self::HERDR
                && spec.args().get(1).map(String::as_str) == Some("report-agent-session")
            {
                let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
                *seen += 1;
                // herdr has seen the agent by the second try: unscripted is exit 0.
                self.fake.clear_scripts();
                self.signal.notify_all();
            }
            outcome
        }

        fn passthrough(&self, spec: &SpawnSpec) -> Outcome {
            self.hold(spec);
            self.fake.passthrough(spec)
        }

        fn session(&self, spec: &SpawnSpec, on_stderr_line: &mut dyn FnMut(&str)) -> Outcome {
            self.hold(spec);
            self.fake.session(spec, on_stderr_line)
        }

        fn watched(&self, spec: &SpawnSpec, on_line: &mut dyn FnMut(&str)) -> Outcome {
            self.fake.watched(spec, on_line)
        }

        fn detach(&self, what: &Invocation) -> DetachOutcome {
            self.fake.detach(what)
        }
    }

    /// herdr refuses a report until it has seen the agent, which it sees by reading
    /// the session the report runs beside: so the report goes again a tick later,
    /// numbered after the first, and stops once the saved session holds it.
    #[test]
    fn a_resume_report_herdr_is_not_ready_for_is_sent_again_while_the_session_runs() {
        let mut scene = in_a_pane_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &["claude", "--resume", "u-1"],
        );
        scene.host.herdr.socket = Some(scene.dir.path().join("herdr.sock").display().to_string());
        std::fs::write(
            scene.dir.path().join("session.json"),
            r#"{"workspaces":[{"id":"w1","public_pane_numbers":{"7":3},"tabs":[{"panes":{"7":{"cwd":"/","agent_resume":{"source":"devlaunch:claude","agent":"claude","argv":["dl","myws","--","claude","--resume","u-1"]}}}}]}]}"#,
        )
        .expect("a saved session");
        let runner = OpenUntilReported::new(&scene.runner, 2);

        let token = HostToken::new();
        let claude_seen = ClaudeSeen::new();
        let context = SessionContext::new(&runner, &scene.host, &token, &claude_seen);
        let _ = workspace_ssh(
            &context,
            "myws",
            Some(&RemoteCommand::argv(&[
                "claude",
                "--session-id",
                "u-1",
                "hi",
            ])),
            None,
            &mut |_| {},
            &mut no_notices(),
        );

        let reports = resume_reports(&scene);
        let seqs: Vec<u128> = reports
            .iter()
            .map(|report| {
                let at = report
                    .iter()
                    .position(|word| word == "--seq")
                    .expect("a seq")
                    + 1;
                report[at].parse().expect("a number")
            })
            .collect();
        // Refused, then sent again: the session held open for exactly that.
        assert_eq!(seqs.len(), 2, "{reports:?}");
        assert!(
            seqs[0] < seqs[1],
            "herdr drops a report older than the last: {seqs:?}"
        );
    }

    /// A Scene whose pane has consented to container reporting and reaches the
    /// manager's `Ready` arm, with `dla`'s resume line and its `by_id` handed over.
    ///
    /// The binary is a real file, because `prepare` measures it; the forward and
    /// the probe are the fake's unscripted successes.
    fn consenting_and_resuming(scene: Scene, line: &[&str], by_id: Option<&[&str]>) -> Scene {
        let words = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect();
        let mut scene = reporting_in_a_pane(scene);
        let binary = scene.dir.path().join("herdr");
        std::fs::write(&binary, "herdr").expect("a herdr binary");
        scene.host.herdr.binary = Some(binary.display().to_string());
        scene.host.agent_resume = herdr::AgentResume::new(words(line), by_id.map(words));
        scene
    }

    /// The OpenSSH session: the one ssh call that carries the pane's coordinates.
    fn coordinated_ssh(scene: &Scene) -> crate::runner::Invocation {
        let pane = format!("SendEnv={}", herdr::PANE_VAR);
        let sessions: Vec<_> = scene
            .runner
            .calls_to("ssh")
            .into_iter()
            .map(|call| call.invocation().clone())
            .filter(|invocation| invocation.args.contains(&pane))
            .collect();
        assert_eq!(sessions.len(), 1, "{sessions:?}");
        sessions.into_iter().next().expect("one session")
    }

    /// The devpod session: `devpod ssh` with the pane's coordinates set.
    fn coordinated_devpod(scene: &Scene) -> Vec<String> {
        let pane = format!("{}=w1:p3", herdr::PANE_VAR);
        let sessions: Vec<Vec<String>> = scene
            .runner
            .args_to("devpod")
            .into_iter()
            .filter(|args| args.first().is_some_and(|verb| verb == "ssh") && args.contains(&pane))
            .collect();
        assert_eq!(sessions.len(), 1, "{sessions:?}");
        sessions.into_iter().next().expect("one session")
    }

    /// The wiring behind a restart after `/clear`: the hook's line reaches the
    /// container beside the other coordinates, on both transports, without the id.
    #[test]
    fn a_consented_pane_hands_the_container_the_line_to_resume_by_id() {
        let prefix = "dl myws -- IS_SANDBOX=1 claude --resume";
        let line = ["IS_SANDBOX=1", "claude", "--resume", "u-1"];
        let by_id: &[&str] = &["IS_SANDBOX=1", "claude", "--resume"];
        let command = RemoteCommand::argv(&["claude", "--session-id", "u-1"]);

        let scene = consenting_and_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &line,
            Some(by_id),
        );
        let (_, notices, _) = a_session(&scene, Some(&command));
        assert!(
            notices
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::SessionManagerReady { .. })),
            "{notices:?}"
        );
        let ssh = coordinated_ssh(&scene);
        assert!(
            ssh.args
                .contains(&format!("SendEnv={}", herdr::RESUME_PREFIX_VAR)),
            "{ssh:?}"
        );
        assert_eq!(
            ssh.env
                .entries
                .get(herdr::RESUME_PREFIX_VAR)
                .map(String::as_str),
            Some(prefix)
        );

        let mut scene = consenting_and_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &line,
            Some(by_id),
        );
        scene.host.stdout_tty = false;
        let _ = a_session(&scene, Some(&command));
        let devpod = coordinated_devpod(&scene);
        let at = devpod
            .iter()
            .position(|arg| *arg == format!("{}={prefix}", herdr::RESUME_PREFIX_VAR))
            .unwrap_or_else(|| panic!("no resume line: {devpod:?}"));
        assert_eq!(devpod[at - 1], "--set-env");
    }

    /// A line that cannot be reopened by id (codex, gemini, `--continue`) gives the
    /// hook nothing, rather than a prefix it would complete wrongly.
    #[test]
    fn a_consented_pane_with_no_line_by_id_hands_the_container_none() {
        let command = RemoteCommand::argv(&["codex"]);
        let line = ["codex", "resume", "--last"];

        let scene = consenting_and_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &line,
            None,
        );
        let _ = a_session(&scene, Some(&command));
        let ssh = coordinated_ssh(&scene);
        assert!(
            !ssh.args
                .iter()
                .any(|arg| arg.contains(herdr::RESUME_PREFIX_VAR)),
            "{ssh:?}"
        );
        assert_eq!(ssh.env.entries.get(herdr::RESUME_PREFIX_VAR), None);

        let mut scene = consenting_and_resuming(
            Scene::new().on_a_terminal(&["myws"]).with_running("myws"),
            &line,
            None,
        );
        scene.host.stdout_tty = false;
        let _ = a_session(&scene, Some(&command));
        let devpod = coordinated_devpod(&scene);
        assert!(
            !devpod
                .iter()
                .any(|arg| arg.contains(herdr::RESUME_PREFIX_VAR)),
            "{devpod:?}"
        );
    }

    #[test]
    fn the_profile_label_is_reported_even_when_the_manager_cannot_be_reached() {
        // The stale-label clear used to sit in `begin_reporting`'s `Ready` arm, which
        // is one exit out of five. No ssh config, no published alias, a forward that
        // would not start and a container that refused all return early, and every one
        // of them still opens the session -- so a pane that had run
        // `dl ws --claude-profile work` and was then reused for a launch that took one
        // of those paths kept asserting `profile=work` over a session on another
        // account. Reported first now, before any of them.
        let scene = reporting_in_a_pane(
            Scene::new()
                .on_a_terminal(&["myws"])
                .with_running("myws")
                .naming_a_claude_profile("work", true),
        );

        let _ = a_session_on_our_own_claude(&scene, Some(&RemoteCommand::argv(&["claude"])));

        let labelled: Vec<Vec<String>> = scene
            .runner
            .calls_to("/opt/herdr/bin/herdr")
            .iter()
            .map(|call| call.invocation().argv().to_vec())
            .filter(|argv| argv.iter().any(|word| word == "report-metadata"))
            .collect();
        assert!(
            labelled
                .iter()
                .any(|argv| argv.iter().any(|word| word.contains("profile=work"))),
            "no profile label was reported: {labelled:?}"
        );
    }

    /// The refusal `clients::claude` builds and nothing used to read.
    ///
    /// `NoToken::ProfileUnreadable` is documented where it is declared as "the one
    /// refusal that must stop a launch", and it was constructed, carried and dropped:
    /// `forwarded_claude` mapped every `Missing` to `None`, so `--claude-profile
    /// typo` started a session forwarding no token at all while the flag reported
    /// nothing. Every unit test around it passed, because they all asked
    /// `resolve_token` and none asked the launch.
    #[test]
    fn a_named_profile_with_no_credential_stops_the_session() {
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", false);

        match a_session_on_our_own_claude(&scene, Some(&RemoteCommand::argv(&["claude"]))) {
            Err(SessionRefused::ClaudeProfile { name, problem }) => {
                assert_eq!(name, "work");
                match problem {
                    ClaudeProfileProblem::NoCredential { directory } => assert!(
                        directory.ends_with("claude-profiles/work"),
                        // The directory and not the credential file: this string is
                        // what the message hands back as a `CLAUDE_CONFIG_DIR`.
                        "{directory}"
                    ),
                    other => panic!("expected NoCredential, got {other:?}"),
                }
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    #[test]
    fn a_refused_profile_spawns_nothing_at_all() {
        // The half that makes it a refusal rather than a message: the token is resolved
        // before the argv is built, so nothing reaches ssh or devpod. A session that
        // started and then complained would already have an agent in it asking for a
        // login.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", false);

        let _ = a_session_on_our_own_claude(&scene, Some(&RemoteCommand::argv(&["claude"])));

        assert!(scene.runner.calls_to("ssh").is_empty(), "openssh was run");
        assert!(
            scene
                .runner
                .calls_to("devpod")
                .iter()
                .all(|call| { call.invocation().argv().get(1).map(String::as_str) != Some("ssh") }),
            "devpod ssh was run"
        );
    }

    #[test]
    fn a_named_profile_that_is_logged_in_forwards_its_own_token() {
        // The other side of the same branch, so the refusal cannot be satisfied by
        // refusing everything.
        let scene = Scene::new()
            .on_a_terminal(&["myws"])
            .with_running("myws")
            .naming_a_claude_profile("work", true);

        a_session_on_our_own_claude(&scene, Some(&RemoteCommand::argv(&["claude"])))
            .expect("a session");

        let calls = scene.runner.calls_to("ssh");
        let call = calls.last().expect("an openssh session");
        assert_eq!(
            call.invocation()
                .env
                .entries
                .get("CLAUDE_CODE_OAUTH_TOKEN")
                .map(String::as_str),
            Some("not-a-real-token-from-the-profile"),
        );
    }

    #[test]
    fn an_ordinary_missing_login_stays_silent_and_starts_the_session() {
        // The behaviour the refusal must not swallow. A host that never ran `claude`,
        // a macOS host whose login is in the keychain and an opted-out host are all
        // ordinary, and none of them named an account for this launch. Warning here
        // would fire on every launch of every host that does not use Claude.
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");

        a_session_on_our_own_claude(&scene, Some(&RemoteCommand::argv(&["echo", "hi"])))
            .expect("a session");

        let calls = scene.runner.calls_to("ssh");
        let call = calls.last().expect("an openssh session");
        assert!(
            !call
                .invocation()
                .env
                .entries
                .contains_key("CLAUDE_CODE_OAUTH_TOKEN"),
            "nothing to forward, and nothing forwarded",
        );
    }

    #[test]
    fn a_profile_name_that_could_not_be_a_directory_names_the_rule() {
        let mut scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");
        scene.host.claude_profiles_root = Some(scene.dir.path().join("claude-profiles"));
        scene.host.claude.profile = Some("../../etc".to_owned());

        match a_session_on_our_own_claude(&scene, Some(&RemoteCommand::argv(&["claude"]))) {
            Err(SessionRefused::ClaudeProfile { name, problem }) => {
                assert_eq!(name, "../../etc");
                // No directory, because the name was refused before one was built from
                // it. A path here would mean a traversal had been composed and only
                // then failed on a read.
                assert_eq!(problem, ClaudeProfileProblem::NotAName);
            }
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    /// The wiring `clients::herdr`'s own tests cannot reach.
    ///
    /// Its unit tests know that `claude` is an agent and that the name belongs in
    /// the environment rather than in argv; only this one knows the launch flow
    /// actually asks. The environment is where it has to land: a session manager
    /// reads `/proc/<pid>/environ` of the pane's processes, and argv is also the
    /// one place another user on the host could read it from.
    #[test]
    fn a_command_that_names_an_agent_names_it_to_the_ssh_child() {
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");

        let _ = a_session(
            &scene,
            Some(&RemoteCommand::argv(&["claude", "fix the bug"])),
        );

        let calls = scene.runner.calls_to("ssh");
        let call = calls.last().expect("an openssh session");
        assert_eq!(
            call.invocation()
                .env
                .entries
                .get(herdr::AGENT_VAR)
                .map(String::as_str),
            Some("claude"),
        );
        assert!(
            !call.argv().iter().any(|arg| arg.contains(herdr::AGENT_VAR)),
            "the name must not travel in argv: {:?}",
            call.argv()
        );
    }

    /// The same name on the other transport, which the launch picks and the caller
    /// does not.
    ///
    /// `Route::DevpodCommand` is where `dl <ws> -- claude` lands whenever the
    /// OpenSSH route is unavailable: no alias published yet (a workspace devpod has
    /// only just created), no ssh config, or output redirected. The agent's name
    /// reached the OpenSSH route alone, so on any of those the launch was silently
    /// nameless -- and `dla`, which sets the variable in its own process before
    /// exec'ing, covered both routes all along.
    #[test]
    fn a_command_that_names_an_agent_names_it_on_the_devpod_route_too() {
        let scene = Scene::new().with_running("myws");

        let _ = a_session(
            &scene,
            Some(&RemoteCommand::argv(&["claude", "fix the bug"])),
        );

        let calls = scene.runner.calls_to("devpod");
        let call = calls.last().expect("a devpod session");
        assert_eq!(
            call.invocation()
                .env
                .entries
                .get(herdr::AGENT_VAR)
                .map(String::as_str),
            Some("claude"),
            "the devpod child carries no agent name, so herdr reads none off it"
        );
        assert!(
            !call.argv().iter().any(|arg| arg.contains(herdr::AGENT_VAR)),
            "the name must not travel into the container: {:?}",
            call.argv()
        );
    }

    /// The other half, and the one that keeps a manager honest: a command that is
    /// not an agent must leave the launch exactly as it was, rather than claiming
    /// the pane holds an agent nothing has detection rules for.
    #[test]
    fn an_ordinary_command_names_no_agent() {
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");

        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["make", "test"])));

        let calls = scene.runner.calls_to("ssh");
        let call = calls.last().expect("an openssh session");
        assert_eq!(call.invocation().env.entries.get(herdr::AGENT_VAR), None);
    }

    #[test]
    fn an_interactive_attach_is_one_devpod_ssh_and_nothing_else() {
        let scene = Scene::new().with_running("myws");

        let (session, _, _) = a_session(&scene, None);

        assert_eq!(session, Ok(Session::RemoteExit { status: 0 }));
        assert_eq!(
            scene.devpod_commands(),
            vec![vec!["ssh".to_owned(), "myws".to_owned()]]
        );
    }

    #[test]
    fn a_command_asks_devpod_to_log_in_json_and_an_attach_does_not() {
        // The two halves of the scoping decision, side by side, because the
        // difference between them is the whole of it. A command gets no pty, so
        // the container's stderr comes back through devpod's stream logger and
        // json is what lets `clients::devpod`'s filter unwrap it. An attach gets
        // one, the container's stderr never touches that stream, and the only
        // thing json would change is the look of devpod's own warnings to the
        // person reading them.
        let scene = Scene::new().with_running("myws");

        let (_, _, _) = a_session(&scene, Some(&RemoteCommand::argv(&["echo", "hi"])));
        assert!(
            scene.devpod_commands()[0].contains(&"--log-output".to_owned()),
            "{:?}",
            scene.devpod_commands()
        );

        let attaching = Scene::new().with_running("myws");
        let (_, _, _) = a_session(&attaching, None);
        assert_eq!(
            attaching.devpod_commands(),
            vec![vec!["ssh".to_owned(), "myws".to_owned()]],
            "an interactive attach logs exactly as it did"
        );
    }

    #[test]
    fn a_one_shot_command_travels_as_the_shlex_quoted_payload() {
        let scene = Scene::new().with_running("myws");

        let (session, _, _) = a_session(&scene, Some(&RemoteCommand::argv(&["echo", "hi"])));

        assert_eq!(session, Ok(Session::RemoteExit { status: 0 }));
        assert_eq!(
            scene.devpod_commands(),
            vec![vec![
                "ssh".to_owned(),
                "myws".to_owned(),
                "--log-output".to_owned(),
                "json".to_owned(),
                "--command".to_owned(),
                "bash -lc 'echo hi'".to_owned(),
            ]]
        );
    }

    #[test]
    fn a_workdir_becomes_a_devpod_flag_and_an_empty_one_becomes_nothing() {
        // devpod falls back to $HOME when given a path that does not exist in the
        // container, so an empty workdir must not become `--workdir ''`.
        let scene = Scene::new().with_running("myws");
        let token = HostToken::new();

        for (workdir, expected) in [
            (
                Some("/workspaces/myws"),
                vec![
                    "ssh".to_owned(),
                    "myws".to_owned(),
                    "--workdir".to_owned(),
                    "/workspaces/myws".to_owned(),
                ],
            ),
            (Some(""), vec!["ssh".to_owned(), "myws".to_owned()]),
            (None, vec!["ssh".to_owned(), "myws".to_owned()]),
        ] {
            scene.runner.forget_calls();

            let claude_seen = ClaudeSeen::new();
            let context = SessionContext::new(&scene.runner, &scene.host, &token, &claude_seen);
            let _ = workspace_ssh(
                &context,
                "myws",
                None,
                workdir,
                &mut nowhere,
                &mut no_notices(),
            );

            assert_eq!(scene.devpod_commands(), vec![expected], "{workdir:?}");
        }
    }

    #[test]
    fn the_openssh_transport_carries_the_same_payload_under_a_pty() {
        // Both transports must deliver the same command to the same shell.
        //
        // And the argv names the config the alias was read out of. This is the
        // whole of `workspace_ssh` measured at once, and it is the assertion that
        // was missing: devlaunch#421's first half taught dl to *read* devpod's real
        // config, and the argv still said `ssh -t myws.devpod` with no `-F` -- so on
        // a host publishing anywhere but `~/.ssh/config`, dl decided it had a
        // terminal and then handed OpenSSH an alias OpenSSH could not resolve.
        // `on_a_terminal` publishes into `$DEVPOD_SSH_CONFIG` and leaves no
        // `~/.ssh/config`, which is exactly that host.
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");
        let published = published_config(&scene.host);
        let socket = ssh::Reuse::derive(&scene.host.ssh_control_dir(), "myws", &[], None);
        let ssh::Reuse::Multiplexed(socket) = socket else {
            panic!("a scratch cache is short enough to multiplex through");
        };

        let (session, _, _) = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));

        assert_eq!(
            session,
            Ok(Session::Terminal {
                exit: Exit::Code(0)
            })
        );
        assert_eq!(
            scene.runner.argvs(),
            vec![vec![
                "ssh".to_owned(),
                "-F".to_owned(),
                published.display().to_string(),
                "-t".to_owned(),
                "-o".to_owned(),
                "ControlMaster=auto".to_owned(),
                "-o".to_owned(),
                format!("ControlPath={}", socket.as_path().display()),
                "-o".to_owned(),
                "ControlPersist=60".to_owned(),
                "myws.devpod".to_owned(),
                "bash -lc claude".to_owned(),
            ]]
        );
        // Not merely "a -F": the file named is the one holding the alias, and it
        // is not the home default OpenSSH would have gone to on its own.
        assert_eq!(ssh::alias_in(&published, "myws"), ssh::Alias::Published);
        assert_ne!(
            published,
            scene.dir.path().join("home").join(".ssh").join("config")
        );
    }

    #[test]
    fn the_session_reports_the_remote_programs_status_and_not_devpods() {
        // devpod exits 1 next to every remote status, so 1 is never the answer.
        let scene = Scene::new().with_running("myws");
        scene.runner.script(
            ["devpod", "ssh"],
            Response::failed(
                1,
                "20:41:27 fatal tunnel to container: run in container: \
                 ssh session: Process exited with status 130\n",
            ),
        );

        let (session, _notices, said) = a_session(&scene, None);

        assert_eq!(session, Ok(Session::RemoteExit { status: 130 }));
        assert_eq!(session.expect("a session").exit_status(), 130);
        assert_eq!(
            said,
            Vec::<String>::new(),
            "nothing has gone wrong, so nothing reaches the user"
        );
    }

    #[test]
    fn a_devpod_that_really_failed_reports_its_own_ending_and_its_words() {
        let scene = Scene::new().with_running("myws");
        scene.runner.script(
            ["devpod", "ssh"],
            Response::failed(
                1,
                "20:41:27 fatal tunnel to container: connection refused\n",
            ),
        );

        let (session, _notices, said) = a_session(&scene, None);

        assert_eq!(
            session,
            Ok(Session::DevpodFailed {
                exit: Exit::Code(1)
            })
        );
        assert_eq!(
            said,
            vec!["20:41:27 fatal tunnel to container: connection refused".to_owned()],
            "devpod's own words reach the user as the session runs"
        );
        assert!(_notices.contains(&LaunchNotice::DevpodSessionFailed {
            exit: Exit::Code(1)
        }));
    }

    #[test]
    fn a_failing_command_in_the_workspace_fails_dl_too() {
        for code in [0, 1, 42, 130] {
            let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");
            scene.runner.script(["ssh"], Response::exited(code));

            let (session, _, _) = a_session(&scene, Some(&RemoteCommand::argv(&["false"])));

            assert_eq!(
                session.expect("a session").exit_status(),
                code,
                "exit {code}"
            );
        }
    }

    #[test]
    fn an_openssh_that_is_not_installed_is_its_own_refusal() {
        // Not devpod's: telling someone to install devpod when devpod is present
        // and working sends them the wrong way.
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");
        scene.runner.script_missing("ssh");

        let (session, _, _) = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));

        assert_eq!(session, Err(SessionRefused::Ssh(ssh::NotRun::NotInstalled)));
    }

    #[test]
    fn the_argv_of_the_session_is_reported_before_it_starts() {
        let scene = Scene::new().with_running("myws");

        let (_, notices, _) = a_session(&scene, Some(&RemoteCommand::argv(&["echo", "hi"])));

        assert!(notices.contains(&LaunchNotice::SshCommand {
            argv: vec![
                "devpod".to_owned(),
                "ssh".to_owned(),
                "myws".to_owned(),
                "--log-output".to_owned(),
                "json".to_owned(),
                "--command".to_owned(),
                "bash -lc 'echo hi'".to_owned(),
            ]
        }));
    }

    // -------------------------------------------------- the token forwarding

    /// A host logged in through an exported `GH_TOKEN`, which costs no subprocess.
    fn logged_in(scene: Scene) -> Scene {
        let mut scene = scene;
        scene.host.gh = gh::HostEnv {
            disable: None,
            gh_token: Some("gho_secretvalue".to_owned()),
            github_token: None,
        };
        scene
    }

    #[test]
    fn the_up_carries_the_token_in_a_private_file_and_never_in_argv() {
        // `devpod up` runs for minutes while an image builds, and its argv is
        // readable by every user on the host for that whole time.
        let scene = logged_in(Scene::new());
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let request = UpRequest::new(
            "myws",
            Naming::Create {
                workspace_id: "myws",
            },
        );

        let outcome = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &request,
            None,
            &mut no_notices(),
        );

        assert_eq!(outcome, Ok(UpOutcome::Started));
        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        let named = up
            .iter()
            .position(|arg| arg == "--workspace-env-file")
            .expect("the flag");
        assert_eq!(named, up.len() - 2, "and it is appended last: {up:?}");
        assert!(
            !up.iter().any(|arg| arg.contains("gho_secretvalue")),
            "{up:?}"
        );
    }

    #[test]
    fn the_staged_token_file_is_gone_once_the_up_is_over() {
        let scene = logged_in(Scene::new());
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();

        let _ = workspace_up(
            &mut context,
            &scene.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &UpRequest::new(
                "myws",
                Naming::Create {
                    workspace_id: "myws",
                },
            ),
            None,
            &mut no_notices(),
        );

        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        let path = up.last().expect("the file's path");
        assert!(!Path::new(path).exists(), "{path} outlived the up");
    }

    #[test]
    fn the_session_names_the_variable_and_carries_the_value_in_the_environment() {
        // ps must never show the token, so only the variable name is an argument.
        let scene = logged_in(Scene::new().with_running("myws"));

        let _ = a_session(&scene, None);

        let call = scene
            .runner
            .calls_to("devpod")
            .into_iter()
            .find(|call| call.args().first().map(String::as_str) == Some("ssh"))
            .expect("a session");
        assert!(call.argv().contains(&"--send-env".to_owned()), "{call:?}");
        assert!(call.argv().contains(&"GH_TOKEN".to_owned()), "{call:?}");
        assert!(
            !call
                .argv()
                .iter()
                .any(|arg| arg.contains("gho_secretvalue")),
            "{call:?}"
        );
        assert_eq!(
            call.invocation()
                .env
                .entries
                .get("GH_TOKEN")
                .map(String::as_str),
            Some("gho_secretvalue")
        );
    }

    #[test]
    fn the_openssh_transport_forwards_the_same_token_by_name() {
        let scene = logged_in(Scene::new().on_a_terminal(&["myws"]).with_running("myws"));

        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));

        let argv = scene
            .runner
            .argvs()
            .into_iter()
            .next()
            .expect("an ssh call");
        assert!(argv.contains(&"SendEnv=GH_TOKEN".to_owned()), "{argv:?}");
        assert!(!argv.iter().any(|arg| arg.contains("gho_secretvalue")));
    }

    #[test]
    fn a_run_with_a_token_and_a_run_without_never_share_a_master() {
        // devlaunch#389's silent failure, closed at the flow rather than at the
        // digest: a master opened by the run with no token filters `SendEnv`
        // against its own empty permit list, so the run *with* a token would get
        // an empty `GH_TOKEN` and an unauthenticated `gh` at exit 0. The two runs
        // cannot find each other's socket, so the state has nowhere to happen.
        //
        // The file names are compared rather than the whole paths, because each
        // scene has a scratch cache of its own; the name is the key.
        let with_token = logged_in(Scene::new().on_a_terminal(&["myws"]).with_running("myws"));
        let without = Scene::new().on_a_terminal(&["myws"]).with_running("myws");

        let _ = a_session(&with_token, Some(&RemoteCommand::argv(&["claude"])));
        let _ = a_session(&without, Some(&RemoteCommand::argv(&["claude"])));

        let keyed = |scene: &Scene| -> String {
            let argv = scene
                .runner
                .argvs()
                .into_iter()
                .next()
                .expect("an ssh call");
            let path = argv
                .iter()
                .find_map(|arg| arg.strip_prefix("ControlPath="))
                .unwrap_or_else(|| panic!("no ControlPath in {argv:?}"))
                .to_owned();
            Path::new(&path)
                .file_name()
                .and_then(|name| name.to_str())
                .expect("a socket name")
                .to_owned()
        };

        assert!(
            keyed(&with_token) != keyed(&without),
            "a permit list of [GH_TOKEN] and one of [] share a master, so the \
             forwarded token would be filtered away in silence"
        );
    }

    #[test]
    fn the_control_socket_lives_under_devlaunchs_own_cache_directory() {
        // Under `XDG_CACHE_HOME` like the rest of dl's storage, in a leaf of its
        // own so the cache's walkers do not read it as a repo, and `dl --purge`
        // takes it away with everything else.
        let scene = Scene::new().on_a_terminal(&["myws"]).with_running("myws");

        let _ = a_session(&scene, Some(&RemoteCommand::argv(&["claude"])));

        let argv = scene
            .runner
            .argvs()
            .into_iter()
            .next()
            .expect("an ssh call");
        let path = argv
            .iter()
            .find_map(|arg| arg.strip_prefix("ControlPath="))
            .unwrap_or_else(|| panic!("no ControlPath in {argv:?}"));
        assert_eq!(
            Path::new(path).parent(),
            Some(scene.host.ssh_control_dir().as_path())
        );
        assert!(scene.host.ssh_control_dir().is_dir());
    }

    #[test]
    fn no_token_means_no_forwarding_flags_at_all() {
        // The default scene has forwarding opted out.
        let scene = Scene::new().with_running("myws");

        let _ = a_session(&scene, None);

        assert_eq!(
            scene.devpod_commands(),
            vec![vec!["ssh".to_owned(), "myws".to_owned()]]
        );
    }

    #[test]
    fn gh_is_only_asked_once_per_launch_and_reports_once() {
        // Asking twice can mean unlocking a keyring twice in one `dl` run — and
        // warning twice about one host that has no login.
        let scene = Scene::new();
        let host = gh::HostEnv::default();
        scene.runner.script(
            ["gh", "auth", "token"],
            Response::failed(1, "not logged in\n"),
        );
        let token = HostToken::new();
        let mut notices = no_notices();

        assert_eq!(token.token(&scene.runner, &host, &mut notices), None);
        assert_eq!(token.token(&scene.runner, &host, &mut notices), None);

        assert_eq!(scene.runner.args_to("gh").len(), 1, "asked once");
        assert_eq!(
            notices,
            vec![LaunchNotice::NoGitHubToken(GhEvent::Refused {
                exit: Exit::Code(1)
            })],
            "and reported once"
        );
    }

    #[test]
    fn a_launch_that_forwards_the_token_twice_asks_gh_once() {
        // One run hands the token to both `devpod up` and `devpod ssh`.
        let scene = Scene::new();
        let mut logged_in = scene;
        logged_in.host.gh = gh::HostEnv::default();
        logged_in.runner.script(
            ["gh", "auth", "token"],
            Response::stdout(format!("gho_{}\n", "a".repeat(36))),
        );
        let token = HostToken::new();
        let mut notices = no_notices();
        let mut context = CommandContext::new(&logged_in.runner);

        let _ = workspace_up(
            &mut context,
            &logged_in.host,
            &token,
            &ClaudeSeen::new(),
            &NoProvisioning,
            &UpRequest::new(
                "myws",
                Naming::Create {
                    workspace_id: "myws",
                },
            ),
            None,
            &mut notices,
        );
        let _ = attaching(&logged_in, &token, "myws", None, &mut notices);

        assert_eq!(logged_in.runner.args_to("gh").len(), 1);
        assert_eq!(
            notices
                .iter()
                .filter(|notice| matches!(notice, LaunchNotice::NoGitHubToken(_)))
                .count(),
            0
        );
    }

    #[test]
    fn a_token_the_host_exported_is_worth_no_subprocess() {
        let scene = logged_in(Scene::new());
        let token = HostToken::new();

        assert!(
            token
                .token(&scene.runner, &scene.host.gh, &mut no_notices())
                .is_some()
        );
        assert_eq!(scene.runner.args_to("gh").len(), 0);
    }

    // ---------------------------------------------------- the dotfiles refresh

    #[test]
    fn the_refresh_gate_is_off_unless_it_is_switched_on() {
        // devpod applies dotfiles when it *provisions* a workspace, and closing
        // that gap costs a round trip in front of every shell — so the people who
        // want it say so (devlaunch#183).
        assert_eq!(
            DotfilesRefresh::from_host(&Host::default()),
            DotfilesRefresh::Off
        );
        for denial in ["", "0", "false", "no", "FALSE", " no "] {
            let host = Host {
                dotfiles_on_attach: Some(denial.to_owned()),
                ..Host::default()
            };
            assert_eq!(
                DotfilesRefresh::from_host(&host),
                DotfilesRefresh::Off,
                "{denial:?}"
            );
        }
        let host = Host {
            dotfiles_on_attach: Some("1".to_owned()),
            ..Host::default()
        };
        assert_eq!(
            DotfilesRefresh::from_host(&host),
            DotfilesRefresh::Requested
        );
    }

    #[test]
    fn the_refresh_command_updates_chezmoi_and_syncs_pixi() {
        let command = dotfiles_command(Some("https://example/dots"), None);

        assert!(command.contains("chezmoi update --force"), "{command}");
        assert!(command.contains("pixi global sync"), "{command}");
        // Bare, not quoted: every character of the URL is in `shlex.quote`'s safe
        // set, so Python leaves it alone too.
        assert!(
            command.contains("git clone https://example/dots \"$DOTFILES_DIR\""),
            "the fallback clones the configured remote: {command}"
        );
    }

    #[test]
    fn the_retry_cannot_turn_a_source_dir_that_is_not_a_repo_into_an_empty_one() {
        // `chezmoi init` with no repo argument `git init`s the source directory
        // when it is not already a repository, and the repo it makes has no
        // upstream -- so `update` fails with `no tracking information`, forever,
        // because every later refresh finds a repository and `init` is a no-op.
        // An actionable `not a git repository` becomes a permanent failure with
        // its own diagnosis destroyed. Verified against chezmoi 2.72.
        //
        // So the retry asks first, and the question is asked of the source
        // directory chezmoi itself names rather than a path spelled here.
        let command = dotfiles_command(None, None);

        let guard = command
            .find("rev-parse --git-dir")
            .expect("the retry is guarded on the source dir being a repository");
        let reinit = command
            .find("chezmoi init")
            .expect("the retry still re-initialises");
        assert!(
            guard < reinit,
            "the guard has to run before `init`, or `init` has already made the repo"
        );
        assert!(
            command.contains("chezmoi source-path"),
            "asking chezmoi where its source is, rather than hardcoding a path -- \
             CLAUDE.md's rule that no /home/<user> path is written down"
        );

        // And the notice is inside the guard, so a network failure or a dirty
        // source tree is no longer announced as a config problem.
        let notice = command
            .find("Re-initialising")
            .expect("the retry still says what it is doing");
        assert!(
            guard < notice,
            "the notice claims a diagnosis the guard makes"
        );
    }

    #[test]
    fn the_re_init_answers_its_own_config_prompts() {
        // `--force` is chezmoi's "make all changes without prompting", which is
        // about changes and not about the `prompt*` functions a config template
        // calls. Without `--promptDefaults` the retry cannot fix its own
        // motivating case: a dotfiles repo that adds a `promptString` variable
        // makes `init` ask for it, and this runs with nobody watching -- dying on
        // `could not open a new TTY` where there is no terminal, and blocking
        // where there is one.
        let command = dotfiles_command(None, None);
        let init = command
            .split("chezmoi init")
            .nth(1)
            .expect("the retry re-initialises");
        let init = init.split("&&").next().expect("the init call's own words");

        assert!(
            init.contains("--promptDefaults"),
            "a prompt function must return its default: {init}"
        );
        assert!(
            init.contains("--no-tty"),
            "a prompt with no default must be a fast error, not a hang inside the \
             bound: {init}"
        );
    }

    #[test]
    fn a_refresh_that_cannot_apply_re_renders_its_config_and_tries_again() {
        // A workspace's chezmoi config is rendered once, at create. When the
        // dotfiles repo later adds a template variable, the pull succeeds and
        // every apply after it dies on `map has no entry for key` -- so the
        // command meant to bring a stale workspace forward was the one command
        // that could not, and no number of repeats helped. The retry must run
        // `init` *after* a failed `update`, because the template naming the new
        // variable arrives in that update's pull.
        let command = dotfiles_command(Some("https://example/dots"), None);

        let first = command
            .find("chezmoi update --force")
            .expect("the refresh still updates");
        let reinit = command
            .find("chezmoi init --force")
            .expect("a failed update re-renders the config");
        let retry = command[reinit..]
            .find("chezmoi update --force")
            .map(|at| at + reinit)
            .expect("and applies again with it");

        assert!(first < reinit, "the pull comes first: {command}");
        assert!(reinit < retry, "then the config, then the apply: {command}");
        assert!(
            command[first..reinit].contains("||"),
            "the re-init is the failure branch, not an unconditional second step: {command}"
        );
        // The sync is downstream of the whole attempt: a workspace that could not
        // apply its dotfiles has no new manifest worth syncing.
        assert!(
            retry < command.find("pixi global sync").expect("and then syncs"),
            "{command}"
        );
    }

    #[test]
    fn a_refresh_with_no_dotfiles_url_says_so_and_exits_one() {
        let command = dotfiles_command(None, None);

        assert!(
            command.contains("chezmoi not found and no DOTFILES_URL configured"),
            "{command}"
        );
        assert!(command.contains("exit 1"), "{command}");
    }

    #[test]
    fn the_automatic_refresh_carries_its_own_deadline_into_the_container() {
        // An unreachable dotfiles remote must hand the shell over rather than sit
        // in front of it, and nothing on dl's side bounds a `chezmoi update`
        // blocked on a network read. The bound is spent inside the container so
        // the process actually waiting dies with the shell that started it.
        let bounded = dotfiles_command(None, Some(DOTFILES_ATTACH_TIMEOUT));

        assert!(bounded.starts_with("timeout 60 bash -c "), "{bounded}");
        assert!(DOTFILES_ATTACH_TIMEOUT > Duration::ZERO);
    }

    #[test]
    fn a_typed_refresh_is_left_unbounded() {
        // `dl <ws> dotfiles` is typed, in the foreground, interruptible, and
        // sometimes a legitimately slow first `pixi global sync`.
        let unbounded = dotfiles_command(None, None);

        assert!(!unbounded.contains("timeout "), "{unbounded}");
    }

    #[test]
    fn an_opted_in_interactive_attach_refreshes_before_the_shell() {
        // The order is the feature: the shell being handed over is the one that
        // reads the new dotfiles.
        let mut scene = Scene::new().with_running("myws");
        scene.host.dotfiles_on_attach = Some("1".to_owned());
        let token = HostToken::new();

        let session = attaching(&scene, &token, "myws", None, &mut no_notices());

        assert_eq!(session, Ok(Session::RemoteExit { status: 0 }));
        let commands = scene.devpod_commands();
        assert_eq!(
            scene.devpod_heads(),
            vec![
                vec!["context".to_owned(), "options".to_owned()],
                vec!["ssh".to_owned(), "myws".to_owned()],
                vec!["ssh".to_owned(), "myws".to_owned()],
            ]
        );
        // `ssh myws --log-output json --command <payload>`: the payload is the
        // sixth word, and the json flag is on the refresh because it is a command
        // and not the attach below it.
        assert!(commands[1][5].contains("chezmoi update"), "{commands:?}");
        assert_eq!(commands[2], vec!["ssh".to_owned(), "myws".to_owned()]);
    }

    #[test]
    fn a_one_shot_command_is_not_worth_a_refresh() {
        // The command renders no prompt and sources no interactive shell, so a
        // refresh in front of it buys it nothing and costs it a round trip. This
        // is the shape wayfinder hands dl for every agent launch.
        let mut scene = Scene::new().with_running("myws");
        scene.host.dotfiles_on_attach = Some("1".to_owned());
        let token = HostToken::new();

        let _ = attaching(
            &scene,
            &token,
            "myws",
            Some(&RemoteCommand::argv(&["echo", "hi"])),
            &mut no_notices(),
        );

        assert_eq!(
            scene.devpod_commands(),
            vec![vec![
                "ssh".to_owned(),
                "myws".to_owned(),
                "--log-output".to_owned(),
                "json".to_owned(),
                "--command".to_owned(),
                "bash -lc 'echo hi'".to_owned(),
            ]]
        );
    }

    #[test]
    fn an_attach_with_the_switch_off_spawns_nothing_but_the_session() {
        let scene = Scene::new().with_running("myws");
        let token = HostToken::new();

        let echo = RemoteCommand::argv(&["echo", "hi"]);
        for command in [None, Some(&echo)] {
            scene.runner.forget_calls();

            let _ = attaching(&scene, &token, "myws", command, &mut no_notices());

            assert_eq!(scene.devpod_commands().len(), 1, "{command:?}");
        }
    }

    #[test]
    fn the_handover_names_the_terminal_before_the_session_takes_it() {
        // Ordering is the whole property. After the session starts, this process
        // may not print again for hours -- so a title said even one notice late is
        // a title that arrives when the work is over. It goes in front of the
        // dotfiles refresh too, which is why it is the first thing the attach does
        // rather than the last thing before the ssh.
        let mut scene = Scene::new().with_running("myws");
        scene.host.stderr_tty = true;
        scene.host.dotfiles_on_attach = Some("1".to_owned());
        let token = HostToken::new();
        let mut notices = Vec::new();

        let _ = attaching(&scene, &token, "myws", None, &mut notices);

        assert_eq!(
            notices.first(),
            Some(&LaunchNotice::TerminalTitle(TerminalTitle::Write(
                "\x1b]2;myws\x07".to_owned()
            ))),
            "{notices:?}"
        );
    }

    #[test]
    fn a_handover_that_names_no_terminal_still_says_so() {
        // `Off` is said rather than skipped, so the sink is the one place that
        // decides nothing gets written. A caller that filtered here would be the
        // second place deciding it, and the two would drift.
        let scene = Scene::new().with_running("myws");
        let token = HostToken::new();
        let mut notices = Vec::new();

        let _ = attaching(&scene, &token, "myws", None, &mut notices);

        assert_eq!(
            notices.first(),
            Some(&LaunchNotice::TerminalTitle(TerminalTitle::Off)),
            "{notices:?}"
        );
    }

    #[test]
    fn the_handover_names_the_herdr_tab_beside_the_terminal_it_names() {
        // Beside the escape and in front of the session, for the escape's own
        // reason: after the ssh takes the terminal this process may not run again
        // for hours, and a tab named then is a tab named after the work is over.
        //
        // Second rather than first because the escape is the one with the deadline
        // -- it is racing the shell prompt that repaints the title -- while a tab
        // label is written once and stays. Neither is allowed to wait for the
        // dotfiles refresh, which is why both sit in front of it.
        let mut scene = Scene::new().with_running("myws");
        scene.host.stderr_tty = true;
        scene.host.herdr_tab_id = Some("w8:tB".to_owned());
        scene.host.dotfiles_on_attach = Some("1".to_owned());
        let token = HostToken::new();
        let mut notices = Vec::new();

        let _ = attaching(&scene, &token, "myws", None, &mut notices);

        assert_eq!(
            notices.get(1),
            Some(&LaunchNotice::HerdrTab(HerdrTabRename::Run {
                bin: HERDR_BIN_FALLBACK.to_owned(),
                tab_id: "w8:tB".to_owned(),
                label: "myws".to_owned(),
            })),
            "{notices:?}"
        );
    }

    #[test]
    fn a_handover_outside_herdr_still_says_it_is_naming_no_tab() {
        // `Off` said rather than skipped, for the reason the title's `Off` is said:
        // the sink is the single place that decides nothing happens. A caller that
        // filtered here would be a second place deciding it.
        let mut scene = Scene::new().with_running("myws");
        scene.host.stderr_tty = true;
        let token = HostToken::new();
        let mut notices = Vec::new();

        let _ = attaching(&scene, &token, "myws", None, &mut notices);

        assert_eq!(
            notices.get(1),
            Some(&LaunchNotice::HerdrTab(HerdrTabRename::Off)),
            "{notices:?}"
        );
    }

    // ------------------------------------------------- stage one: the plan

    #[test]
    fn a_git_triple_is_planned_with_its_remote() {
        assert_eq!(
            plan("blooop/devlaunch@wayfinder/devlaunch-7"),
            Ok(Plan::Triple {
                owner: "blooop".to_owned(),
                repo: "devlaunch".to_owned(),
                branch: Some("wayfinder/devlaunch-7".to_owned()),
                remote_url: "git@github.com:blooop/devlaunch.git".to_owned(),
            })
        );
        assert_eq!(
            plan("blooop/devlaunch"),
            Ok(Plan::Triple {
                owner: "blooop".to_owned(),
                repo: "devlaunch".to_owned(),
                branch: None,
                remote_url: "git@github.com:blooop/devlaunch.git".to_owned(),
            })
        );
    }

    #[test]
    fn an_owner_or_repo_that_would_traverse_the_cache_is_refused_before_anything_is_locked() {
        // `ensure_repo` joins repos_dir/<owner>/<repo> and would otherwise act on
        // a traversal first and reject it after: `x/..` resolves to repos_dir
        // itself and `../x` leaves it entirely.
        assert_eq!(
            plan("x/.."),
            Err(UnsafeName {
                part: NamePart::Repo,
                name: "..".to_owned()
            })
        );
    }

    #[test]
    fn a_bare_name_is_planned_as_a_workspace_devpod_already_has() {
        // Everything creatable is a path or a git spec and matched first.
        assert_eq!(
            plan("devlaunch-main-abcdefgh"),
            Ok(Plan::Existing {
                name: "devlaunch-main-abcdefgh".to_owned()
            })
        );
    }

    #[test]
    fn a_github_tree_link_is_planned_as_the_triple_it_names() {
        // Not handed to devpod as a URL: devpod clones `.../tree/<branch>` as a
        // repository name and GitHub refuses it.
        assert_eq!(
            plan("https://github.com/owner/repo/tree/feature/x"),
            plan("owner/repo@feature/x")
        );
        assert_eq!(
            plan("https://github.com/owner/repo/tree/feature/x"),
            Ok(Plan::Triple {
                owner: "owner".to_owned(),
                repo: "repo".to_owned(),
                branch: Some("feature/x".to_owned()),
                remote_url: "git@github.com:owner/repo.git".to_owned(),
            })
        );
        assert_eq!(
            plan("https://github.com/../repo/tree/main"),
            Err(UnsafeName {
                part: NamePart::Owner,
                name: "..".to_owned()
            })
        );
    }

    #[test]
    fn a_url_is_planned_as_something_devpod_clones_itself() {
        let planned = plan("https://github.com/blooop/devlaunch").expect("a plan");

        match planned {
            Plan::Creatable {
                source,
                workspace_id,
            } => {
                assert_eq!(source, "https://github.com/blooop/devlaunch");
                assert!(!workspace_id.is_empty());
            }
            other => panic!("expected a creatable plan, got {other:?}"),
        }
    }

    #[test]
    fn a_path_spec_reaches_devpod_as_written_and_is_named_after_its_directory() {
        let planned = plan("/tmp/./a-project").expect("a plan");

        assert_eq!(
            planned,
            Plan::Creatable {
                source: "/tmp/./a-project".to_owned(),
                workspace_id: "a-project".to_owned(),
            }
        );
    }

    #[test]
    fn a_path_spec_is_named_what_devpod_itself_would_name_its_directory() {
        // Expected ids are devpod's own `ToID` (pkg/workspace/id.go) run over the
        // same absolute paths. An explicit `--id` outside `[a-z0-9-]`, or past 48
        // characters, is refused by devpod before it does anything.
        let cases = [
            ("/tmp/FIC_Interface", "ficinterface"),
            ("/tmp/My_Proj.v2", "myproj-v2"),
            ("/tmp/fic-interface", "fic-interface"),
            ("/tmp/a--b", "a--b"),
            ("/tmp/Repo.GIT", "repo"),
            ("/tmp/café Ünï", "caf---n"),
            ("/tmp/\u{130}\u{212A}", "ik"),
            ("/tmp/-lead_", "lead"),
            ("/tmp/__", ""),
            (
                "/tmp/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa__________bbbbbbbbbbbbbbbbbbbb",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbb",
            ),
            (
                "/tmp/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-b",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            ),
        ];
        for (spec, id) in cases {
            match plan(spec).expect("a plan") {
                Plan::Creatable { workspace_id, .. } => {
                    assert_eq!(workspace_id, id, "for {spec:?}");
                }
                other => panic!("expected a creatable plan for {spec:?}, got {other:?}"),
            }
        }
    }

    // -------------------------------- the cold path's refusal, as a reason

    /// devlaunch#339: a metadata-refused cold open surfaces as the typed arm.
    ///
    /// [`ColdRefused`] carried a `reason: String` until #340, filled by `dl`
    /// rendering a [`StartupError`] and quoted straight back into this refusal.
    /// That was the one place the binary's own prose travelled back *through* core,
    /// and what it cost is visible from here: a caller holding the refusal could
    /// read the sentence and could not ask which of the three things went wrong.
    ///
    /// So the assertion is the whole value, not a substring of one. The refusal
    /// arrives at the launch's own refusal as the reason it *is*, with the
    /// [`MetadataError`](crate::domain::metadata::MetadataError) the store produced
    /// still inside it and no sentence anywhere along the way. Flatten either level
    /// back to a string and this stops compiling, which is the failure it is here
    /// for.
    #[test]
    fn a_metadata_refused_cold_open_surfaces_as_the_typed_arm() {
        let refused = name_default_branch(
            &mut MetadataWillNotOpen,
            "blooop",
            "devlaunch",
            "git@github.com:blooop/devlaunch.git",
            &mut no_notices(),
        );

        assert_eq!(
            refused,
            Err(BranchNotNamed::Cold(ColdRefused::Startup(
                StartupError::Metadata(metadata_refusal())
            )))
        );
    }

    /// The other arm that opens the cold path, carrying the same reason unchanged.
    ///
    /// Both are worth pinning because they are separate `map_err`s over the same
    /// `open`, and a refusal that survived one of them and was stringified by the
    /// other would be the old bug back in half the launches.
    #[test]
    fn the_cold_arm_of_a_host_side_preparation_carries_the_same_typed_reason() {
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");

        let refused = prepare(
            &mut MetadataWillNotOpen,
            &workspace,
            "git@github.com:blooop/devlaunch.git",
            None,
            &mut no_notices(),
        );

        assert_eq!(
            refused,
            Err(NotPrepared::Cold(ColdRefused::Startup(
                StartupError::Metadata(metadata_refusal())
            )))
        );
    }

    /// The arm that replaced an English literal.
    ///
    /// `NoColdPath` used to refuse with the sentence "the cold path is not available
    /// to this caller", written in core, which is the rule #251 §5 states. It is a
    /// variant now and the sentence is the binary's.
    #[test]
    fn a_launcher_with_no_cold_path_refuses_with_an_arm_rather_than_a_sentence() {
        let mut none = NoColdPath;

        assert_eq!(none.open().err(), Some(ColdRefused::NoColdPath));
    }

    // -------------------------------- stage two: which workspace, and is it warm

    #[test]
    fn a_warm_named_branch_launch_reads_no_metadata_at_all() {
        // devlaunch#145: building the clone manager reads config.toml, loads
        // metadata.json under its lock and runs the migration. A launch that
        // attaches to a workspace devpod already reports as Running uses none of
        // that, so it must pay for none of it — and here that is stated by the
        // cold path never being opened.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "wayfinder/devlaunch-7")
            .expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let mut context = CommandContext::new(&scene.runner);

        let resolution = resolve_triple(
            &mut context,
            &mut NeverCold,
            &workspace,
            &mut no_notices(),
            Patience::AsLongAsItTakes,
        );

        assert_eq!(
            resolution,
            Ok(Resolution::Warm {
                placement: Placement::Known {
                    workspace_id: workspace.value().to_owned(),
                    title: workspace.label(),
                    state: ContainerState::Running,
                }
            })
        );
        assert_eq!(
            scene.devpod_commands(),
            vec![vec![
                "status".to_owned(),
                workspace.value().to_owned(),
                "--output".to_owned(),
                "json".to_owned(),
            ]]
        );
    }

    #[test]
    fn an_id_metadata_recorded_is_still_titled_by_the_triple_it_was_recorded_for() {
        // `resolve_known_workspace` answers with the id `metadata.json` recorded when
        // devpod has never heard of the derived one -- a workspace created under an
        // older id scheme and not yet reconciled (devlaunch#88). Nothing about that
        // is a guess: the triple is the one the user typed and this crate validated,
        // and the id is the one the record itself maps that triple to. So the tab
        // reads `devlaunch@main` while the `dl --ls` row reads
        // `devlaunch-main-legacy` -- the tab names the workspace, the row names the
        // devpod workspace. `recorded_label` reaches the same workspace from the
        // other side, by the bare id, and has to reach this same name or the profile
        // collects a second title line.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running("devlaunch-main-legacy");
        {
            let (mut storage, _) = MetadataStorage::open(scene.cache_dir().join("metadata.json"))
                .expect("a fresh store");
            let mut record = WorktreeInfo::new(
                &workspace,
                scene
                    .cache_dir()
                    .join("repos/blooop/devlaunch/devlaunch-main-legacy"),
            );
            record.devpod_workspace_id = Some("devlaunch-main-legacy".to_owned());
            storage.add_worktree(record).expect("the record is saved");
        }
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let mut context = CommandContext::new(&scene.runner);

        let resolution = resolve_triple(
            &mut context,
            &mut cold,
            &workspace,
            &mut no_notices(),
            Patience::AsLongAsItTakes,
        );

        assert_eq!(
            resolution,
            Ok(Resolution::Warm {
                placement: Placement::Known {
                    workspace_id: "devlaunch-main-legacy".to_owned(),
                    title: "devlaunch@main".to_owned(),
                    state: ContainerState::Running,
                }
            })
        );
        assert_eq!(
            workspace.label(),
            "devlaunch@main",
            "the title is this triple's label and not a string that happens to match",
        );
    }

    #[test]
    fn a_workspace_devpod_does_not_know_resolves_cold() {
        let workspace = WorkspaceId::new("owner", "repo", "feature/x").expect("a safe triple");
        let scene = Scene::new();
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let mut context = CommandContext::new(&scene.runner);

        let resolution = resolve_triple(
            &mut context,
            &mut cold,
            &workspace,
            &mut no_notices(),
            Patience::AsLongAsItTakes,
        );

        assert_eq!(
            resolution,
            Ok(Resolution::Cold {
                workspace: workspace.clone()
            })
        );
        assert_eq!(cold.opens.get(), 1, "the record was consulted exactly once");
    }

    // ------------------------------------- stage two: the derived-id collision
    //
    // blooop/devlaunch#438. `COLLIDING_A` and `COLLIDING_B` are a real pair: two
    // branches of one repository whose triples derive one id, found by searching
    // the shape the module doc records having seen in the wild -- long release
    // refs differing only past the truncation point, so the readable halves are
    // identical and only the four-character suffix separates them. They are
    // written down rather than searched for at test time because a fixed pair is
    // the same test every run, and because finding one is a birthday search over
    // 36^4 that has no business running in a unit test.
    //
    // If a change to the derivation moves them apart, the first test below fails
    // and says so, rather than the guard's tests quietly passing against two ids
    // that no longer collide.

    const COLLIDING_A: &str = "release/999999999999999999999911630";
    const COLLIDING_B: &str = "release/999999999999999999999911783";

    /// Add one worktree record to the store at *cache_dir*, and save it.
    fn record_worktree(
        cache_dir: &Path,
        owner: &str,
        repo: &str,
        branch: &str,
        workspace_id: &str,
    ) {
        let (mut storage, _) =
            MetadataStorage::open(cache_dir.join("metadata.json")).expect("a fresh store opens");
        storage
            .add_worktree(WorktreeInfo::as_an_older_dl_recorded_it(
                owner,
                repo,
                branch,
                cache_dir.join(format!("repos/{owner}/{repo}/{workspace_id}")),
                workspace_id,
            ))
            .expect("the record is saved");
    }

    #[test]
    fn both_of_the_colliding_refs_really_do_derive_one_id() {
        let a = WorkspaceId::new("blooop", "devlaunch", COLLIDING_A).expect("a safe triple");
        let b = WorkspaceId::new("blooop", "devlaunch", COLLIDING_B).expect("a safe triple");

        assert_ne!(COLLIDING_A, COLLIDING_B, "two different branches");
        assert_eq!(
            a.value(),
            b.value(),
            "the pair the collision tests are written against no longer collides"
        );
    }

    #[test]
    fn a_launch_whose_derived_id_another_triple_already_holds_is_refused() {
        // The failure being closed: devpod workspace names are global rather than
        // scoped by repository, so the second of two colliding triples finds the
        // first one's container under its own derived id, attaches, and says
        // nothing. The user gets somebody else's checkout, and a later `rm` on
        // either one deletes a clone the other still claims.
        let held = WorkspaceId::new("blooop", "devlaunch", COLLIDING_A).expect("a safe triple");
        let scene = Scene::new().with_running(held.value());
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            COLLIDING_A,
            held.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            &format!("blooop/devlaunch@{COLLIDING_B}"),
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Refused(LaunchRefusal::IdCollision {
                workspace_id: held.value().to_owned(),
                owner: "blooop".to_owned(),
                repo: "devlaunch".to_owned(),
                branch: COLLIDING_B.to_owned(),
                recorded_owner: "blooop".to_owned(),
                recorded_repo: "devlaunch".to_owned(),
                recorded_branch: COLLIDING_A.to_owned(),
            }))
        );
        assert_eq!(
            scene.devpod_heads(),
            Vec::<Vec<String>>::new(),
            "refused before devpod was asked anything, so nothing attached"
        );
    }

    #[test]
    fn a_launch_that_matches_its_own_record_attaches_and_reads_no_machinery() {
        // The warm path, unchanged and unslowed. A record holding this triple's own
        // derived id is not a collision -- it is the ordinary case, every workspace
        // dl has ever made -- and the guard looking at the records must not turn
        // devlaunch#145's warm attach into a cache migration under the metadata
        // lock. `opens` is the assertion: the guard read the file, the machinery
        // stayed down.
        let workspace =
            WorkspaceId::new("blooop", "devlaunch", COLLIDING_A).expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            COLLIDING_A,
            workspace.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );

            let launched = launch.run(
                &format!("blooop/devlaunch@{COLLIDING_A}"),
                &LaunchVerb::Attach {
                    command: Some(RemoteCommand::argv(&["true"])),
                },
                None,
            );

            assert_eq!(
                launched,
                Ok(Launched::Session(Session::RemoteExit { status: 0 })),
                "the triple's own record is not a collision"
            );
        }
        assert_eq!(
            cold.opens.get(),
            0,
            "a warm launch still brings no clone manager, config or migration up"
        );
    }

    // -------------------------------------- what a warm launch says it skipped
    //
    // devlaunch#560. The warm arm does no git, which is devlaunch#144's decision
    // and is not what these are about: they are about the launch saying so. The
    // report is computed from dl's own clone with no network call, so the negative
    // pinned beside each positive -- no fetch, no extra devpod round trip -- is
    // what stops this growing into the fetch it was chosen over.

    /// A worktree record for *workspace* whose devpod workspace id is `devpod_id`,
    /// which is what a workspace created under an older id scheme looks like once
    /// devlaunch#88 has written the second copy down.
    fn record_devpod_id(cache_dir: &Path, workspace: &WorkspaceId, devpod_id: &str) {
        let (mut storage, _) =
            MetadataStorage::open(cache_dir.join("metadata.json")).expect("a fresh store opens");
        let mut recorded = WorktreeInfo::new(
            workspace,
            cache_dir.join(format!("repos/blooop/devlaunch/{devpod_id}")),
        );
        recorded.devpod_workspace_id = Some(devpod_id.to_owned());
        storage.add_worktree(recorded).expect("the record is saved");
    }

    /// A workspace clone on disk where the triple derives one, with just enough in
    /// it for `clone_is_there` to answer yes.
    fn given_clone(cache_dir: &Path, workspace: &WorkspaceId) -> PathBuf {
        let path = crate::flows::repo_manager::clone_dir(
            &crate::domain::xdg::clone_root_in(cache_dir),
            workspace,
        );
        std::fs::create_dir_all(path.join(".git")).expect("a scratch clone");
        path
    }

    /// One warm triple launch over *scene*, answering `counts` to every git call:
    /// everything it said, and how many times it opened the cold machinery.
    fn warm_launch_saying(scene: &Scene, spec: &str, counts: &str) -> (Vec<LaunchNotice>, usize) {
        scene
            .runner
            .script(["git"], Response::stdout(format!("{counts}\n")));
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let launched = launch.run(
                spec,
                &LaunchVerb::Attach {
                    command: Some(RemoteCommand::argv(&["true"])),
                },
                None,
            );
            assert_eq!(
                launched,
                Ok(Launched::Session(Session::RemoteExit { status: 0 })),
                "the launch itself is unaffected"
            );
        }
        (parts.said, cold.opens.get())
    }

    #[test]
    fn a_warm_triple_whose_checkout_is_behind_says_so_and_still_fetches_nothing() {
        // The session this closes: a branch was pushed to several times, the
        // launch attached to the container that was already up, and the checkout
        // inside it was the branch's first commit. Everything dl printed was true
        // and none of it was that.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        given_clone(scene.cache_dir(), &workspace);

        let (said, opens) = warm_launch_saying(&scene, "blooop/devlaunch@main", "0\t37");

        assert!(
            said.contains(&LaunchNotice::CheckoutBehind {
                workspace_id: workspace.value().to_owned(),
                branch: "main".to_owned(),
                ahead: 0,
                behind: 37,
            }),
            "the one fact the attach was missing: {said:?}"
        );
        // The whole of the cost. One `rev-list` over a local repository, and the
        // devpod calls the warm arm always made. `args_to` drops the program and
        // `about` leads with `--git-dir` and `--work-tree`, which is why the verb
        // starts at 2.
        assert_eq!(
            as_strs(&scene.runner.args_to("git"))
                .iter()
                .map(|argv| argv[2..].to_vec())
                .collect::<Vec<_>>(),
            [[
                "rev-list",
                "--left-right",
                "--count",
                "HEAD...refs/remotes/origin/main"
            ]],
            "no fetch: the report is what the clone already knew"
        );
        assert_eq!(
            scene.devpod_heads(),
            [
                vec!["status".to_owned(), workspace.value().to_owned()],
                vec!["ssh".to_owned(), workspace.value().to_owned()],
            ],
            "and no second devpod round trip to pay for it"
        );
        assert_eq!(
            opens, 0,
            "reading the clone is not a reason to open the machinery (devlaunch#145)"
        );
    }

    #[test]
    fn a_checkout_that_is_only_ahead_of_its_ref_is_nobodys_news() {
        // Local commits are work somebody put there on purpose, and a hot attach
        // has to stay quiet. Pinned because the obvious reading of "diverged" would
        // report this, and reporting it would train people to ignore the line.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        given_clone(scene.cache_dir(), &workspace);

        let (said, _opens) = warm_launch_saying(&scene, "blooop/devlaunch@main", "4\t0");

        assert!(
            !said
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::CheckoutBehind { .. })),
            "{said:?}"
        );
    }

    #[test]
    fn a_checkout_that_has_diverged_reports_both_counts() {
        // Commits on both sides, which is the case "37 behind" alone describes
        // wrongly: the four commits are the reader's own and they are told so.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        given_clone(scene.cache_dir(), &workspace);

        let (said, _opens) = warm_launch_saying(&scene, "blooop/devlaunch@main", "4\t37");

        assert!(
            said.contains(&LaunchNotice::CheckoutBehind {
                workspace_id: workspace.value().to_owned(),
                branch: "main".to_owned(),
                ahead: 4,
                behind: 37,
            }),
            "{said:?}"
        );
    }

    #[test]
    fn a_warm_triple_with_no_clone_on_disk_reads_nothing_and_says_nothing() {
        // A workspace whose clone was removed under it, which is the ordinary way
        // to reach here with nothing to read. One stat, no spawn: git would answer
        // this with a refusal that costs a process.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());

        let (said, opens) = warm_launch_saying(&scene, "blooop/devlaunch@main", "0\t37");

        assert!(
            !said
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::CheckoutBehind { .. })),
            "{said:?}"
        );
        assert_eq!(
            scene.runner.args_to("git"),
            Vec::<Vec<String>>::new(),
            "the clone is not there, so nothing was asked about it"
        );
        assert_eq!(opens, 0, "and the machinery stayed down (devlaunch#145)");
    }

    #[test]
    fn a_bare_workspace_name_reads_no_clone_even_when_the_caller_knows_the_triple() {
        // Two silences in one launch, and both are deliberate. `Plan::Existing`
        // carries the raw spec and no triple, so there is no clone path to derive;
        // and the triple the picker recovers is allowed to name the tab and nothing
        // else (see `Launch::recognised_as`), so it may not be turned into a claim
        // about a directory either.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        given_clone(scene.cache_dir(), &workspace);
        scene.runner.script(["git"], Response::stdout("0\t37\n"));
        let mut cold = NeverCold;
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        )
        .recognised_as(Some(workspace.clone()));

        let launched = launch.run(
            workspace.value(),
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert_eq!(
            scene.runner.args_to("git"),
            Vec::<Vec<String>>::new(),
            "a bare name asks git nothing, as it did before"
        );
    }

    #[test]
    fn a_warm_workspace_addressed_by_a_recorded_id_reads_no_clone() {
        // devlaunch#88's arm: devpod denies the derived id and answers for the one
        // `metadata.json` records instead. The clone directory is a function of the
        // *derived* id, so reading one here would report a directory that is not
        // this container's source -- and the recorded path is only readable by
        // opening the store, which this arm may not do (devlaunch#145).
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let legacy = "devlaunch-main-legacy";
        let scene = Scene::new().with_running(legacy);
        record_devpod_id(scene.cache_dir(), &workspace, legacy);
        given_clone(scene.cache_dir(), &workspace);

        let (said, _opens) = warm_launch_saying(&scene, "blooop/devlaunch@main", "0\t37");

        assert!(
            !said
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::CheckoutBehind { .. })),
            "{said:?}"
        );
        assert_eq!(
            scene.runner.args_to("git"),
            Vec::<Vec<String>>::new(),
            "no clone was read for a workspace this triple does not name"
        );
    }

    #[test]
    fn a_repository_spelled_in_another_case_is_the_same_workspace_and_is_not_refused() {
        // The convergence `suffix` exists to guarantee, seen from the guard's side.
        // GitHub's owners are case-insensitive, so `NVIDIA/cuda-samples` and
        // `nvidia/cuda-samples` are one repository and derive one id on purpose --
        // the alternative is one repo cloned twice into two containers. A guard that
        // compared the triples as raw strings read the second spelling as a
        // *different* triple holding the first one's id and refused it, and the
        // refusal it printed told the reader to rename one of the two branches when
        // both branches are `main`: a message naming no way out that exists, in
        // front of a workspace the reader already has running.
        let recorded = WorkspaceId::new("nvidia", "cuda-samples", "main").expect("a safe triple");
        let typed = WorkspaceId::new("NVIDIA", "cuda-samples", "main").expect("a safe triple");
        assert_eq!(
            typed.value(),
            recorded.value(),
            "the two spellings are one workspace, which is what makes this a trap"
        );
        let scene = Scene::new().with_running(recorded.value());
        record_worktree(
            scene.cache_dir(),
            "nvidia",
            "cuda-samples",
            "main",
            recorded.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "NVIDIA/cuda-samples@main",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 })),
            "the other spelling of a repository is not an intruder holding its id"
        );
    }

    #[test]
    fn a_ref_that_differs_only_in_case_is_a_different_workspace_and_does_collide() {
        // The other half of the rule, and the reason the fix folds two of the three
        // parts rather than all of them. Git refs are case-sensitive: `Main` and
        // `main` can both exist in one repository, so they are two workspaces. Were
        // the ref folded along with the owner, this launch would be waved through to
        // attach to the other branch's container -- the exact silent wrong-checkout
        // this guard exists to stop.
        let typed = WorkspaceId::new("owner", "repo", "Main").expect("a safe triple");
        let other = WorkspaceId::new("owner", "repo", "main").expect("a safe triple");
        assert_ne!(
            typed.value(),
            other.value(),
            "the two refs hash apart, which is why the collision below has to be staged"
        );
        let scene = Scene::new().with_running(typed.value());
        record_worktree(
            scene.cache_dir(),
            "owner",
            "repo",
            "main",
            // The `main` record is put on the id `Main` derives. Two refs differing
            // only in case do not collide on their own -- they hash apart by design
            // -- so a real collision between them cannot be produced, only staged.
            // What is under test is the comparison, not the hash: the guard has to
            // read these two as different triples.
            typed.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "owner/repo@Main",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Refused(LaunchRefusal::IdCollision {
                workspace_id: typed.value().to_owned(),
                owner: "owner".to_owned(),
                repo: "repo".to_owned(),
                branch: "Main".to_owned(),
                recorded_owner: "owner".to_owned(),
                recorded_repo: "repo".to_owned(),
                recorded_branch: "main".to_owned(),
            })),
            "a ref differing only in case is a different branch, not the same one"
        );
    }

    #[test]
    fn a_record_whose_branch_is_not_a_legal_ref_does_not_block_a_launch() {
        // The old derivation coerced unsafe refs instead of rejecting them, so a
        // stored branch is not necessarily a ref `WorkspaceId::new` will accept.
        // The migration reports such a record as `unusable` and carries on; the
        // guard skips it. A guard that failed on it would refuse every launch on
        // the machine, which is far worse than the one-in-thirty-seven-thousand
        // accident it is watching for.
        let workspace = WorkspaceId::new("owner", "repo", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        record_worktree(
            scene.cache_dir(),
            "owner",
            "repo",
            "a branch with spaces",
            "repo-a-branch-with-spaces-legacy",
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "owner/repo@main",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
    }

    #[test]
    fn a_store_that_cannot_be_read_does_not_refuse_a_launch() {
        // `recorded_id` states the rule and the guard honours it: a lookup that
        // failed means "no collision found", not an error. The records here hold
        // the colliding record from the refusal test, so the only thing standing
        // between this launch and a refusal is that the look came up empty.
        let held = WorkspaceId::new("blooop", "devlaunch", COLLIDING_A).expect("a safe triple");
        let scene = Scene::new().with_running(held.value());
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            COLLIDING_A,
            held.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = UnreadableRecords(RealCold::new(scene.cache_dir(), git));
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            &format!("blooop/devlaunch@{COLLIDING_B}"),
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 })),
            "an unreadable store means no collision, not a refusal"
        );
    }

    #[test]
    fn a_placement_answers_the_fast_attach_question_on_its_own() {
        // Python reads it off two correlated locals; here it is one value.
        let running = Placement::Known {
            workspace_id: "myws".to_owned(),
            title: "myws".to_owned(),
            state: ContainerState::Running,
        };
        let stopped = Placement::Known {
            workspace_id: "myws".to_owned(),
            title: "myws".to_owned(),
            state: ContainerState::Stopped,
        };
        let creating = Placement::Creating {
            workspace_id: "myws".to_owned(),
            title: "myws".to_owned(),
            source: "/clone".to_owned(),
        };
        let listed = Placement::Listed {
            workspace_id: "myws".to_owned(),
            title: "myws".to_owned(),
        };

        assert!(running.is_running());
        assert!(!stopped.is_running());
        assert!(!creating.is_running(), "a create is never warm");
        assert!(
            !listed.is_running(),
            "and neither is a workspace devpod would not describe"
        );
        assert!(matches!(listed.naming(), Naming::Known { .. }));
        assert_eq!(
            running.source(),
            "myws",
            "a known workspace is its own source"
        );
        assert_eq!(creating.source(), "/clone");
        assert!(matches!(running.naming(), Naming::Known { .. }));
        assert!(matches!(creating.naming(), Naming::Create { .. }));
    }

    // ------------------------------------------------ the launch, end to end

    /// Everything a launch needs, over one scene.
    struct Launching<'a> {
        context: CommandContext<'a>,
        refresh: Refresh<'a>,
        provision: RecordingProvision,
        /// Where devpod's session chatter goes. See [`nowhere`].
        chatter: fn(&str),
        /// What the launch said, in the order it said it. A `Vec` because a test
        /// wants the sequence; the binary's sink prints instead.
        said: Vec<LaunchNotice>,
    }

    fn launching<'a>(
        runner: &'a FakeRunner,
        updater: &'a SelfInvocation,
        cache_path: &'a Path,
    ) -> Launching<'a> {
        Launching {
            context: CommandContext::new(runner),
            refresh: Refresh::new(updater, cache_path),
            provision: RecordingProvision::default(),
            chatter: nowhere,
            said: Vec::new(),
        }
    }

    #[test]
    fn a_warm_attach_forwards_the_claude_login_the_host_remembers() {
        // The path that runs no pass at all: a workspace that is up and finished
        // creating goes straight to a session. Nothing observes its config directory
        // during that launch, so without the host's own records the credential worked
        // only on the launch that *created* the workspace. Found by launching a real
        // workspace twice, which is the only place it shows.
        let workspace =
            WorkspaceId::new("octocat", "Hello-World", "master").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        let home = tempfile::tempdir().expect("a scratch home");
        std::fs::create_dir_all(home.path().join(".claude")).expect("a config dir");
        std::fs::write(
            home.path().join(".claude/.credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"not-a-real-warm-token"}}"#,
        )
        .expect("a credential");
        scene.host.home = Some(home.path().to_path_buf());

        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        parts.provision.claude_remembered = Some(ClaudeConfig::Ours);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "octocat/Hello-World@master",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );
        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );

        let ssh = scene
            .runner
            .calls_to("devpod")
            .into_iter()
            .find(|call| call.args().first().map(String::as_str) == Some("ssh"))
            .expect("a session");
        assert!(
            ssh.argv().contains(&claude::TOKEN_VAR.to_owned()),
            "{ssh:?}"
        );
        assert_eq!(
            ssh.invocation()
                .env
                .entries
                .get(claude::TOKEN_VAR)
                .map(String::as_str),
            Some("not-a-real-warm-token")
        );
    }

    #[test]
    fn a_warm_attach_with_nothing_remembered_forwards_nothing_and_costs_nothing() {
        // A workspace this build has never provisioned. No login is forwarded, and
        // no round trip is spent finding out: the attach path stays exactly as
        // cheap and as quiet as it was. Such a workspace acquires an answer on its
        // next `up`, and a workspace created by this build has one from the start.
        let workspace =
            WorkspaceId::new("octocat", "Hello-World", "master").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        let home = tempfile::tempdir().expect("a scratch home");
        std::fs::create_dir_all(home.path().join(".claude")).expect("a config dir");
        std::fs::write(
            home.path().join(".claude/.credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"not-a-real-warm-token"}}"#,
        )
        .expect("a credential");
        scene.host.home = Some(home.path().to_path_buf());

        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );
        let _ = launch.run(
            "octocat/Hello-World@master",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["true"])),
            },
            None,
        );

        let ssh = scene
            .runner
            .calls_to("devpod")
            .into_iter()
            .find(|call| call.args().first().map(String::as_str) == Some("ssh"))
            .expect("a session");
        assert!(
            !ssh.argv().contains(&claude::TOKEN_VAR.to_owned()),
            "{ssh:?}"
        );
        assert!(
            parts
                .provision
                .passes
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_empty(),
            "a warm attach must not start paying for a round trip it never paid for"
        );
    }

    #[test]
    fn a_warm_git_spec_one_shot_is_one_status_and_one_ssh() {
        // The launcher path: `dl owner/repo@branch -- cmd`, workspace warm. This
        // is the exact shape wayfinder hands dl for every agent launch, so its
        // overhead is what sits between picking a ticket and a running agent.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "wayfinder/devlaunch-7")
            .expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "blooop/devlaunch@wayfinder/devlaunch-7",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["echo", "hi"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert_eq!(
            scene.devpod_commands(),
            vec![
                vec![
                    "status".to_owned(),
                    workspace.value().to_owned(),
                    "--output".to_owned(),
                    "json".to_owned(),
                ],
                vec![
                    "ssh".to_owned(),
                    workspace.value().to_owned(),
                    "--log-output".to_owned(),
                    "json".to_owned(),
                    "--command".to_owned(),
                    "bash -lc 'echo hi'".to_owned(),
                ],
            ]
        );
    }

    #[test]
    fn a_triple_names_the_terminal_after_the_label_devpod_is_not_addressed_by() {
        // The tab reads `devlaunch@feature/auth` where devpod, in this same launch
        // (the `status` and `ssh` below), is addressed by
        // `devlaunch-feature-auth-np10`. Both halves are asserted here because the
        // claim is the relationship between them: the label is the id's segments
        // read for a person, the suffix off and the branch spelled as it was typed,
        // so a tab still matches a `dl --ls` row by eye without carrying the four
        // characters nothing reads.
        //
        // `feature/auth` is the ref that shows what the separators buy: the id has
        // to flatten the slash, so it reads as the name of a different branch this
        // repository could have (`feature-auth`) and cannot say which of the two the
        // session is in. The tab is under no such rule and does not pay it. What the
        // label still gives up is the owner and the length -- see `TerminalTitle`
        // for why the full spec was the wrong trade.
        let workspace =
            WorkspaceId::new("blooop", "devlaunch", "feature/auth").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        scene.host.stderr_tty = true;
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "blooop/devlaunch@feature/auth",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["echo", "hi"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert!(
            parts.said.iter().any(|notice| notice
                == &LaunchNotice::TerminalTitle(TerminalTitle::Write(format!(
                    "\x1b]2;{}\x07",
                    workspace.label()
                )))),
            "{:?}",
            parts.said
        );
        assert_eq!(workspace.label(), "devlaunch@feature/auth");
        // And the id is what devpod was given, unchanged by any of this.
        assert_eq!(workspace.value(), "devlaunch-feature-auth-np10");
        assert!(
            scene
                .devpod_commands()
                .iter()
                .all(|call| call.iter().any(|word| word == workspace.value())),
            "{:?}",
            scene.devpod_commands()
        );
    }

    #[test]
    fn a_bare_name_a_caller_recognised_is_titled_by_the_label_after_all() {
        // The picker opens a workspace **by id** and is the one caller that still
        // knows its triple: it read the owner and repo out of the cache layout and
        // the branch out of the clone's `HEAD` in order to draw the row. Without
        // that handed on, `dl` with no arguments -- the way a workspace is reopened
        // -- put `devlaunch-main-3j1t` on the tab where the same workspace opened as
        // `dl blooop/devlaunch@main` put `devlaunch@main`, and the two names would
        // then pile up in the profile a line each.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        scene.host.stderr_tty = true;
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            )
            .recognised_as(Some(workspace.clone()));
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
    }

    #[test]
    fn a_triple_that_no_longer_derives_this_id_is_not_what_the_tab_says() {
        // `HEAD` is the branch checked out *now*, so a `git switch` inside the
        // container leaves the picker holding a triple that derives a different
        // workspace. Naming the tab from it would put another workspace's label on
        // this one. The check is core's and not the picker's: the picker carries the
        // evidence, `label_if_derived` reaches the verdict, and it is the last such
        // verdict in the module. A record is not held to it, because a record is not
        // a reading of a live checkout. What a stale triple falls through to is the
        // records and only then the id, so `NeverCold` here is what makes the id the
        // answer -- `a_stale_picker_triple_falls_through_to_the_record_and_not_to_the_id`
        // is the other half, where there is a record to fall through to.

        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let switched = WorkspaceId::new("blooop", "devlaunch", "other").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            )
            .recognised_as(Some(switched));
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(
            parts.provision.titles(),
            vec![Some(workspace.value().to_owned())]
        );
    }

    #[test]
    fn a_stale_picker_triple_falls_through_to_the_record_and_not_to_the_id() {
        // The other half of the test above, and the half the fall-through exists
        // for: a `git switch` inside the container costs the picker its evidence,
        // but it does not touch the file dl wrote when it made the workspace. A
        // stale triple that dropped straight to `unwrap_or_else` would put
        // `devlaunch-main-3j1t` on the tab with `devlaunch@main` recorded one lookup
        // away, which is throwing away dl's own answer rather than falling back to
        // one. The test above passes `NeverCold` and so pins only the arm where
        // there is nothing recorded to reach.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let switched = WorkspaceId::new("blooop", "devlaunch", "other").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        scene.host.stderr_tty = true;
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "main",
            workspace.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            )
            .recognised_as(Some(switched));
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
    }

    #[test]
    fn a_workspace_reached_by_its_id_is_named_by_the_record_that_holds_its_triple() {
        // blooop/devlaunch#632. This arm is not the rare one and it is the one that
        // renames the tab *last*: every pane herdr opens beside a session re-enters
        // as `dl <workspace_id>` and nothing else. It had only the id to say and
        // said it, putting `devlaunch-herdr-title2-tg2z` over the
        // `devlaunch@herdr_title2` the pane next door had just put there. The triple
        // is not readable out of the id, but it does not have to be read out: the
        // records hold it beside the id derived from it.
        let workspace =
            WorkspaceId::new("blooop", "devlaunch", "herdr_title2").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        scene.host.stderr_tty = true;
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "herdr_title2",
            workspace.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        // Spelled out as well as compared, because the label is the whole point of
        // the bug: the `@`, the `_` and the case all survive, and the suffix goes.
        assert_eq!(workspace.label(), "devlaunch@herdr_title2");
        // The profile line rather than the escape, for the reason the picker's test
        // asserts the same one: it is the name that survives the launch, and the two
        // are one string by construction (`names_for`, `herdr_tab_contract`).
        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
        assert_eq!(
            cold.opens.get(),
            0,
            "the records were read and the machinery stayed down (devlaunch#145)"
        );
    }

    #[test]
    fn the_tab_herdr_is_told_to_rename_carries_the_recorded_label_too() {
        // blooop/devlaunch#632 is a *herdr tab* bug, and this is the sink it was
        // reported against. Every other test on this arm reads the name off the
        // provision pass or off the escape, either of which could go on saying
        // `devlaunch@herdr_title2` while the rename herdr actually receives went
        // back to saying the id -- and the tab is the thing the user was looking at.
        // Both names come off the one `placement.title()`, and this is what holds
        // the rename to it for the launch shape the pane shell uses: `dl
        // <workspace_id>` and nothing else.
        let workspace =
            WorkspaceId::new("blooop", "devlaunch", "herdr_title2").expect("a safe triple");
        let mut scene = Scene::new().with_running(workspace.value());
        scene.host.stderr_tty = true;
        scene.host.herdr_tab_id = Some("w8:tB".to_owned());
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "herdr_title2",
            workspace.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(
                workspace.value(),
                &LaunchVerb::Attach {
                    command: Some(RemoteCommand::argv(&["true"])),
                },
                None,
            );
        }

        assert!(
            parts.said.iter().any(|notice| notice
                == &LaunchNotice::HerdrTab(HerdrTabRename::Run {
                    bin: HERDR_BIN_FALLBACK.to_owned(),
                    tab_id: "w8:tB".to_owned(),
                    label: workspace.label(),
                })),
            "{:?}",
            parts.said
        );
    }

    #[test]
    fn a_record_that_holds_this_id_names_it_whatever_its_triple_derives_now() {
        // devlaunch#88: a workspace made under an older id scheme is addressed by the
        // id `metadata.json` recorded rather than by the one its triple derives now.
        // The record is not a guess about which workspace this is -- it is the file
        // dl wrote when it made it -- so the triple in it is what the workspace *is*,
        // and the tab says so. `devlaunch@main` on a tab whose `dl --ls` row reads
        // `devlaunch-main-legacy`: the tab names the workspace, the row names the
        // devpod workspace, and names are not required to be unique.
        let legacy = "devlaunch-main-legacy";
        let mut scene = Scene::new().with_running(legacy);
        scene.host.stderr_tty = true;
        record_worktree(scene.cache_dir(), "blooop", "devlaunch", "main", legacy);
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(legacy, &LaunchVerb::Up, None);
        }

        let derived = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        assert_ne!(
            derived.value(),
            legacy,
            "the record's triple derives some other id, which is the whole case",
        );
        assert_eq!(parts.provision.titles(), vec![Some(derived.label())]);
    }

    #[test]
    fn a_record_of_another_devpod_workspace_does_not_name_this_one() {
        // The other direction of devlaunch#88, and the one the lookup still refuses:
        // the record is `devlaunch-main-legacy`'s, and the id being launched is the
        // `devlaunch-main-3j1t` its triple *would* derive now -- a devpod workspace
        // of its own, which devpod holds directly and the record says nothing about.
        // A record names the workspace it is the record *of*, and this is not it.
        // The check that the record holds this id is the only one left, so this is
        // what keeps the lookup honest.
        let derived = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let mut scene = Scene::new().with_running(derived.value());
        scene.host.stderr_tty = true;
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "main",
            "devlaunch-main-legacy",
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(derived.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(
            parts.provision.titles(),
            vec![Some(derived.value().to_owned())]
        );
    }

    #[test]
    fn the_records_answer_a_reader_holding_only_a_cache_directory_the_same_name() {
        // `recorded_label_in` is the way in for a caller that has no launch to ask.
        // `dla <id>` with no prompt on the line names the tab in front of a boot it
        // cannot wait for, so it has a cache directory, an id, and nothing else --
        // and it has to reach the name the launch will reach, or the tab carries the
        // bare id for the whole editor window and an entire `devpod up`
        // (blooop/devlaunch#632). One derivation, asked two ways.
        let scene = Scene::new();
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "main",
            "devlaunch-main-legacy",
        );

        assert_eq!(
            recorded_label_in(scene.cache_dir(), "devlaunch-main-legacy").as_deref(),
            Some("devlaunch@main"),
        );
        // The same two refusals the launch's side makes, because they are the same
        // lookup: an id no record holds is a devpod workspace this record says
        // nothing about, and a cache that is not there is a store with nothing in it
        // rather than a failure. Both leave the caller its own id to fall back on.
        assert_eq!(
            recorded_label_in(scene.cache_dir(), "devlaunch-main-3j1t"),
            None,
        );
        assert_eq!(
            recorded_label_in(
                &scene.cache_dir().join("no-cache-here"),
                "devlaunch-main-legacy",
            ),
            None,
        );
        assert!(
            !scene.cache_dir().join("no-cache-here").exists(),
            "a look creates nothing, which is what lets this sit in front of a launch",
        );
    }

    #[test]
    fn a_tab_name_reads_back_to_the_listed_workspaces_that_carry_it() {
        // The tab says `devlaunch@main` long after the session that named it has
        // gone, and that name is what `dl rmt` reads from the tab. The
        // record that names the tab is the record that answers, and only for ids
        // devpod still lists: a stale record must not become an id to act on.
        let scene = Scene::new();
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "main",
            "devlaunch-main-legacy",
        );
        record_worktree(
            scene.cache_dir(),
            "someone",
            "devlaunch",
            "main",
            "devlaunch-main-fork",
        );
        let records = MetadataStorage::look(MetadataStorage::path_in(scene.cache_dir()));

        assert_eq!(
            recorded_ids_labelled(&records, "devlaunch@main", |id| id
                == "devlaunch-main-legacy"),
            ["devlaunch-main-legacy"],
        );
        // Two forks on one branch are one tab name, and both come back: which one
        // the person meant is theirs to say.
        assert_eq!(
            recorded_ids_labelled(&records, "devlaunch@main", |_| true),
            ["devlaunch-main-fork", "devlaunch-main-legacy"],
        );
        assert!(recorded_ids_labelled(&records, "devlaunch@main", |_| false).is_empty());
        assert!(recorded_ids_labelled(&records, "devlaunch@other", |_| true).is_empty());
    }

    #[test]
    fn a_record_whose_triple_will_not_parse_is_walked_past_rather_than_answered_with() {
        // `is_safe_name` refuses an empty ref, and nothing stops such a record
        // reaching `metadata.json`: a store hand-edited, or written by the Python
        // implementation, holds triples this crate never validated. The scan for
        // "which record is this workspace" asks only which record *says* it is
        // (`stored_as`), so one it walks past on the way costs nothing. A scan that
        // parsed each record as it went would end at the broken one and put
        // `devlaunch-main-3j1t` on the tab with the answer sitting one entry further
        // down, which is the id standing in for a record dl has.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        assert!(
            WorkspaceId::new("blooop", "devlaunch", "").is_err(),
            "the record written first is one no triple parses back out of",
        );
        let mut scene = Scene::new().with_running(workspace.value());
        scene.host.stderr_tty = true;
        // First in the file, and the record of some other workspace entirely.
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "",
            "devlaunch-broken-0000",
        );
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "main",
            workspace.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
    }

    #[test]
    fn a_bare_name_names_the_terminal_after_the_id_because_that_is_all_it_has() {
        // A name dl has no record of, which is the arm where the id is still all
        // there is: `myws` is not one of dl's own ids, nothing in `metadata.json`
        // derives it (`NeverCold` answers for a scene with no store at all), and it
        // is what the user typed. Pinned beside the spec case so that a change to
        // one has to say what it means for the other.
        let mut scene = Scene::new().with_running("myws");
        scene.host.stderr_tty = true;
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run(
            "myws",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["echo", "hi"])),
            },
            None,
        );

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert!(
            parts.said.iter().any(|notice| notice
                == &LaunchNotice::TerminalTitle(TerminalTitle::Write(
                    "\x1b]2;myws\x07".to_owned()
                ))),
            "{:?}",
            parts.said
        );
    }

    #[test]
    fn a_warm_bare_name_attach_is_one_status_and_one_ssh() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Attach { command: None }, None);

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert_eq!(
            scene.devpod_commands(),
            vec![
                vec![
                    "status".to_owned(),
                    "myws".to_owned(),
                    "--output".to_owned(),
                    "json".to_owned(),
                ],
                vec!["ssh".to_owned(), "myws".to_owned()],
            ]
        );
        drop(launch);
        assert!(parts.said.contains(&LaunchNotice::AlreadyRunningAttaching {
            workspace_id: "myws".to_owned()
        }));
    }

    /// A create that died in its `postCreateCommand` leaves the container up, so
    /// `devpod status` says `Running` and the fast-attach arm fires — dl attaches
    /// to a workspace devpod never finished setting up.
    ///
    /// What the user sees is not a setup error. devpod records the create's result
    /// only on the way out of a *successful* `up`, and the remote user lives in
    /// that result (`.MergedConfig.remoteUser`), so `devpod ssh` for a workspace
    /// without one falls back to **root**. Everything the image put on the remote
    /// user's PATH is then missing, and the session dies on `claude: command not
    /// found` — a message about the wrong thing entirely, from a container that
    /// will never work no matter how many times it is attached to.
    ///
    /// Measured against devpod 0.26.1, with a devcontainer whose
    /// `postCreateCommand` exits 1: `devpod status` answers `Running`, no
    /// `workspace_result.json` is written, no `Host <id>.devpod` alias appears, and
    /// `devpod ssh --command whoami` answers `root` with `HOME=/root`.
    ///
    /// So a running container is not on its own evidence that there is anything to
    /// attach to, and this launch must bring the workspace up instead — which
    /// re-runs the lifecycle hooks that failed and reports their failure, rather
    /// than hiding it behind a missing binary.
    #[test]
    fn a_running_workspace_whose_create_never_finished_is_brought_up_not_attached() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_aborted("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let _ = launch.run("myws", &LaunchVerb::Attach { command: None }, None);

        drop(launch);
        assert!(
            scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "an unfinished create must be brought up, not attached to: {:?}",
            scene.devpod_commands()
        );
        assert!(
            !parts.said.contains(&LaunchNotice::AlreadyRunningAttaching {
                workspace_id: "myws".to_owned()
            }),
            "a workspace devpod never finished is not `already running`"
        );
    }

    /// The launch that is cut short between `devpod up` and the end of dl's own
    /// setup pass, which is the moment this whole record exists for.
    ///
    /// A Ctrl-C there leaves a container devpod calls `Running` *and* finished
    /// creating -- devpod wrote its result on the way out of the `up`, and
    /// everything after it was dl's. So [`CreateRecord`] answers `Completed`, the
    /// fast-attach arm fires, and the session opens in a container with no `gh`, no
    /// `claude`, no hostname and no zellij. Nothing about the container says
    /// otherwise, so every later `dl <ws>` does the same thing: the workspace is
    /// permanently half-built, and the only recovery is knowing to type
    /// `dl <ws> up`.
    ///
    /// The container itself is sound, so this does not re-run the `up` the way an
    /// unfinished *create* does. It runs the pass that did not finish, and then
    /// attaches.
    #[test]
    fn a_running_workspace_whose_setup_pass_never_finished_is_provisioned_before_attaching() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_completed("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        parts.provision.pass_never_finished = true;
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Attach { command: None }, None);

        drop(launch);
        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 })),
            "the session still opens: the container is sound, only dl's work was not"
        );
        assert_eq!(
            parts.provision.occasions(),
            [PassOccasion::TopUp],
            "the container never stopped, so the pass is a top-up and not an after-up"
        );
        assert!(
            !scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "a sound container is not rebuilt to finish dl's own pass: {:?}",
            scene.devpod_commands()
        );
        assert!(
            parts.said.contains(&LaunchNotice::SetupPassNeverFinished {
                workspace_id: "myws".to_owned()
            }),
            "the extra round trip is explained: {:?}",
            parts.said
        );
    }

    /// The other side of it, and the one that keeps the fast path fast: a workspace
    /// with no interrupted pass behind it still attaches in one round trip.
    ///
    /// Without this, "did the last pass finish" could be answered by provisioning on
    /// every warm attach -- which would pass the test above and put a `devpod ssh`
    /// on the hottest path dl has, for every workspace dl never provisioned.
    #[test]
    fn a_warm_attach_with_no_interrupted_pass_behind_it_still_runs_none() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_completed("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let _ = launch.run("myws", &LaunchVerb::Attach { command: None }, None);

        drop(launch);
        assert_eq!(parts.provision.occasions(), [], "no pass at all");
    }

    /// The other side of the same check: a create devpod *did* finish still takes
    /// the fast path. Without this, "is it set up" could be answered by refusing
    /// every fast attach, which would pass the test above and cost every warm
    /// launch its whole reason for existing.
    #[test]
    fn a_running_workspace_whose_create_finished_still_fast_attaches() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_completed("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Attach { command: None }, None);

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert_eq!(
            scene.devpod_commands(),
            vec![
                vec![
                    "status".to_owned(),
                    "myws".to_owned(),
                    "--output".to_owned(),
                    "json".to_owned(),
                ],
                vec!["ssh".to_owned(), "myws".to_owned()],
            ]
        );
        drop(launch);
        assert!(parts.said.contains(&LaunchNotice::AlreadyRunningAttaching {
            workspace_id: "myws".to_owned()
        }));
    }

    #[test]
    fn an_unknown_bare_name_is_refused_after_asking_devpod_twice() {
        // `status` consults the provider while `list` reads devpod's own records,
        // so refusing on the status alone would be a wrong diagnosis.
        let scene = Scene::new();
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("no-such-ws", &LaunchVerb::Attach { command: None }, None);

        assert_eq!(
            launched,
            Ok(Launched::Refused(LaunchRefusal::UnknownWorkspace {
                name: "no-such-ws".to_owned()
            }))
        );
        assert_eq!(
            scene.devpod_heads(),
            vec![
                vec!["status".to_owned(), "no-such-ws".to_owned()],
                vec!["list".to_owned(), "--output".to_owned()],
            ]
        );
    }

    #[test]
    fn a_bare_name_devpod_lists_but_cannot_describe_is_still_usable() {
        // This workspace exists, and reaching for it is the whole point: a
        // provider that is broken, reconfigured or gone still lists.
        let scene = Scene::new();
        scene
            .runner
            .add_workspace("broken-ws", WorkspaceState::Stopped);
        scene.runner.script(
            ["devpod", "status", "broken-ws"],
            Response::failed(1, "provider gone\n"),
        );
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("broken-ws", &LaunchVerb::Attach { command: None }, None);

        // Not a refusal: the launch goes on to `up` it, because devpod knows it —
        // and the placement says devpod described nothing rather than claiming a
        // state devpod never gave.
        assert!(
            !matches!(launched, Ok(Launched::Refused(_))),
            "{launched:?}"
        );
        assert!(
            scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "{:?}",
            scene.devpod_commands()
        );
    }

    #[test]
    fn a_devcontainer_choice_a_running_workspace_cannot_honour_is_named() {
        let scene = Scene::new().with_running("myws");
        let variant = spec::resolve_devcontainer_ref("robot").expect("a variant");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let _ = launch.run(
            "myws",
            &LaunchVerb::Attach { command: None },
            Some(&variant),
        );

        drop(launch);
        assert!(
            parts
                .said
                .contains(&LaunchNotice::DevcontainerIgnoredRunning {
                    workspace_id: "myws".to_owned(),
                    spec: "myws".to_owned(),
                }),
            "{:?}",
            parts.said
        );
    }

    #[test]
    fn the_up_verb_on_a_running_workspace_still_tops_up_the_tools() {
        // `up` is one of the two verbs named as how a workspace that missed
        // provisioning gets it, so returning here without them would make the
        // documented recovery the one path that cannot recover.
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Up, None)
        };

        assert_eq!(launched, Ok(Launched::AlreadyRunning));
        assert_eq!(parts.provision.provisioned(), vec!["myws".to_owned()]);
        // The occasion the verdict cache was built for: `dl <ws> up` is the prewarm,
        // run over and over against a workspace that is already up, and the round
        // trip this pass would otherwise pay is the whole of what it costs.
        assert_eq!(parts.provision.occasions(), vec![PassOccasion::TopUp]);
        assert_eq!(
            scene.devpod_heads(),
            vec![vec!["status".to_owned(), "myws".to_owned()]],
            "and no up at all"
        );
    }

    #[test]
    fn a_workspace_opened_both_ways_installs_two_names_and_the_last_one_wins() {
        // The price of the `@`, pinned so that it is a decision and not a surprise,
        // and narrowed by blooop/devlaunch#632 to the case below: a workspace dl
        // holds **no record of**, opened both ways, by spec and later by the id it
        // derived. The spec resolves a triple and installs the label; the id has no
        // triple and no record to look one up in (`NeverCold`), so it installs the
        // id. Two different strings for one workspace. The sibling test is the
        // ordinary case, where a record makes both ways agree.
        //
        // The profile line is deduped by a hash of its own text, so the second does
        // not replace the first, it appends -- and the last append is what every
        // prompt obeys, which leaves the tab reading `devlaunch-main-3j1t` where the
        // spec had asked for `devlaunch@main`.
        //
        // It is bounded at one extra line and one less readable tab, and it is what
        // naming after the id bought outright: every arm agreed on the id, so there
        // was one line ever. What that cost was the `@`, on every launch, to keep a
        // guarantee that only bites when the same workspace is reached two ways.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run("blooop/devlaunch@main", &LaunchVerb::Up, None);
        }
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(
            parts.provision.titles(),
            vec![Some(workspace.label()), Some(workspace.value().to_owned())],
            "with no record to look the triple up in, the spec installs the label \
             and the bare id installs the id"
        );
    }

    #[test]
    fn a_workspace_dl_recorded_installs_one_name_however_it_is_opened() {
        // The other half of the pair above, and the ordinary case: dl made this
        // workspace, so dl has a record of it, so the id names the same triple the
        // spec did. One string, installed twice, deduped by the hash of its own text
        // into a single profile line -- and a tab that says the same thing whichever
        // way the workspace was reached, which is what blooop/devlaunch#632 is.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        record_worktree(
            scene.cache_dir(),
            "blooop",
            "devlaunch",
            "main",
            workspace.value(),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        for spec in ["blooop/devlaunch@main", workspace.value()] {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(spec, &LaunchVerb::Up, None);
        }

        assert_eq!(
            parts.provision.titles(),
            vec![Some(workspace.label()), Some(workspace.label())],
            "both ways name the workspace the same, so the profile keeps one line"
        );
    }

    #[test]
    fn a_workspace_names_itself_the_same_the_moment_after_it_is_created() {
        // blooop/devlaunch#632 from the cold end, which is the end a person is
        // actually standing at. Every other test on this arm starts from a
        // workspace that already exists and a record something else wrote, so the
        // one sequence nobody had run is the one everybody runs: `dl
        // blooop/devlaunch@herdr_title2` on a workspace that is not there yet, and
        // seconds later a second pane opening in the same tab and re-entering as
        // `dl <workspace_id>`. Nothing here calls `record_worktree`: the record the
        // second launch reads is the one the first launch's own `prepare_cold`
        // wrote (`workspace_clone.rs`, step 5), which is the whole claim.
        //
        // Two `RealCold`s rather than one, because the second launch is a second
        // process: it opens `metadata.json` again rather than inheriting the store
        // the first one still had in hand. A record that was only ever in memory
        // would pass with one and fail here, which is the difference worth having.
        let workspace =
            WorkspaceId::new("blooop", "devlaunch", "herdr_title2").expect("a safe triple");
        let scene = Scene::new();
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut cold = RealCold::new(scene.cache_dir(), Git::new(&scene.runner));
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run("blooop/devlaunch@herdr_title2", &LaunchVerb::Up, None);
        }

        // The cold path really was taken: devpod had never heard of this id before
        // the launch, and the launch is what made it. Asserted rather than assumed,
        // because a scene that quietly resolved warm would make the rest of this
        // test the sibling above with more steps.
        assert_eq!(
            scene.runner.state_of(workspace.value()),
            Some(WorkspaceState::Running),
            "the first launch created the workspace rather than finding it",
        );

        {
            let mut cold = RealCold::new(scene.cache_dir(), Git::new(&scene.runner));
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(workspace.value(), &LaunchVerb::Up, None);
        }

        assert_eq!(
            parts.provision.titles(),
            vec![Some(workspace.label()), Some(workspace.label())],
            "the second launch has only the id, and the record the first one wrote \
             is what turns it back into the name the tab already carried",
        );
    }

    #[test]
    fn a_ref_holding_a_control_cannot_reach_the_container_at_all() {
        // `is_safe_name` accepts one trailing newline -- Python's `$` anchor did, and
        // the quirk is ported deliberately -- so `main\n` is a ref. It used to be a
        // *name* too, because the container was told the spec, and an unfiltered
        // newline lands in a file every login sources, inside the quoted word,
        // splitting one PS1 assignment over two physical lines.
        //
        // Naming after the derived name closed that by construction rather than by
        // filtering: `slug` erases the newline before an id exists, so there is no
        // control left for the label to carry either. So this asserts the label
        // arrives whole -- had `sanitize_title` found anything to drop, the name
        // installed would not be `label()`.
        // `sanitize_title` still earns its keep on the two arms that reach a title
        // without deriving one, a bare devpod name and a path leaf, and
        // `a_spec_cannot_smuggle_a_second_escape_into_the_title` is where the raw
        // spec is pushed through it.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main\n").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("blooop/devlaunch@main\n", &LaunchVerb::Up, None)
        };

        assert_eq!(launched, Ok(Launched::AlreadyRunning));
        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
    }

    #[test]
    fn the_pass_is_told_to_have_the_container_keep_titling_after_the_label() {
        // The other half of the title, and the half that lasts. dl's own escape is
        // overwritten by the first interactive prompt; this is the name the pass
        // installs in the container's profile so every prompt after that writes it
        // again. Same string as the escape, same switch governing it -- one name,
        // two places it has to reach.
        let workspace =
            WorkspaceId::new("blooop", "devlaunch", "feature/auth").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("blooop/devlaunch@feature/auth", &LaunchVerb::Up, None)
        };

        assert_eq!(launched, Ok(Launched::AlreadyRunning));
        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
    }

    #[test]
    fn the_title_switch_reaches_the_container_and_not_just_dls_own_escape() {
        // `DEVLAUNCH_NO_TITLE` has to govern every piece or it governs none: a host
        // that silenced the escape and still had its profile edited would find the
        // variable did nothing it could see. Three pieces now -- the escape, the
        // `PS1` line, and claude's suppression -- and refusing a container title
        // here is what takes all of them with it, since they share one stage.
        let mut scene = Scene::new().with_running("myws");
        scene.host.no_title = Some("1".to_owned());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Up, None)
        };

        assert_eq!(launched, Ok(Launched::AlreadyRunning));
        assert_eq!(parts.provision.titles(), vec![None]);
    }

    #[test]
    fn a_headless_up_still_installs_the_name_the_next_session_will_read() {
        // `stderr_tty` is false here, which is `dl <ws> up` redirected -- a prewarm.
        // dl writes no escape of its own, correctly: there is no terminal to write
        // to. The container is still taught the name, because the session that
        // arrives later is the one it is for, and asking this pass to guess whether
        // one ever will is a question it cannot answer.
        let workspace = WorkspaceId::new("blooop", "devlaunch", "main").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        assert!(!scene.host.stderr_tty, "the premise of this test");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("blooop/devlaunch@main", &LaunchVerb::Up, None)
        };

        assert_eq!(launched, Ok(Launched::AlreadyRunning));
        assert_eq!(parts.provision.titles(), vec![Some(workspace.label())]);
        // And nothing was written to the terminal that is not there.
        assert!(
            !parts.said.iter().any(|notice| matches!(
                notice,
                LaunchNotice::TerminalTitle(TerminalTitle::Write(_))
            )),
            "{:?}",
            parts.said
        );
    }

    /// `dl <ws> up` is what a user types to fix a workspace, so it is the worst
    /// verb to answer "already running" for a create that never finished: the
    /// container is up, nothing in it is set up, and the one command documented as
    /// the recovery would be the one that declines to run it.
    #[test]
    fn the_up_verb_brings_up_a_running_workspace_whose_create_never_finished() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_aborted("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Up, None)
        };

        assert_ne!(
            launched,
            Ok(Launched::AlreadyRunning),
            "a workspace devpod never finished is not `already running`"
        );
        assert!(
            scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("up")),
            "the recovery verb must run the recovery: {:?}",
            scene.devpod_commands()
        );
    }

    /// The other side: a create devpod *did* finish still short-circuits, so the
    /// check above cannot be satisfied by making `up` always re-walk a lifecycle
    /// the workspace has already been through.
    #[test]
    fn the_up_verb_on_a_finished_running_workspace_still_runs_no_up() {
        let scene = Scene::new()
            .with_running("myws")
            .with_create_completed("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Up, None)
        };

        assert_eq!(launched, Ok(Launched::AlreadyRunning));
        assert_eq!(
            scene.devpod_heads(),
            vec![vec!["status".to_owned(), "myws".to_owned()]],
            "and no up at all"
        );
    }

    #[test]
    fn a_devpod_that_went_missing_during_provisioning_ends_the_launch() {
        // Python's `DevpodNotInstalled` is deliberately not an `OSError`, so it
        // travels out of the launch and `main()` renders exit 127 for it — no
        // session, no attach. The trait answers it for that reason, and this is the
        // arm that carries it: the launch aborts, and the binary has no bookkeeping
        // of its own to reconstruct the number from.
        for (verb, running) in [
            (LaunchVerb::Up, true),
            (LaunchVerb::Attach { command: None }, false),
        ] {
            let scene = if running {
                Scene::new().with_running("myws")
            } else {
                Scene::new().with_stopped("myws")
            };
            let updater = SelfInvocation::new("dl");
            let completion = scene.cache_dir().join("completion.json");
            let mut parts = launching(&scene.runner, &updater, &completion);
            parts.provision.lost_devpod = true;
            let mut cold = NeverCold;
            let launched = {
                let mut launch = Launch::new(
                    &mut parts.context,
                    &mut parts.refresh,
                    &mut cold,
                    &parts.provision,
                    &scene.host,
                    &mut parts.chatter,
                    &mut parts.said,
                );
                launch.run("myws", &verb, None)
            };

            assert_eq!(
                launched,
                Err(LaunchAborted::DevpodNotRun(NotRun::NotInstalled)),
                "{verb:?}"
            );
            assert!(
                !scene
                    .devpod_heads()
                    .iter()
                    .any(|argv| argv.first().map(String::as_str) == Some("ssh")),
                "a launch that lost devpod still attached: {:?}",
                scene.devpod_heads()
            );
        }
    }

    #[test]
    fn the_code_verb_opens_the_ide_and_does_not_attach() {
        let scene = Scene::new().with_stopped("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Code, None);

        assert_eq!(launched, Ok(Launched::Ready));
        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        assert!(
            up.windows(2)
                .any(|pair| pair == ["--ide".to_owned(), "vscode".to_owned()]),
            "{up:?}"
        );
        assert!(
            !scene
                .devpod_commands()
                .iter()
                .any(|argv| argv.first().map(String::as_str) == Some("ssh")),
            "code does not attach"
        );
    }

    #[test]
    fn the_restart_verb_stops_then_starts_then_attaches() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Restart, None);

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        let verbs: Vec<String> = scene
            .devpod_commands()
            .into_iter()
            .filter_map(|argv| argv.into_iter().next())
            .filter(|verb| verb != "context")
            .collect();
        assert_eq!(
            verbs,
            vec![
                "status".to_owned(),
                "stop".to_owned(),
                // The provider guard, which every `up` asks ahead of itself.
                "provider".to_owned(),
                "up".to_owned(),
                "ssh".to_owned()
            ]
        );
    }

    #[test]
    fn a_recreate_rebuilds_and_then_attaches() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Recreate, None);

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        assert!(up.contains(&"--recreate".to_owned()), "{up:?}");
    }

    /// A recreate keeps the workspace, so it keeps every volume its containers
    /// used: per-workspace caches are what a recreate is meant to survive.
    #[test]
    fn a_recreate_reads_and_removes_no_volume() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let _ = launch.run("myws", &LaunchVerb::Recreate, None);

        let volume_calls: Vec<_> = scene
            .runner
            .argvs()
            .into_iter()
            .filter(|argv| {
                argv.first().map(String::as_str) == Some("docker")
                    && (argv.get(1).map(String::as_str) == Some("volume")
                        || argv.iter().any(|arg| arg.starts_with("volume=")))
            })
            .collect();
        assert_eq!(volume_calls, Vec::<Vec<String>>::new());
    }

    /// A scene whose launch runs in herdr pane `w1:p9`, with one other pane, `w1:p1`,
    /// running Claude in `myws` and a saved line to start it again (devlaunch#673).
    fn in_herdr_beside_claude(scene: &mut Scene) -> Vec<String> {
        const HERDR: &str = "/opt/herdr/bin/herdr";
        let socket = scene.cache_dir().join("herdr.sock");
        scene.host.herdr = herdr::HostEnv {
            in_pane: Some("1".to_owned()),
            pane_id: Some("w1:p9".to_owned()),
            socket: Some(socket.display().to_string()),
            ..herdr::HostEnv::default()
        };
        scene.host.herdr_bin = Some(HERDR.to_owned());
        let line = vec![
            "dl",
            "myws",
            "--",
            "claude",
            "--remote-control=myws",
            "--resume",
            "4b1e",
        ];
        std::fs::write(
            scene.cache_dir().join("session.json"),
            format!(
                r#"{{"workspaces":[{{"id":"w1","public_pane_numbers":{{"1":1}},"tabs":[{{"panes":{{"1":{{"agent_resume":{{"argv":{}}}}}}}}}]}}]}}"#,
                serde_json::to_string(&line).expect("json")
            ),
        )
        .expect("a session file");
        scene.runner.script(
            [HERDR, "pane", "list"],
            Response::stdout(
                r#"{"id":"l","result":{"type":"pane_list","panes":[{"pane_id":"w1:p1","tab_id":"w1:t1","focused":false},{"pane_id":"w1:p9","tab_id":"w1:t2","focused":true}]}}"#,
            ),
        );
        scene.runner.script(
            [HERDR, "pane", "process-info", "--pane", "w1:p1"],
            Response::stdout(
                r#"{"id":"p","result":{"type":"pane_process_info","process_info":{"foreground_processes":[{"argv":["devpod","ssh","myws"]}]}}}"#,
            ),
        );
        scene.runner.script(
            [HERDR, "agent", "get", "w1:p1"],
            Response::stdout(
                r#"{"id":"a","result":{"type":"agent","agent":{"agent":"claude","agent_status":"idle"}}}"#,
            ),
        );
        scene.runner.script([HERDR, "pane", "run"], Response::ok());
        scene
            .runner
            .script([HERDR, "pane", "report-agent-session"], Response::ok());
        scene.runner.script([HERDR], Response::exited(1));
        line.into_iter().map(str::to_owned).collect()
    }

    /// The recreate ends the agent in `w1:p1`, and the launch types its line back
    /// in once the new container is up and before its own shell takes this pane.
    #[test]
    fn a_recreate_starts_the_agents_it_ended_again_in_their_panes() {
        let mut scene = Scene::new().with_running("myws");
        let line = in_herdr_beside_claude(&mut scene);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Recreate, None)
        };

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        let argvs = scene.runner.argvs();
        let at = |wanted: &dyn Fn(&[String]) -> bool| {
            argvs
                .iter()
                .position(|argv| wanted(argv))
                .unwrap_or_else(|| panic!("not run: {argvs:?}"))
        };
        let up = at(&|argv| argv.get(1).map(String::as_str) == Some("up"));
        let listed = at(&|argv| argv.get(1..3) == Some(&["pane".to_owned(), "list".to_owned()]));
        let typed = at(&|argv| argv.get(1..3) == Some(&["pane".to_owned(), "run".to_owned()]));
        let session = at(&|argv| {
            argv.first().map(String::as_str) == Some("devpod")
                && argv.get(1).map(String::as_str) == Some("ssh")
        });
        assert!(listed < up, "the panes were read after the container went");
        assert!(
            up < typed,
            "the line was typed before the new container was up"
        );
        assert!(typed < session, "the line waited behind this pane's shell");
        assert_eq!(
            argvs[typed][3..],
            [
                "w1:p1".to_owned(),
                crate::shell::join(line.iter().map(String::as_str))
            ]
        );
        // The typed `dl` reports no line, so the recreate reports the one it
        // typed: without it the next recreate finds none and ends the agent.
        let reported = at(&|argv| {
            argv.get(1..4)
                == Some(&[
                    "pane".to_owned(),
                    "report-agent-session".to_owned(),
                    "w1:p1".to_owned(),
                ])
        });
        assert!(
            typed < reported,
            "the line was reported before it was typed"
        );
        assert_eq!(argvs[reported][11..], line[..]);
        assert!(
            !parts.said.contains(&LaunchNotice::AgentSessionLineNotKept {
                pane_id: "w1:p1".to_owned(),
            }),
            "{:?}",
            parts.said
        );
        assert!(
            parts.said.contains(&LaunchNotice::AgentSessionsHeld {
                workspace_id: "myws".to_owned(),
                panes: vec!["w1:p1".to_owned()],
            }),
            "{:?}",
            parts.said
        );
        assert!(
            parts.said.contains(&LaunchNotice::AgentSessionRestarted {
                pane_id: "w1:p1".to_owned(),
            }),
            "{:?}",
            parts.said
        );
    }

    /// The thread that reports a typed line panics, so nothing confirmed the
    /// line. The pane counts as not kept, the same as a refused report.
    #[test]
    fn a_report_that_panics_leaves_its_line_not_kept() {
        let held = agent_sessions::HeldSessions {
            sessions: vec![
                agent_sessions::HeldSession {
                    pane_id: "w3:pAX".to_owned(),
                    line: vec!["dl".to_owned()],
                },
                agent_sessions::HeldSession {
                    pane_id: "w3:pB2".to_owned(),
                    line: vec!["dl".to_owned()],
                },
            ],
            unresumable: Vec::new(),
        };
        let restarted = [
            agent_sessions::Restarted::Typed {
                pane_id: "w3:pAX".to_owned(),
            },
            agent_sessions::Restarted::Typed {
                pane_id: "w3:pB2".to_owned(),
            },
        ];

        let unconfirmed = unconfirmed_lines(&held, &restarted, &|session| {
            assert!(session.pane_id != "w3:pAX", "the report broke");
            agent_sessions::LineKept::Kept
        });

        assert_eq!(
            unconfirmed,
            [("w3:pAX".to_owned(), agent_sessions::LineKept::NotKept)]
        );
    }

    /// herdr refuses the report of the typed line, so the next recreate would
    /// find no line for the pane. The recreate says so, rather than that all went
    /// well.
    #[test]
    fn a_recreate_says_when_herdr_did_not_keep_a_restarted_agents_line() {
        let mut scene = Scene::new().with_running("myws");
        scene.runner.script(
            ["/opt/herdr/bin/herdr", "pane", "report-agent-session"],
            Response::failed(1, r#"{"error":{"code":"pane_not_found"}}"#),
        );
        in_herdr_beside_claude(&mut scene);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch
                .run("myws", &LaunchVerb::Recreate, None)
                .expect("a launch");
        }

        assert!(
            parts.said.contains(&LaunchNotice::AgentSessionLineNotKept {
                pane_id: "w1:p1".to_owned(),
            }),
            "{:?}",
            parts.said
        );
        assert!(
            !parts.said.contains(&LaunchNotice::AgentSessionRestarted {
                pane_id: "w1:p1".to_owned(),
            }),
            "{:?}",
            parts.said
        );
    }

    /// Outside herdr there are no panes to read, so the recreate says it ends the
    /// agents and goes ahead.
    #[test]
    fn a_recreate_outside_herdr_says_it_cannot_see_the_agents_and_goes_ahead() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Recreate, None)
        };

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert!(
            parts.said.contains(&LaunchNotice::AgentSessionsUnseen {
                workspace_id: "myws".to_owned(),
            }),
            "{:?}",
            parts.said
        );
    }

    /// A recreate whose `up` fails types nothing, and hands each line over to be
    /// run by hand.
    #[test]
    fn a_recreate_that_fails_hands_over_the_lines_it_did_not_type() {
        let mut scene = Scene::new().with_running("myws");
        let line = in_herdr_beside_claude(&mut scene);
        scene
            .runner
            .script(["devpod", "up"], Response::failed(7, "devpod: no\n"));
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Recreate, None)
        };

        assert_eq!(
            launched,
            Ok(Launched::Refused(LaunchRefusal::UpRefused {
                workspace_id: "myws".to_owned(),
                exit: Exit::Code(7)
            }))
        );
        assert!(
            !scene
                .runner
                .argvs()
                .iter()
                .any(|argv| argv.get(1..3) == Some(&["pane".to_owned(), "run".to_owned()])),
            "a line was typed after a failed recreate"
        );
        assert!(
            parts
                .said
                .contains(&LaunchNotice::AgentSessionNotRestarted {
                    pane_id: "w1:p1".to_owned(),
                    line: crate::shell::join(line.iter().map(String::as_str)),
                }),
            "{:?}",
            parts.said
        );
    }

    /// `dl --refresh-stale` runs unattended: the recreate starts the agents
    /// again in their panes, and hands no session to anybody.
    #[test]
    fn an_unattended_recreate_starts_the_agents_again_and_attaches_nothing() {
        let mut scene = Scene::new().with_running("myws");
        in_herdr_beside_claude(&mut scene);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::RecreateUnattended, None)
        };

        assert_eq!(launched, Ok(Launched::Ready));
        let argvs = scene.runner.argvs();
        let up = argvs
            .iter()
            .find(|argv| argv.get(1).map(String::as_str) == Some("up"))
            .expect("an up");
        assert!(up.contains(&"--recreate".to_owned()), "{up:?}");
        assert!(
            argvs
                .iter()
                .any(|argv| argv.get(1..3) == Some(&["pane".to_owned(), "run".to_owned()])),
            "the agent was not started again: {argvs:?}"
        );
        assert!(
            !argvs.iter().any(|argv| {
                argv.first().map(String::as_str) == Some("devpod")
                    && argv.get(1).map(String::as_str) == Some("ssh")
            }),
            "a session was opened: {argvs:?}"
        );
        assert!(
            parts.said.contains(&LaunchNotice::AgentSessionRestarted {
                pane_id: "w1:p1".to_owned(),
            }),
            "{:?}",
            parts.said
        );
    }

    fn recreate(
        scene: &Scene,
        verb: &LaunchVerb,
    ) -> (Result<Launched, LaunchAborted>, Vec<LaunchNotice>) {
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", verb, None)
        };
        (launched, parts.said)
    }

    const UNTAG: [&str; 5] = ["docker", "image", "rm", "--force", "proj-8260d:devpod-9409"];

    /// devpod reuses the tag it built a workspace's image under, so a recreate
    /// of a stale workspace removes that tag first, and devpod builds the image
    /// again from the newer reference.
    #[test]
    fn a_recreate_of_a_stale_derived_image_removes_devpods_tag_before_the_up() {
        let scene = Scene::new()
            .with_running("myws")
            .with_stale_derived_image("myws");
        scene.runner.script(UNTAG, Response::ok());

        let (launched, said) = recreate(&scene, &LaunchVerb::RecreateUnattended);

        assert_eq!(launched, Ok(Launched::Ready));
        let argvs = scene.runner.argvs();
        let at = |wanted: &dyn Fn(&[String]) -> bool| {
            argvs
                .iter()
                .position(|argv| wanted(argv))
                .unwrap_or_else(|| panic!("not run: {argvs:?}"))
        };
        let untagged = at(&|argv| argv == UNTAG);
        let up = at(&|argv| argv.get(1).map(String::as_str) == Some("up"));
        assert!(untagged < up, "the tag was removed after the up");
        assert!(
            said.contains(&LaunchNotice::DerivedImageRemoved {
                workspace_id: "myws".to_owned(),
                image: "proj-8260d:devpod-9409".to_owned(),
            }),
            "{said:?}"
        );
    }

    /// A tag that stays would make `dl --refresh-stale` recreate the workspace
    /// on every run and never make it current, so it does not recreate it.
    #[test]
    fn an_unattended_recreate_that_cannot_remove_devpods_tag_does_not_run() {
        let scene = Scene::new()
            .with_running("myws")
            .with_stale_derived_image("myws");
        scene.runner.script(
            UNTAG,
            Response::failed(1, "Error response from daemon: busy\n"),
        );

        let (launched, _) = recreate(&scene, &LaunchVerb::RecreateUnattended);

        assert_eq!(
            launched,
            Ok(Launched::Refused(LaunchRefusal::DerivedImageKept(
                DerivedImageKept {
                    workspace_id: "myws".to_owned(),
                    image: "proj-8260d:devpod-9409".to_owned(),
                    why: "Error response from daemon: busy".to_owned(),
                }
            )))
        );
        assert!(
            !scene
                .runner
                .argvs()
                .iter()
                .any(|argv| argv.get(1).map(String::as_str) == Some("up")),
            "the recreate ran"
        );
    }

    /// A recreate the user asked for goes ahead, and says the workspace stays
    /// on the older image.
    #[test]
    fn a_recreate_that_cannot_remove_devpods_tag_goes_ahead_and_says_so() {
        let scene = Scene::new()
            .with_running("myws")
            .with_stale_derived_image("myws");
        scene.runner.script(
            UNTAG,
            Response::failed(1, "Error response from daemon: busy\n"),
        );

        let (launched, said) = recreate(&scene, &LaunchVerb::Recreate);

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert!(
            scene
                .runner
                .argvs()
                .iter()
                .any(|argv| argv.get(1).map(String::as_str) == Some("up")),
            "the recreate did not run"
        );
        assert!(
            said.contains(&LaunchNotice::DerivedImageKept(DerivedImageKept {
                workspace_id: "myws".to_owned(),
                image: "proj-8260d:devpod-9409".to_owned(),
                why: "Error response from daemon: busy".to_owned(),
            })),
            "{said:?}"
        );
    }

    /// Outside herdr, `dl --refresh-stale` recreates only a workspace it has seen
    /// no Claude process in, so the warning that the recreate ends unseen agents
    /// would be false there.
    #[test]
    fn an_unattended_recreate_outside_herdr_does_not_warn_of_agents_it_ends() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::RecreateUnattended, None)
        };

        assert_eq!(launched, Ok(Launched::Ready));
        assert!(
            !parts
                .said
                .iter()
                .any(|notice| matches!(notice, LaunchNotice::AgentSessionsUnseen { .. })),
            "{:?}",
            parts.said
        );
    }

    /// A recreate whose `devpod up` the OS would not start never touched the
    /// container, so the agent in `w1:p1` still runs: nothing is typed and no line
    /// is handed over to start a second one.
    #[test]
    fn a_recreate_whose_up_never_started_leaves_the_agents_alone() {
        let mut scene = Scene::new().with_running("myws");
        in_herdr_beside_claude(&mut scene);
        let failure = crate::runner::OsFailure {
            kind: std::io::ErrorKind::PermissionDenied,
            errno: Some(13),
        };
        scene
            .runner
            .script(["devpod", "up"], Response::NotStarted(failure));
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Recreate, None)
        };

        assert_eq!(
            launched,
            Err(LaunchAborted::DevpodNotRun(NotRun::Blocked(failure)))
        );
        assert!(
            !scene
                .runner
                .argvs()
                .iter()
                .any(|argv| argv.get(1..3) == Some(&["pane".to_owned(), "run".to_owned()])),
            "a line was typed into a pane whose agent still runs"
        );
        assert!(
            !parts.said.iter().any(|notice| matches!(
                notice,
                LaunchNotice::AgentSessionNotRestarted { .. }
                    | LaunchNotice::AgentSessionInThisPane { .. }
            )),
            "{:?}",
            parts.said
        );
    }

    /// A `code` or a `reset` is not a recreate: herdr is not asked.
    #[test]
    fn only_a_recreate_asks_herdr_for_the_agents_it_would_end() {
        for verb in [LaunchVerb::Code, LaunchVerb::Reset] {
            let mut scene = Scene::new().with_running("myws");
            in_herdr_beside_claude(&mut scene);
            let updater = SelfInvocation::new("dl");
            let completion = scene.cache_dir().join("completion.json");
            let mut parts = launching(&scene.runner, &updater, &completion);
            let mut cold = NeverCold;
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run("myws", &verb, None);

            assert!(
                !scene
                    .runner
                    .argvs()
                    .iter()
                    .any(|argv| argv.get(1).map(String::as_str) == Some("pane")),
                "{verb:?}: {:?}",
                scene.runner.argvs()
            );
        }
    }

    /// A stopped workspace has no container for an agent to run in, so there is
    /// nothing a recreate ends and herdr is not asked.
    #[test]
    fn a_recreate_of_a_stopped_workspace_asks_herdr_nothing() {
        let mut scene = Scene::new().with_stopped("myws");
        in_herdr_beside_claude(&mut scene);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );
        let _ = launch.run("myws", &LaunchVerb::Recreate, None);

        assert!(
            !scene
                .runner
                .argvs()
                .iter()
                .any(|argv| argv.get(1).map(String::as_str) == Some("pane")),
            "{:?}",
            scene.runner.argvs()
        );
    }

    /// herdr that will not list its panes is a recreate that cannot see the
    /// agents, said as such, and the recreate goes ahead.
    #[test]
    fn a_recreate_whose_herdr_will_not_list_its_panes_says_so_and_goes_ahead() {
        const HERDR: &str = "/opt/herdr/bin/herdr";
        let mut scene = Scene::new().with_running("myws");
        scene.host.herdr = herdr::HostEnv {
            in_pane: Some("1".to_owned()),
            pane_id: Some("w1:p9".to_owned()),
            socket: Some(scene.cache_dir().join("herdr.sock").display().to_string()),
            ..herdr::HostEnv::default()
        };
        scene.host.herdr_bin = Some(HERDR.to_owned());
        scene
            .runner
            .script([HERDR, "pane", "list"], Response::exited(1));
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let launched = {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Recreate, None)
        };

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        assert!(
            parts.said.contains(&LaunchNotice::AgentSessionsUnanswered {
                workspace_id: "myws".to_owned(),
            }),
            "{:?}",
            parts.said
        );
    }

    #[test]
    fn a_reset_asks_for_a_clean_slate_and_then_attaches() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        );

        let launched = launch.run("myws", &LaunchVerb::Reset, None);

        assert_eq!(
            launched,
            Ok(Launched::Session(Session::RemoteExit { status: 0 }))
        );
        let up = scene
            .devpod_commands()
            .into_iter()
            .find(|argv| argv.first().map(String::as_str) == Some("up"))
            .expect("an up");
        assert!(up.contains(&"--reset".to_owned()), "{up:?}");
    }

    #[test]
    fn only_the_two_recreates_recreate_and_only_refresh_stale_runs_unattended() {
        // (verb, is_recreate, is_unattended)
        for (verb, recreate, unattended) in [
            (LaunchVerb::Attach { command: None }, false, false),
            (LaunchVerb::Up, false, false),
            (LaunchVerb::Code, false, false),
            (LaunchVerb::Recreate, true, false),
            (LaunchVerb::RecreateUnattended, true, true),
            (LaunchVerb::Reset, false, false),
            (LaunchVerb::Restart, false, false),
            (LaunchVerb::Dotfiles, false, false),
        ] {
            assert_eq!(verb.is_recreate(), recreate, "{verb:?}");
            assert_eq!(verb.is_unattended(), unattended, "{verb:?}");
        }
    }

    #[test]
    fn a_refused_up_warms_the_cache_for_up_and_code_and_for_nothing_else() {
        // dl.py 4779/4788: those two ask for the refresh *before* they read the
        // return code, so a `devpod up` that failed still warms the cache; every
        // other verb returns on the failure first. Where the ask happens is control
        // flow rather than rendering, so it is pinned here rather than at the
        // binary — the observable difference is a background child.
        for (verb, warms) in [
            (LaunchVerb::Up, true),
            (LaunchVerb::Code, true),
            (LaunchVerb::Attach { command: None }, false),
            (LaunchVerb::Recreate, false),
            (LaunchVerb::Reset, false),
        ] {
            let scene = Scene::new().with_stopped("myws");
            scene
                .runner
                .script(["devpod", "up"], Response::failed(7, "devpod: no\n"));
            let updater = SelfInvocation::new("dl");
            let completion = scene.cache_dir().join("completion.json");
            let mut parts = launching(&scene.runner, &updater, &completion);
            let mut cold = NeverCold;
            let launched = {
                let mut launch = Launch::new(
                    &mut parts.context,
                    &mut parts.refresh,
                    &mut cold,
                    &parts.provision,
                    &scene.host,
                    &mut parts.chatter,
                    &mut parts.said,
                );
                launch.run("myws", &verb, None)
            };

            assert_eq!(
                launched,
                Ok(Launched::Refused(LaunchRefusal::UpRefused {
                    workspace_id: "myws".to_owned(),
                    exit: Exit::Code(7)
                })),
                "{verb:?}"
            );
            let refreshes = scene
                .runner
                .args_to("dl")
                .into_iter()
                .filter(|args| args.first().map(String::as_str) == Some("--update-cache"))
                .count();
            assert_eq!(refreshes, usize::from(warms), "{verb:?}");
        }
    }

    #[test]
    fn every_workspace_verb_forces_exactly_one_refresh_afterwards() {
        // Workspace commands change what the cache describes, so they force one
        // refresh — after the command, not before, and never more than one.
        // `restart` used to spawn twice: once up front and once from the stop.
        for verb in [
            LaunchVerb::Attach { command: None },
            LaunchVerb::Up,
            LaunchVerb::Code,
            LaunchVerb::Recreate,
            LaunchVerb::Reset,
            LaunchVerb::Restart,
        ] {
            let scene = Scene::new().with_stopped("myws");
            let updater = SelfInvocation::new("dl");
            let completion = scene.cache_dir().join("completion.json");
            let mut parts = launching(&scene.runner, &updater, &completion);
            let mut cold = NeverCold;
            {
                let mut launch = Launch::new(
                    &mut parts.context,
                    &mut parts.refresh,
                    &mut cold,
                    &parts.provision,
                    &scene.host,
                    &mut parts.chatter,
                    &mut parts.said,
                );
                let launched = launch.run("myws", &verb, None);
                assert!(launched.is_ok(), "{verb:?}: {launched:?}");
            }

            let refreshes: Vec<Vec<String>> = scene
                .runner
                .args_to("dl")
                .into_iter()
                .filter(|args| args.first().map(String::as_str) == Some("--update-cache"))
                .collect();
            assert_eq!(
                refreshes,
                vec![vec!["--update-cache".to_owned(), "--force".to_owned()]],
                "{verb:?}"
            );
        }
    }

    #[test]
    fn a_refused_spec_spawns_no_refresh_at_all() {
        // A spec dl refuses to act on changed nothing worth re-indexing.
        let scene = Scene::new();
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run("nonexistent", &LaunchVerb::Attach { command: None }, None);
        }

        assert_eq!(scene.runner.args_to("dl"), Vec::<Vec<String>>::new());
    }

    // --------------------------------------------- how many repo-lock cycles

    /// Every repo-lock file the launch created under `repos_dir`.
    ///
    /// Counted by path rather than by call, because dl takes three kinds of lock
    /// and only this one is being counted: the metadata lock is
    /// `metadata.json.lock` and the launch lock is `<id>.lock` under
    /// `launch-locks/`. The lock files are never unlinked, so their presence is
    /// the record that the repo lock was taken at all — and for the counts that
    /// matter here (0 versus more than 0) that is the whole question.
    fn repo_lock_files(repos_dir: &Path) -> Vec<PathBuf> {
        fn walk(at: &Path, found: &mut Vec<PathBuf>) {
            let Ok(entries) = std::fs::read_dir(at) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path.file_name().is_some_and(|name| name == ".lock") {
                    found.push(path);
                }
            }
        }
        let mut found = Vec::new();
        walk(repos_dir, &mut found);
        found
    }

    #[test]
    fn a_warm_launch_with_from_is_refused_and_opens_nothing() {
        // A workspace that exists already has its branch, so `--from` has
        // nothing to cut. Opening it anyway would look as if the base had been
        // honoured; the refusal is the one the cold arm gives an existing branch.
        let workspace = WorkspaceId::new("owner", "repo", "feature/x").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let mut launch = Launch::new(
            &mut parts.context,
            &mut parts.refresh,
            &mut cold,
            &parts.provision,
            &scene.host,
            &mut parts.chatter,
            &mut parts.said,
        )
        .from_ref(Some("develop".to_owned()));
        let launched = launch.run(
            "owner/repo@feature/x",
            &LaunchVerb::Attach {
                command: Some(RemoteCommand::argv(&["echo", "hi"])),
            },
            None,
        );

        let refusal = format!("{launched:?}");
        assert!(
            refusal.contains("BranchAlreadyExists") && refusal.contains("feature/x"),
            "a warm launch with --from was not refused: {refusal}"
        );
    }

    #[test]
    fn a_warm_named_branch_launch_never_touches_the_repo_lock() {
        // The fast path pinned from the lock side: a workspace devpod already
        // knows needs no clone, so it must not touch the repo lock — which is
        // also what keeps it from queueing behind a sibling's cold launch of the
        // same repo.
        let workspace = WorkspaceId::new("owner", "repo", "feature/x").expect("a safe triple");
        let scene = Scene::new().with_running(workspace.value());
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let launched = launch.run(
                "owner/repo@feature/x",
                &LaunchVerb::Attach {
                    command: Some(RemoteCommand::argv(&["echo", "hi"])),
                },
                None,
            );
            assert!(launched.is_ok(), "{launched:?}");
        }

        assert_eq!(
            repo_lock_files(&scene.cache_dir().join("repos")),
            Vec::<PathBuf>::new()
        );
    }

    #[test]
    fn a_warm_bare_spec_launch_takes_the_repo_lock_only_to_name_the_default_branch() {
        // One extra cycle, and it is deliberate: folding it in means holding the
        // repo lock across the fast-attach `devpod status`, which every sibling
        // launch of this repo would then queue behind (devlaunch#200).
        let scene = Scene::new();
        let workspace = WorkspaceId::new("owner", "repo", "main").expect("a safe triple");
        scene
            .runner
            .add_workspace(workspace.value(), WorkspaceState::Running);
        // A bare clone with a HEAD, as a real `git clone --bare` leaves it.
        scene.runner.script(
            ["git", "symbolic-ref"],
            Response::stdout("refs/heads/main\n"),
        );
        let git = Git::new(&scene.runner);
        let mut cold = RealCold::new(scene.cache_dir(), git);
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            let _ = launch.run(
                "owner/repo",
                &LaunchVerb::Attach {
                    command: Some(RemoteCommand::argv(&["echo", "hi"])),
                },
                None,
            );
        }

        assert_eq!(
            repo_lock_files(&scene.cache_dir().join("repos"))
                .into_iter()
                .map(|path| path
                    .strip_prefix(scene.cache_dir())
                    .map(Path::to_path_buf)
                    .ok())
                .collect::<Vec<_>>(),
            vec![Some(PathBuf::from("repos/owner/repo/.lock"))]
        );
    }

    // ------------------------------------------------------------- timing
    //
    // No lock of their own: every one of these holds a [`Scene`], which is what
    // keeps the process-global registry to one test at a time.

    fn measured<T>(seam: timing::Seam, test: impl FnOnce() -> T) -> (T, timing::Document) {
        timing::install(Some(timing::Registry::start(
            timing::Mode::Document,
            seam,
            0.0,
        )));
        let outcome = test();
        let report = timing::emit().expect("a report from an installed registry");
        let document = report.document().expect("document mode").clone();
        (outcome, document)
    }

    fn stage_names(document: &timing::Document) -> Vec<&str> {
        document.stages.iter().map(|stage| stage.stage).collect()
    }

    fn span_labels<'a>(document: &'a timing::Document, stage: &str) -> Vec<&'a str> {
        document
            .stages
            .iter()
            .find(|record| record.stage == stage)
            .map(|record| {
                record
                    .spans
                    .iter()
                    .map(|span| span.label.as_str())
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn a_warm_launch_reports_the_devpod_probe_and_the_attach_and_nothing_else() {
        // A warm launch does no host git work and lends no tools, and the two
        // stages it never reached are absent rather than zeroed.
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;

        let (launched, document) = measured(timing::Seam::default(), || {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Attach { command: None }, None)
        });

        assert!(launched.is_ok(), "{launched:?}");
        assert_eq!(stage_names(&document), ["devpod-up", "attach"]);
        assert_eq!(span_labels(&document, "devpod-up"), ["devpod status"]);
        assert_eq!(span_labels(&document, "attach"), ["devpod ssh"]);
    }

    #[test]
    fn a_cold_up_charges_the_devpod_round_trips_to_the_up_stage() {
        let scene = Scene::new();
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();

        let (outcome, document) = measured(timing::Seam::default(), || {
            workspace_up(
                &mut context,
                &scene.host,
                &token,
                &ClaudeSeen::new(),
                &NoProvisioning,
                &UpRequest::new(
                    "brand-new",
                    Naming::Create {
                        workspace_id: "brand-new",
                    },
                ),
                None,
                &mut no_notices(),
            )
        });

        assert_eq!(outcome, Ok(UpOutcome::Started));
        assert_eq!(stage_names(&document), ["devpod-up"]);
        // `devpod provider` among them, and charged to this stage rather than to
        // one of its own: the provider guard is part of what an `up` costs.
        assert_eq!(
            span_labels(&document, "devpod-up"),
            ["devpod context", "devpod provider", "devpod up"]
        );
    }

    #[test]
    fn a_launch_that_found_the_workspace_already_up_is_a_prewarm_hit() {
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;
        let seam = timing::Seam {
            keystroke: None,
            prewarm_fired: Some(1.0),
        };

        let (_, document) = measured(seam, || {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Attach { command: None }, None)
        });

        assert_eq!(
            document.prewarm.as_ref().and_then(|prewarm| prewarm.shape),
            Some("hit")
        );
    }

    #[test]
    fn a_launch_that_ran_the_up_itself_is_a_prewarm_miss() {
        let scene = Scene::new();
        let mut context = CommandContext::new(&scene.runner);
        let token = HostToken::new();
        let seam = timing::Seam {
            keystroke: None,
            prewarm_fired: Some(1.0),
        };

        let (_, document) = measured(seam, || {
            workspace_up(
                &mut context,
                &scene.host,
                &token,
                &ClaudeSeen::new(),
                &NoProvisioning,
                &UpRequest::new(
                    "brand-new",
                    Naming::Create {
                        workspace_id: "brand-new",
                    },
                ),
                None,
                &mut no_notices(),
            )
        });

        assert_eq!(
            document.prewarm.as_ref().and_then(|prewarm| prewarm.shape),
            Some("miss")
        );
    }

    #[test]
    fn a_launch_that_waited_for_its_prewarm_is_partial() {
        // The middle case: the prewarm was still running, so this launch queued
        // behind it and got a container it did not have to build — but paid the
        // wait the prewarm existed to avoid.
        let scene = Scene::new().with_running("myws");
        let provision = RecordingProvision::default();
        let request = UpRequest::new(
            "owner/repo",
            Naming::Create {
                workspace_id: "myws",
            },
        );
        let seam = timing::Seam {
            keystroke: None,
            prewarm_fired: Some(1.0),
        };

        let (outcome, document) = measured(seam, || contended_up(&scene, &request, &provision));

        assert_eq!(outcome.0, Ok(UpOutcome::SkippedSiblingWon));
        assert_eq!(
            document.prewarm.as_ref().and_then(|prewarm| prewarm.shape),
            Some("partial")
        );
    }

    #[test]
    fn a_launch_with_nothing_prewarmed_claims_no_shape() {
        // Absent, not "miss": no prewarm was fired, so there is no prewarm to
        // report the outcome of.
        let scene = Scene::new().with_running("myws");
        let updater = SelfInvocation::new("dl");
        let completion = scene.cache_dir().join("completion.json");
        let mut parts = launching(&scene.runner, &updater, &completion);
        let mut cold = NeverCold;

        let (_, document) = measured(timing::Seam::default(), || {
            let mut launch = Launch::new(
                &mut parts.context,
                &mut parts.refresh,
                &mut cold,
                &parts.provision,
                &scene.host,
                &mut parts.chatter,
                &mut parts.said,
            );
            launch.run("myws", &LaunchVerb::Attach { command: None }, None)
        });

        assert_eq!(document.prewarm, None);
    }

    #[test]
    fn the_openssh_transport_is_named_in_the_summary() {
        let scene = logged_in(Scene::new().on_a_terminal(&["myws"]).with_running("myws"));
        let token = HostToken::new();

        let (_, document) = measured(timing::Seam::default(), || {
            attaching(
                &scene,
                &token,
                "myws",
                Some(&RemoteCommand::argv(&["claude"])),
                &mut no_notices(),
            )
        });

        assert_eq!(span_labels(&document, "attach"), ["ssh"]);
    }

    #[test]
    fn the_token_round_trip_is_host_prep_even_when_it_happens_mid_attach() {
        // Host prep is an owner, not a region of the timeline: the token trip is
        // the host's work wherever on the launch it falls, and the stage it
        // interrupts is not charged for it.
        let scene = Scene::new().with_running("myws");
        let mut logged_out = scene;
        logged_out.host.gh = gh::HostEnv::default();
        logged_out.runner.script(
            ["gh", "auth", "token"],
            Response::stdout(format!("gho_{}\n", "a".repeat(36))),
        );
        let token = HostToken::new();

        let (_, document) = measured(timing::Seam::default(), || {
            attaching(&logged_out, &token, "myws", None, &mut no_notices())
        });

        assert_eq!(span_labels(&document, "host-prep"), ["gh auth token"]);
        assert_eq!(span_labels(&document, "attach"), ["devpod ssh"]);
    }

    #[test]
    fn a_token_the_host_exported_costs_no_span_at_all() {
        // `resolve_token` answers from the environment without spawning, and
        // Python's span sits inside the branch that spawns.
        let scene = logged_in(Scene::new().with_running("myws"));
        let token = HostToken::new();

        let (_, document) = measured(timing::Seam::default(), || {
            attaching(&scene, &token, "myws", None, &mut no_notices())
        });

        assert_eq!(stage_names(&document), ["attach"]);
    }
}
