# CLI Command Design for Git Repositories and Worktrees (`sli`)

This document outlines the command-line interface design for `sli`, a `kubectl`-like tool to manage local git repositories and their associated worktrees.

## Conceptual Resources

1. **`repo` (Repository)**: A local git repository registered with `sli`.
2. **`worktree` (Git Worktree)**: A directory linked to a repository containing a checked-out branch.
3. **`branch` (Git Branch)**: A branch inside a repository.

---

## Command Reference

The CLI is structured as: `sli <verb> <resource> [args] [options]`

### 1. `sli get`
Used to view resources and their statuses.

* **`sli get repos`**
  * **Description**: Lists all registered repositories.
  * **Fields**: Name, Path, Current Branch, Status (e.g. Dirty/Clean).

* **`sli get worktrees [<repo_name>]`**
  * **Description**: Lists the worktrees associated with a repository.
  * **Arguments**:
    * `<repo_name>` (Optional): The name of the registered repository. If omitted, defaults to the repository matching the current working directory.
  * **Fields**: Worktree Path, Checked-out Branch, Commit Hash.

* **`sli get branch [<repo_name>]`**
  * **Description**: Lists the local branches for a repository.
  * **Arguments**:
    * `<repo_name>` (Optional): Defaults to the repository matching the current working directory.
  * **Fields**: Branch Name, Active Status (currently checked out in main or a worktree), Tracking Branch.

---

### 2. `sli add`
Used to track/register resources under `sli`.

* **`sli add repo <path> [--name <name>]`**
  * **Description**: Registers an existing local git repository with `sli`.
  * **Arguments**:
    * `<path>`: The file system path to the repository.
  * **Options**:
    * `--name <name>` (Optional): A custom display name for the repository. If not provided, it defaults to the directory name.

---

### 3. `sli remove`
Used to detach/untrack resources from `sli` configuration without modifying files on disk.

* **`sli remove repo <repo_name>`**
  * **Description**: Stops tracking the repository in `sli`'s configuration. **Crucially, this does not delete the repository files on disk.**
  * **Arguments**:
    * `<repo_name>`: The name of the repository to stop tracking.

---

### 4. `sli delete`
Used to delete resources from both the disk and `sli` configuration.

* **`sli delete repo <repo_name> [--force]`**
  * **Description**: Unregisters the repository from `sli` and **deletes the actual directory/files from the disk**.
  * **Arguments**:
    * `<repo_name>`: The name of the repository to delete.
  * **Options**:
    * `--force` / `-f` (Optional): Bypasses confirmation prompts and deletes even if there are uncommitted changes.

* **`sli delete worktree <path> [--force]`**
  * **Description**: Deletes a worktree from the disk and removes its association from the parent git repository (equivalent to `git worktree remove`).
  * **Arguments**:
    * `<path>`: The file system path of the worktree to delete.
  * **Options**:
    * `--force` / `-f` (Optional): Bypasses checks (e.g., if there are modified or untracked files in the worktree).

---

### 5. `sli create`
Used to create new resources.

* **`sli create worktree --repo <repo_name> --path <path> --branch <branch> [--new-branch]`**
  * **Description**: Creates a new git worktree for a registered repository.
  * **Options**:
    * `--repo <repo_name>`: The name of the registered repository.
    * `--path <path>` (Optional): The directory path where the new worktree should be located. Defaults to the current working directory.
    * `--branch <branch>`: The target branch to check out in the worktree.
    * `--new-branch` / `-b`: If specified, creates a new branch with the name specified in `--branch`.
