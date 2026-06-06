use crate::config::{Config, Repository};
use anyhow::{Context, Result, bail};
use std::fs;
use std::path::PathBuf;

#[derive(clap::Args, Debug)]
pub struct AddRepoArgs {
    /// The path to the repository
    pub path: PathBuf,

    /// Custom name for the repository (defaults to the directory name)
    #[arg(long)]
    pub name: Option<String>,
}

/// Runs the `sli add repo <path>` command to register a new repository.
pub fn run(args: AddRepoArgs) -> Result<()> {
    let absolute_path = fs::canonicalize(&args.path)
        .with_context(|| format!("Failed to resolve path '{}'", args.path.to_string_lossy()))?;

    if !absolute_path.is_dir() {
        bail!("Path '{}' is not a directory", absolute_path.to_string_lossy());
    }

    // Check if it's a git repository
    let git_dir = absolute_path.join(".git");
    if !git_dir.exists() {
        bail!(
            "Path '{}' is not a git repository (missing .git directory)",
            absolute_path.to_string_lossy()
        );
    }

    // Resolve name
    let repo_name = match args.name {
        Some(n) => n,
        None => {
            absolute_path
                .file_name()
                .context("Could not determine repository name from path")?
                .to_string_lossy()
                .into_owned()
        }
    };

    let mut config = Config::load()?;

    // Check for duplicates
    if config.repositories.iter().any(|r| r.name == repo_name) {
        bail!("Repository with name '{}' is already registered", repo_name);
    }
    if config.repositories.iter().any(|r| r.path == absolute_path) {
        bail!("Repository at path '{}' is already registered", absolute_path.to_string_lossy());
    }

    let new_repo = Repository {
        name: repo_name.clone(),
        path: absolute_path.clone(),
    };

    config.repositories.push(new_repo);
    config.save()?;

    println!("Added repository '{}' at '{}'", repo_name, absolute_path.to_string_lossy());
    Ok(())
}
