//! What the knowledge base reads of a repository (SPEC §25.6.3): which files a checkout
//! holds, and its main branch's commits.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::{Git, Result};

/// One commit, as `git log` tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub sha: String,
    /// When it was committed.
    pub at_ms: u64,
    pub subject: String,
    pub body: String,
    /// The files it changed, as paths in the repository.
    pub files: Vec<String>,
}

/// Between two commits, and between a commit's fields: bytes no message holds.
const RECORD: char = '\x1e';
const FIELD: char = '\x1f';

impl Git {
    /// The files under `dir` that git knows or would add: tracked, and untracked that
    /// nothing ignores (`ls-files -co --exclude-standard`). Paths inside `dir`, with `/`.
    pub fn ls_files(&self, dir: &Path) -> Result<Vec<String>> {
        let out = self.run(dir, &["ls-files", "-co", "--exclude-standard", "-z"])?;
        Ok(out.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect())
    }

    /// The branch whose history is the repository's: its default branch when that is a
    /// commit here, else whatever is checked out. `None`: a repository with no commit.
    pub fn history_tip(&self, dir: &Path) -> Option<(String, String)> {
        let branch = self.default_branch(dir).filter(|b| self.rev(dir, b).is_some());
        let name = branch.unwrap_or_else(|| "HEAD".into());
        let sha = self.rev(dir, &name)?;
        Some((name, sha))
    }

    /// The commits of `tip`'s history, newest first, at most `max`: all of them, or only
    /// those `since` (a commit) doesn't have. Merges are left out (they say nothing of their
    /// own). `here`: only commits that changed something under `dir` (a folder inside a
    /// repository).
    pub fn log(
        &self,
        dir: &Path,
        tip: &str,
        since: Option<&str>,
        max: usize,
        here: bool,
    ) -> Result<Vec<Commit>> {
        self.check_rev_arg("a commit", tip)?;
        let range = match since {
            Some(s) => {
                self.check_rev_arg("a commit", s)?;
                format!("{s}..{tip}")
            }
            None => tip.to_owned(),
        };
        let n = format!("-n{max}");
        let format = format!("--format={RECORD}%H{FIELD}%ct{FIELD}%s{FIELD}%b{FIELD}");
        let mut args = vec![
            "-c",
            "core.quotePath=false",
            "log",
            "--no-merges",
            "--name-only",
            n.as_str(),
            format.as_str(),
            range.as_str(),
        ];
        if here {
            args.extend(["--", "."]);
        }
        Ok(parse_log(&self.run(dir, &args)?))
    }
}

impl Git {
    /// When each file under `dir` was last changed by a commit of what is checked out: its
    /// path inside `dir` (with `/`) → the commit's time, from the newest `max` commits that
    /// changed something there (SPEC §25.6.3, KB6.6). A file none of them touched is not in
    /// it. Empty for a repository with no commit. In a shallow clone, the oldest commits it
    /// has (its boundary) date nothing: such a commit holds every file it had, changed or
    /// not.
    pub fn file_dates(&self, dir: &Path, max: usize) -> HashMap<String, u64> {
        let n = format!("-n{max}");
        let format = format!("--format={RECORD}%H %ct");
        let args = [
            "-c",
            "core.quotePath=false",
            "log",
            "--no-merges",
            "--relative",
            "--name-only",
            n.as_str(),
            format.as_str(),
            "HEAD",
            "--",
            ".",
        ];
        let Ok(out) = self.run(dir, &args) else { return HashMap::new() };
        parse_dates(&out, &self.shallow_boundary(dir))
    }

    /// The commits a shallow clone's history stops at (none in a whole one).
    pub fn shallow_boundary(&self, dir: &Path) -> HashSet<String> {
        let shallow = self
            .run(dir, &["rev-parse", "--is-shallow-repository"])
            .is_ok_and(|o| o.trim() == "true");
        if !shallow {
            return HashSet::new();
        }
        let Ok(file) =
            self.run(dir, &["rev-parse", "--path-format=absolute", "--git-path", "shallow"])
        else {
            return HashSet::new();
        };
        std::fs::read_to_string(file.trim())
            .map(|t| crate::lines(&t).map(|l| l.trim().to_owned()).collect())
            .unwrap_or_default()
    }

    /// The files under `dir` whose text is not what the checked-out commit has: changed,
    /// staged or not (paths inside `dir`). Empty where nothing is committed.
    pub fn changed_files(&self, dir: &Path) -> HashSet<String> {
        let args =
            ["-c", "core.quotePath=false", "diff", "--name-only", "--relative", "-z", "HEAD"];
        let Ok(out) = self.run(dir, &args) else { return HashSet::new() };
        out.split('\0').filter(|p| !p.is_empty()).map(str::to_owned).collect()
    }
}

/// [`Git::file_dates`]' output: newest first, so a path's first commit is its last change.
/// The commits of `boundary` date nothing.
pub fn parse_dates(out: &str, boundary: &HashSet<String>) -> HashMap<String, u64> {
    let mut dates = HashMap::new();
    for record in out.split(RECORD) {
        let mut lines = crate::lines(record);
        let Some((sha, at)) = lines.next().and_then(|l| l.trim().split_once(' ')) else {
            continue;
        };
        let Ok(at) = at.parse::<u64>() else { continue };
        if boundary.contains(sha) {
            continue;
        }
        for f in lines.map(str::trim).filter(|f| !f.is_empty()) {
            dates.entry(f.to_owned()).or_insert(at.saturating_mul(1000));
        }
    }
    dates
}

/// `git log`'s output in [`Git::log`]'s format. Whatever the text, it gives commits or
/// nothing: a record that is not one is passed over.
pub fn parse_log(out: &str) -> Vec<Commit> {
    out.split(RECORD)
        .filter_map(|record| {
            let mut fields = record.splitn(5, FIELD);
            let sha = fields.next()?.trim();
            let at = fields.next()?.trim().parse::<u64>().ok()?;
            let (subject, body, files) = (fields.next()?, fields.next()?, fields.next()?);
            if sha.len() < 7 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            Some(Commit {
                sha: sha.to_owned(),
                at_ms: at.saturating_mul(1000),
                subject: subject.trim().to_owned(),
                body: body.trim().to_owned(),
                files: crate::lines(files).map(|f| f.trim().to_owned()).collect(),
            })
        })
        .collect()
}
