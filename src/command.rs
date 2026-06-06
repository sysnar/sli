pub mod config;

use clap::{Parser, Subcommand};
use config::{Config, Repository};
use std::fs;
use std::io;
use std::path::PathBuf;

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
    Repo {
        /// The path to the repository
        path: PathBuf,

        /// Custom name for the repository (defaults to the directory name)
        #[arg(long)]
        name: Option<String>,
    },
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Get { resource } => match resource {
            GetResources::Repos => {
                let config = Config::load()?;
                if config.repositories.is_empty() {
                    println!("No repositories tracked yet. Use 'sli add repo <path>' to start tracking repositories.");
                    return Ok(());
                }

                println!("Repositories:");
                for repo in config.repositories {
                    println!("  - {}", repo.name);
                }
            }
        },
        Commands::Add { resource } => match resource {
            AddResources::Repo { path, name } => {
                let absolute_path = fs::canonicalize(&path)
                    .map_err(|e| io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("Failed to resolve path '{}': {}", path.to_string_lossy(), e)
                    ))?;

                if !absolute_path.is_dir() {
                    return Err(format!("Path '{}' is not a directory", absolute_path.to_string_lossy()).into());
                }

                // Check if it's a git repository
                let git_dir = absolute_path.join(".git");
                if !git_dir.exists() {
                    return Err(format!(
                        "Path '{}' is not a git repository (missing .git directory)",
                        absolute_path.to_string_lossy()
                    ).into());
                }

                // Resolve name
                let repo_name = match name {
                    Some(n) => n,
                    None => {
                        absolute_path
                            .file_name()
                            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Could not determine repository name from path"))?
                            .to_string_lossy()
                            .into_owned()
                    }
                };

                let mut config = Config::load()?;

                // Check for duplicates
                if config.repositories.iter().any(|r| r.name == repo_name) {
                    return Err(format!("Repository with name '{}' is already registered", repo_name).into());
                }
                if config.repositories.iter().any(|r| r.path == absolute_path) {
                    return Err(format!("Repository at path '{}' is already registered", absolute_path.to_string_lossy()).into());
                }

                let new_repo = Repository {
                    name: repo_name.clone(),
                    path: absolute_path.clone(),
                };

                config.repositories.push(new_repo);
                config.save()?;

                println!("Added repository '{}' at '{}'", repo_name, absolute_path.to_string_lossy());
            }
        },
    }

    Ok(())
}
