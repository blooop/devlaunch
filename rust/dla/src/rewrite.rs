//! A `dla` command line, rewritten into a `dl` one.
//!
//! Ported from `devlaunch/aid.py`. Nothing here spawns anything, reads anything or
//! decides anything about a container: the whole module is one string-to-strings
//! function and the agent table it reads. That is the point — a `dla` that drove
//! containers itself is a `dla` that builds one `dl` would have reused, which is
//! the drift `aid.py` was rewritten to end.

use dl::NonEmpty;

/// How one coding agent is started inside the workspace.
///
/// Split three ways because not every part of the line belongs everywhere: `env`
/// and `command` always run, while `prompt_flags` only joins them when there is a
/// prompt — gemini's way of taking an initial prompt is a flag that is a syntax
/// error without one.
struct Agent {
    /// The words the agent is started with.
    command: &'static [&'static str],
    /// Words that only make sense beside a prompt.
    prompt_flags: &'static [&'static str],
    /// Variables set for the agent's process and nothing else, sorted by name —
    /// Python sorts them, and the order is in the payload's bytes.
    env: &'static [(&'static str, &'static str)],
    /// The flag this agent starts a remotely drivable session with, if it has one.
    ///
    /// `None` is the honest answer for codex and gemini: Remote Control is Claude
    /// Code's feature and there is nothing to map it onto. Read as a capability
    /// rather than hard-coded as `agent == "claude"` so the refusal below and the
    /// command built here read the same table, and adding an agent that grows one
    /// is a row rather than a search.
    ///
    /// It is also what [`RemoteControlRequest::settle`] reads to decide whether a
    /// line asking for Remote Control is a launch or a refusal, so the capability is
    /// stated once and consulted from both ends.
    remote_control: Option<&'static str>,
    /// How this agent is told which model to run.
    model: Spelling,
    /// How this agent is told how hard to think, if it can be.
    ///
    /// `None` is gemini, which has no such setting. Read the way
    /// [`Self::remote_control`] is read: a typed `--effort` beside `None` is a
    /// refusal, and one beside `Some` reaches the agent.
    effort: Option<Spelling>,
    /// Whether this agent signs in with the host's Claude login, which is what
    /// `--claude-profile` chooses. The account picker is offered for these only.
    claude_login: bool,
    /// The words that reopen one of this agent's earlier sessions instead of
    /// starting a new one: what `dla resume` appends in place of a prompt.
    ///
    /// Words rather than a flag, because the agents do not agree on the shape.
    /// claude takes a flag, and a bare `--resume` opens its session picker. codex
    /// takes a subcommand, and a bare `resume` opens its picker too. gemini takes a
    /// flag, and a bare `--resume` reopens the latest session, since gemini keeps
    /// its picker inside the session (`/resume`). The words go last on the line,
    /// because claude's `--resume [value]` takes an optional value and would read
    /// any word after it as a search term.
    ///
    /// The claude row was read off `claude --help` (2.1.x). The codex and gemini
    /// rows are those CLIs' documented spellings and were not run where this was
    /// written, because neither was installed there.
    resume: &'static [&'static str],
    /// The flag that names a new session's id, when the agent takes one of dla's
    /// choosing: claude's `--session-id <uuid>`.
    ///
    /// What lets herdr bring the session back after a restart. dla mints the id,
    /// so the line that reopens the session (`resume` then the id) is known before
    /// the session exists. `None` for codex and gemini, which name their own.
    session_id: Option<&'static str>,
    /// The words that reopen the most recent session *without* a picker, for a
    /// restore that has no id: claude's `--continue`, codex's `resume --last`,
    /// gemini's `--resume` (which already skips the picker, see [`Agent::resume`]).
    ///
    /// Read off `claude --help` (2.1.284) and `codex resume --help` (0.159.0).
    /// gemini's is its documented spelling and was not run where this was written.
    latest: &'static [&'static str],
}

/// How one agent is told one setting: a flag word, then the value behind a prefix.
///
/// Two words always, so the value can never be read as the prompt or glued onto
/// the flag before it. The prefix is what codex needs: it has no effort flag, only
/// a config key, so its spelling is `-c` then `model_reasoning_effort=<value>`.
///
/// **The spelling is a fact, the values are only suggestions.** The models and
/// effort levels each agent takes change with every release of that agent, and the
/// agent checks them itself, so dla passes a value on as it was typed and never
/// refuses one. `offered` is what the picker lists on a first run, before there are
/// recent choices to list. A stale entry costs a row nobody picks, and a missing one
/// costs typing the name once.
struct Spelling {
    flag: &'static str,
    prefix: &'static str,
    offered: &'static [&'static str],
}

/// claude's model aliases, from `claude --help` (2.1.280). An alias follows the
/// newest model of its family, so these age slower than full names.
const CLAUDE_MODELS: &[&str] = &["opus", "sonnet", "fable"];

/// claude's `--effort` levels, from `claude --help` (2.1.280).
const CLAUDE_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh", "max"];

/// codex's common reasoning efforts. Its `ReasoningEffort` has more, and takes
/// names it does not know (codex-rs/protocol/src/openai_models.rs).
const CODEX_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh"];

impl Spelling {
    /// The two words that tell the agent `value`.
    fn words(&self, value: &str) -> [String; 2] {
        [self.flag.to_owned(), format!("{}{value}", self.prefix)]
    }
}

/// The word that makes a line reopen an earlier session: `dla resume [workspace]`.
///
/// A verb and not a flag, for dl's reason: `dl stop` is the verb with no
/// workspace, and a verb in the first slot is what the picker hangs off. Only the
/// first positional word is read this way, so `dla owner/repo resume the work` is
/// still a prompt, and `dla ./resume` still names a directory. The cost is dl's
/// cost too: a workspace called `resume` has to be written `dla resume resume`.
pub(crate) const RESUME_WORD: &str = "resume";

/// The agent this build starts when nothing picks one.
pub(crate) const DEFAULT_AGENT: &str = "claude";

/// The variable that changes the default, for people who do not want to type a flag
/// every time. A `--flag` on the command line still wins.
pub(crate) const AGENT_ENV_VAR: &str = "DEVLAUNCH_AID_AGENT";

/// Base command per agent. The prompt, when there is one, is appended as a single
/// quoted argument; each of these CLIs takes an initial prompt that way and then
/// drops into its interactive session.
///
/// **Every agent here is started in its own full-auto mode**, because the whole
/// point of a dl workspace is that the agent is already inside a disposable
/// container with only this repo in it, so the per-tool prompts it would otherwise
/// ask on the host buy nothing and stop an unattended `dla owner/repo fix the bug`
/// dead. The flag is per-CLI and each one spells it its own way:
/// `--dangerously-skip-permissions` for claude,
/// `--dangerously-bypass-approvals-and-sandbox` for codex, `--yolo` for gemini.
/// Held by `every_agent_starts_in_full_auto`.
///
/// codex is the one worth spelling out, because it offers two modes and only one of
/// them is this one. `--full-auto` reads like the answer and is not, for two
/// reasons and the first is the one that matters: it *still escalates to a person*.
/// It is an approval policy plus a sandbox, not an absence of approvals, so an
/// unattended run stops and asks -- which is exactly the failure this rule exists to
/// prevent. Only `--dangerously-bypass-approvals-and-sandbox` sets the policy to
/// never ask. The second reason is the sandbox it keeps: workspace-write with the
/// network off, so `gh`, `cargo fetch` and `pip install` fail inside a container
/// that has a network and a checkout the agent is meant to be able to push from.
/// The container is already the sandbox, so a second one nested inside it subtracts
/// exactly the capabilities dl went to the trouble of provisioning.
///
/// `IS_SANDBOX=1` is what makes that flag usable at all here. claude refuses it
/// outright under uid 0 — "cannot be used with root/sudo privileges", exit 1 — and
/// plenty of devcontainers run as root, so without this dla would not start in them
/// at all. The variable is claude's own way of being told the refusal is answering
/// for a machine that isn't there, which is exactly a dl workspace.
///
/// `CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1` is one of the pieces of dl naming the
/// terminal after the workspace, and without it that name lasts about a second.
/// claude writes the terminal title continuously, from its own read of what the
/// session is doing; a multiplexer takes the last writer's word for it, so the two
/// are not two signals but one contest, and claude wins every round after the
/// first. Turning claude's off is what makes dl's stick, and that is the trade
/// worth taking: which workspace a pane *is* does not change, while what claude is
/// doing in it is already on screen inside the pane.
///
/// Set here rather than forwarded from the host because dla is what decided to
/// start claude, so dla is what owes the consequence -- a `dl <ws> -- claude ...`
/// somebody typed themselves is their command, not dla's to rewrite. It also costs
/// no new machinery: this table is already an env prefix on a payload that runs
/// under `bash -lc`.
///
/// dl now writes the same variable into the container's login profile from its
/// title stage, which is what covers the sessions this table cannot reach -- a
/// claude somebody starts for themselves. That rule is unchanged rather than
/// abandoned: an export is the environment a command inherits, not a rewrite of
/// anyone's command. This entry stays because the two do not reach the same
/// sessions. The profile export lands when a workspace enters Running and is read
/// by shells that start after it, so a container that was already up when dl
/// learned this needs a re-login; the prefix here works on the next `dla` either
/// way, and a prefix and an inherited value of the same variable agree.
///
/// In the order Python's dict is written, which is the order `--help` lists the
/// flags in after sorting.
///
/// **A name here doubles as a session manager's id**, because it is what dla
/// exports as `HERDR_AGENT` (`main.rs`'s `SESSION_MANAGER_AGENT_VAR`). herdr keeps
/// a detection manifest per agent, keyed by exactly these strings, so `claude`
/// classifies a pane where `claude-code` or `Claude` would identify nothing and
/// silently run no rules at all. Adding a row means checking the manager knows the
/// name: herdr publishes one manifest per agent and covers most of these CLIs
/// already. No test can hold this, because the list of ids lives in herdr and not
/// in this tree, which is the honest reason it is written here rather than
/// asserted somewhere.
const AGENTS: &[(&str, Agent)] = &[
    (
        "claude",
        Agent {
            command: &["claude", "--dangerously-skip-permissions"],
            prompt_flags: &[],
            env: &[
                ("CLAUDE_CODE_DISABLE_TERMINAL_TITLE", "1"),
                ("IS_SANDBOX", "1"),
            ],
            remote_control: Some("--remote-control"),
            model: Spelling {
                flag: "--model",
                prefix: "",
                offered: CLAUDE_MODELS,
            },
            effort: Some(Spelling {
                flag: "--effort",
                prefix: "",
                offered: CLAUDE_EFFORTS,
            }),
            claude_login: true,
            resume: &["--resume"],
            session_id: Some("--session-id"),
            latest: &["--continue"],
        },
    ),
    (
        "codex",
        Agent {
            command: &["codex", "--dangerously-bypass-approvals-and-sandbox"],
            prompt_flags: &[],
            env: &[],
            remote_control: None,
            // No model names are offered: codex's change too often to seed.
            model: Spelling {
                flag: "--model",
                prefix: "",
                offered: &[],
            },
            effort: Some(Spelling {
                flag: "-c",
                prefix: "model_reasoning_effort=",
                offered: CODEX_EFFORTS,
            }),
            claude_login: false,
            resume: &["resume"],
            session_id: None,
            latest: &["resume", "--last"],
        },
    ),
    (
        "gemini",
        Agent {
            command: &["gemini", "--yolo"],
            prompt_flags: &["--prompt-interactive"],
            env: &[],
            remote_control: None,
            model: Spelling {
                flag: "--model",
                prefix: "",
                offered: &[],
            },
            effort: None,
            claude_login: false,
            resume: &["--resume"],
            session_id: None,
            latest: &["--resume"],
        },
    ),
];

/// dla's own flag for the model the agent runs. dla's word, not the agent's: each
/// row of [`AGENTS`] says how its own CLI spells it.
pub(crate) const MODEL_FLAG: &str = "--model";

/// dla's own flag for how hard the agent thinks, spelled per agent the same way.
pub(crate) const EFFORT_FLAG: &str = "--effort";

/// dla's flags that take a value, read before the spec and never passed to dl.
///
/// Each takes its value as the next word or joined by `=`. They are read only
/// ahead of the spec, like the agent flags: after it, they are prompt text.
const AGENT_VALUE_OPTIONS: &[&str] = &[MODEL_FLAG, EFFORT_FLAG];

/// dla's own flag for Claude Code's Remote Control, which is not dl's and must not
/// reach it.
///
/// It has to be intercepted ahead of the "unknown leading flag goes to dl" rule for
/// that reason alone: dl has never heard of it and would exit 2 on contact. The
/// canonical spelling, which is the one the refusal names.
pub(crate) const REMOTE_CONTROL_FLAG: &str = "--remote-control";

/// Every spelling that asks for Remote Control by name.
///
/// `--remote` is here because it is what people type. The long spelling is four
/// words of hyphenated English and the short one is the obvious guess at it, and a
/// guess that falls through to "unknown leading flag" reaches dl, which exits 2
/// about a flag the person half-typed correctly. An alias costs a row.
const REMOTE_CONTROL_FLAGS: &[&str] = &[REMOTE_CONTROL_FLAG, "--remote"];

/// Every spelling that turns Remote Control off, with the same alias.
const NO_REMOTE_CONTROL_FLAGS: &[&str] = &["--no-remote-control", "--no-remote"];

/// The variable that turns the default off, for people who do not want a remotely
/// drivable session at all. A `--flag` on the command line still wins.
pub(crate) const REMOTE_CONTROL_ENV_VAR: &str = "DEVLAUNCH_AID_REMOTE_CONTROL";

/// The values that leave the default where it is, lowercased and trimmed.
const REMOTE_CONTROL_YES: &[&str] = &["1", "true", "on", "yes"];

/// The values that turn the default off.
const REMOTE_CONTROL_NO: &[&str] = &["0", "false", "off", "no"];

/// `dl` options whose value is a separate argument.
///
/// dla splits its own command line before handing it to dl and has to tell such a
/// value from the workspace spec. Python keeps the list in `dl.py`
/// (`DL_VALUE_OPTIONS`) next to the parsing it describes; here it is the one thing
/// dla knows about dl's grammar.
///
/// A flag missing from this list is not passed through wrongly, it is read as *prompt
/// text*, because everything after the workspace is the prompt. `dla --claude-profile
/// work owner/repo fix it` would send `dl` a prompt beginning "work". That is why the
/// list is here rather than inferred.
///
/// **`--claude-profile` chooses which host credential `dl` forwards, and nothing
/// else.** It is not the claude.ai login the container's own `claude` is paired to
/// for Remote Control, which lives in the container with the rest of the agent's
/// state (docs/cli.md, "It needs a claude.ai login inside the workspace"). So
/// `dla --claude-profile work` still lists its session under whichever account the
/// container is signed in to. Two credentials, and this one is the token forwarded
/// into the session.
///
/// **`--from` is listed for the same reason and no other: `dla` has no `--from`
/// of its own** (that is a separate change), but a line typed as `dla --from
/// develop owner/repo fix it` still has to read "develop" as the base rather
/// than as the first word of the prompt, so dl's own grammar is recognised here
/// exactly as `--claude-profile`'s is.
const DL_VALUE_OPTIONS: &[&str] = &["--devcontainer", "--claude-profile", "--from"];

/// The modifier the suffix options take, peeled only in their company.
///
/// On its own at the end of a line `--force` is prompt text. It is also the one
/// word that must not reach dl as a *leading* option on its own: dl reads argv
/// positionally to decide whether `--force` is the force flag or the workspace's
/// name, and a `--force` in the workspace slot is a workspace called `--force`.
const SUFFIX_MODIFIERS: &[&str] = &["--force"];

/// dl options a line may end with, which ride *with* the prompt.
///
/// dla's rule is that everything after the spec is prompt, flags and all, which is
/// what lets a prompt go unquoted. These are the one exception, and it is bounded to
/// earn it — see [`peel_suffix`]. They exist because appending to a recalled line is
/// the cheap edit a shell offers and rewriting the front of one is not, so "and then
/// delete it" has to be spellable as a suffix or it is not spellable at all.
///
/// **The prompt survives it, which is the whole difference from what `--rm` used to
/// be.** It means "run the prompt *and then* delete the workspace" — the commonest
/// thing anybody wants of an agent line: send it in, let it work, get the disk back.
///
/// Bounded three ways to earn the exception: only at the very end of the line, only
/// these exact words, and only as whole argv words. `dla <ws> explain the --rm flag`
/// ends on `flag` and is untouched, and a quoted `dla <ws> 'why --rm'` is one
/// argument that is not `--rm`. Divergence row 32.
const SUFFIX_OPTIONS: &[&str] = &["--rm"];

/// The retired spellings, peeled for one reason: so dl refuses them by name.
///
/// Left out of the peel they would fall into the *prompt* — dla joins every
/// post-spec word — and `dla <ws> 'review this pr' --autorm` would quietly ask an
/// agent to read `--autorm` where it used to delete the workspace. Peeled, they ride
/// to dl ahead of nothing at all: [`Task::Retired`] builds no agent command, so dl
/// refuses the spelling before a workspace is booted or a prompt is asked for.
///
/// They are not [`SUFFIX_OPTIONS`] because that list is what a *running* line may
/// carry, and both of these end the line instead. Divergence row 32.
const SUFFIX_RETIRED: &[&str] = &["--stop", "--autorm"];

/// The names a `--flag` can pick an agent by, sorted — for the help and for the
/// refusal that lists them.
pub(crate) fn agent_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = AGENTS.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    names
}

/// The agents that take an `--effort`, sorted, for the refusal that lists them.
pub(crate) fn effort_agent_names() -> Vec<&'static str> {
    let mut names: Vec<&'static str> = AGENTS
        .iter()
        .filter(|(_, row)| row.effort.is_some())
        .map(|(name, _)| *name)
        .collect();
    names.sort_unstable();
    names
}

/// One value the interactive flow asks for once the agent is settled. The agent
/// is not one of these: the launcher picker chooses it, as a [`Launcher`] row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Knob {
    Model,
    Effort,
}

impl Knob {
    /// Every knob, in the order the pickers ask them.
    pub(crate) const ALL: [Knob; 2] = [Knob::Model, Knob::Effort];
}

/// Whether `agent` has this knob at all.
pub(crate) fn takes(agent: &str, knob: Knob) -> bool {
    agent_row(agent).is_some_and(|row| match knob {
        Knob::Model => true,
        Knob::Effort => row.effort.is_some(),
    })
}

/// The values the table suggests for this knob. Accounts are never suggested
/// here: they are read off the disk by `dl`.
pub(crate) fn suggestions(agent: &str, knob: Knob) -> &'static [&'static str] {
    let Some(row) = agent_row(agent) else {
        return &[];
    };
    match knob {
        Knob::Model => row.model.offered,
        Knob::Effort => row.effort.as_ref().map_or(&[], |spelling| spelling.offered),
    }
}

/// One row of the agent picker: an agent, and for claude which login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Launcher {
    pub(crate) agent: &'static str,
    /// A named Claude login, or `None` for the one the host uses anyway. Always
    /// `None` for an agent without a Claude login.
    pub(crate) profile: Option<String>,
}

impl Launcher {
    /// The word the recent-choices file keeps this row by: `claude`, or
    /// `claude/work` for a named login. A profile name is a directory name, so it
    /// cannot hold a `/`.
    pub(crate) fn key(&self) -> String {
        match &self.profile {
            Some(profile) => format!("{}/{profile}", self.agent),
            None => self.agent.to_owned(),
        }
    }

    /// The dla words that choose this row, for the front of a command line.
    fn words(&self) -> Vec<String> {
        let mut words = vec![format!("--{}", self.agent)];
        if let Some(profile) = &self.profile {
            words.push("--claude-profile".to_owned());
            words.push(profile.clone());
        }
        words
    }
}

/// The rows the agent picker offers for this line, in table order: one per Claude
/// login for an agent that signs in with one, one for each other agent.
///
/// `profiles` is the named Claude logins that can launch; the default login is
/// always a row. A line that already names a login offers nothing, and a line
/// that typed an agent offers only that agent's rows.
///
/// **A row is offered only if the line it makes parses**, which is what keeps the
/// rules in one place: `--remote-control` on the line leaves out codex and gemini,
/// and `--effort` leaves out gemini, because [`parse_dla_args`] refuses those
/// lines. Nothing here restates why.
pub(crate) fn launchers(
    argv: &[String],
    environment: Environment<'_>,
    parsed: &DlaArgs,
    profiles: &[String],
) -> Vec<Launcher> {
    if parsed.claude_profile().is_some() {
        return Vec::new();
    }
    AGENTS
        .iter()
        .filter(|(name, _)| !parsed.agent_typed || parsed.agent() == Some(*name))
        .flat_map(|(name, row)| {
            let named = profiles.iter().filter(|_| row.claude_login).cloned();
            std::iter::once(None)
                .chain(named.map(Some))
                .map(|profile| Launcher {
                    agent: name,
                    profile,
                })
        })
        .filter(|launcher| relaunched(argv, environment, launcher).is_ok())
        .collect()
}

/// The command line with `launcher`'s words in front, parsed again.
///
/// In front, so a word the person typed still comes later and wins, the way the
/// last of two agent flags does.
pub(crate) fn relaunched(
    argv: &[String],
    environment: Environment<'_>,
    launcher: &Launcher,
) -> Result<DlaArgs, UsageError> {
    let mut line = launcher.words();
    line.extend(argv.iter().cloned());
    match parse_dla_args(&line, environment)? {
        Line::Ready(parsed) => Ok(parsed),
        // Only a line with no workspace is unpicked, and the picker only runs for a
        // line that named one.
        Line::Unpicked(_) => Err(UsageError::NoWorkspace),
    }
}

/// Whether `agent` signs in with the host's Claude login.
pub(crate) fn takes_claude_login(agent: &str) -> bool {
    agent_row(agent).is_some_and(|row| row.claude_login)
}

/// Whether a word can be a value for `--model`, `--effort` or `--claude-profile`:
/// not empty, and not a flag.
pub(crate) fn usable_value(value: &str) -> bool {
    !value.is_empty() && !value.starts_with('-')
}

/// The values [`REMOTE_CONTROL_ENV_VAR`] takes, yes before no — for the refusal that
/// lists them. Read off the same two lists the parse reads, so the sentence cannot
/// offer a value the parse would reject.
pub(crate) fn remote_control_values() -> Vec<&'static str> {
    REMOTE_CONTROL_YES
        .iter()
        .chain(REMOTE_CONTROL_NO)
        .copied()
        .collect()
}

/// The dla command line could not be understood.
///
/// One arm per thing a person can get wrong. Python's `UsageError` carries the
/// sentence; here the sentence is [`crate::render`]'s and this is what happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum UsageError {
    /// No workspace anywhere on the command line.
    NoWorkspace,
    /// `DEVLAUNCH_AID_AGENT` names an agent this build has never heard of. Only the
    /// environment can reach this: a `--flag` that is not an agent's is passed
    /// through to dl, as any other unknown flag is.
    UnknownAgentInEnvironment { name: String },
    /// `--remote-control` on a line that starts an agent with no Remote Control.
    ///
    /// Carries the agent so the sentence can name it, because the flag is not
    /// always what chose it: `DEVLAUNCH_AID_AGENT=codex` reaches this with nothing
    /// on the command line saying codex.
    ///
    /// Only a *typed* flag reaches this. The default that Remote Control now is
    /// cannot: [`RemoteControlRequest::Default`] beside an agent without one is
    /// silently off, because a default that refused would refuse every codex and
    /// gemini launch on the machine.
    RemoteControlUnsupported { agent: String },
    /// `DEVLAUNCH_AID_REMOTE_CONTROL` holds something that is neither a yes nor a no.
    ///
    /// Refused rather than read as one or the other, because both readings are a
    /// guess: `DEVLAUNCH_AID_REMOTE_CONTROL=claude` silently meaning *on* is a person
    /// who thinks they turned something off, and silently meaning *off* is a person
    /// who thinks they turned something on.
    UnknownRemoteControlInEnvironment { value: String },
    /// `--model` or `--effort` with nothing after it, or with another flag where
    /// its value goes.
    MissingValue { flag: &'static str },
    /// `--effort` on a line that starts an agent with no effort setting.
    ///
    /// Carries the agent for the reason [`Self::RemoteControlUnsupported`] does:
    /// `DEVLAUNCH_AID_AGENT` can be what chose it.
    EffortUnsupported { agent: String },
    /// `dla resume <workspace>` with words after the workspace.
    ///
    /// Refused rather than handed on, because the words have no one place to go:
    /// claude would read them as a search term for its picker, codex as a session
    /// id, and gemini as a session index. A line that means three things by agent
    /// is a line nobody can predict.
    ResumeTakesNoPrompt { words: String },
}

/// The variables dla reads, resolved by the caller.
///
/// A struct rather than two `Option<&str>` parameters, because two adjacent optional
/// strings of the same type are two arguments a call site can swap with no compiler
/// anywhere to say so. Reading them is [`crate::main`]'s job, not this module's: the
/// whole of this file is a function from strings to strings, and an environment read
/// inside it is a fact a test cannot vary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Environment<'a> {
    /// `DEVLAUNCH_AID_AGENT`.
    pub(crate) agent: Option<&'a str>,
    /// `DEVLAUNCH_AID_REMOTE_CONTROL`.
    pub(crate) remote_control: Option<&'a str>,
}

/// What the command line asked of Remote Control, before any agent is consulted.
///
/// Three arms rather than a bool, because "nothing was said" and "it was asked for"
/// are the same *outcome* for claude and opposite outcomes for codex: one is silence
/// and the other is exit 1. A bool collapses them, and the collapse is the bug that
/// would turn the new default into a refusal on every non-claude launch.
///
/// Settled against the agent by [`RemoteControlRequest::settle`], which is a total
/// match over both sums rather than an `if`, so the row that must not refuse and the
/// row that must are two rows of the same table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemoteControlRequest {
    /// Nothing on the command line said either way, and the environment did not turn
    /// the default off. On where the agent has it, silently absent where it has not.
    Default,
    /// `--remote-control` (or `--remote`) was typed. On, or a refusal naming the
    /// agent that has not got it: the person asked for something by name.
    Insisted,
    /// `--no-remote-control` (or `--no-remote`) was typed, or the environment turned
    /// the default off. A plain local session, whichever agent this is.
    Off,
}

/// Whether the session that gets started is remotely drivable, settled.
///
/// Two arms where the request above has three, and that is the shape of the thing
/// rather than a loss: "nothing was said" and "it was asked for" are different
/// *questions* and the same *answer* once an agent is named. All three-ness lives in
/// [`RemoteControlRequest`], and the arm that cannot exist beside codex is kept out
/// by [`RemoteControlRequest::settle`] being a total match over both sums rather
/// than by anything downstream re-checking.
///
/// No session name is carried, because the name is not a second thing to decide: it
/// is always the id of the workspace the spec names, which [`build_launch`] asks
/// for when it builds the line, and a field holding it beside the spec would be two
/// fields that must agree and so two fields that can disagree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemoteControl {
    /// Started with the agent's Remote Control flag, named after the workspace.
    On,
    /// The ordinary local session.
    Off,
}

impl RemoteControlRequest {
    /// The request, answered by the agent that will run.
    ///
    /// Exhaustive over both sums on purpose. The two rows that look alike are the
    /// ones worth reading twice: `Default` beside an agent with no Remote Control is
    /// **silence**, and `Insisted` beside the same agent is **exit 1**. That is the
    /// whole difference between a default and a request, and it is a row here rather
    /// than a condition somewhere else.
    fn settle(self, agent: &str) -> Result<RemoteControl, UsageError> {
        let capability = AGENTS
            .iter()
            .find(|(name, _)| *name == agent)
            .and_then(|(_, started)| started.remote_control);
        match (self, capability) {
            // Asked to be off, or an agent that has none and nobody said otherwise.
            (Self::Off, _) | (Self::Default, None) => Ok(RemoteControl::Off),
            (Self::Default | Self::Insisted, Some(_)) => Ok(RemoteControl::On),
            (Self::Insisted, None) => Err(UsageError::RemoteControlUnsupported {
                agent: agent.to_owned(),
            }),
        }
    }
}

/// A dla command line, split into the pieces the dl one is built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DlaArgs {
    /// The workspace, in any spelling dl accepts. Always present: the parse refuses
    /// a command line without one, so there is no "maybe a workspace" state here.
    pub(crate) spec: String,
    /// dl options seen before the spec (`--devcontainer x`), passed through as-is.
    pub(crate) dl_options: Vec<String>,
    /// dl options that must land *after* the spec, from [`Suffix::options`].
    ///
    /// A separate list from `dl_options` because the position is load-bearing rather
    /// than cosmetic: dl reads argv positionally to decide whether a `--force` is the
    /// force flag or the workspace's name, so a flag peeled off the end of the line
    /// has to go back *behind* the spec. `--autorm` would survive either side; the
    /// `--force` that can accompany it would not, and one list that is right for both
    /// beats two rules for one list.
    pub(crate) spec_options: Vec<String>,
    pub(crate) task: Task,
    /// Whether an agent flag on the line chose the agent, rather than the build's
    /// default or `DEVLAUNCH_AID_AGENT`. The agent picker is not asked across
    /// agents when one was typed.
    pub(crate) agent_typed: bool,
}

/// What the line asks dl to do with the workspace.
///
/// A sum rather than a prompt beside a bool, because the second arm has no use for
/// a prompt and building one for it would be building a thing to ignore: a line
/// carrying a retired spelling starts no agent, so there is nothing to prompt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Task {
    /// Start an agent, with this prompt. Empty is a session with no prompt rather
    /// than a prompt that is empty.
    Agent {
        agent: String,
        prompt: String,
        /// Whether this session is started with Claude Code's Remote Control on,
        /// already settled against the agent.
        ///
        /// Settled rather than requested, and it lives here rather than on
        /// [`DlaArgs`], because those two choices are what keep the illegal states
        /// out. On the task, because a [`Task::Retired`] line starts no agent at
        /// all, and a Remote Control state beside it would describe a session
        /// nobody opens. Settled, because [`RemoteControlRequest::settle`] has
        /// already answered the request against the agent's table row, so a parsed
        /// line cannot describe codex being started with a feature codex has never
        /// had, and no later stage has to ask again.
        remote_control: RemoteControl,
        /// The model and the effort the line asked for, already checked against the
        /// agent: an effort is only ever here beside an agent that can take one.
        tuning: Tuning,
    },
    /// Reopen one of the agent's earlier sessions in the workspace: `dla resume`.
    ///
    /// Its own arm and not an [`Task::Agent`] with a flag, because it has no prompt.
    /// The agent's own picker is what chooses the session, so a prompt beside it
    /// would be a field to ignore, and the interactive editor, which asks for a
    /// prompt, must not open for it.
    Resume {
        agent: String,
        /// As on [`Task::Agent`]: settled against the agent's table row.
        remote_control: RemoteControl,
        /// As on [`Task::Agent`]: a resumed session can run another model.
        tuning: Tuning,
    },
    /// A line spelling a flag this build has retired ([`SUFFIX_RETIRED`]).
    ///
    /// Carries nothing: what it asks dl for is the *refusal*, which is dl's sentence
    /// to write and needs no argument from here. Naming it as its own arm rather
    /// than letting the line through as an agent is what keeps the interactive flow
    /// from booting a workspace and asking for a prompt on the way to exit 1.
    Retired,
}

/// The model and the effort an agent line asked for. `None` passes no flag, so
/// the agent starts on its own default.
///
/// A struct rather than two more `Option<&str>` parameters on
/// [`build_agent_command`], because two adjacent optional strings are two
/// arguments a call site can swap with nothing to say so.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tuning {
    pub(crate) model: Option<String>,
    pub(crate) effort: Option<String>,
}

impl DlaArgs {
    /// The agent this line starts, when it starts one.
    ///
    /// `None` is a retired-spelling line, which starts none — the distinction the
    /// caller needs when reporting an agent name the environment invented.
    pub(crate) fn agent(&self) -> Option<&str> {
        match &self.task {
            Task::Agent { agent, .. } | Task::Resume { agent, .. } => Some(agent),
            Task::Retired => None,
        }
    }

    /// Whether this line resumes an agent session rather than starting one.
    pub(crate) fn resumes(&self) -> bool {
        matches!(self.task, Task::Resume { .. })
    }

    /// The same line with the prompt the interactive editor collected.
    ///
    /// A retired-spelling line is returned unchanged — it has no prompt to replace,
    /// and the interactive flow never reaches one — so this cannot turn a refusal
    /// back into a launch.
    pub(crate) fn with_prompt(mut self, typed: String) -> Self {
        if let Task::Agent { prompt, .. } = &mut self.task {
            *prompt = typed;
        }
        self
    }

    /// The model and effort an agent line asked for.
    pub(crate) fn tuning(&self) -> Option<&Tuning> {
        match &self.task {
            Task::Agent { tuning, .. } | Task::Resume { tuning, .. } => Some(tuning),
            Task::Retired => None,
        }
    }

    /// The same line with the model and effort the pickers settled. A line that
    /// starts no agent is returned unchanged, as [`Self::with_prompt`] does.
    pub(crate) fn with_tuning(mut self, settled: Tuning) -> Self {
        if let Task::Agent { tuning, .. } | Task::Resume { tuning, .. } = &mut self.task {
            *tuning = settled;
        }
        self
    }

    /// The Claude login the line names for dl, in either spelling dl takes. The
    /// last one wins, as it does for dl.
    pub(crate) fn claude_profile(&self) -> Option<&str> {
        let mut named = None;
        for (at, word) in self.dl_options.iter().enumerate() {
            if word == "--claude-profile" {
                named = self.dl_options.get(at + 1).map(String::as_str);
            } else if let Some(joined) = word.strip_prefix("--claude-profile=") {
                named = Some(joined);
            }
        }
        named
    }

    /// The same line with the spec a pull request reference resolved to.
    ///
    /// dla holds the spec in three places `dl` never sees — the banner, the early
    /// tab name, and the background boot's own argv — so the reference has to be
    /// resolved here rather than left to dl's own rewrite. Replacing it once, in
    /// front of all three, is what keeps them naming one workspace: the boot and
    /// the launch that follows it are two `dl::run` calls, and two lookups could
    /// answer differently.
    pub(crate) fn with_spec(mut self, spec: String) -> Self {
        self.spec = spec;
        self
    }
}

/// What the parse settled: a line that names its workspace, or one that asks for
/// the picker first.
///
/// Two arms rather than an `Option` spec on [`DlaArgs`], because only one line can
/// be missing its workspace — `dla resume` on its own — and everything downstream
/// of the parse (the pull request lookup, the banner, the boot, the dl line) needs
/// a workspace to act on. Keeping the gap out here is what lets [`DlaArgs::spec`]
/// stay a `String` that is always there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    Ready(DlaArgs),
    /// `dla resume` with no workspace: pick one, then [`Unpicked::picked`].
    Unpicked(Unpicked),
}

/// A `dla resume` line waiting for the workspace the picker will choose.
///
/// Everything [`DlaArgs`] holds except the spec, with the task's fields in place
/// of a [`Task`], because the only task a line with no workspace can reach is
/// [`Task::Resume`]. Private fields and one way out, so the only thing that can be
/// done with it is to name the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unpicked {
    dl_options: Vec<String>,
    spec_options: Vec<String>,
    agent: String,
    remote_control: RemoteControl,
    tuning: Tuning,
    agent_typed: bool,
}

impl Unpicked {
    /// The same line, for the workspace that was picked.
    pub(crate) fn picked(self, spec: String) -> DlaArgs {
        DlaArgs {
            spec,
            dl_options: self.dl_options,
            spec_options: self.spec_options,
            agent_typed: self.agent_typed,
            task: Task::Resume {
                agent: self.agent,
                remote_control: self.remote_control,
                tuning: self.tuning,
            },
        }
    }
}

/// The dl command line that boots the workspace without attaching to it.
///
/// `[<dl options>…, <spec>, "up"]` — dl's own warm-up verb, which is idempotent
/// and hands over no session. This is what the interactive flow runs in the
/// background while the prompt is being typed, so it deliberately carries **no
/// suffix options**: `--rm` beside `up` is a pair dl refuses by name, `up` hands
/// over no session for a removal to wait on anyway, and the flag still rides on the
/// foreground attach line where it means what it means.
pub(crate) fn build_boot_args(parsed: &DlaArgs) -> Vec<String> {
    let mut args = parsed.dl_options.clone();
    args.push(parsed.spec.clone());
    args.push("up".to_owned());
    args
}

/// Whether Remote Control is on by default, when no flag says.
///
/// Unset, empty or a yes leaves the default where the build put it, which is
/// [`RemoteControlRequest::Default`] — on for the agents that have it. A no turns it
/// off for every launch from this shell.
///
/// A yes answers `Default` rather than `Insisted` on purpose: the variable sets a
/// *default*, and a default that refused would make `DEVLAUNCH_AID_REMOTE_CONTROL=1`
/// in a profile break every `dla --codex` on the machine. Only a flag somebody typed
/// on the line in front of them insists.
fn default_remote_control(environment: Option<&str>) -> Result<RemoteControlRequest, UsageError> {
    let value = environment.unwrap_or("").trim().to_ascii_lowercase();
    if value.is_empty() || REMOTE_CONTROL_YES.contains(&value.as_str()) {
        return Ok(RemoteControlRequest::Default);
    }
    if REMOTE_CONTROL_NO.contains(&value.as_str()) {
        return Ok(RemoteControlRequest::Off);
    }
    Err(UsageError::UnknownRemoteControlInEnvironment {
        // The value as it was written, not as it was lowercased: the sentence quotes
        // back what somebody has to go and find in a profile.
        value: environment.unwrap_or("").trim().to_owned(),
    })
}

/// The agent to use when no flag picks one.
pub(crate) fn default_agent(environment: Option<&str>) -> Result<String, UsageError> {
    let name = environment.unwrap_or("").trim();
    if name.is_empty() {
        return Ok(DEFAULT_AGENT.to_owned());
    }
    if !AGENTS.iter().any(|(known, _)| *known == name) {
        return Err(UsageError::UnknownAgentInEnvironment {
            name: name.to_owned(),
        });
    }
    Ok(name.to_owned())
}

/// Whether a peeled run names a spelling this build has retired.
///
/// Derived from the run rather than carried beside it: a `retired` field would be a
/// second copy of a fact the words already state, and the two could disagree.
fn names_a_retired_spelling(options: &[String]) -> bool {
    options
        .iter()
        .any(|word| SUFFIX_RETIRED.contains(&word.as_str()))
}

/// Whether `argv` ends on a run that spells a retired flag.
///
/// For the caller of a [`UsageError::NoWorkspace`]: that refusal on such a line is
/// final, because a picked spec appended after the run would stop it being the end
/// of the line, and the retired word would no longer be peeled.
pub(crate) fn spells_a_retired_flag(argv: &[String]) -> bool {
    peel_suffix(argv).is_some_and(|suffix| names_a_retired_spelling(&suffix.options))
}

/// A peeled trailing run, split by whose flag each word is.
///
/// The split is the point. [`Self::options`] rides on to dl, and the remote-control
/// request does not: dl has never heard of `--no-remote-control` and exits 2 on
/// contact, so a run carrying one has to be read here and dropped rather than
/// forwarded whole.
struct Suffix<'a> {
    /// The line with the run taken off, which is what the prompt is built from.
    line: &'a [String],
    /// dl's own, forwarded after the spec.
    options: Vec<String>,
    /// What the run asked of Remote Control, or `None` if it said nothing.
    ///
    /// An `Option` rather than a [`RemoteControlRequest::Default`], because "said
    /// nothing" has to leave an earlier flag standing: `dla --no-remote <ws> fix it
    /// --rm` turned it off before the spec and the `--rm` run must not turn it back
    /// on.
    remote_control: Option<RemoteControlRequest>,
}

/// Split a trailing run of dl flags off the end of a command line.
///
/// The one exception to "everything after the spec is prompt", and bounded three
/// ways to earn it: only at the very *end* of the line, only the exact words in
/// [`SUFFIX_OPTIONS`], [`SUFFIX_RETIRED`] and [`SUFFIX_MODIFIERS`], and only when an
/// option or a retired spelling is among them. A prompt whose last word happens to
/// be `--force` is untouched, and so is one that merely mentions `--rm` inside it —
/// `dla <ws> fix the --rm flag` ends on `flag`, and a quoted `dla <ws> 'drop --rm'`
/// is one argument that is not `--rm`.
///
/// A `--force` in the run is peeled with them, which is what gets `dla <ws> <prompt>
/// --rm --force` the sentence dl has for that pair instead of a `--force` silently
/// glued onto the prompt.
///
/// **Options come out ahead of modifiers, whichever order they were typed in**, and
/// that is not cosmetic. dl recovers `--force`'s meaning from its *position* in the
/// word stream — index 1 is the verb slot, and a `--force` there is an unknown verb
/// rather than the modifier. dla emits the spec at index 0, so a `--force` reaching
/// index 1 is exactly `dla <ws> <prompt> --force --autorm`, which used to answer
/// `Unknown command '--force'` about a line whose real problem is the pair. One
/// option ahead of it puts it at index 2, where dl reads it as the modifier and
/// refuses the pair by name. Reordering two flags is safe in a way reordering words
/// is not: clap takes them in any order, and only the positional recovery cares.
///
/// Answers `None` rather than an empty suffix, so the caller has no "peeled
/// nothing" case to tell from "peeled something".
///
/// **Divergence row 30**, dla's half: Python joined every post-spec word into the
/// prompt with no exception, so `dla <ws> <prompt> --rm` asked an agent to read
/// `--rm`.
fn peel_suffix(argv: &[String]) -> Option<Suffix<'_>> {
    let is_suffix = |word: &str| {
        SUFFIX_OPTIONS.contains(&word)
            || SUFFIX_RETIRED.contains(&word)
            || SUFFIX_MODIFIERS.contains(&word)
            || REMOTE_CONTROL_FLAGS.contains(&word)
            || NO_REMOTE_CONTROL_FLAGS.contains(&word)
    };
    let mut at = argv.len();
    while at > 0 && is_suffix(argv[at - 1].as_str()) {
        at -= 1;
    }
    let run = &argv[at..];
    let names = |list: &[&str]| run.iter().any(|word| list.contains(&word.as_str()));
    // A run of nothing but modifiers is prompt text, which is the rule `--force`
    // alone has always been read by.
    if !names(SUFFIX_OPTIONS)
        && !names(SUFFIX_RETIRED)
        && !names(REMOTE_CONTROL_FLAGS)
        && !names(NO_REMOTE_CONTROL_FLAGS)
    {
        return None;
    }
    // Modifiers held back and appended, so an option always precedes one — see the
    // positional argument above. Typed order is kept *within* each group.
    let mut options: Vec<String> = Vec::new();
    let mut modifiers: Vec<String> = Vec::new();
    let mut remote_control = None;
    for word in run {
        if REMOTE_CONTROL_FLAGS.contains(&word.as_str()) {
            remote_control = Some(RemoteControlRequest::Insisted);
        } else if NO_REMOTE_CONTROL_FLAGS.contains(&word.as_str()) {
            remote_control = Some(RemoteControlRequest::Off);
        } else if SUFFIX_MODIFIERS.contains(&word.as_str()) {
            modifiers.push(word.clone());
        } else {
            options.push(word.clone());
        }
    }
    options.append(&mut modifiers);
    Some(Suffix {
        line: &argv[..at],
        options,
        remote_control,
    })
}

/// Split a dla command line into agent, dl options, workspace spec, and the task.
///
/// The first argument that is neither an agent flag nor a dl option is the workspace
/// spec; everything after it is the prompt, flags and all, so a prompt never has to
/// be quoted to protect it from dla's own parsing — except a trailing dl option,
/// which [`peel_suffix`] takes off first and which rides beside the prompt.
///
/// A `--rm` can also arrive *before* the spec (`dla --rm owner/repo fix it`), which
/// is the same request written the other way round: an unrecognised leading flag is
/// passed through to dl, and dl takes it in either position.
///
/// [`RESUME_WORD`] in the spec's place makes it a resume line, and the next
/// positional word is the spec. With none, the answer is [`Line::Unpicked`] and
/// the caller asks the picker, unless the line spells a retired flag: that is
/// [`UsageError::NoWorkspace`], as it is on any other line with no spec.
pub(crate) fn parse_dla_args(
    argv: &[String],
    environment: Environment<'_>,
) -> Result<Line, UsageError> {
    // Resolved before anything else, and kept even for a line that turns out to
    // start no agent: a `DEVLAUNCH_AID_AGENT` naming an agent that does not exist
    // is broken regardless of what this particular line asked for. Same for a
    // `DEVLAUNCH_AID_REMOTE_CONTROL` that is neither a yes nor a no.
    let mut agent = default_agent(environment.agent)?;
    let mut remote_control = default_remote_control(environment.remote_control)?;
    let mut tuning = Tuning::default();
    let mut agent_typed = false;
    let (line, trailing, trailing_remote_control) = match peel_suffix(argv) {
        Some(suffix) => (suffix.line, suffix.options, suffix.remote_control),
        None => (argv, Vec::new(), None),
    };
    let mut dl_options: Vec<String> = Vec::new();
    let mut spec: Option<String> = None;
    let mut resuming = false;
    let mut at = 0;
    while at < line.len() {
        let word = line[at].as_str();
        if let Some(named) = agent_flag(word) {
            agent = named.to_owned();
            agent_typed = true;
            at += 1;
            continue;
        }
        // Ahead of the pass-through below, because dl has never heard of these:
        // left to fall through they would reach dl as unknown options and exit 2.
        // After the spec they are prompt text like any other word, which is the rule
        // every flag on this line is read by. Last one typed wins, as it does for
        // the agent flags: a line is read left to right and re-read the same way.
        if REMOTE_CONTROL_FLAGS.contains(&word) {
            remote_control = RemoteControlRequest::Insisted;
            at += 1;
            continue;
        }
        if NO_REMOTE_CONTROL_FLAGS.contains(&word) {
            remote_control = RemoteControlRequest::Off;
            at += 1;
            continue;
        }
        if let Some((flag, value, width)) = agent_value(line, at)? {
            let slot = if flag == MODEL_FLAG {
                &mut tuning.model
            } else {
                &mut tuning.effort
            };
            *slot = Some(value.to_owned());
            at += width;
            continue;
        }
        if DL_VALUE_OPTIONS.contains(&word) {
            // Take the value with it; dl reports a missing one.
            dl_options.extend(line[at..line.len().min(at + 2)].iter().cloned());
            at += 2;
            continue;
        }
        if word.starts_with('-') {
            // dla does not need to know every dl flag to stay out of its way.
            dl_options.push(word.to_owned());
            at += 1;
            continue;
        }
        // Once, so that `dla resume resume` still reaches a workspace called that.
        if word == RESUME_WORD && !resuming {
            resuming = true;
            at += 1;
            continue;
        }
        spec = Some(word.to_owned());
        at += 1;
        break;
    }
    // The words after the spec, which are a prompt everywhere but a resume line.
    let rest = &line[at.min(line.len())..];
    if resuming && !rest.is_empty() {
        return Err(UsageError::ResumeTakesNoPrompt {
            words: rest.join(" "),
        });
    }
    // dl is what refuses a retired spelling, and it needs a workspace to be asked
    // about, so a resume line carrying one goes no further than `dla --stop` does.
    let retired = names_a_retired_spelling(&trailing);
    if spec.is_none() && (!resuming || retired) {
        return Err(UsageError::NoWorkspace);
    }
    // A run at the end of the line was typed after everything before it, so it wins
    // for the same reason the last of two leading flags does. This is the position
    // the off switch is actually typed in: appending to a recalled line is the cheap
    // edit a shell offers, and rewriting the front of one is not.
    if let Some(asked) = trailing_remote_control {
        remote_control = asked;
    }
    // Settled after the workspace, because a line missing both is missing a
    // workspace first: that is the sentence which tells somebody what a dla line
    // looks like. Settled before the task is built, so the `RemoteControl` the task
    // carries is one an agent row supplied the flag for.
    let remote_control = remote_control.settle(&agent)?;
    // Settled at the same point and for the same reason as Remote Control.
    if tuning.effort.is_some() && agent_row(&agent).is_some_and(|row| row.effort.is_none()) {
        return Err(UsageError::EffortUnsupported { agent });
    }
    let Some(spec) = spec else {
        return Ok(Line::Unpicked(Unpicked {
            dl_options,
            spec_options: trailing,
            agent,
            remote_control,
            tuning,
            agent_typed,
        }));
    };
    let task = if retired {
        Task::Retired
    } else if resuming {
        Task::Resume {
            agent,
            remote_control,
            tuning,
        }
    } else {
        Task::Agent {
            agent,
            prompt: rest.join(" "),
            remote_control,
            tuning,
        }
    };
    Ok(Line::Ready(DlaArgs {
        spec,
        dl_options,
        spec_options: trailing,
        agent_typed,
        task,
    }))
}

/// The table row for `agent`, when it has one.
fn agent_row(agent: &str) -> Option<&'static Agent> {
    AGENTS
        .iter()
        .find(|(name, _)| *name == agent)
        .map(|(_, row)| row)
}

/// One of [`AGENT_VALUE_OPTIONS`] at `line[at]`, with its value and how many words
/// the pair took: two for `--model opus`, one for `--model=opus`.
///
/// `Ok(None)` is a word that is not one of them. A missing value, an empty one or
/// one that starts with `-` is refused: `dla --model --codex <ws>` is a typo, not a
/// model called `--codex`.
fn agent_value(
    line: &[String],
    at: usize,
) -> Result<Option<(&'static str, &str, usize)>, UsageError> {
    let word = line[at].as_str();
    for &flag in AGENT_VALUE_OPTIONS {
        let (value, width) = if word == flag {
            (line.get(at + 1).map(String::as_str), 2)
        } else if let Some(joined) = word
            .strip_prefix(flag)
            .and_then(|rest| rest.strip_prefix('='))
        {
            (Some(joined), 1)
        } else {
            continue;
        };
        return match value {
            Some(value) if usable_value(value) => Ok(Some((flag, value, width))),
            _ => Err(UsageError::MissingValue { flag }),
        };
    }
    Ok(None)
}

/// Which agent `--gemini` and friends name.
fn agent_flag(word: &str) -> Option<&'static str> {
    let named = word.strip_prefix("--")?;
    AGENTS
        .iter()
        .map(|(name, _)| *name)
        .find(|name| *name == named)
}

/// The argv that starts the agent inside the workspace.
///
/// Words, not a shell string, because dl's `-- <command>` form is argv: it quotes
/// what it is given (`shell::join`) on the way into the remote payload, so a caller
/// that pre-composed a line would have that line quoted as one command name. It used
/// to be one string, back when dl rejoined the tail with plain spaces and a
/// pre-quoted line survived by accident — the same accident that re-split everybody
/// else's quoted argument.
///
/// The composed payload is unchanged by all of that: every word this returns is
/// either already shell-safe or gets the same quoting dla used to apply itself, so
/// what reaches the remote shell is byte for byte what it was.
///
/// `None` is an agent this build has no entry for, which only a caller inventing a
/// name can produce — [`parse_dla_args`] answers with a name from the table.
///
/// `remote_control` is the session name to start Claude Code's Remote Control under,
/// or `None` for the ordinary local session. A name rather than a bool because
/// claude's `--remote-control [name]` takes an *optional* one, so a bare flag ahead
/// of a prompt would eat the prompt as the session's name; passing the name always,
/// `=`-joined into one argv word, is what makes that impossible. An agent whose table
/// row has no Remote Control flag ignores the name rather than inventing one — a
/// state [`parse_dla_args`] settles before it can be built.
#[cfg(test)]
pub(crate) fn build_agent_command(
    agent: &str,
    prompt: &str,
    remote_control: Option<&str>,
    tuning: &Tuning,
) -> Option<NonEmpty<String>> {
    agent_line(agent, Opening::Prompt(prompt), remote_control, tuning, None)
}

/// The argv that reopens one of the agent's earlier sessions inside the workspace.
///
/// [`build_agent_command`]'s line with the agent's [`Agent::resume`] words where
/// the prompt would go: the same variables, the same full-auto flag and the same
/// Remote Control name, so a resumed session is started exactly as the one it
/// resumes was.
pub(crate) fn build_resume_command(
    agent: &str,
    remote_control: Option<&str>,
    tuning: &Tuning,
) -> Option<NonEmpty<String>> {
    agent_line(agent, Opening::Resume, remote_control, tuning, None)
}

/// How a session begins: with a prompt (empty for none), or by reopening one.
#[derive(Clone, Copy)]
enum Opening<'a> {
    Prompt(&'a str),
    Resume,
    /// Reopening one after herdr restarts: `session` is the id dla named it with,
    /// or `None` for the most recent one.
    Restore(Option<&'a str>),
}

/// The one builder behind [`build_agent_command`], [`build_resume_command`] and
/// [`build_launch`].
fn agent_line(
    agent: &str,
    opening: Opening<'_>,
    remote_control: Option<&str>,
    tuning: &Tuning,
    session: Option<&str>,
) -> Option<NonEmpty<String>> {
    let started = agent_row(agent)?;
    // No prompt to be interactive about: start the agent's plain session, without
    // the flags that only make sense alongside one.
    let mut words: Vec<&str> = started.command.to_vec();
    // The model before the effort, in one fixed order whatever order they were
    // typed in. An effort beside an agent with no spelling for one is dropped here,
    // which only a caller that skipped the parse can reach.
    let settings: Vec<String> = [
        tuning
            .model
            .as_deref()
            .map(|model| started.model.words(model)),
        started
            .effort
            .as_ref()
            .zip(tuning.effort.as_deref())
            .map(|(spelling, effort)| spelling.words(effort)),
    ]
    .into_iter()
    .flatten()
    .flatten()
    .collect();
    words.extend(settings.iter().map(String::as_str));
    let named_session = started
        .remote_control
        .zip(remote_control)
        .map(|(flag, name)| format!("{flag}={name}"));
    if let Some(named_session) = &named_session {
        words.push(named_session.as_str());
    }
    // Ahead of the prompt, which is always last. Only a fresh session is named:
    // claude refuses `--session-id` beside `--resume` unless forking, and `session`
    // is `None` on every other line.
    if let (Some(flag), Some(id), Opening::Prompt(_)) = (started.session_id, session, opening) {
        words.push(flag);
        words.push(id);
    }
    match opening {
        Opening::Prompt("") => {}
        Opening::Prompt(prompt) => {
            words.extend(started.prompt_flags.iter().copied());
            words.push(prompt);
        }
        Opening::Resume => words.extend(started.resume.iter().copied()),
        Opening::Restore(Some(id)) if started.session_id.is_some() => {
            words.extend(started.resume.iter().copied());
            words.push(id);
        }
        Opening::Restore(_) => words.extend(started.latest.iter().copied()),
    }
    // Assignments prefixing a command set the variables for that command only, so
    // the agent is the one process that sees them and nothing in the login shell dl
    // runs this under is changed. Still spelled as an assignment rather than as
    // `env NAME=value`: `=` is in dl's shell-safe set, so a bare `NAME=value` word
    // reaches the remote shell unquoted and keeps that meaning, and the payload
    // stays the one README documents.
    let mut line: Vec<String> = started
        .env
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    line.extend(words.into_iter().map(str::to_owned));
    // `NonEmpty` rather than the `Vec`, because an empty tail is not a smaller
    // answer but a different one: `build_dl_args` would emit `[<spec>, "--"]` and
    // dl reads a separator with nothing after it as a plain interactive attach, so
    // an agent that was asked for would arrive as a shell. Unreachable while every
    // row has a command -- which `every_agent_in_the_table_composes_into_argv_dl_can_carry`
    // is what holds -- and now unrepresentable rather than merely untaken.
    NonEmpty::of(line)
}

/// [`build_launch`]'s command line alone, for a session dla names no id for.
#[cfg(test)]
pub(crate) fn build_dl_args(
    parsed: &DlaArgs,
    workspace_id_of: &dyn Fn(&str) -> Option<String>,
) -> Option<Vec<String>> {
    build_launch(parsed, workspace_id_of, None).map(|launch| launch.dl_args)
}

/// What dla hands dl: the command line, and how the agent it starts is started
/// again after herdr restarts.
#[derive(Debug)]
pub(crate) struct Launch {
    pub(crate) dl_args: Vec<String>,
    /// `None` for a line that starts no agent, and for one whose workspace goes
    /// when the session does (`--rm`): there is nothing to come back to.
    pub(crate) resume: Option<dl::AgentResume>,
}

/// The dl command line that does the work, as [`Launch::dl_args`].
///
/// `[<dl options>…, <spec>, "--", <agent argv>…]` — the agent's command and each of
/// its arguments as their own word, which is the shape `dl` reads: it quotes the tail
/// itself on the way into the remote payload, so the prompt stays one argument
/// without dla quoting anything.
///
/// `--rm` lands between the spec and the `--`, so the agent still gets its prompt and
/// dl still gets the flag: `[…, <spec>, "--rm", "--", <agent command>]`.
///
/// A retired-spelling line is `[<dl options>…, <spec>, <options>…]` and has **no `--`
/// tail**: there is no agent to start, and a command tail would only give dl a second
/// thing to complain about ahead of the spelling that is the actual problem. The
/// options still go *after* the spec so that a `--force` among them lands where dl
/// reads it as the modifier rather than as the workspace's name.
///
/// `workspace_id_of` answers which workspace the spec names, and is asked only
/// for a session started with Remote Control, which is named after that id. A
/// function rather than the answer, because the answer costs a `devpod status` for
/// a triple and a line with Remote Control off has no use for it; `main` hands in
/// [`dl::workspace_id_of`], and a test hands in a table.
///
/// The fresh session is named `session` when the agent takes a name of dla's
/// choosing, and beside the line goes the one that reopens it.
///
/// The reopening line is the agent's own line with no prompt, so a restore does
/// not send the prompt again, and with the session's id or the agent's "most
/// recent" words where the prompt was. Beside it goes the same line with only the
/// id left off, which the container hook completes when the agent starts a new
/// session under it (`/clear`); only an agent with [`Agent::session_id`] has one,
/// since only claude has the hook.
pub(crate) fn build_launch(
    parsed: &DlaArgs,
    workspace_id_of: &dyn Fn(&str) -> Option<String>,
    session: Option<&str>,
) -> Option<Launch> {
    let mut args = parsed.dl_options.clone();
    args.push(parsed.spec.clone());
    // Behind the spec and ahead of the verb flags, which is where dl reads them as
    // modifiers rather than as the workspace's name.
    args.extend(parsed.spec_options.iter().cloned());
    // The session is named after the workspace, so the list on claude.ai reads as
    // the workspaces they opened, and by its id rather than the spec as typed,
    // because the id is a name another agent can message. Claude Code's
    // `SendMessage` refuses any `to` holding a `/` ("to must be a bare teammate
    // name"), which every `owner/repo` spec does, and the id is the name `dl --ls`,
    // devpod and the hostname already use.
    //
    // The spec is the fallback only for a spec no id can be found for, which the
    // launch below then refuses itself. A resumed session takes the same name, so
    // it is listed on claude.ai where the session it resumes was.
    let named = |remote_control: &RemoteControl| match remote_control {
        RemoteControl::On => {
            Some(workspace_id_of(&parsed.spec).unwrap_or_else(|| parsed.spec.clone()))
        }
        RemoteControl::Off => None,
    };
    let (command, agent, restored, remote, tuning) = match &parsed.task {
        Task::Agent {
            agent,
            prompt,
            remote_control,
            tuning,
        } => {
            let remote = named(remote_control);
            let command = agent_line(
                agent,
                Opening::Prompt(prompt),
                remote.as_deref(),
                tuning,
                session,
            )?;
            (command, agent, session, remote, tuning)
        }
        Task::Resume {
            agent,
            remote_control,
            tuning,
        } => {
            let remote = named(remote_control);
            (
                build_resume_command(agent, remote.as_deref(), tuning)?,
                agent,
                None,
                remote,
                tuning,
            )
        }
        Task::Retired => {
            return Some(Launch {
                dl_args: args,
                resume: None,
            });
        }
    };
    let removed = args.iter().any(|word| word == "--rm");
    let resume = (!removed).then(|| {
        // The same model and effort as the line it reopens, as `dla resume` has.
        let line = agent_line(
            agent,
            Opening::Restore(restored),
            remote.as_deref(),
            tuning,
            None,
        )?;
        let by_id =
            agent_line(agent, Opening::Resume, remote.as_deref(), tuning, None).filter(|_| {
                AGENTS
                    .iter()
                    .any(|(name, it)| name == agent && it.session_id.is_some())
            });
        dl::AgentResume::new(
            line.iter().cloned().collect(),
            by_id.map(|by_id| by_id.iter().cloned().collect()),
        )
    });
    args.push("--".to_owned());
    args.extend(command.iter().cloned());
    Some(Launch {
        dl_args: args,
        resume: resume.flatten(),
    })
}

#[cfg(test)]
mod tests {
    //! The Python `test_aid`'s three parsing classes (retired with the Python tree
    //! in #267), which are the whole of dla's own behaviour: what the command line
    //! splits into, what shell command comes out, and what dl is handed.

    use super::*;

    /// What `dl::workspace_id_of` answers for every spec in these tests, which
    /// never ask devpod anything.
    const WORKSPACE_ID: &str = "ws-id";

    fn id_of(_spec: &str) -> Option<String> {
        Some(WORKSPACE_ID.to_owned())
    }

    fn words(argv: &[&str]) -> Vec<String> {
        argv.iter().map(|word| (*word).to_owned()).collect()
    }

    /// [`super::parse_dla_args`] for a line that names its workspace, which is
    /// every line these tests parse but the ones that ask for the picker. Those
    /// call [`super::parse_dla_args`] by its full path.
    fn parse_dla_args(
        argv: &[String],
        environment: Environment<'_>,
    ) -> Result<DlaArgs, UsageError> {
        super::parse_dla_args(argv, environment).map(|line| match line {
            Line::Ready(parsed) => parsed,
            Line::Unpicked(unpicked) => panic!("{argv:?} asked for the picker: {unpicked:?}"),
        })
    }

    fn parsed(argv: &[&str]) -> DlaArgs {
        parse_dla_args(&words(argv), Environment::default()).expect("a usable command line")
    }

    /// An environment naming an agent and saying nothing about Remote Control.
    fn agent_env(agent: Option<&str>) -> Environment<'_> {
        Environment {
            agent,
            remote_control: None,
        }
    }

    /// An environment setting the Remote Control default and naming no agent.
    fn remote_env(remote_control: &str) -> Environment<'_> {
        Environment {
            agent: None,
            remote_control: Some(remote_control),
        }
    }

    /// The prompt an agent line carries. Panics on a retired-spelling line or a
    /// resume line, which carry none.
    fn prompt(parsed: &DlaArgs) -> &str {
        match &parsed.task {
            Task::Agent { prompt, .. } => prompt,
            Task::Retired => panic!("a retired-spelling line has no prompt"),
            Task::Resume { .. } => panic!("a resume line has no prompt"),
        }
    }

    /// What the line settled Remote Control on. Panics on a retired-spelling line,
    /// which starts no session to drive.
    fn remote_control(parsed: &DlaArgs) -> RemoteControl {
        match &parsed.task {
            Task::Agent { remote_control, .. } | Task::Resume { remote_control, .. } => {
                *remote_control
            }
            Task::Retired => panic!("a retired-spelling line starts no agent"),
        }
    }

    // ------------------------------------------------------- the split

    #[test]
    fn a_spec_on_its_own_is_the_whole_command_line() {
        let parsed = parsed(&["owner/repo"]);

        assert_eq!(parsed.spec, "owner/repo");
        assert_eq!(prompt(&parsed), "");
        assert!(parsed.dl_options.is_empty());
        assert_eq!(parsed.agent(), Some(DEFAULT_AGENT));
    }

    #[test]
    fn a_resolved_spec_reaches_every_argv_the_line_produces() {
        // The pull request lookup happens once, in `main`, and lands here. Both
        // command lines dla builds have to carry the answer: `build_boot_args` is
        // a `dl::run` of its own, and a boot that warmed one workspace while the
        // launch attached to another is the failure the single lookup exists to
        // prevent.
        let parsed = parsed(&["blooop/devlaunch@#579", "fix", "it"])
            .with_spec("blooop/devlaunch@pr_link".to_owned());

        assert_eq!(parsed.spec, "blooop/devlaunch@pr_link");
        // The id is asked of the spec the reference resolved to, never of the
        // reference itself.
        let resolved = |spec: &str| {
            (spec == "blooop/devlaunch@pr_link").then(|| "devlaunch-pr-link-ab12".to_owned())
        };
        let launch = build_dl_args(&parsed, &resolved).expect("an agent line builds");
        assert_eq!(
            launch.first().map(String::as_str),
            Some("blooop/devlaunch@pr_link")
        );
        // And the session on the phone is named after the branch rather than after
        // the reference somebody pasted.
        assert!(
            launch
                .iter()
                .any(|word| word == "--remote-control=devlaunch-pr-link-ab12"),
            "{launch:?}"
        );
        assert_eq!(build_boot_args(&parsed), ["blooop/devlaunch@pr_link", "up"]);
    }

    #[test]
    fn the_prompt_is_everything_after_the_spec_joined_with_spaces() {
        assert_eq!(
            prompt(&parsed(&["owner/repo", "fix", "the", "bug"])),
            "fix the bug"
        );
        // A prompt the host's shell already unquoted arrives as one word, and stays
        // one word.
        assert_eq!(
            prompt(&parsed(&["owner/repo", "fix the bug"])),
            "fix the bug"
        );
    }

    #[test]
    fn a_flag_after_the_spec_belongs_to_the_prompt() {
        let parsed = parsed(&["owner/repo", "explain", "--verbose", "mode"]);

        assert!(parsed.dl_options.is_empty());
        assert_eq!(prompt(&parsed), "explain --verbose mode");
    }

    #[test]
    fn an_agent_flag_picks_the_agent_and_is_not_passed_on() {
        let parsed = parsed(&["--gemini", "owner/repo", "hi"]);

        assert_eq!(parsed.agent(), Some("gemini"));
        assert_eq!(parsed.spec, "owner/repo");
        assert_eq!(prompt(&parsed), "hi");
        assert!(parsed.dl_options.is_empty());
    }

    #[test]
    fn a_flag_on_the_command_line_beats_the_environments_default() {
        let chosen = parse_dla_args(
            &words(&["--codex", "owner/repo"]),
            agent_env(Some("gemini")),
        )
        .expect("a usable command line");

        assert_eq!(chosen.agent(), Some("codex"));
    }

    #[test]
    fn the_environment_sets_the_default_agent() {
        let chosen = parse_dla_args(&words(&["owner/repo"]), agent_env(Some("gemini")))
            .expect("a usable command line");

        assert_eq!(chosen.agent(), Some("gemini"));
        // And an unset or blank variable is no choice at all rather than an agent
        // called "": Python `.strip()`s it and falls back.
        for blank in [None, Some(""), Some("  ")] {
            assert_eq!(
                parse_dla_args(&words(&["owner/repo"]), agent_env(blank))
                    .expect("a usable command line")
                    .agent(),
                Some(DEFAULT_AGENT)
            );
        }
    }

    #[test]
    fn an_agent_the_environment_invented_is_refused() {
        assert_eq!(
            parse_dla_args(&words(&["owner/repo"]), agent_env(Some("nope"))),
            Err(UsageError::UnknownAgentInEnvironment {
                name: "nope".to_owned()
            })
        );
    }

    #[test]
    fn a_dl_option_takes_its_value_with_it_and_neither_is_the_spec() {
        let parsed = parsed(&["--devcontainer", "robot", "owner/repo", "hi"]);

        assert_eq!(parsed.dl_options, ["--devcontainer", "robot"]);
        assert_eq!(parsed.spec, "owner/repo");
        assert_eq!(prompt(&parsed), "hi");
    }

    #[test]
    fn an_unknown_leading_flag_goes_to_dl() {
        // dla does not need to know every dl flag to stay out of its way — and a dl
        // that does not know it either is the one that says so.
        let parsed = parsed(&["--shared", "owner/repo"]);

        assert_eq!(parsed.dl_options, ["--shared"]);
        assert_eq!(parsed.spec, "owner/repo");
    }

    #[test]
    fn a_command_line_with_no_workspace_is_refused() {
        for argv in [vec!["--claude"], vec!["--devcontainer", "robot"], vec![]] {
            assert_eq!(
                parse_dla_args(&words(&argv), Environment::default()),
                Err(UsageError::NoWorkspace),
                "{argv:?}"
            );
        }
    }

    // ------------------------------------------------- the retired spellings

    #[test]
    fn a_retired_spelling_starts_no_agent_and_is_handed_to_dl_to_refuse() {
        // The transitional line: `--autorm` recalled from history, now spelled
        // `--rm`. Peeled rather than joined into the prompt, so the person gets dl's
        // sentence naming the new spelling instead of an agent asked to read
        // `--autorm` — and with no `--` tail, so dl refuses before a workspace is
        // booted or an agent runs.
        assert_eq!(
            parsed(&["owner/repo", "fix the bug", "--autorm"]).task,
            Task::Retired
        );
        assert_eq!(
            build_dl_args(&parsed(&["owner/repo", "fix the bug", "--autorm"]), &id_of)
                .expect("a retired-spelling line needs no agent"),
            ["owner/repo", "--autorm"]
        );
        assert_eq!(
            build_dl_args(
                &parsed(&["--devcontainer", "robot", "owner/repo", "hi", "--stop",]),
                &id_of
            )
            .expect("a retired-spelling line needs no agent"),
            ["--devcontainer", "robot", "owner/repo", "--stop"]
        );
    }

    #[test]
    fn a_prompt_that_merely_mentions_a_suffix_flag_is_still_a_prompt() {
        // The bound the peel is worth having: only the exact word, only at the very
        // end. Everything else stays what dla has always made it.
        assert_eq!(
            prompt(&parsed(&["owner/repo", "fix", "the", "--rm", "flag"])),
            "fix the --rm flag"
        );
        assert_eq!(
            prompt(&parsed(&["owner/repo", "explain --rm"])),
            "explain --rm"
        );
        // `--force` alone names no option, so it is not a suffix — and a `--force`
        // handed to dl as a leading option would be read as the workspace's name.
        assert_eq!(
            prompt(&parsed(&["owner/repo", "do it", "--force"])),
            "do it --force"
        );
    }

    #[test]
    fn a_suffix_flag_with_no_workspace_is_still_no_workspace() {
        for argv in [vec!["--rm"], vec!["--stop", "--force"]] {
            assert_eq!(
                parse_dla_args(&words(&argv), Environment::default()),
                Err(UsageError::NoWorkspace),
                "{argv:?}"
            );
        }
    }

    // --------------------------------------------- the agent's command

    #[test]
    fn every_agent_in_the_table_composes_into_argv_dl_can_carry() {
        // Two invariants the table has to hold that its type does not, both of them
        // silent at the point an entry is edited rather than here.
        //
        // A value is spliced in bare (`NAME=value`) and stays an assignment prefix
        // only while dl's quoting leaves the whole word alone. Give one a space or a
        // `$` and dl quotes it to `'NAME=a b'`, which bash reads as a program name:
        // the launch dies at 127 with the variable never set. Quoting it here first
        // does not help, because dl would then quote the quotes.
        //
        // An empty `command` would make `build_agent_command` answer `Some(vec![])`,
        // and `build_dl_args` would emit `[<spec>, "--"]` -- a separator with nothing
        // after it, which dl reads as a plain interactive attach. An agent was asked
        // for and a shell would arrive.
        for (agent, started) in AGENTS {
            assert!(
                !started.command.is_empty(),
                "{agent} has no command, so its `--` tail would be empty"
            );
            for (name, value) in started.env {
                let word = format!("{name}={value}");
                assert_eq!(
                    dl::shell::quote(&word),
                    word,
                    "{agent}'s {name} needs quoting, so it would reach the remote \
                     shell as a command name rather than an assignment"
                );
            }
        }
    }

    /// The agent's argv, for a name the table has.
    fn agent_argv(agent: &str, prompt: &str, remote_control: Option<&str>) -> Vec<String> {
        build_agent_command(agent, prompt, remote_control, &Tuning::default())
            .expect("a known agent")
            .iter()
            .cloned()
            .collect()
    }

    #[test]
    fn claude_is_started_sandboxed_with_and_without_a_prompt() {
        // The flag alone is not enough, and the gap is silent: claude exits 1 with
        // "cannot be used with root/sudo privileges" when it sees
        // --dangerously-skip-permissions under uid 0, and a devcontainer running as
        // root is ordinary.
        assert_eq!(
            agent_argv("claude", "fix the bug", None),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "fix the bug",
            ]
        );
        assert_eq!(
            agent_argv("claude", "", None),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
            ]
        );
    }

    #[test]
    fn an_agent_that_needs_no_variable_gets_none() {
        for agent in ["codex", "gemini"] {
            let command = agent_argv(agent, "hi", None);
            assert!(
                !command.iter().any(|word| word.contains("IS_SANDBOX")),
                "{command:?}"
            );
        }
    }

    #[test]
    fn gemini_gets_its_interactive_flag_only_beside_a_prompt() {
        assert_eq!(
            agent_argv("gemini", "hi", None),
            ["gemini", "--yolo", "--prompt-interactive", "hi"]
        );
        assert_eq!(agent_argv("gemini", "", None), ["gemini", "--yolo"]);
    }

    #[test]
    fn every_agent_starts_in_full_auto() {
        // The rule the table's own doc comment states, held against the table
        // rather than against one row of it, so an agent added without its
        // full-auto flag fails here instead of stopping an unattended run to ask
        // about its first edit. Each CLI spells the flag its own way, so the
        // spellings are named rather than pattern-matched -- codex in particular
        // has a second mode, `--full-auto`, which still escalates to a person, and
        // picking it would be a silent regression rather than a visible one.
        let expected = [
            ("claude", "--dangerously-skip-permissions"),
            ("codex", "--dangerously-bypass-approvals-and-sandbox"),
            ("gemini", "--yolo"),
        ];

        // The *names* against the table's keys, not `expected.len()` against
        // `AGENTS.len()`, which was the first shape of this and let an agent through
        // unchecked: `expected` holding claude, codex, codex is three rows long
        // beside a three-row table while claude is never launched at all. Reviewed
        // into existence -- with the count, dropping claude's flag and duplicating
        // codex's row passed here.
        let mut named: Vec<&str> = expected.iter().map(|(agent, _)| *agent).collect();
        named.sort_unstable();
        let mut known: Vec<&str> = AGENTS.iter().map(|(name, _)| *name).collect();
        known.sort_unstable();
        assert_eq!(
            named, known,
            "an agent was added or removed without saying how it starts unattended"
        );

        for (agent, flag) in expected {
            // As a whole argv word. `contains` is the same trap the docs guard in
            // `dla/tests/rewrite.rs` records: every truncation of a flag is a
            // substring of it, and so is every flag that merely starts with one, so
            // a table entry reading `--yolo-dry-run` satisfied a `contains("--yolo")`
            // while asking gemini for the opposite of full auto. The words are argv
            // now, so this is a comparison per word rather than a split of a line.
            for prompt in ["hi", ""] {
                let command = agent_argv(agent, prompt, None);
                assert!(
                    command.iter().any(|word| word == flag),
                    "{agent} is not in full auto (prompt {prompt:?}): {command:?}"
                );
            }
        }
    }

    #[test]
    fn a_prompt_is_one_argument_however_it_is_spelled() {
        // The prompt is one word here and stays one word through dl, which quotes
        // every word it is handed. Nothing is quoted at this layer any more, so what
        // this asserts is that no layer *splits* it: a second command cannot be
        // smuggled in, because `;` never reaches a shell as syntax.
        assert_eq!(
            agent_argv("claude", "don't break \"this\"", None),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "don't break \"this\"",
            ]
        );
        assert_eq!(
            agent_argv("claude", "hi; rm -rf /", None),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "hi; rm -rf /",
            ]
        );
    }

    #[test]
    fn an_agent_nothing_knows_has_no_command() {
        assert_eq!(
            build_agent_command("clippy", "hi", None, &Tuning::default()),
            None
        );
    }

    // ------------------------------------------- the dl command line

    #[test]
    fn the_dl_command_line_is_options_then_spec_then_the_command() {
        assert_eq!(
            build_dl_args(&parsed(&["owner/repo@branch", "fix", "it"]), &id_of)
                .expect("a known agent"),
            [
                "owner/repo@branch",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "fix it",
            ]
        );
        assert_eq!(
            build_dl_args(&parsed(&["--devcontainer", "robot", "owner/repo"]), &id_of)
                .expect("a known agent"),
            [
                "--devcontainer",
                "robot",
                "owner/repo",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
            ]
        );
    }

    #[test]
    fn the_tail_after_the_separator_is_argv_and_the_prompt_is_one_word_of_it() {
        // What this used to assert was the bug: dl rejoined the tail with plain
        // spaces, so dla kept the quoting inside one argument and everybody else's
        // quoted argument was re-split. The tail is argv now, and the
        // property worth holding is that the prompt is *one* word of it however
        // many words were typed -- dl quotes each one on the way to the remote
        // shell, so a word that survives here survives all the way.
        let args = build_dl_args(
            &parsed(&["owner/repo", "fix", "the", "flaky", "test"]),
            &id_of,
        )
        .expect("a known agent");
        let after = args
            .iter()
            .position(|word| word == "--")
            .expect("the -- separator");

        assert_eq!(
            args[after + 1..],
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "fix the flaky test",
            ]
        );
    }

    #[test]
    fn every_agent_in_the_table_is_reachable_by_its_own_flag() {
        for name in agent_names() {
            let chosen = parse_dla_args(
                &words(&[&format!("--{name}"), "owner/repo"]),
                Environment::default(),
            )
            .expect("a usable command line");

            assert_eq!(chosen.agent(), Some(name));
            assert!(
                build_agent_command(name, "hi", None, &Tuning::default()).is_some(),
                "{name}"
            );
        }
    }

    // ------------------------------------------------- the suffix option

    #[test]
    fn a_trailing_rm_keeps_the_prompt_and_rides_beside_it() {
        // The line somebody actually types — send the agent in, and have the
        // workspace go when it is done — so the prompt has to survive the flag
        // rather than lose to it, which under row 30 it did not.
        let chosen = parsed(&["owner/repo@fix/x", "fix the flaky test", "--rm"]);

        assert_eq!(prompt(&chosen), "fix the flaky test");
        assert_eq!(chosen.spec_options, ["--rm"]);
        assert_eq!(chosen.agent(), Some("claude"));
    }

    #[test]
    fn rm_lands_between_the_spec_and_the_agent_command() {
        // Behind the spec, because that is where dl reads a flag as a modifier
        // rather than as the workspace's name, and ahead of the `--`, because
        // everything after that belongs to the workspace's command.
        let built = build_dl_args(&parsed(&["owner/repo", "fix it", "--rm"]), &id_of)
            .expect("an agent line builds");

        assert_eq!(
            built,
            [
                "owner/repo",
                "--rm",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "fix it",
            ]
        );
    }

    #[test]
    fn rm_before_the_spec_is_the_same_request() {
        // An unknown leading flag is passed through to dl, which is all `--rm`
        // needs: dl accepts it in any position, unlike `--force`.
        let built = build_dl_args(&parsed(&["--rm", "owner/repo", "fix it"]), &id_of)
            .expect("an agent line");

        assert_eq!(built[0], "--rm");
        assert_eq!(built[1], "owner/repo");
    }

    #[test]
    fn rm_with_no_prompt_is_a_session_that_cleans_up_after_itself() {
        let chosen = parsed(&["owner/repo", "--rm"]);

        assert_eq!(prompt(&chosen), "");
        assert_eq!(chosen.spec_options, ["--rm"]);
    }

    #[test]
    fn the_off_switch_works_at_the_end_of_the_line_where_it_is_typed() {
        // The position it is actually typed in. Appending to a recalled line is the
        // cheap edit a shell offers, so an off switch that only worked ahead of the
        // spec was an off switch nobody could reach without retyping the line: it
        // started the session anyway *and* handed claude `--no-remote` to read.
        for spelling in ["--no-remote-control", "--no-remote"] {
            let chosen = parsed(&["owner/repo", "fix the bug", spelling]);

            assert_eq!(remote_control(&chosen), RemoteControl::Off, "{spelling}");
            assert_eq!(prompt(&chosen), "fix the bug", "{spelling}");
            // And it is dla's flag, so it must not ride on to dl, which has never
            // heard of it and exits 2 on contact.
            assert!(chosen.spec_options.is_empty(), "{spelling}");
        }
    }

    #[test]
    fn a_trailing_off_switch_beats_a_leading_on_one() {
        // Left to right, the same way two leading flags are read: the run at the end
        // was typed last, so it is the one that counts.
        let chosen = parsed(&["--remote-control", "owner/repo", "fix it", "--no-remote"]);

        assert_eq!(remote_control(&chosen), RemoteControl::Off);
        assert_eq!(prompt(&chosen), "fix it");
    }

    #[test]
    fn a_trailing_rm_leaves_an_earlier_off_switch_where_it_was() {
        // The reason the peel reports "said nothing" rather than "asked for the
        // default": a `--rm` run must not turn back on what a leading `--no-remote`
        // turned off.
        let chosen = parsed(&["--no-remote", "owner/repo", "fix it", "--rm"]);

        assert_eq!(remote_control(&chosen), RemoteControl::Off);
        assert_eq!(chosen.spec_options, ["--rm"]);
        assert_eq!(prompt(&chosen), "fix it");
    }

    #[test]
    fn the_on_switch_also_works_appended() {
        // Both directions, because the whole point of the peel is that appending
        // means what appending looks like it means.
        let chosen = parsed(&["--no-remote", "owner/repo", "fix it", "--remote"]);

        assert_eq!(remote_control(&chosen), RemoteControl::On);
        assert_eq!(prompt(&chosen), "fix it");
        assert!(chosen.spec_options.is_empty());
    }

    #[test]
    fn an_appended_off_switch_rides_beside_rm_without_reaching_dl() {
        // The two suffixes together, which is the line somebody recalls and adds to
        // twice. dl gets its flag and only its flag.
        let chosen = parsed(&["owner/repo", "fix it", "--rm", "--no-remote"]);

        assert_eq!(remote_control(&chosen), RemoteControl::Off);
        assert_eq!(chosen.spec_options, ["--rm"]);
        assert_eq!(prompt(&chosen), "fix it");
    }

    #[test]
    fn a_prompt_that_merely_mentions_rm_is_still_a_prompt() {
        // The bound the peel is worth having: only the exact word, only at the very
        // end, only as a whole argv word.
        assert_eq!(
            prompt(&parsed(&["owner/repo", "explain the --rm flag"])),
            "explain the --rm flag"
        );
        assert_eq!(
            prompt(&parsed(&["owner/repo", "explain", "--rm", "please"])),
            "explain --rm please"
        );
        assert!(
            parsed(&["owner/repo", "explain the --rm flag"])
                .spec_options
                .is_empty()
        );
    }

    /// A pair typed at the *front* is emitted at the front, and that is the spelling
    /// dla actually produces.
    ///
    /// Everything above is about the trailing run, because that is the position a
    /// recalled line grows in. But dla takes any leading `-` word it does not
    /// recognise and puts it ahead of the spec without knowing what it means, so
    /// `dla --rm --force <ws> <prompt>` reaches dl with both flags *before* the
    /// workspace. dla decides nothing about whether that is safe, and it must not:
    /// what makes it safe is dl answering the pair by name before it reads where
    /// `--force` sits, which `dl`'s `the_pair_dla_emits_is_refused_ahead_of_where_force_sits`
    /// is the other half of. Pinned here so the line those two agree about is a
    /// line somebody has actually written down.
    #[test]
    fn a_leading_pair_reaches_dl_as_the_pair_it_is() {
        let chosen = parsed(&["--rm", "--force", "owner/repo", "fix it"]);

        assert_eq!(chosen.dl_options, ["--rm", "--force"]);
        assert_eq!(prompt(&chosen), "fix it");
        let built = build_dl_args(&chosen, &id_of).expect("an agent line");
        assert_eq!(
            &built[..3],
            ["--rm", "--force", "owner/repo"],
            "the pair stopped reaching dl ahead of the spec: {built:?}"
        );
    }

    #[test]
    fn force_alone_at_the_end_of_a_line_is_still_prompt_text() {
        // A run of nothing but modifiers is not a suffix, which is the rule that
        // keeps `--force` out of a prompt's way.
        assert_eq!(
            prompt(&parsed(&["owner/repo", "use the --force"])),
            "use the --force"
        );
        assert_eq!(
            prompt(&parsed(&["owner/repo", "use the", "--force"])),
            "use the --force"
        );
    }

    #[test]
    fn rm_and_force_are_handed_to_dl_whole_so_dl_can_refuse_the_pair() {
        // dl refuses `--force` beside `--rm` by name. Peeling both is what gets
        // the person that sentence, where leaving `--force` in the prompt would glue
        // it silently onto what the agent reads.
        let chosen = parsed(&["owner/repo", "fix it", "--rm", "--force"]);

        assert_eq!(prompt(&chosen), "fix it");
        assert_eq!(chosen.spec_options, ["--rm", "--force"]);
    }

    #[test]
    fn force_never_lands_in_dls_verb_slot_whichever_order_it_was_typed_in() {
        // The order the flags come out in is dl's positional reading, not the user's
        // typing: dl recovers `--force`'s meaning from where it sits, and dla's spec
        // takes index 0, so a `--force` emitted next would be read as an unknown
        // *verb* — answering `Unknown command '--force'` about a line whose real
        // problem is the pair. An option ahead of it puts it at index 2, where dl
        // reads it as the modifier and refuses the pair by name.
        let typed_backwards = parsed(&["owner/repo", "fix it", "--force", "--rm"]);

        assert_eq!(typed_backwards.spec_options, ["--rm", "--force"]);
        assert_eq!(prompt(&typed_backwards), "fix it");
        let built = build_dl_args(&typed_backwards, &id_of).expect("an agent line");
        assert_eq!(
            built.iter().position(|word| word == "--force"),
            Some(2),
            "--force reached dl's verb slot: {built:?}"
        );
    }

    #[test]
    fn a_retired_spelling_beside_the_live_one_is_still_dls_to_refuse() {
        // `--rm --autorm` is one request written twice, half of it in a spelling
        // this build has retired — and naming which half is dl's job, not dla's.
        // So the whole run travels and no agent command is built.
        let chosen = parsed(&["owner/repo", "review this pr", "--rm", "--autorm"]);

        assert_eq!(chosen.task, Task::Retired);
        assert_eq!(chosen.spec_options, ["--rm", "--autorm"]);
        assert_eq!(
            build_dl_args(&chosen, &id_of).expect("a retired-spelling line"),
            ["owner/repo", "--rm", "--autorm"]
        );
    }

    #[test]
    fn the_help_names_rm_and_says_the_agent_still_runs() {
        let help = crate::help();

        assert!(help.contains("--rm"), "{help}");
        assert!(help.contains("the agent still runs"), "{help}");
        // And it names the verb, because "delete it now" no longer has a dla
        // spelling at all and the help is where somebody looks for where it went.
        assert!(help.contains("dl <workspace> rm"), "{help}");
    }

    // ------------------------------------------------- remote control

    #[test]
    fn a_bare_line_starts_claude_with_remote_control_on() {
        // The default, and the whole of this change: nothing typed, and the session
        // is drivable from claude.ai. Asserted as the exact string because every
        // piece of it is load-bearing — the flag, the `=`, the unquoted command
        // substitution, and where it sits relative to the prompt.
        assert_eq!(
            build_dl_args(
                &parsed(&["owner/repo@branch", "fix", "the", "flaky", "test"]),
                &id_of
            )
            .expect("a known agent"),
            [
                "owner/repo@branch",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "fix the flaky test",
            ]
        );
        // And with no prompt, which is the launch this most often is: the flag is
        // not one of the ones that only make sense beside a prompt.
        assert_eq!(
            build_dl_args(&parsed(&["owner/repo@branch"]), &id_of).expect("a known agent"),
            [
                "owner/repo@branch",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
            ]
        );
    }

    #[test]
    fn the_default_is_silently_off_for_an_agent_that_has_none() {
        // The regression that would break every non-claude launch on the machine.
        // A default is not a request: codex and gemini have no Remote Control, and
        // the answer to nobody asking for one is silence, not exit 1.
        for agent in ["codex", "gemini"] {
            let chosen = parsed(&[&format!("--{agent}"), "owner/repo", "hi"]);

            assert_eq!(remote_control(&chosen), RemoteControl::Off, "{agent}");
        }
        assert_eq!(
            build_dl_args(&parsed(&["--codex", "owner/repo", "hi"]), &id_of)
                .expect("a known agent"),
            [
                "owner/repo",
                "--",
                "codex",
                "--dangerously-bypass-approvals-and-sandbox",
                "hi",
            ]
        );
        assert_eq!(
            build_dl_args(&parsed(&["--gemini", "owner/repo", "hi"]), &id_of)
                .expect("a known agent"),
            [
                "owner/repo",
                "--",
                "gemini",
                "--yolo",
                "--prompt-interactive",
                "hi",
            ]
        );
        // And the same through the variable, which is how somebody who set it once
        // launches every line.
        let chosen = parse_dla_args(&words(&["owner/repo", "hi"]), agent_env(Some("codex")))
            .expect("a usable command line");
        assert_eq!(remote_control(&chosen), RemoteControl::Off);
    }

    #[test]
    fn remote_control_is_dlas_own_flag_and_never_reaches_dl() {
        // dl has never heard of it, so falling through to the "unknown leading flag
        // goes to dl" rule would exit 2 rather than start anything. It is read
        // wherever the agent flags are read, and in either order beside them.
        for argv in [
            vec!["--remote-control", "owner/repo", "fix", "it"],
            vec!["--remote-control", "--claude", "owner/repo", "fix", "it"],
            vec!["--claude", "--remote-control", "owner/repo", "fix", "it"],
            vec!["--no-remote-control", "owner/repo", "fix", "it"],
            vec!["--remote", "owner/repo", "fix", "it"],
            vec!["--no-remote", "owner/repo", "fix", "it"],
        ] {
            let chosen = parsed(&argv);

            assert!(chosen.dl_options.is_empty(), "{argv:?}");
            assert_eq!(chosen.spec, "owner/repo", "{argv:?}");
            assert_eq!(prompt(&chosen), "fix it", "{argv:?}");
        }
    }

    #[test]
    fn the_short_spellings_parse_as_the_long_ones() {
        // `--remote` is what somebody types when they have typed `--remote-control`
        // once and cannot face it again. Falling through to dl, which is what an
        // unrecognised leading flag does, exits 2 on a line that is nearly right.
        for (long, short) in [
            ("--remote-control", "--remote"),
            ("--no-remote-control", "--no-remote"),
        ] {
            assert_eq!(
                parsed(&[long, "owner/repo", "fix", "it"]),
                parsed(&[short, "owner/repo", "fix", "it"]),
                "{short} did not parse as {long}"
            );
        }
        // Including the refusal, which is the alias's other half: a `--remote`
        // beside codex has to say the same thing the long spelling says.
        assert_eq!(
            parse_dla_args(
                &words(&["--codex", "--remote", "owner/repo"]),
                Environment::default()
            ),
            Err(UsageError::RemoteControlUnsupported {
                agent: "codex".to_owned()
            })
        );
    }

    #[test]
    fn no_remote_control_turns_it_off_and_leaves_nothing_behind() {
        // The off switch, in both spellings, asserted on the exact string: a flag
        // that turned it off "mostly" would be a session on claude.ai that nobody
        // meant to publish.
        for flag in ["--no-remote-control", "--no-remote"] {
            let built = build_dl_args(&parsed(&[flag, "owner/repo@fix/x", "fix", "it"]), &id_of)
                .expect("a known agent");

            assert_eq!(
                built,
                [
                    "owner/repo@fix/x",
                    "--",
                    "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                    "IS_SANDBOX=1",
                    "claude",
                    "--dangerously-skip-permissions",
                    "fix it",
                ],
                "{flag}"
            );
            assert!(
                !built.iter().any(|word| word.contains("--remote-control")),
                "{flag} left a --remote-control behind: {built:?}"
            );
        }
        // And beside codex or gemini it is not a refusal: turning off what an agent
        // has not got is a no-op, not a mistake worth stopping a launch for.
        for agent in ["--codex", "--gemini"] {
            assert!(
                parse_dla_args(
                    &words(&[agent, "--no-remote-control", "owner/repo"]),
                    Environment::default()
                )
                .is_ok(),
                "{agent}"
            );
        }
    }

    #[test]
    fn the_last_remote_control_flag_typed_is_the_one_that_counts() {
        // Read left to right, like the agent flags, so a recalled line with
        // `--no-remote` appended to it means what appending it looks like it means.
        assert_eq!(
            remote_control(&parsed(&["--remote-control", "--no-remote", "owner/repo"])),
            RemoteControl::Off
        );
        assert_eq!(
            remote_control(&parsed(&["--no-remote", "--remote-control", "owner/repo"])),
            RemoteControl::On
        );
    }

    #[test]
    fn a_prompt_that_merely_mentions_the_switches_is_still_a_prompt() {
        // The bound that survives the peel, and the whole of it: only the exact word,
        // only as a whole argv word, and only in the run at the very *end* of the
        // line. Asking an agent about Remote Control is a thing somebody may well
        // want to do, and everything here is still the prompt it reads.
        for mentioned in [
            // Not at the end: the run stops at `please`, so nothing is peeled.
            vec!["owner/repo", "explain", "--remote-control", "please"],
            vec!["owner/repo", "explain", "--no-remote", "please"],
            // One argv word the host's shell already unquoted, which is not the flag.
            vec!["owner/repo", "explain --remote-control"],
            vec!["owner/repo", "why is --no-remote off"],
        ] {
            let chosen = parsed(&mentioned);

            assert!(
                prompt(&chosen).contains("remote"),
                "{mentioned:?} lost its prompt: {:?}",
                prompt(&chosen)
            );
            assert_eq!(
                remote_control(&chosen),
                RemoteControl::On,
                "{mentioned:?} moved the default"
            );
            assert!(chosen.spec_options.is_empty(), "{mentioned:?}");
        }
    }

    #[test]
    fn remote_control_with_no_workspace_is_still_no_workspace() {
        // The missing workspace is the first thing wrong with the line, and its
        // sentence is the one that says what a dla line looks like.
        for argv in [
            vec!["--remote-control"],
            vec!["--remote-control", "--codex"],
            vec!["--no-remote-control"],
            vec!["--remote"],
            vec!["--no-remote"],
        ] {
            assert_eq!(
                parse_dla_args(&words(&argv), Environment::default()),
                Err(UsageError::NoWorkspace),
                "{argv:?}"
            );
        }
    }

    #[test]
    fn a_session_name_that_needs_quoting_is_still_one_word() {
        // The whole `--flag=<name>` is one word, which is what keeps a name holding
        // a space from leaving claude reading the rest of the line as its own
        // arguments. dl quotes it from here.
        assert_eq!(
            agent_argv("claude", "", Some("./my project")),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=./my project",
            ]
        );
        assert_eq!(
            agent_argv("claude", "hi", Some("owner/repo@it's-mine")),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=owner/repo@it's-mine",
                "hi",
            ]
        );
    }

    #[test]
    fn an_agent_without_remote_control_is_refused_when_the_flag_is_typed() {
        // Silently dropping a *typed* flag would start a session nobody can reach
        // from claude.ai, and passing it on would hand codex an argument it has no
        // meaning for. Refusing names the problem while the line can still be
        // retyped, and before a workspace is booted. The default is the opposite
        // case and stays silent: see the test above.
        for flag in ["--codex", "--gemini"] {
            let refused = parse_dla_args(
                &words(&[flag, "--remote-control", "owner/repo"]),
                Environment::default(),
            );

            assert_eq!(
                refused,
                Err(UsageError::RemoteControlUnsupported {
                    agent: flag.trim_start_matches('-').to_owned()
                }),
                "{flag}"
            );
        }
        // And the agent the *environment* picked, which is the case with nothing on
        // the command line naming an agent at all.
        assert_eq!(
            parse_dla_args(
                &words(&["--remote-control", "owner/repo"]),
                agent_env(Some("codex"))
            ),
            Err(UsageError::RemoteControlUnsupported {
                agent: "codex".to_owned()
            })
        );
        // A `--claude` after it still wins, so the refusal is about the agent the
        // line settles on rather than the order the flags were typed in.
        assert!(
            parse_dla_args(
                &words(&["--remote-control", "--claude", "owner/repo"]),
                agent_env(Some("codex"))
            )
            .is_ok()
        );
    }

    #[test]
    fn the_boot_line_carries_no_remote_control() {
        // `build_boot_args` is dl options and `up`: it starts no agent, so there is
        // no session for a name to belong to. Checked on a default-on line, which is
        // now every line.
        for argv in [
            vec!["owner/repo@fix/x"],
            vec!["--remote-control", "owner/repo@fix/x"],
        ] {
            assert_eq!(
                build_boot_args(&parsed(&argv)),
                ["owner/repo@fix/x", "up"],
                "{argv:?}"
            );
        }
    }

    // ------------------------------------- the remote control variable

    #[test]
    fn the_variable_turns_the_default_off_in_every_spelling_of_no() {
        // Case and surrounding space are the two things a profile line picks up on
        // its way through a shell, so neither may change the answer.
        for value in ["0", "false", "off", "no", "OFF", "  No  "] {
            let chosen = parse_dla_args(&words(&["owner/repo"]), remote_env(value))
                .expect("a usable command line");

            assert_eq!(remote_control(&chosen), RemoteControl::Off, "{value:?}");
        }
    }

    #[test]
    fn the_variable_saying_yes_leaves_the_default_where_it_already_is() {
        // Including empty and unset, which is the overwhelmingly common case.
        for value in [
            None,
            Some(""),
            Some("  "),
            Some("1"),
            Some("true"),
            Some("on"),
            Some("YES"),
        ] {
            let chosen = parse_dla_args(
                &words(&["owner/repo"]),
                Environment {
                    agent: None,
                    remote_control: value,
                },
            )
            .expect("a usable command line");

            assert_eq!(remote_control(&chosen), RemoteControl::On, "{value:?}");
        }
        // A yes is a *default*, not a request: it must not turn every codex launch
        // on the machine into a refusal, which is what reading it as `Insisted`
        // would do.
        let codex = parse_dla_args(
            &words(&["--codex", "owner/repo"]),
            Environment {
                agent: None,
                remote_control: Some("1"),
            },
        )
        .expect("a usable command line");

        assert_eq!(remote_control(&codex), RemoteControl::Off);
    }

    #[test]
    fn a_variable_that_is_neither_a_yes_nor_a_no_is_refused() {
        // Both readings of `DEVLAUNCH_AID_REMOTE_CONTROL=claude` are a guess, and
        // both leave somebody sure they set something they did not.
        for value in ["claude", "2", "yes please", "-"] {
            assert_eq!(
                parse_dla_args(&words(&["owner/repo"]), remote_env(value)),
                Err(UsageError::UnknownRemoteControlInEnvironment {
                    value: value.to_owned()
                }),
                "{value:?}"
            );
        }
    }

    #[test]
    fn a_flag_on_the_command_line_beats_the_variable_in_both_directions() {
        // The rule `DEVLAUNCH_AID_AGENT` is already read by: the variable is a
        // default, and the line in front of you is not.
        let insisted = parse_dla_args(&words(&["--remote-control", "owner/repo"]), remote_env("0"))
            .expect("a usable command line");

        assert_eq!(remote_control(&insisted), RemoteControl::On);

        let refused_it = parse_dla_args(&words(&["--no-remote", "owner/repo"]), remote_env("1"))
            .expect("a usable command line");

        assert_eq!(remote_control(&refused_it), RemoteControl::Off);
    }

    #[test]
    fn a_broken_variable_is_refused_even_on_a_line_that_starts_no_agent() {
        // Same rule as the agent variable: a variable that cannot be read is broken
        // regardless of what this particular line asked for, and the retired
        // spelling would otherwise hide it behind dl's refusal.
        assert_eq!(
            parse_dla_args(
                &words(&["owner/repo", "hi", "--autorm"]),
                remote_env("maybe")
            ),
            Err(UsageError::UnknownRemoteControlInEnvironment {
                value: "maybe".to_owned()
            })
        );
    }

    // ------------------------------------------------ the interactive line

    #[test]
    fn the_boot_line_is_options_then_spec_then_up_and_nothing_else() {
        // The background boot must not carry the suffix options: `--autorm` beside
        // `up` is a pair dl refuses, and the flag's meaning belongs to the attach.
        let chosen = parsed(&[
            "--devcontainer",
            "robot",
            "owner/repo@fix/x",
            "--autorm",
            "--force",
        ]);

        assert_eq!(
            build_boot_args(&chosen),
            ["--devcontainer", "robot", "owner/repo@fix/x", "up"]
        );
        // The peeled pair still rides on the attach line, untouched.
        assert_eq!(chosen.spec_options, ["--autorm", "--force"]);
    }

    #[test]
    fn an_unknown_leading_flag_boots_with_the_same_flag() {
        // Whatever dl makes of it, the boot and the attach must be the same
        // launch, so the flag goes to both or the two could open different
        // workspaces.
        assert_eq!(
            build_boot_args(&parsed(&["--shared", "owner/repo"])),
            ["--shared", "owner/repo", "up"]
        );
    }

    #[test]
    fn a_typed_prompt_lands_where_an_argv_prompt_would_have() {
        // The whole point of `with_prompt`: the editor's text goes through the
        // same quoting and the same prompt flags as a prompt typed on the command
        // line, so the two spellings cannot drift.
        let chosen = parsed(&["owner/repo", "--rm"]).with_prompt("fix the bug".to_owned());

        assert_eq!(prompt(&chosen), "fix the bug");
        assert_eq!(
            build_dl_args(&chosen, &id_of).expect("an agent line"),
            [
                "owner/repo",
                "--rm",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "fix the bug",
            ]
        );
    }

    #[test]
    fn a_typed_prompt_keeps_each_agents_own_prompt_grammar() {
        let chosen = parse_dla_args(&words(&["--gemini", "owner/repo"]), Environment::default())
            .expect("a usable command line")
            .with_prompt("explain this".to_owned());

        assert_eq!(
            build_dl_args(&chosen, &id_of).expect("an agent line"),
            [
                "owner/repo",
                "--",
                "gemini",
                "--yolo",
                "--prompt-interactive",
                "explain this",
            ]
        );
    }

    #[test]
    fn a_typed_prompt_keeps_whatever_the_line_settled_remote_control_on() {
        // The interactive path is the promptless launch, which is where most
        // `dla <ws>` lines go, so both states have to survive the editor: a session
        // that came back local would be one nobody can pick up elsewhere, and one
        // that came back drivable would be one somebody turned off.
        let on = parsed(&["owner/repo@fix/x"]).with_prompt("fix the bug".to_owned());

        assert_eq!(remote_control(&on), RemoteControl::On);
        assert_eq!(
            build_dl_args(&on, &id_of).expect("an agent line"),
            [
                "owner/repo@fix/x",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "fix the bug",
            ]
        );

        let off =
            parsed(&["--no-remote-control", "owner/repo@fix/x"]).with_prompt("fix it".to_owned());

        assert_eq!(remote_control(&off), RemoteControl::Off);
        assert_eq!(
            build_dl_args(&off, &id_of).expect("an agent line"),
            [
                "owner/repo@fix/x",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "fix it",
            ]
        );
    }

    #[test]
    fn an_empty_submission_is_the_plain_session_it_always_was() {
        let chosen = parsed(&["owner/repo"]).with_prompt(String::new());

        assert_eq!(
            build_dl_args(&chosen, &id_of).expect("an agent line"),
            [
                "owner/repo",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
            ]
        );
    }

    // --- the model and the effort --------------------------------------------

    /// The words the agent is started with, off the dl line: everything after `--`.
    fn agent_words(argv: &[&str]) -> Vec<String> {
        let dl = build_dl_args(&parsed(argv), &id_of).expect("an agent line");
        let at = dl
            .iter()
            .position(|word| word == "--")
            .expect("a `--` tail");
        dl[at + 1..].to_vec()
    }

    /// What `parse_dla_args` refused the line with.
    fn refused(argv: &[&str]) -> UsageError {
        parse_dla_args(&words(argv), Environment::default()).expect_err("a refusal")
    }

    #[test]
    fn a_model_reaches_each_agent_as_its_own_flag() {
        // Ahead of the Remote Control flag and the prompt, so neither can be read as
        // the model's value. All three CLIs happen to spell it `--model <m>`.
        assert_eq!(
            agent_words(&["--model", "opus", "owner/repo", "fix", "it"]),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--model",
                "opus",
                "--remote-control=ws-id",
                "fix it",
            ]
        );
        assert_eq!(
            agent_words(&["--codex", "--model", "gpt-5.5", "owner/repo", "hi"]),
            [
                "codex",
                "--dangerously-bypass-approvals-and-sandbox",
                "--model",
                "gpt-5.5",
                "hi",
            ]
        );
        assert_eq!(
            agent_words(&["--gemini", "--model", "gemini-3-pro", "owner/repo", "hi"]),
            [
                "gemini",
                "--yolo",
                "--model",
                "gemini-3-pro",
                "--prompt-interactive",
                "hi",
            ]
        );
    }

    #[test]
    fn an_effort_reaches_each_agent_that_has_one_in_that_agents_spelling() {
        // claude has a flag of its own. codex has none: effort is a config key, and
        // `-c key=value` is how codex overrides one from the command line. A value
        // that does not parse as TOML is taken as a literal string, so the bare
        // `high` needs no quotes (codex-rs/utils/cli/src/config_override.rs).
        assert_eq!(
            agent_words(&["--effort", "high", "owner/repo"]),
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--effort",
                "high",
                "--remote-control=ws-id",
            ]
        );
        assert_eq!(
            agent_words(&["--codex", "--effort", "high", "owner/repo"]),
            [
                "codex",
                "--dangerously-bypass-approvals-and-sandbox",
                "-c",
                "model_reasoning_effort=high",
            ]
        );
    }

    #[test]
    fn the_model_goes_ahead_of_the_effort_whichever_was_typed_first() {
        assert_eq!(
            agent_words(&["--effort", "max", "--model", "opus", "owner/repo"]),
            agent_words(&["--model", "opus", "--effort", "max", "owner/repo"]),
        );
    }

    #[test]
    fn a_value_is_passed_on_as_typed_and_never_checked() {
        // The agents add models and effort levels faster than dla is released, and
        // codex already takes effort values it does not know by name. A value the
        // agent does not have is the agent's to answer for: claude warns and moves on.
        assert_eq!(
            agent_words(&["--codex", "--effort", "ultra-new", "owner/repo"]),
            [
                "codex",
                "--dangerously-bypass-approvals-and-sandbox",
                "-c",
                "model_reasoning_effort=ultra-new",
            ]
        );
    }

    #[test]
    fn a_value_can_be_joined_to_its_flag() {
        assert_eq!(
            parsed(&["--model=opus", "--effort=high", "owner/repo"]),
            parsed(&["--model", "opus", "--effort", "high", "owner/repo"]),
        );
    }

    #[test]
    fn the_last_value_typed_for_a_flag_wins() {
        assert_eq!(
            parsed(&["--model", "sonnet", "--model", "opus", "owner/repo"]),
            parsed(&["--model", "opus", "owner/repo"]),
        );
    }

    #[test]
    fn a_flag_with_no_value_is_refused_by_name() {
        // A flag in the value's place is the typo this catches: `dla --model --codex
        // <ws>` would otherwise start claude with a model called `--codex`.
        for (argv, flag) in [
            (vec!["--model"], MODEL_FLAG),
            (vec!["--model="], MODEL_FLAG),
            (vec!["--model", "--codex", "owner/repo"], MODEL_FLAG),
            (vec!["--effort", "", "owner/repo"], EFFORT_FLAG),
        ] {
            assert_eq!(
                refused(&argv),
                UsageError::MissingValue { flag },
                "{argv:?}"
            );
        }
    }

    #[test]
    fn an_effort_beside_an_agent_that_has_none_is_refused() {
        // gemini has no effort setting, so a typed `--effort` has nothing to reach.
        // Refused rather than dropped, for the reason `--remote-control` is: the
        // person asked for something by name.
        assert_eq!(
            refused(&["--gemini", "--effort", "high", "owner/repo"]),
            UsageError::EffortUnsupported {
                agent: "gemini".to_owned()
            }
        );
    }

    #[test]
    fn the_flags_after_the_spec_are_prompt_like_any_other_flag() {
        let chosen = parsed(&["owner/repo", "use", "--model", "opus"]);
        assert_eq!(prompt(&chosen), "use --model opus");
        assert_eq!(
            chosen,
            parsed(&["owner/repo"]).with_prompt("use --model opus".to_owned())
        );
    }

    #[test]
    fn the_background_boot_carries_neither_flag() {
        // The boot is `dl <ws> up`, and dl has never heard of either word.
        assert_eq!(
            build_boot_args(&parsed(&[
                "--model",
                "opus",
                "--effort",
                "high",
                "owner/repo"
            ])),
            ["owner/repo", "up"]
        );
    }

    #[test]
    fn a_login_the_picker_chose_reaches_dl_ahead_of_the_spec() {
        let chosen = relaunched(
            &words(&["owner/repo"]),
            Environment::default(),
            &Launcher {
                agent: "claude",
                profile: Some("work".to_owned()),
            },
        )
        .expect("a usable command line");
        let dl = build_dl_args(&chosen, &id_of).expect("an agent line");
        assert_eq!(dl[..3], ["--claude-profile", "work", "owner/repo"]);
    }

    #[test]
    fn a_profile_on_the_line_is_seen_in_either_spelling() {
        assert_eq!(
            parsed(&["--claude-profile", "work", "owner/repo"]).claude_profile(),
            Some("work")
        );
        assert_eq!(
            parsed(&["--claude-profile=work", "owner/repo"]).claude_profile(),
            Some("work")
        );
        assert_eq!(parsed(&["owner/repo"]).claude_profile(), None);
    }

    #[test]
    fn the_settings_each_agent_takes_are_read_off_the_table() {
        assert!(takes("gemini", Knob::Model));
        assert!(!takes("gemini", Knob::Effort));
        assert!(takes("codex", Knob::Effort));
        assert!(suggestions("claude", Knob::Effort).contains(&"max"));
        assert!(suggestions("gemini", Knob::Effort).is_empty());
    }

    #[test]
    fn a_tuning_the_pickers_settled_replaces_the_lines_own() {
        let settled = Tuning {
            model: Some("opus".to_owned()),
            effort: None,
        };
        let chosen = parsed(&["owner/repo"]).with_tuning(settled.clone());
        assert_eq!(chosen.tuning(), Some(&settled));
        assert_eq!(chosen, parsed(&["--model", "opus", "owner/repo"]));
    }

    fn launcher(agent: &'static str, profile: Option<&str>) -> Launcher {
        Launcher {
            agent,
            profile: profile.map(str::to_owned),
        }
    }

    fn launchers_for(argv: &[&str], profiles: &[&str]) -> Vec<Launcher> {
        let argv = words(argv);
        let profiles: Vec<String> = profiles.iter().map(|name| (*name).to_owned()).collect();
        launchers(
            &argv,
            Environment::default(),
            &parse_dla_args(&argv, Environment::default()).expect("a usable command line"),
            &profiles,
        )
    }

    #[test]
    fn the_agent_picker_offers_each_claude_login_then_each_other_agent() {
        assert_eq!(
            launchers_for(&["owner/repo"], &["personal", "work"]),
            [
                launcher("claude", None),
                launcher("claude", Some("personal")),
                launcher("claude", Some("work")),
                launcher("codex", None),
                launcher("gemini", None),
            ]
        );
    }

    #[test]
    fn a_typed_agent_offers_only_its_own_logins() {
        assert_eq!(
            launchers_for(&["--claude", "owner/repo"], &["work"]),
            [launcher("claude", None), launcher("claude", Some("work"))]
        );
        assert_eq!(
            launchers_for(&["--codex", "owner/repo"], &["work"]),
            [launcher("codex", None)]
        );
    }

    #[test]
    fn a_named_login_on_the_line_offers_nothing() {
        assert!(launchers_for(&["--claude-profile", "work", "owner/repo"], &["work"]).is_empty());
    }

    #[test]
    fn a_row_the_line_would_refuse_is_not_offered() {
        // The refusals are parse_dla_args's, read by trying each row.
        assert_eq!(
            launchers_for(&["--remote-control", "owner/repo"], &[]),
            [launcher("claude", None)]
        );
        assert_eq!(
            launchers_for(&["--effort", "high", "owner/repo"], &[]),
            [launcher("claude", None), launcher("codex", None)]
        );
    }

    #[test]
    fn a_chosen_row_is_the_line_with_its_flags_in_front() {
        let argv = words(&["--model", "opus", "owner/repo"]);
        let chosen = relaunched(
            &argv,
            Environment::default(),
            &launcher("claude", Some("work")),
        )
        .expect("a usable command line");
        assert_eq!(chosen.claude_profile(), Some("work"));
        assert_eq!(
            chosen.tuning().and_then(|t| t.model.as_deref()),
            Some("opus")
        );

        let codex = relaunched(&argv, Environment::default(), &launcher("codex", None))
            .expect("a usable command line");
        assert_eq!(codex.agent(), Some("codex"));
        // Remote Control was only the default, so codex is quietly without it.
        assert_eq!(remote_control(&codex), RemoteControl::Off);
    }

    #[test]
    fn a_row_is_kept_by_its_agent_and_login() {
        assert_eq!(launcher("claude", None).key(), "claude");
        assert_eq!(launcher("claude", Some("work")).key(), "claude/work");
    }

    #[test]
    fn a_remote_control_session_is_named_after_the_workspace_id_not_the_spec() {
        // Claude Code's `SendMessage` refuses any `to` with a `/` in it ("to must be
        // a bare teammate name"), so a session named `owner/repo@feat/x` showed up
        // in every other agent's `ListAgents` and could not be messaged by any of
        // them. The id has no `/` and is the name `dl --ls` prints.
        let asked = std::cell::RefCell::new(Vec::new());
        let id_of = |spec: &str| {
            asked.borrow_mut().push(spec.to_owned());
            Some("repo-feat-x-ab12".to_owned())
        };

        let built = build_dl_args(&parsed(&["owner/repo@feat/x", "fix it"]), &id_of)
            .expect("an agent line");

        assert!(
            built
                .iter()
                .any(|word| word == "--remote-control=repo-feat-x-ab12"),
            "{built:?}"
        );
        assert!(
            !built
                .iter()
                .any(|word| word.starts_with("--remote-control=owner/"))
        );
        // The spec is still what dl is handed: the id names the session, not the
        // launch.
        assert_eq!(built.first().map(String::as_str), Some("owner/repo@feat/x"));
        assert_eq!(*asked.borrow(), ["owner/repo@feat/x"]);
    }

    #[test]
    fn a_session_with_remote_control_off_never_asks_for_the_id() {
        // The id costs a `devpod status` for a triple, which a line that names no
        // session has no use for.
        let never = |spec: &str| -> Option<String> { panic!("asked for the id of {spec}") };

        let built = build_dl_args(&parsed(&["owner/repo", "fix it", "--no-remote"]), &never)
            .expect("an agent line");

        assert!(
            !built
                .iter()
                .any(|word| word.starts_with("--remote-control")),
            "{built:?}"
        );
    }

    #[test]
    fn a_spec_with_no_id_keeps_the_spec_as_the_session_name() {
        // Only a spec the launch refuses has no id, and the launch then says why;
        // the session line it would have started is left as it always was.
        let built =
            build_dl_args(&parsed(&["owner/repo", "fix it"]), &|_| None).expect("an agent line");

        assert!(
            built
                .iter()
                .any(|word| word == "--remote-control=owner/repo"),
            "{built:?}"
        );
    }

    // ------------------------------------------------------- dla resume

    /// A resume line that names no workspace, waiting for the picker.
    fn unpicked(argv: &[&str]) -> Unpicked {
        match super::parse_dla_args(&words(argv), Environment::default()) {
            Ok(Line::Unpicked(unpicked)) => unpicked,
            other => panic!("{argv:?} did not ask for the picker: {other:?}"),
        }
    }

    #[test]
    fn resume_alone_asks_for_the_picker_and_then_resumes_claude_in_the_pick() {
        // The whole feature, end to end on the dla side: the picked id becomes the
        // spec, and the line is a fresh launch's with `--resume` where the prompt
        // would be. `--resume` is last because claude reads a word after it as a
        // search term.
        let parsed = unpicked(&["resume"]).picked("devlaunch-main-3j1t".to_owned());

        assert_eq!(
            build_dl_args(&parsed, &id_of).expect("a known agent"),
            [
                "devlaunch-main-3j1t",
                "--",
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--remote-control=ws-id",
                "--resume",
            ]
        );
    }

    #[test]
    fn resume_with_a_workspace_needs_no_picker() {
        let parsed = parsed(&["resume", "owner/repo@branch"]);

        assert_eq!(parsed.spec, "owner/repo@branch");
        assert_eq!(
            parsed.task,
            Task::Resume {
                agent: "claude".to_owned(),
                remote_control: RemoteControl::On,
                tuning: Tuning::default(),
            }
        );
    }

    #[test]
    fn every_agent_resumes_with_its_own_words_at_the_end_of_the_line() {
        for (name, agent) in AGENTS {
            let flag = format!("--{name}");
            let built =
                build_dl_args(&parsed(&[&flag, "resume", "ws"]), &id_of).expect("a known agent");

            assert!(!agent.resume.is_empty(), "{name} has no way to resume");
            assert!(built.ends_with(&words(agent.resume)), "{name}: {built:?}");
            // Still full auto: a resumed session is started as a fresh one is.
            for word in agent.command {
                assert!(built.iter().any(|built| built == word), "{name}: {built:?}");
            }
        }
    }

    #[test]
    fn the_agent_flag_and_the_off_switch_work_on_either_side_of_resume() {
        for argv in [["--codex", "resume", "ws"], ["resume", "--codex", "ws"]] {
            assert_eq!(parsed(&argv).agent(), Some("codex"), "{argv:?}");
        }
        for argv in [
            ["--no-remote", "resume", "ws"],
            ["resume", "ws", "--no-remote"],
        ] {
            let built = build_dl_args(&parsed(&argv), &id_of).expect("a known agent");
            assert!(
                !built
                    .iter()
                    .any(|word| word.starts_with("--remote-control")),
                "{argv:?}: {built:?}"
            );
            assert_eq!(built.last().map(String::as_str), Some("--resume"));
        }
    }

    #[test]
    fn words_after_the_workspace_on_a_resume_line_are_refused() {
        assert_eq!(
            super::parse_dla_args(
                &words(&["resume", "owner/repo", "fix", "it"]),
                Environment::default()
            ),
            Err(UsageError::ResumeTakesNoPrompt {
                words: "fix it".to_owned()
            })
        );
    }

    #[test]
    fn resume_is_a_verb_only_in_the_first_slot() {
        // After the spec it is prompt text, as every word there is.
        assert_eq!(
            prompt(&parsed(&["owner/repo", "resume", "the", "work"])),
            "resume the work"
        );
        // And said twice, the second is a workspace called `resume`.
        let twice = parsed(&["resume", "resume"]);
        assert_eq!(twice.spec, "resume");
        assert!(matches!(twice.task, Task::Resume { .. }));
    }

    #[test]
    fn rm_rides_a_resume_line_from_either_end() {
        let leading = unpicked(&["--rm", "resume"]).picked("ws".to_owned());
        let trailing = parsed(&["resume", "ws", "--rm"]);

        for built in [leading, trailing].map(|line| build_dl_args(&line, &id_of)) {
            let built = built.expect("a known agent");
            let separator = built.iter().position(|word| word == "--").expect("a --");
            assert!(built[..separator].contains(&"--rm".to_owned()), "{built:?}");
            assert_eq!(built.last().map(String::as_str), Some("--resume"));
        }
    }

    #[test]
    fn a_retired_spelling_on_a_resume_line_with_no_workspace_asks_for_one_before_any_picker() {
        for retired in ["--stop", "--autorm"] {
            assert_eq!(
                super::parse_dla_args(&words(&["resume", retired]), Environment::default()),
                Err(UsageError::NoWorkspace),
                "{retired}"
            );
        }
    }

    #[test]
    fn a_retired_spelling_on_a_resume_line_with_a_workspace_is_left_for_dl_to_refuse() {
        assert_eq!(parsed(&["resume", "ws", "--autorm"]).task, Task::Retired);
    }

    #[test]
    fn a_resumed_session_takes_the_model_and_effort_too() {
        // Ahead of Remote Control, and the resume words stay last, where claude's
        // `--resume [value]` needs them.
        let dl = build_dl_args(
            &parsed(&["--model", "opus", "--effort", "max", "resume", "ws"]),
            &id_of,
        )
        .expect("a resume line");
        let at = dl
            .iter()
            .position(|word| word == "--")
            .expect("a `--` tail");
        assert_eq!(
            dl[at + 1..],
            [
                "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
                "IS_SANDBOX=1",
                "claude",
                "--dangerously-skip-permissions",
                "--model",
                "opus",
                "--effort",
                "max",
                "--remote-control=ws-id",
                "--resume",
            ]
        );
    }

    #[test]
    fn an_effort_on_a_resume_line_for_gemini_is_refused_like_any_other() {
        assert_eq!(
            refused(&["--gemini", "--effort", "high", "resume", "ws"]),
            UsageError::EffortUnsupported {
                agent: "gemini".to_owned()
            }
        );
    }

    // ------------------------------------------ starting again after a restart

    const SESSION: &str = "0f3c9a4e-8d1b-4c2a-9e7f-5b6a1d2c3e4f";

    fn line(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| (*word).to_owned()).collect()
    }

    const CLAUDE: &[&str] = &[
        "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
        "IS_SANDBOX=1",
        "claude",
        "--dangerously-skip-permissions",
        "--remote-control=ws-id",
    ];

    fn with<'a>(base: &[&'a str], more: &[&'a str]) -> Vec<&'a str> {
        base.iter().chain(more).copied().collect()
    }

    /// The id is minted by dla, so the line that reopens it is known before the
    /// session exists -- and the prompt is not in it, or a restore would send it again.
    #[test]
    fn a_fresh_claude_session_is_named_and_reopened_by_that_name() {
        let launch = build_launch(&parsed(&["owner/repo", "fix", "it"]), &id_of, Some(SESSION))
            .expect("an agent line");
        let separator = launch
            .dl_args
            .iter()
            .position(|word| word == "--")
            .expect("a --");
        assert_eq!(
            launch.dl_args[separator + 1..],
            with(CLAUDE, &["--session-id", SESSION, "fix it"])
        );
        assert_eq!(
            launch.resume,
            dl::AgentResume::new(
                line(&with(CLAUDE, &["--resume", SESSION])),
                Some(line(&with(CLAUDE, &["--resume"]))),
            )
        );
    }

    /// `dla resume` opens claude's picker, so the id is not dla's to know: a restore
    /// reopens the latest session, and the container hook names the real one when
    /// it can.
    #[test]
    fn a_picked_session_is_reopened_as_the_latest_one() {
        let launch = build_launch(&parsed(&["resume", "owner/repo"]), &id_of, Some(SESSION))
            .expect("an agent line");
        assert!(
            !launch.dl_args.iter().any(|word| word == "--session-id"),
            "claude refuses --session-id beside --resume: {:?}",
            launch.dl_args
        );
        assert_eq!(
            launch.resume,
            dl::AgentResume::new(
                line(&with(CLAUDE, &["--continue"])),
                Some(line(&with(CLAUDE, &["--resume"]))),
            )
        );
    }

    /// `dla resume --codex` and `--gemini` open the agent's own picker too, and
    /// neither has a hook: a restore reopens the latest session in its own spelling.
    #[test]
    fn a_picked_codex_or_gemini_session_is_reopened_as_the_latest_one() {
        for (flag, expected) in [
            (
                "--codex",
                &[
                    "codex",
                    "--dangerously-bypass-approvals-and-sandbox",
                    "resume",
                    "--last",
                ][..],
            ),
            ("--gemini", &["gemini", "--yolo", "--resume"][..]),
        ] {
            let launch = build_launch(
                &parsed(&[flag, "resume", "owner/repo"]),
                &id_of,
                Some(SESSION),
            )
            .expect("an agent line");
            assert_eq!(
                launch.resume,
                dl::AgentResume::new(line(expected), None),
                "{flag}"
            );
        }
    }

    /// No id to hand (the kernel's random source was unreadable): the latest session.
    #[test]
    fn without_an_id_a_fresh_session_is_reopened_as_the_latest_one() {
        let launch =
            build_launch(&parsed(&["owner/repo", "hi"]), &id_of, None).expect("an agent line");
        assert!(!launch.dl_args.iter().any(|word| word == "--session-id"));
        assert_eq!(
            launch.resume,
            dl::AgentResume::new(
                line(&with(CLAUDE, &["--continue"])),
                Some(line(&with(CLAUDE, &["--resume"]))),
            )
        );
    }

    /// codex and gemini take no id of dla's choosing and have no hook: each
    /// reopens its latest session in its own spelling.
    #[test]
    fn the_other_agents_reopen_their_latest_session() {
        for (flag, expected) in [
            (
                "--codex",
                &[
                    "codex",
                    "--dangerously-bypass-approvals-and-sandbox",
                    "resume",
                    "--last",
                ][..],
            ),
            ("--gemini", &["gemini", "--yolo", "--resume"][..]),
        ] {
            let launch = build_launch(&parsed(&[flag, "owner/repo", "hi"]), &id_of, Some(SESSION))
                .expect("an agent line");
            assert!(!launch.dl_args.iter().any(|word| word == SESSION), "{flag}");
            assert_eq!(
                launch.resume,
                dl::AgentResume::new(line(expected), None),
                "{flag}"
            );
        }
    }

    /// A workspace removed when the session ends has nothing to come back to.
    #[test]
    fn a_line_that_removes_its_workspace_is_not_reopened() {
        let launch = build_launch(
            &parsed(&["owner/repo", "hi", "--rm"]),
            &id_of,
            Some(SESSION),
        )
        .expect("an agent line");
        assert_eq!(launch.resume, None);
        let launch = build_launch(&parsed(&["owner/repo", "--autorm"]), &id_of, Some(SESSION))
            .expect("a retired line");
        assert_eq!(launch.resume, None);
    }

    /// A restore after herdr restarts is the same session, so it keeps the model
    /// and effort the launch asked for, as `dla resume` does.
    #[test]
    fn a_restored_session_keeps_the_model_and_effort() {
        let launch = build_launch(
            &parsed(&["--model", "opus", "--effort", "max", "owner/repo", "hi"]),
            &id_of,
            Some(SESSION),
        )
        .expect("an agent line");
        let tuned = &[
            "CLAUDE_CODE_DISABLE_TERMINAL_TITLE=1",
            "IS_SANDBOX=1",
            "claude",
            "--dangerously-skip-permissions",
            "--model",
            "opus",
            "--effort",
            "max",
            "--remote-control=ws-id",
        ][..];
        assert_eq!(
            launch.resume,
            dl::AgentResume::new(
                line(&with(tuned, &["--resume", SESSION])),
                Some(line(&with(tuned, &["--resume"]))),
            )
        );
    }
}
