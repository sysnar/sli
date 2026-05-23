# sli

A small Git worktree manager CLI written in Rust.

## Commands

```bash
sli list                 # list worktrees
sli new <name>           # create ../<repo>.<name> on a new branch
sli add <path> [branch]  # add a worktree manually
sli remove <path>        # remove a worktree
sli prune                # prune stale worktree metadata
```

## Example

Inside a Git repository:

```bash
sli new login
```

If the repo folder is `project`, this creates:

```text
../project.login
```

on a new branch named `login`.

## Build

```bash
cargo build --release
```

## Run locally

```bash
cargo run -- help
```
