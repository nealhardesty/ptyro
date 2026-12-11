# Synthetic transcripts for copy mode's conversation reader

Hand-written, made-up lines (no real session's content) for `ptyro_agents::history`, covering what
the real, sanitized fixtures (`claude-2.1.329/`, `codex-0.167.1/`, `agy-1.5.26/`) don't. Their
shapes follow the real files: SPEC §20.8 and the field shapes of Claude Code 2.1.x transcripts and
Codex rollouts read on the owner's Mac (types and keys only).

- `claude.jsonl` (Claude Code): two `text` blocks of one message (joined), a `thinking` block (never
  shown), `Read` with `toolUseResult.file.numLines`, `Edit` with a two-hunk
  `toolUseResult.structuredPatch`, `Edit` with no patch (the diff from its input), `MultiEdit`,
  `Write` of a new file (`structuredPatch: []`), an `Edit` refused with `is_error`, a `Bash` with an
  empty result, an MCP tool whose result is an image block, two parallel calls answered in one
  `user` line, `ToolSearch` (left out), a user's `!` command (`<bash-input>`, then
  `<bash-stdout>…<bash-stderr>…`), a side-chain line, an `isApiErrorMessage` line, an `isMeta`
  caveat, a pasted image beside the user's words, a slash command with arguments, and a call whose
  result never came.
- `codex-calls.jsonl` (an older Codex, no `item_completed` events): a `user` message without
  `content_item_kinds` and an `<environment_context>` one, a `reasoning` item (never shown),
  `function_call` `shell` calls paired with `function_call_output`s holding `{output, metadata:
  {exit_code}}` (one non-zero), and a `custom_tool_call` `apply_patch` over two files.
- `codex-items.jsonl` (Codex 0.167-style `item_completed` events): a `function_call` before the
  first item (dropped once an item says what ran), a `CommandExecution` with `exit_code` 101, a
  `FileChange` `update` with a `unified_diff`, one deleting a file and adding another, a failed
  `McpToolCall` (`status: failed`, `error.message`) and a completed one. The `update` change's
  `unified_diff` field is from Codex's source, not seen in a rollout here.
- `agy.jsonl` (Antigravity): a `PLANNER_RESPONSE` with two calls (`view_file`, `run_command`)
  answered by the next two `GENERIC` steps in order, a non-zero "Command exited with code 2.", a
  `GENERIC` step with no call waiting, and an `ERROR` step with an `error` and no content.
