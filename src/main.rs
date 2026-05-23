use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args_os();
    let _program = args.next();

    match args
        .next()
        .and_then(|arg| arg.into_string().ok())
        .as_deref()
    {
        Some("list") | Some("ls") => git(&["worktree", "list"]),
        Some("new") => {
            let name = required_arg(args.next(), "missing worktree name")?;
            create_named_worktree(&name)
        }
        Some("add") => {
            let path = required_arg(args.next(), "missing worktree path")?;
            let branch = args.next();
            add_worktree(&path, branch)
        }
        Some("remove") | Some("rm") => {
            let path = required_arg(args.next(), "missing worktree path")?;
            git_os(&[OsString::from("worktree"), OsString::from("remove"), path])
        }
        Some("prune") => git(&["worktree", "prune"]),
        Some("help") | Some("--help") | Some("-h") | None => {
            print_help();
            Ok(())
        }
        Some(command) => Err(format!("unknown command `{command}`. Try `sli help`.")),
    }
}

fn create_named_worktree(name: &OsString) -> Result<(), String> {
    let root = git_output(&["rev-parse", "--show-toplevel"])?;
    let repo_name = Path::new(root.trim())
        .file_name()
        .ok_or_else(|| "could not detect repository name".to_string())?;

    let mut path = PathBuf::from(root.trim());
    path.pop();
    path.push(format!(
        "{}.{}",
        repo_name.to_string_lossy(),
        name.to_string_lossy()
    ));

    git_os(&[
        OsString::from("worktree"),
        OsString::from("add"),
        OsString::from("-b"),
        name.clone(),
        path.into_os_string(),
    ])
}

fn add_worktree(path: &OsString, branch: Option<OsString>) -> Result<(), String> {
    let mut args = vec![
        OsString::from("worktree"),
        OsString::from("add"),
        path.clone(),
    ];
    if let Some(branch) = branch {
        args.push(branch);
    }
    git_os(&args)
}

fn required_arg(arg: Option<OsString>, message: &str) -> Result<OsString, String> {
    arg.ok_or_else(|| message.to_string())
}

fn git(args: &[&str]) -> Result<(), String> {
    let status = Command::new("git")
        .args(args)
        .status()
        .map_err(|err| format!("failed to run git: {err}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("git exited with status {status}"))
    }
}

fn git_os(args: &[OsString]) -> Result<(), String> {
    let status = Command::new("git")
        .args(args)
        .status()
        .map_err(|err| format!("failed to run git: {err}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("git exited with status {status}"))
    }
}

fn git_output(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|err| format!("failed to run git: {err}"))?;

    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|err| format!("git output was not UTF-8: {err}"))
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

fn print_help() {
    println!(
        "sli - small git worktree helper\n\n\
Usage:\n\
  sli list | ls                 List worktrees\n\
  sli new <name>                Create ../<repo>.<name> on new branch <name>\n\
  sli add <path> [branch]       Add a worktree at path, optionally from branch\n\
  sli remove <path> | rm <path> Remove a worktree\n\
  sli prune                     Prune stale worktree metadata\n\
  sli help                      Show this help\n"
    );
}
