# Antigravity CLI (`agy`) 1.5.26, captured 2026-12-08

What a real, signed-in `agy` 1.5.26 sent on macOS. Paths become `/home/u`, the account `user@example.com`.

- `hooks/*.json`: hook stdin. They come from a ptyro-style plugin folder (`~/.gemini/config/plugins/<name>/hooks.json`).
  - `PreToolUse.json` and `PostToolUse.json` (`run_command`) are copied field for field from two runs of the same
    prompt. The other files are verbatim.
- `transcript_full.jsonl`: `brain/<conversation>/.system_generated/logs/transcript_full.jsonl` of the
  permission run.
- `usage.json`: `agy usage --json` while signed in. Signed out, it exits 1 and prints
  "Please sign in to view account usage…".

OSC 7501 reports seen in the same session (`AGY_CLI_OSC7501=on`; the `msg` is base64, shown decoded here):

    state=blocked:kind=auth:app=antigravity:msg=«Sign in required»
    state=idle:app=antigravity
    state=working:app=antigravity
    state=blocked:kind=permission:app=antigravity:msg=«Approve Bash: curl -s -o /dev/null …»
    state=done:app=antigravity:msg=«The command exited with code `0` and produced the following output:»
