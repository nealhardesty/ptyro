//! Which sessions want attention, and answering one from peek.

use super::*;

impl App {
    // ── attention, peek (SPEC §9.4–§9.6, M4.5) ──────────────────────────────

    /// Sessions wanting attention, most urgent first (blocked > errored > done > idle >
    /// exited, oldest first); only this workspace's unless `everywhere`.
    pub fn attention_order(&self, everywhere: bool) -> Vec<SessionId> {
        let here = self.ordered();
        let mut v: Vec<(&SessionInfo, AttentionKind, u64)> = self
            .sessions
            .iter()
            .filter(|s| everywhere || here.contains(&s.id))
            .filter_map(|s| s.attention.as_ref().map(|a| (s, a.kind, a.since_ms)))
            .collect();
        v.sort_by_key(|(_, k, t)| (*k, *t));
        v.into_iter().map(|(s, _, _)| s.id).collect()
    }

    /// `a`: the next session that wants you (`attention.scope`).
    pub(super) fn next_attention(&mut self) {
        use ptyro_core::config::AttentionScope;
        let scope = self.config.attention.scope;
        let mut target = self.attention_order(scope == AttentionScope::Global).first().copied();
        if target.is_none() && scope == AttentionScope::CurrentFirst {
            target = self.attention_order(true).first().copied();
        }
        let Some(id) = target else {
            self.toast("nothing needs you");
            return;
        };
        if let Some(s) = self.session(id).cloned() {
            let ws = self.home_of(&s);
            if ws != self.workspace {
                self.toast(format!("→ {ws}"));
            }
        }
        self.pick(id);
    }

    /// Attention counts of other workspaces, for status-bar badges (`me ⚠1`).
    pub fn other_workspace_attention(&self) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        for w in &self.workspaces {
            if w.name == self.workspace {
                continue;
            }
            let n = self
                .sessions
                .iter()
                .filter(|s| s.attention.is_some() && self.home_of(s) == w.name)
                .count();
            if n > 0 {
                out.push((w.name.clone(), n));
            }
        }
        out
    }

    pub(crate) fn open_peek(&mut self, id: SessionId) {
        self.overlay =
            Some(Overlay::Peek { session: id, screen: String::new(), reply: String::new() });
        self.request(
            Pending::Peek(id),
            Request::ReadScreen { addr: id.full(), format: ptyro_protocol::ScreenFormat::Plain },
        );
    }

    pub(super) fn peek_key(
        &mut self,
        key: KeyEvent,
        session: SessionId,
        screen: String,
        mut reply: String,
    ) {
        // y/a/n answer a permission prompt only: a question wants a typed reply, and "no, use
        // sqlite" must not start by answering "deny".
        let blocked = self.session(session).and_then(|s| s.status.as_ref()).is_some_and(|r| {
            r.status == AgentStatus::Blocked && r.kind.as_deref() == Some("permission")
        });
        let ctrl = key.mods.has(Mods::CTRL);
        match key.code {
            KeyCode::Esc => return,
            _ if is_newline_key(&key) => reply.push('\n'),
            // With nothing typed, y/a/n answer a permission prompt.
            KeyCode::Char { c: c @ ('y' | 'a' | 'n') } if reply.is_empty() && blocked && !ctrl => {
                let decision = match c {
                    'y' => "allow",
                    'a' => "always",
                    _ => "deny",
                };
                self.request(
                    Pending::Done(format!("answered {decision}")),
                    Request::Answer {
                        addr: session.full(),
                        decision: decision.into(),
                        expect: None,
                    },
                );
                return;
            }
            KeyCode::Enter if reply.is_empty() => {
                self.show(session, None);
                return;
            }
            KeyCode::Enter => {
                self.request(
                    Pending::Done("sent".into()),
                    Request::SendText {
                        addr: session.full(),
                        text: reply,
                        enter: true,
                        wait_ready_ms: None,
                        once: None,
                    },
                );
                self.request(
                    Pending::Done(String::new()),
                    Request::ClearAttention { addr: session.full() },
                );
                return;
            }
            KeyCode::Backspace => {
                reply.pop();
            }
            KeyCode::Char { c: 'u' } if ctrl => reply.clear(),
            KeyCode::Char { c } if !ctrl => reply.push(c),
            _ => {}
        }
        self.overlay = Some(Overlay::Peek { session, screen, reply });
    }

    /// The focused session's profile usage, for the status bar.
    pub fn usage_for(&self, profile: &str) -> Vec<&Usage> {
        let mut v: Vec<&Usage> = self.usage.values().filter(|u| u.profile == profile).collect();
        v.sort_by(|a, b| a.agent.cmp(&b.agent));
        v
    }

    /// Status counts for the bar: (live, working, blocked).
    pub fn counts(&self) -> (usize, usize, usize) {
        let live = self.sessions.iter().filter(|s| s.state.is_live()).count();
        let status = |want: AgentStatus| {
            self.sessions
                .iter()
                .filter(|s| {
                    s.state.is_live() && s.status.as_ref().is_some_and(|r| r.status == want)
                })
                .count()
        };
        (live, status(AgentStatus::Working), status(AgentStatus::Blocked))
    }

    pub fn is_controller(&self, id: SessionId) -> bool {
        self.controller.get(&id).copied().unwrap_or(true)
    }

    pub fn exit_state(&self, id: SessionId) -> Option<ProcessState> {
        self.session(id).filter(|s| !s.state.is_live()).map(|s| s.state.clone())
    }
}
