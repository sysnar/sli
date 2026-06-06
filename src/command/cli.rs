use anyhow::Result;
use clap::{Parser, Subcommand};
use crate::command::{add_repo, get_repos};

#[derive(Parser)]
#[command(name = "sli")]
#[command(about = "A CLI tool for managing local git repositories and worktrees", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Get information about resources
    Get {
        #[command(subcommand)]
        resource: GetResources,
    },
    /// Add a resource to sli
    Add {
        #[command(subcommand)]
        resource: AddResources,
    },
}

#[derive(Subcommand)]
pub enum GetResources {
    /// Get all registered repositories
    Repos,
}

#[derive(Subcommand)]
pub enum AddResources {
    /// Track an existing repository
    Repo(add_repo::AddRepoArgs),
}

pub fn run() -> Result<()> {
    let cli = <Cli as clap::Parser>::parse();

    match cli.command {
        Commands::Get { resource } => match resource {
            GetResources::Repos => get_repos::run()?,
        },
        Commands::Add { resource } => match resource {
            AddResources::Repo(args) => add_repo::run(args)?,
        },
    }

    Ok(())
}
