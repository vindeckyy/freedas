mod cmd;
mod codex_cmds;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(
    name = "freedas",
    version,
    about = "Freedas - open-source coding agent"
)]
pub(crate) struct Cli {
    /// Project directory (starts in directory)
    pub project: Option<String>,
    #[command(subcommand)]
    pub command: Option<Commands>,
    /// Working directory override
    #[arg(long = "cd", short = 'C', global = true, value_name = "DIR")]
    pub cd: Option<String>,
    /// Named configuration profile from freedas.jsonc
    #[arg(long, short = 'p', global = true, value_name = "PROFILE")]
    pub profile: Option<String>,
    /// Inline config override as `key=value` (repeatable, dot-separated paths)
    #[arg(
        long = "config",
        alias = "set",
        global = true,
        value_name = "KEY=VALUE"
    )]
    pub config_overrides: Vec<String>,
    /// Sandbox filesystem posture: read-only, workspace-write, or full-access
    #[arg(long, global = true, value_name = "POLICY")]
    pub sandbox: Option<String>,
    /// Extra writable directory for the sandbox (repeatable)
    #[arg(long = "add-dir", global = true, value_name = "DIR")]
    pub add_dir: Vec<String>,
    /// Convenience alias for `--auto --sandbox workspace-write`
    #[arg(long = "full-auto", global = true)]
    pub full_auto: bool,
    #[arg(long, short = 'c')]
    pub continue_: bool,
    #[arg(long, short = 's')]
    pub session: Option<String>,
    #[arg(long)]
    pub fork: bool,
    #[arg(long)]
    pub worktree: Option<Option<String>>,
    #[arg(long)]
    pub agent: Option<String>,
    #[arg(long, short = 'm')]
    pub model: Option<String>,
    #[arg(long)]
    pub variant: Option<String>,
    #[arg(long, conflicts_with = "manual")]
    pub auto: bool,
    #[arg(long, conflicts_with = "auto")]
    pub manual: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum Commands {
    /// Run one task headlessly
    #[command(visible_alias = "exec")]
    Run {
        /// Task prompt (reads stdin when omitted or `-`)
        task: Option<String>,
        #[arg(long, default_value = "text", value_parser = ["json", "text"])]
        format: String,
        #[arg(long, short = 'f')]
        file: Vec<String>,
        /// Image(s) to attach to the prompt (png, jpeg, webp, gif)
        #[arg(long = "image", short = 'i', value_delimiter = ',')]
        image: Vec<String>,
        /// Path to a JSON Schema file enforcing the final response shape
        #[arg(long = "output-schema", value_name = "FILE")]
        output_schema: Option<String>,
        /// Write the final assistant message to a file
        #[arg(long = "output-last-message", short = 'o', value_name = "FILE")]
        output_last_message: Option<String>,
        /// Run in memory without persisting session files to SQLite
        #[arg(long)]
        ephemeral: bool,
        #[arg(long)]
        attach: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        worktree: Option<Option<String>>,
        #[arg(long, short = 'c')]
        continue_: bool,
        #[arg(long, short = 's')]
        session: Option<String>,
        #[arg(long)]
        fork: bool,
        #[arg(long)]
        agent: Option<String>,
        #[arg(long, short = 'm')]
        model: Option<String>,
        #[arg(long)]
        variant: Option<String>,
        #[arg(long, conflicts_with = "manual")]
        auto: bool,
        #[arg(long, conflicts_with = "auto")]
        manual: bool,
    },
    /// Run a non-interactive code review against uncommitted changes, a branch, or a commit
    Review {
        /// Review staged, unstaged, and untracked changes
        #[arg(long, conflicts_with_all = ["base", "commit"])]
        uncommitted: bool,
        /// Review changes against the given base branch
        #[arg(long, value_name = "BRANCH", conflicts_with_all = ["uncommitted", "commit"])]
        base: Option<String>,
        /// Review the changes introduced by a commit SHA
        #[arg(long, value_name = "SHA", conflicts_with_all = ["uncommitted", "base"])]
        commit: Option<String>,
        /// Optional commit title for context
        #[arg(long, value_name = "TITLE", requires = "commit")]
        title: Option<String>,
        #[arg(long, default_value = "text", value_parser = ["json", "text"])]
        format: String,
        #[arg(long = "output-last-message", short = 'o', value_name = "FILE")]
        output_last_message: Option<String>,
        #[arg(long, short = 'm')]
        model: Option<String>,
        #[arg(long)]
        variant: Option<String>,
        #[arg(long)]
        auto: bool,
        /// Optional custom review focus instructions
        prompt: Option<String>,
    },
    /// Resume a previous interactive session
    Resume {
        session_id: Option<String>,
        /// Resume the most recent session in this project
        #[arg(long)]
        last: bool,
        /// List sessions across all projects
        #[arg(long)]
        all: bool,
    },
    /// Fork a previous session and open it interactively
    Fork {
        session_id: Option<String>,
        /// Fork the most recent session in this project
        #[arg(long)]
        last: bool,
    },
    /// Diagnose local installation, config, credentials, sandbox, and storage health
    Doctor {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        summary: bool,
    },
    /// Run a command inside Freedas's OS sandbox
    Sandbox {
        /// Sandbox posture: read-only, workspace-write, or full-access
        #[arg(long)]
        mode: Option<String>,
        /// Network posture: deny or allow
        #[arg(long)]
        network: Option<String>,
        /// Print the generated sandbox policy instead of executing
        #[arg(long = "print-profile")]
        print_profile: bool,
        /// Command to run inside the sandbox (after `--`)
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Generate shell completion scripts (bash, zsh, fish, powershell)
    Completion {
        #[arg(default_value = "bash")]
        shell: String,
    },
    /// Inspect or test lifecycle hooks (`hooks.json`)
    Hooks {
        #[arg(default_value = "list")]
        action: String,
        event: Option<String>,
        #[arg(long)]
        target: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Evaluate prefix execution policy rules (`.rules`)
    Execpolicy {
        #[command(subcommand)]
        command: ExecpolicyCommands,
    },
    /// Connect the TUI to a running server
    Attach { url: String },
    /// Check out a pull request and start
    Pr { number: u64 },
    /// Session management
    Session {
        #[command(subcommand)]
        command: SessionCommands,
    },
    /// Export a session as JSON
    Export {
        id: Option<String>,
        /// Disable secret/home-path redaction (raw backup; default sanitizes)
        #[arg(long)]
        unsanitized: bool,
        #[arg(long)]
        output: Option<String>,
    },
    /// Import a session JSON file
    Import { file: String },
    /// Token and cost statistics
    Stats {
        #[arg(long)]
        days: Option<i64>,
        #[arg(long)]
        tools: bool,
        #[arg(long)]
        models: bool,
        #[arg(long)]
        project: Option<String>,
    },
    /// Preview or apply import of instruction/skill files
    Sync {
        #[arg(default_value = "")]
        action: String,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        dir: Option<String>,
        #[arg(long)]
        memory: Option<String>,
        /// Store imported memories globally (user scope) instead of the current project.
        #[arg(long)]
        global: bool,
    },
    /// Agent management
    Agent {
        #[command(subcommand)]
        command: AgentCommands,
    },
    /// Skill registry
    Skill {
        #[command(subcommand)]
        command: SkillCommands,
    },
    /// MCP server management
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    /// Plugins
    Plugin {
        module: Option<String>,
        #[arg(long)]
        global: bool,
        #[command(subcommand)]
        command: Option<PluginCommands>,
    },
    /// List models
    Models {
        #[arg(long)]
        json: bool,
    },
    /// Provider credentials
    Providers {
        #[command(subcommand)]
        command: ProvidersCommands,
    },
    /// Workspace selection
    Workspace {
        #[command(subcommand)]
        command: WorkspaceCommands,
    },
    /// Start the local web interface
    Web {
        #[arg(long)]
        port: Option<u16>,
    },
    /// Start the headless server
    Serve {
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        hostname: Option<String>,
        #[arg(long)]
        cors: Vec<String>,
        /// Bind a non-loopback address. Requires FREEDAS_SERVER_TOKEN.
        #[arg(long)]
        allow_remote: bool,
    },
    /// Agent Client Protocol server over stdio
    Acp,
    /// Remote control relay
    Relay {
        #[command(subcommand)]
        command: RelayCommands,
    },
    /// Router diagnostics
    Router {
        #[command(subcommand)]
        command: RouterCommands,
    },
    /// Memory management
    Memory {
        #[command(subcommand)]
        command: MemoryCommands,
    },
    /// Print the another-harness rule set
    Rules,
    /// Benchmark harness
    Bench {
        #[command(subcommand)]
        command: BenchCommands,
    },
    /// Print data/config/state paths, config layers, or prompt preview
    Debug {
        #[arg(default_value = "")]
        what: String,
        /// Optional prompt text for `debug prompt`
        prompt: Option<String>,
    },
    /// Upgrade to the latest version
    Upgrade { version: Option<String> },
    /// Uninstall
    Uninstall {
        #[arg(long)]
        keep_config: bool,
        #[arg(long)]
        keep_data: bool,
        /// Delete without the interactive confirmation.
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum ExecpolicyCommands {
    /// Check how loaded `.rules` evaluate a command
    Check {
        /// Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied)
        #[arg(long = "rules", short = 'r', value_name = "PATH")]
        rules: Vec<String>,
        #[arg(long, alias = "pretty")]
        json: bool,
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum SessionCommands {
    List {
        /// Include archived sessions
        #[arg(long)]
        all: bool,
        /// Show only archived sessions
        #[arg(long)]
        archived: bool,
    },
    Delete {
        id: String,
    },
    Archive {
        id: String,
    },
    Unarchive {
        id: String,
    },
    Fork {
        id: String,
        #[arg(long)]
        at: Option<String>,
    },
    Rename {
        id: String,
        title: String,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum AgentCommands {
    Create {
        #[arg(long)]
        global: bool,
        #[arg(long)]
        id: Option<String>,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        mode: Option<String>,
        #[arg(long)]
        model: Option<String>,
        /// Extra rule as `action:resource=effect` (repeatable).
        #[arg(long)]
        permission: Vec<String>,
    },
    List,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum SkillCommands {
    List {
        #[arg(long)]
        local: bool,
        #[arg(long)]
        auto: bool,
    },
    Push {
        name: String,
        #[arg(long)]
        dir: Option<String>,
    },
    Pull {
        name: String,
        #[arg(long)]
        global: bool,
        #[arg(long)]
        force: bool,
    },
    Forget {
        id: String,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum PluginCommands {
    List,
    Remove { name: String },
    Update { name: Option<String> },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum McpCommands {
    List,
    Add {
        name: String,
        #[arg(long)]
        url: Option<String>,
        /// Local server command: everything after `--`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    Auth {
        name: String,
    },
    Logout {
        name: String,
    },
    Debug {
        name: String,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum ProvidersCommands {
    Login { provider: Option<String> },
    List,
    Logout { provider: Option<String> },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum WorkspaceCommands {
    List,
    Use { slug: String },
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum RelayCommands {
    Start {
        #[arg(long)]
        foreground: bool,
    },
    Stop,
    Share {
        id: String,
    },
    Unshare {
        id: String,
    },
    Status,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum RouterCommands {
    Explain {
        #[arg(long)]
        last: bool,
    },
    Stats,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum MemoryCommands {
    List {
        /// Include every project's memories, not just this project's.
        #[arg(long)]
        global: bool,
    },
    Show {
        id: String,
        #[arg(long)]
        global: bool,
    },
    Forget {
        id: String,
        #[arg(long)]
        global: bool,
    },
    Export,
}

#[derive(Subcommand, Debug, Clone)]
pub(crate) enum BenchCommands {
    Run {
        #[arg(long)]
        suite: String,
        #[arg(long)]
        repeat: Option<u32>,
        #[arg(long, value_parser = ["static", "learned", "off"])]
        router: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        json: bool,
    },
}

fn main() {
    // Unix pipes should terminate output-producing commands quietly when the
    // consumer closes them, not turn `println!` into a panic. Rust ignores
    // SIGPIPE at startup; restoring the default is standard CLI behavior.
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }

    // Parse CLI before starting Tokio or initializing tracing so `--version`,
    // `--help`, and pure-sync commands exit in ~2ms with minimal RSS.
    let cli = Cli::parse();

    if let Some(Commands::Completion { ref shell }) = cli.command {
        match codex_cmds::run_completion(shell) {
            Ok(0) => return,
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("freedas: {e:#}");
                std::process::exit(1);
            }
        }
    }

    tracing_subscriber::fmt::try_init().ok();
    let project = cli
        .cd
        .clone()
        .or_else(|| cli.project.clone())
        .unwrap_or_else(|| ".".into());
    let project_root = std::path::PathBuf::from(project);
    let project_root = freedas_core::paths::find_project_root(&project_root);

    if let Some(res) = cmd::try_run_tui_sync(&cli, project_root.clone()) {
        match res {
            Ok(0) => return,
            Ok(code) => std::process::exit(code),
            Err(e) => {
                eprintln!("freedas: {e:#}");
                std::process::exit(1);
            }
        }
    }

    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("freedas: runtime init failed: {e}");
            std::process::exit(1);
        }
    };

    match rt.block_on(cmd::run(cli, project_root)) {
        Ok(0) => {}
        // Distinct exit codes: 3 permission-blocked, 4 budget, 5 sandbox.
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("freedas: {e:#}");
            std::process::exit(1);
        }
    }
}
