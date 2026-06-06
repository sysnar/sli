use crate::config::Config;
use anyhow::Result;

/// Runs the `sli get repos` command to list all tracked repository names.
pub fn run() -> Result<()> {
    let config = Config::load()?;
    if config.repositories.is_empty() {
        println!("No repositories tracked yet. Use 'sli add repo <path>' to start tracking repositories.");
        return Ok(());
    }

    println!("Repositories:");
    for repo in config.repositories {
        println!("  - {}", repo.name);
    }
    Ok(())
}
