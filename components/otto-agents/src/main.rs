use std::path::PathBuf;
use std::sync::Arc;

use clap::{Parser, Subcommand};
use otto_agents::acp::AcpBackend;
use otto_agents::agent::{Backend, EchoBackend};
use otto_agents::dialog::Islands;
use otto_agents::server::Listen;
use otto_agents::store::Store;
use otto_agents::{Server, cli, client, config, facade};

#[derive(Parser)]
#[command(version, about = "Otto's agent service, over the Agent Host Protocol")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the server (the default when no command is given).
    Serve(ServeArgs),
    /// List the server's sessions.
    Sessions {
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Forget stored sessions. The agent keeps its own history; this removes
    /// what otto-agents stored about them.
    Forget {
        /// Session id, or the start of one, as listed by `otto-agents sessions`.
        /// Defaults to the most recent session.
        session: Option<String>,
        /// Forget every session.
        #[arg(long, conflicts_with = "session")]
        all: bool,
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Start a session with an agent and enter it in this terminal, in the
    /// agent's own interface. The session is the desktop's: it shows up in
    /// Ask, and what is said here is there the next time it is opened.
    New {
        /// The agent, by its id in `agents.toml` or the name it is shown
        /// under. Defaults to the service's first agent.
        agent: Option<String>,
        /// The folder the session works in. Defaults to this one.
        #[arg(long, short = 'C')]
        cwd: Option<PathBuf>,
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Take up a session that is already there in this terminal, in the
    /// agent's own interface. The terminal writes its history from then on.
    Enter {
        /// Session id, or the start of one, as listed by `otto-agents sessions`.
        /// Defaults to the most recent session.
        session: Option<String>,
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Check the things that stop Ask working, and say which one is wrong.
    Doctor {
        /// Agent configuration file. Defaults to Otto's config files.
        #[arg(long, env = "OTTO_AGENTS_CONFIG")]
        config: Option<PathBuf>,
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Print a session's transcript.
    Show {
        /// Session id, or the start of one, as listed by `otto-agents sessions`.
        /// Defaults to the most recent session.
        session: Option<String>,
        /// Keep printing while the agent works, until it is done.
        #[arg(long, short)]
        follow: bool,
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Speak ACP on stdin and stdout, as one agent whose sessions are the
    /// desktop's. For tools that drive ACP agents: they start
    /// `otto-agents acp` in place of an agent command.
    Acp {
        /// The agent new sessions run, by its id in `agents.toml` or the name
        /// it is shown under. Defaults to the service's first agent.
        #[arg(long)]
        agent: Option<String>,
        /// Who answers the agent's permission requests: the desktop only (the
        /// default), or the ACP client as well as the desktop, first answer
        /// wins. `client` lets whoever can write to the client approve tool
        /// calls, "always" rules included, so it is opt-in.
        #[arg(long, value_enum, default_value = "desktop")]
        permissions: facade::Permissions,
        /// The chat app messages are relayed from, such as `Telegram`: each
        /// one tells the agent it was written away from the desktop, on the
        /// person's phone.
        #[arg(long, value_name = "APP")]
        remote: Option<String>,
        /// The server: `unix:///path` (the default, in the runtime directory) or `ws://`.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// Show a herdr session in herdr-app: its terminal's tab, in front.
    /// What Ctrl+O runs for a session of `serve --herdr`.
    #[command(hide = true)]
    HerdrShow {
        /// The agent's own id for the session.
        session: String,
        /// The server, which starts the session again when it is not running.
        #[arg(long, env = "OTTO_AGENTS_URL", default_value_t = client::default_url())]
        url: String,
    },
    /// The `ask` MCP server a herdr session's Claude Code runs: its
    /// questions wait in the terminal's labels for Otto's answer.
    #[command(hide = true)]
    HerdrAsk,
    /// Claude Code's `PermissionRequest` hook in a herdr session, answered
    /// from Otto.
    #[command(hide = true)]
    HerdrPermission,
    /// Put the desktop's skills and its agent where each harness looks for them.
    #[command(alias = "skills")]
    Plugins {
        #[command(subcommand)]
        command: PluginsCommand,
    },
}

#[derive(Subcommand)]
enum PluginsCommand {
    /// Link every skill Otto ships into the skills directory, as
    /// `<dir>/<name>` pointing at the skill's own directory, and write the
    /// plugin's agent in each harness's own dialect where that harness is set
    /// up. Anything already there that is not ours is left alone. Safe to run
    /// again: an unchanged source writes nothing.
    Install {
        /// The skills directory. Defaults to `~/.agents/skills`, which agents
        /// with skill discovery read.
        #[arg(long)]
        dir: Option<PathBuf>,
        /// The home directory the harnesses' files are placed under. Defaults
        /// to `$HOME`; for trying the installer out somewhere harmless.
        #[arg(long)]
        home: Option<PathBuf>,
        /// Only this harness's agent file (opencode, hermes, codex or pi), and
        /// no skills.
        #[arg(long)]
        only: Option<String>,
    },
    /// Show the plugins and skills found, whether each skill is linked, and
    /// where each harness's copy of the agent stands.
    Status {
        /// The skills directory to check. Defaults to `~/.agents/skills`.
        #[arg(long)]
        dir: Option<PathBuf>,
        /// The home directory to check the harnesses' files under. Defaults
        /// to `$HOME`.
        #[arg(long)]
        home: Option<PathBuf>,
        /// Only this harness (opencode, hermes, codex or pi).
        #[arg(long)]
        only: Option<String>,
    },
}

#[derive(Parser)]
struct ServeArgs {
    /// Where to accept connections: a socket path (the default, in the runtime
    /// directory) or `host:port`. TCP is unauthenticated: for development.
    #[arg(long, env = "OTTO_AGENTS_LISTEN")]
    listen: Option<Listen>,
    /// Agent configuration file. Defaults to Otto's config files.
    #[arg(long, env = "OTTO_AGENTS_CONFIG")]
    config: Option<PathBuf>,
    /// Serve a built-in echo agent instead of real agents, for trying out clients.
    #[arg(long)]
    echo: bool,
    /// Run sessions as agents' own terminals in herdr: Claude Code, pi,
    /// opencode or Codex (plan 0016). The default when herdr is installed, unless
    /// `agents.toml` sets `backend`.
    #[arg(long, conflicts_with_all = ["echo", "acp"])]
    herdr: bool,
    /// Run agents over ACP in the service, whatever `agents.toml` says.
    #[arg(long, conflicts_with = "echo")]
    acp: bool,
    /// Where sessions are kept between runs. Defaults to
    /// `$XDG_STATE_HOME/otto-agents/sessions`; with `--echo`, sessions are only
    /// kept when this is given.
    #[arg(long, env = "OTTO_AGENTS_STATE_DIR")]
    state_dir: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let command = Cli::parse()
        .command
        .unwrap_or_else(|| Command::Serve(ServeArgs::parse_from(["otto-agents"])));
    // Every subcommand, not just `serve`: a `plugins install` that cannot read
    // something says so through `tracing` like everything else, and `RUST_LOG`
    // is how anyone would think to ask for it.
    // Logs go to stderr: standard output is `otto-agents acp`'s protocol
    // stream.
    otto_foundations::logging::init("info");
    match command {
        Command::Serve(args) => serve(args).await,
        Command::Sessions { url } => cli::list_sessions(&url).await,
        Command::Forget { session, all, url } => {
            cli::forget_sessions(&url, session.as_deref(), all).await
        }
        Command::New { agent, cwd, url } => {
            cli::new_session(&url, agent.as_deref(), cwd.as_deref()).await
        }
        Command::Enter { session, url } => cli::enter(&url, session.as_deref()).await,
        Command::Doctor { config, url } => cli::doctor(&url, config.as_deref()).await,
        Command::HerdrShow { session, url } => otto_agents::herdr::show(&session, &url).await,
        Command::HerdrAsk => otto_agents::herdr_tools::serve_ask().await,
        Command::HerdrPermission => otto_agents::herdr_tools::permission_hook().await,
        Command::Show {
            session,
            follow,
            url,
        } => cli::show_session(&url, session.as_deref(), follow).await,
        Command::Acp {
            agent,
            permissions,
            remote,
            url,
        } => facade::serve(&url, agent.as_deref(), permissions, remote).await,
        Command::Plugins {
            command: PluginsCommand::Install { dir, home, only },
        } => cli::install_plugins(dir.as_deref(), home.as_deref(), only.as_deref()),
        Command::Plugins {
            command: PluginsCommand::Status { dir, home, only },
        } => cli::plugins_status(dir.as_deref(), home.as_deref(), only.as_deref()),
    }
}

async fn serve(args: ServeArgs) -> anyhow::Result<()> {
    let config = match args.echo {
        true => None,
        false => Some(config::load(args.config.as_deref())?),
    };
    let herdr = config.as_ref().is_some_and(|config| {
        args.herdr
            || !args.acp
                && config.backend(otto_agents::herdr::installed()) == config::Backend::Herdr
    });
    let (backend, idle_timeout): (Arc<dyn Backend>, _) = if args.echo {
        (Arc::new(EchoBackend), Some(config::DEFAULT_IDLE_TIMEOUT))
    } else if herdr {
        tracing::info!("sessions run in herdr");
        let config = config.expect("a configuration");
        let backend = otto_agents::herdr::HerdrBackend::new(&config);
        backend.install_integrations();
        (Arc::new(backend), None)
    } else {
        let config = config.expect("a configuration");
        for agent in &config.agents {
            tracing::info!(id = %agent.id, command = %agent.command, permissions = ?agent.permissions, "agent configured");
        }
        let idle_timeout = config.idle_timeout();
        (
            Arc::new(AcpBackend::new(config.agents, config.terminal)),
            idle_timeout,
        )
    };
    // Echo sessions are for trying clients out, and are not kept alongside
    // real ones unless asked.
    let state_dir = match args.state_dir {
        Some(dir) => Some(dir),
        None if args.echo => None,
        // herdr sessions are herdr's: they are kept apart from the ACP
        // service's, which the herdr backend does not have.
        None if herdr => Store::herdr_dir(),
        None => Store::default_dir(),
    };
    let store = state_dir.map(|dir| {
        tracing::info!(dir = %dir.display(), "keeping sessions");
        Store::new(dir)
    });
    let listen = match args.listen {
        Some(listen) => listen,
        None => Listen::default_endpoint()?,
    };
    let server = Server::listen(&listen, backend, Arc::new(Islands::default()), store).await?;
    tracing::info!("listening on {}", server.endpoint()?.url());
    let host = server.host();
    host.set_idle_timeout(idle_timeout);

    // SIGTERM is what `systemctl --user stop` sends, so it is the path that
    // actually runs; without it the last second of state goes unsaved.
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    tokio::select! {
        result = server.run() => result?,
        _ = tokio::signal::ctrl_c() => tracing::info!("shutting down"),
        _ = terminate.recv() => tracing::info!("asked to stop"),
    }
    // What changed since the last periodic save.
    host.save();
    Ok(())
}
