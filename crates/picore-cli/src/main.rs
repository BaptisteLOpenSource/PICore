mod commands;
mod mcp;
mod output;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use output::fail;

#[derive(Parser)]
#[command(name = "picore", version)]
struct Cli {
    #[arg(long, global = true)]
    json: bool,
    #[arg(long, global = true)]
    quiet: bool,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
pub enum Cmd {
    Root {
        #[command(subcommand)]
        action: RootCmd,
    },
    Index,
    List,
    Gui,
    /// Update picore to the latest release
    Update,
    /// Read-only MCP server over stdio
    Mcp,
    #[command(visible_alias = "o")]
    Open {
        name: String,
    },
    /// Print the directory of a Project or Worktree
    Path {
        query: String,
    },
    /// Print the canonical branch and Worktree path for an issue (writes nothing)
    WtName {
        issue: u32,
        /// Project query, default: current directory
        project: Option<String>,
    },
    /// Name, path, branch, tags and GitHub metadata of a Project or Worktree
    Info {
        query: String,
    },
    /// Print shell function `pcd` (cd to a Project or Worktree)
    Init {
        shell: InitShell,
    },
    Status {
        name: Option<String>,
        #[arg(long)]
        remote: bool,
        /// List changed files under each Worktree
        #[arg(long)]
        files: bool,
    },
    /// Fast-forward a Project's checked-out branch from its remote (never merges)
    Pull {
        name: String,
    },
    Worktrees {
        name: Option<String>,
        /// List ignored files left in each linked Worktree
        #[arg(long)]
        ignored: bool,
    },
    Prune {
        target: Option<String>,
        #[arg(long)]
        yes: bool,
        #[arg(long)]
        force: bool,
        /// List ignored files removed with each Worktree
        #[arg(long)]
        ignored: bool,
    },
    #[command(hide = true)]
    Completions {
        shell: clap_complete::Shell,
    },
    #[command(hide = true)]
    Man,
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum InitShell {
    Fish,
    Zsh,
    Bash,
}

#[derive(Subcommand)]
pub enum RootCmd {
    Add { path: PathBuf },
    Remove { path: PathBuf },
    List,
}

fn main() -> ExitCode {
    #[cfg(unix)]
    {
        // Rust ignores SIGPIPE by default, so restore it: pipes end us quietly.
        unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    }
    let cli = Cli::parse();
    let Cmd::Mcp = cli.command else {
        return commands::run(cli.json, cli.quiet, &cli.command);
    };
    mcp::run().unwrap_or_else(|e| fail(cli.json, "error", &e.to_string(), &[]))
}
