use super::*;

fn env(home: &str, ptyro_home: Option<&str>) -> Env {
    Env {
        home: Some(PathBuf::from(home)),
        xdg_config_home: None,
        ptyro_home: ptyro_home.map(PathBuf::from),
        exe: PathBuf::from("/x/ptyro"),
        in_session: false,
    }
}

fn class(exe: &str) -> BinaryAction {
    classify_binary(Path::new(exe), &env("/home/me", None), false)
}

#[test]
fn the_binary_is_removed_only_where_it_was_put_by_hand() {
    assert_eq!(class("/home/me/.local/bin/ptyro"), BinaryAction::Remove);
    assert_eq!(class("/usr/local/bin/ptyro"), BinaryAction::Remove);
    assert_eq!(class("/opt/tools/ptyro"), BinaryAction::Remove);
    assert_eq!(class("/home/me/.cargo/bin/ptyro"), BinaryAction::ViaCargo);
    assert_eq!(
        class("/opt/homebrew/Cellar/ptyro/0.0.4/bin/ptyro"),
        BinaryAction::Manual { command: "brew uninstall ptyro".into() }
    );
    assert_eq!(
        class("/usr/local/Cellar/ptyro/0.0.4/bin/ptyro"),
        BinaryAction::Manual { command: "brew uninstall ptyro".into() }
    );
    assert_eq!(
        class("/home/linuxbrew/.linuxbrew/bin/ptyro"),
        BinaryAction::Manual { command: "brew uninstall ptyro".into() }
    );
    assert_eq!(
        class("/home/me/.cargo/registry/src/x/ptyro/ptyro"),
        BinaryAction::Manual { command: "cargo uninstall ptyro".into() }
    );
    assert!(matches!(class("/usr/bin/ptyro"), BinaryAction::Manual { .. }), "a package's file");
    // A build is never removed.
    assert!(matches!(class("/src/ptyro/target/debug/ptyro"), BinaryAction::Keep { .. }));
    assert!(matches!(class("/src/ptyro/target/release/ptyro"), BinaryAction::Keep { .. }));
    // Nor when told not to, nor in a sandbox.
    assert!(matches!(
        classify_binary(Path::new("/home/me/.local/bin/ptyro"), &env("/home/me", None), true),
        BinaryAction::Keep { .. }
    ));
    assert!(matches!(
        classify_binary(
            Path::new("/home/me/.local/bin/ptyro"),
            &env("/home/me", Some("/tmp/h")),
            false
        ),
        BinaryAction::Keep { .. }
    ));
}

#[test]
fn only_the_lines_ptyro_wrote_leave_an_rc_file() {
    let rc = "export PATH=$HOME/bin:$PATH\n\
              \n\
              # ptyro completions (live session and worktree names)\n\
              source <(ptyro completions zsh)\n\
              alias ll='ls -l'\n\
              eval \"$(ptyro shell-init zsh)\"\n\
              if command -v ptyro >/dev/null; then eval \"$(ptyro shell-init zsh)\"; fi\n\
              # my note about ptyro\n\
              ptyro shell-init fish | source\n";
    let (out, gone) = strip_rc(rc);
    assert_eq!(
        out,
        "export PATH=$HOME/bin:$PATH\n\
         alias ll='ls -l'\n\
         if command -v ptyro >/dev/null; then eval \"$(ptyro shell-init zsh)\"; fi\n\
         # my note about ptyro\n"
    );
    assert!(gone.iter().any(|l| l.contains("ptyro completions zsh")));
    assert!(gone.iter().any(|l| l.starts_with("# ptyro completions")));
    assert_eq!(
        gone.iter().filter(|l| l.trim().is_empty()).count(),
        1,
        "the blank line before the comment"
    );
    // What it left but mentions ptyro's commands is pointed out.
    assert_eq!(
        rc_mentions(rc),
        vec![
            r#"if command -v ptyro >/dev/null; then eval "$(ptyro shell-init zsh)"; fi"#.to_owned()
        ]
    );
    // A file ptyro never touched is unchanged, byte for byte (no trailing newline too).
    for text in ["", "plain\n", "no newline at the end", "a\n\n\nb\n"] {
        assert_eq!(strip_rc(text), (text.to_owned(), Vec::new()), "{text:?}");
    }
    // A line at the very top, and the last line without its newline.
    assert_eq!(strip_rc("eval \"$(ptyro shell-init bash)\"").0, "");
    // PowerShell's profile (WIN1).
    let profile = "$env:EDITOR = 'nvim'\nptyro shell-init pwsh | Out-String | Invoke-Expression\nptyro completions powershell | Out-String | Invoke-Expression\n";
    let (kept, gone) = strip_rc(profile);
    assert_eq!(kept, "$env:EDITOR = 'nvim'\n");
    assert_eq!(gone.len(), 2);
    assert_eq!(strip_rc("a\nsource <(ptyro completions bash)").0, "a");
}

// Unix: the layout under test is $HOME and the XDG folders as Unix spells them.
#[cfg(unix)]
#[test]
fn a_plan_never_guesses_where_ptyro_lives() {
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| PathBuf::from("/h"))).unwrap();
    let d = dirs_of(&paths, &Opts::default());
    assert_eq!(
        d.iter().map(|d| (d.name, d.path.display().to_string())).collect::<Vec<_>>(),
        vec![
            ("config", "/h/config".to_owned()),
            ("data", "/h/data".to_owned()),
            ("state", "/h/state".to_owned()),
            ("runtime", "/h/run".to_owned()),
        ]
    );
    let keep = dirs_of(&paths, &Opts { keep_config: true, keep_data: true, ..Opts::default() });
    assert_eq!(
        keep.iter().filter(|d| d.keep).map(|d| d.name).collect::<Vec<_>>(),
        ["config", "data"]
    );
    // State that is the data directory is listed once.
    let same = Paths { state: paths.data.clone(), ..paths.clone() };
    assert_eq!(dirs_of(&same, &Opts::default()).iter().filter(|d| d.path == paths.data).count(), 1);
    // A socket pushed into /tmp by a long path is ptyro's directory too.
    let long =
        Paths::resolve(|k| (k == "PTYRO_HOME").then(|| PathBuf::from("/x".repeat(60)))).unwrap();
    assert!(dirs_of(&long, &Opts::default()).iter().any(|d| d.name == "socket"));
}

#[test]
fn sizes_read_as_people_do_and_links_are_not_followed() {
    assert_eq!(human_bytes(0), "0 B");
    assert_eq!(human_bytes(1023), "1023 B");
    assert_eq!(human_bytes(1536), "1.5 KiB");
    assert_eq!(human_bytes(5 << 20), "5.0 MiB");
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("a"), vec![0u8; 100]).unwrap();
    std::fs::create_dir(d.path().join("sub")).unwrap();
    std::fs::write(d.path().join("sub/b"), vec![0u8; 50]).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/", d.path().join("link")).unwrap();
    assert_eq!(dir_size(d.path()), 150, "a link to / is not walked");
    assert_eq!(dir_size(&d.path().join("missing")), 0);
}

fn plan_with(worktrees: Vec<Worktree>) -> Plan {
    Plan {
        sandbox: None,
        daemon_running: true,
        sessions_live: Some(2),
        dirs: vec![Dir {
            name: "data",
            path: "/home/me/.local/share/ptyro".into(),
            bytes: 3 << 20,
            keep: false,
        }],
        logins: true,
        chats: Some(4096),
        knowledge: Some(8192),
        notes: Some(512),
        kb_notes: None,
        uncommitted_total: worktrees.iter().filter(|w| w.uncommitted > 0).count(),
        worktrees,
        service: None,
        rc: Vec::new(),
        tailscale: None,
        refs: vec![Refs { repo: "/r".into(), archive: 2, taken: 1, other: 0 }],
        purge_refs: false,
        binary: Binary { path: "/home/me/.local/bin/ptyro".into(), action: BinaryAction::Remove },
        kept: vec!["your repositories".into(), "3 snapshot ref(s) under refs/ptyro/".into()],
        command: "ptyro uninstall".into(),
    }
}

#[test]
fn the_plan_says_what_goes_what_is_lost_and_what_stays() {
    let w = Worktree {
        path: "/home/me/.local/share/ptyro/worktrees/app/fix".into(),
        repo: Some("/home/me/app".into()),
        branch: Some("ptyro/fix".into()),
        uncommitted: 3,
        unpushed: 1,
        locked: true,
    };
    let p = plan_with(vec![w]);
    let text = render(&p, &env("/home/me", None));
    for want in [
        "2 running",
        "~/.local/share/ptyro (3.0 MiB)",
        "agent logins",
        "your scratchpad notes",
        "what the knowledge base kept of your work, kb.db (8.0 KiB)",
        "ptyro/fix",
        "3 uncommitted change(s) will be lost",
        "1 commit(s) not pushed",
        "(locked)",
        "~/.local/bin/ptyro",
        "Kept:",
        "3 snapshot ref(s)",
    ] {
        assert!(text.contains(want), "{want:?} in\n{text}");
    }
    // The same, machine-readably, with the lost work counted.
    let j = serde_json::to_value(&p).unwrap();
    assert_eq!(j["uncommitted_total"], 1);
    assert_eq!(j["binary"]["action"], "remove");
    assert_eq!(j["worktrees"][0]["uncommitted"], 3);
    // Not run on a Homebrew install: the command that does it.
    let mut brew = plan_with(Vec::new());
    brew.binary.action = BinaryAction::Manual { command: "brew uninstall ptyro".into() };
    assert!(render(&brew, &env("/home/me", None)).contains("`brew uninstall ptyro`"));
}

// Unix: shell rc files under $HOME and XDG, as Unix spells them.
#[cfg(unix)]
#[test]
fn rc_files_follow_xdg_and_home() {
    let mut e = env("/home/me", None);
    let files = rc_files(&e);
    assert!(files.contains(&PathBuf::from("/home/me/.zshrc")));
    assert!(files.contains(&PathBuf::from("/home/me/.config/fish/config.fish")));
    e.xdg_config_home = Some("/cfg".into());
    assert!(rc_files(&e).contains(&PathBuf::from("/cfg/fish/config.fish")));
    e.home = None;
    assert!(rc_files(&e).is_empty());
}

/// The tools `ptyro setup` installed were on PATH only through `ptyro shell-init`'s line: taking
/// that line out puts a plain PATH line for them in its place (BOOT1), once.
#[test]
fn the_shell_init_line_leaves_a_path_line_for_setups_tools() {
    let tools = [PathBuf::from("/h/ptyro-tools/node/bin")];
    let rc = "export A=1\n\n# ptyro shell integration, and the tools ptyro setup installed\neval \"$(ptyro shell-init bash)\"\n";
    let (text, gone, adds) = rewrite_rc(Path::new("/h/.bashrc"), rc, &tools);
    assert_eq!(gone.iter().filter(|l| !l.trim().is_empty()).count(), 2);
    assert!(!text.contains("ptyro shell-init"));
    assert!(text.starts_with("export A=1\n"));
    assert!(text.contains("PATH='/h/ptyro-tools/node/bin':\"$PATH\""), "{text}");
    assert_eq!(adds.len(), 2, "the comment and one line: {adds:?}");
    // Run again (uninstall twice): nothing more to take out or add.
    let (again, gone2, adds2) = rewrite_rc(Path::new("/h/.bashrc"), &text, &tools);
    assert_eq!((again.as_str(), gone2.len(), adds2.len()), (text.as_str(), 0, 0));
    // fish gets fish's form; no tools folder, or only completions removed: nothing added.
    let (fish, _, _) = rewrite_rc(
        Path::new("/h/.config/fish/config.fish"),
        "ptyro shell-init fish | source\n",
        &tools,
    );
    assert!(fish.contains("contains -- '/h/ptyro-tools/node/bin' $PATH"), "{fish}");
    assert!(
        rewrite_rc(Path::new("/h/.zshrc"), "eval \"$(ptyro shell-init zsh)\"\n", &[]).2.is_empty()
    );
    assert!(
        rewrite_rc(Path::new("/h/.zshrc"), "source <(ptyro completions zsh)\n", &tools)
            .2
            .is_empty()
    );
    // The plan says so.
    let mut p = plan_with(Vec::new());
    p.rc.push(RcEdit {
        file: "/home/me/.bashrc".into(),
        lines: gone,
        mentions: Vec::new(),
        adds: adds.clone(),
    });
    let shown = render(&p, &env("/home/me", None));
    assert!(shown.contains("so the tools ptyro setup installed stay on PATH"), "{shown}");
    assert!(shown.contains(adds[1].trim()), "{shown}");
}

/// SPEC §25.12: notes are your writing. They are named in the plan and left where they are,
/// unless `--delete-notes`.
#[test]
fn notes_stay_where_they_are_unless_told() {
    let notes = |delete| Notes {
        path: "/home/me/.local/share/ptyro/kb/notes".into(),
        count: 3,
        bytes: 2048,
        delete,
    };
    let mut p = plan_with(Vec::new());
    p.kb_notes = Some(notes(true));
    let text = render(&p, &env("/home/me", None));
    assert!(
        text.contains(
            "your notes    3 notes you and your agents wrote, ~/.local/share/ptyro/kb/notes (2.0 KiB)"
        ),
        "{text}"
    );
    p.kb_notes = Some(notes(false));
    assert!(!render(&p, &env("/home/me", None)).contains("your notes    "));
    assert_eq!(serde_json::to_value(&p).unwrap()["kb_notes"]["count"], 3);

    // Everything else in the data directory goes; the notes and the folders above them stay.
    let t = tempfile::tempdir().unwrap();
    let data = t.path().join("data");
    let keep = data.join("kb").join("notes");
    std::fs::create_dir_all(keep.join("work/_global/_old")).unwrap();
    std::fs::write(keep.join("work/_global/a.md"), "a").unwrap();
    std::fs::write(keep.join("work/_global/_old/b.md"), "b").unwrap();
    std::fs::write(keep.join("work/_global/c.txt"), "c").unwrap();
    std::fs::write(data.join("kb.db"), "x").unwrap();
    std::fs::write(data.join("kb").join("other"), "x").unwrap();
    std::fs::create_dir_all(data.join("profiles/work")).unwrap();
    assert_eq!(count_notes(&keep), 2);
    assert_eq!(count_notes(&data.join("nothing")), 0);
    remove_tree_but(&data, &keep).unwrap();
    assert!(
        keep.join("work/_global/a.md").exists() && keep.join("work/_global/_old/b.md").exists()
    );
    let left = |d: &std::path::Path| std::fs::read_dir(d).unwrap().count();
    assert_eq!((left(&data), left(&data.join("kb"))), (1, 1));
}
