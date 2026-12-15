//! `ptyro fake-gh`: enough of the GitHub CLI for starting work from an issue or a pull request,
//! and for reading a GitHub account (§25.6.6), to be tested without GitHub. A test puts a `gh`
//! wrapper on the daemon's PATH that runs this, with `PTYRO_FAKE_GH` naming a state directory:
//!
//! | file | role |
//! |---|---|
//! | `calls.log` | every invocation, one per line (written) |
//! | `pr.json` | the PR (`gh pr view`) |
//! | `issue.json` | `gh issue view` |
//! | `accounts/<owner>.json` | `gh api graphql` (an account's repositories): an array of GraphQL `Repository` nodes, printed one a line as `--jq '…nodes[]'` does |
//! | `list-fails` | when present, `gh api graphql` prints it and fails |
//! | `remotes/<owner>/<repo>.git` | what `gh repo clone OWNER/REPO DIR -- ARGS…` clones (git, with ARGS; `origin` then says github.com, as gh leaves it) |
//! | `fail-<repo>` | `gh repo clone` of that repository prints it and fails |
//! | `stall-<repo>` | `gh repo clone` of that repository writes nothing and never ends |
//! | `slow-<repo>` | `gh repo clone` of that repository says it is at work for that many milliseconds first (`started-<repo>` is made when it starts) |

use std::io::Write;
use std::path::{Path, PathBuf};

fn read(dir: &Path, f: &str) -> Option<String> {
    std::fs::read_to_string(dir.join(f)).ok()
}

pub fn main(args: &[String]) -> i32 {
    let Some(dir) = std::env::var_os("PTYRO_FAKE_GH").map(PathBuf::from) else {
        eprintln!("fake-gh: PTYRO_FAKE_GH is not set");
        return 2;
    };
    if let Ok(mut f) =
        std::fs::OpenOptions::new().create(true).append(true).open(dir.join("calls.log"))
    {
        let _ = writeln!(f, "{}", args.join(" "));
    }
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let (file, missing) = match a.as_slice() {
        ["pr", "view", ..] => ("pr.json", "no pull requests found"),
        ["issue", "view", ..] => ("issue.json", "could not find issue"),
        ["api", "graphql", ..] => return list(&dir, &a),
        ["repo", "clone", repo, dest, rest @ ..] => return clone(&dir, repo, dest, rest),
        _ => {
            eprintln!("fake-gh: unsupported: {}", args.join(" "));
            return 2;
        }
    };
    match read(&dir, file) {
        Some(t) => {
            println!("{t}");
            0
        }
        None => {
            eprintln!("{missing}");
            1
        }
    }
}

/// `gh api graphql -F owner=X …`: the account's repositories, one a line.
fn list(dir: &Path, a: &[&str]) -> i32 {
    if let Some(said) = read(dir, "list-fails") {
        eprintln!("{}", said.trim());
        return 1;
    }
    let owner = a.iter().find_map(|x| x.strip_prefix("owner=")).unwrap_or_default();
    let Some(text) = read(dir, &format!("accounts/{owner}.json")) else {
        eprintln!("GraphQL: Could not resolve to a RepositoryOwner with the login of '{owner}'.");
        return 1;
    };
    let Ok(serde_json::Value::Array(nodes)) = serde_json::from_str(&text) else {
        eprintln!("fake-gh: accounts/{owner}.json is not an array");
        return 2;
    };
    for n in nodes {
        println!("{n}");
    }
    0
}

/// `gh repo clone OWNER/REPO DIR [-- GIT ARGS…]`: git clones `remotes/OWNER/REPO.git`.
fn clone(dir: &Path, repo: &str, dest: &str, rest: &[&str]) -> i32 {
    let name = repo.rsplit('/').next().unwrap_or(repo);
    if dir.join(format!("stall-{name}")).exists() {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    }
    if let Some(said) = read(dir, &format!("fail-{name}")) {
        eprintln!("{}", said.trim());
        return 1;
    }
    if let Some(ms) = read(dir, &format!("slow-{name}")).and_then(|t| t.trim().parse::<u64>().ok())
    {
        let _ = std::fs::write(dir.join(format!("started-{name}")), "");
        let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        while std::time::Instant::now() < until {
            eprintln!("Receiving objects: …");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    let remote = dir.join("remotes").join(format!("{repo}.git"));
    if !remote.exists() {
        eprintln!(
            "GraphQL: Could not resolve to a Repository with the name '{repo}'. (repository)"
        );
        return 1;
    }
    let args: Vec<&str> = rest.iter().copied().skip_while(|x| *x == "--").collect();
    let url = format!("file://{}", remote.display());
    match std::process::Command::new("git").arg("clone").args(&args).arg(&url).arg(dest).status() {
        // As `gh repo clone` leaves it: `origin` is the repository on GitHub.
        Ok(s) if s.success() => {
            let origin = format!("https://github.com/{repo}.git");
            let set = std::process::Command::new("git")
                .args(["-C", dest, "remote", "set-url", "origin", &origin])
                .status();
            i32::from(!set.is_ok_and(|s| s.success()))
        }
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("fake-gh: git: {e}");
            1
        }
    }
}
