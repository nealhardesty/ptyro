ptyro screenshots for the marketing site (captured 2026-12-16, ptyro 0.0.109 dev build).
ALL agents in these shots are scripted fakes (`ptyro fake-agent`) running in an isolated
PTYRO_HOME with demo repos (api, blog, walrus, infra, dotfiles). No real agents, accounts or data.
TUI/CLI shots: the real ptyro output captured from a pty (150x38 / 118 cols), rendered to HTML
with a window frame and screenshotted at 2x. Web shots: real web app in headless Chrome, dark
scheme; the session cards' project/worktree text was patched in the DOM (the app showed raw ids).

tui-home.webp     Home / Mission Control: NEEDS YOU, LEFT HANGING, WORKING, dossier   2834x1744
tui-sidebar.webp Sidebar (worktrees, sessions) + agent pane with a blocked permission prompt
cli-status.webp  `ptyro status` and `ptyro home` in a terminal
cli-recall.webp  `ptyro recall` searching sessions and notes (stands in for a TUI recall shot)
web-sessions.webp Web app Sessions tab, phone viewport 390x844 @3x, Allow/Deny on blocked agents
web-home.webp     Web app Home tab, desktop 1440x900 @2x, mission cards and dossier
web-terminal.webp A session's terminal in the browser with the permission banner, 1440x900 @2x
web-settings.webp Web configuration panel (Attention section), 1440x900 @2x

Served files (optimized 2026-12-16; the original 2x/3x PNG captures are not kept here):
NAME.webp      lightbox size, 1920 px wide (web-sessions.webp: 1170 px, its native width), lossy q84
NAME-720.webp  thumbnail, 720 px wide (web-sessions-480.webp: 480 px), q82
Rebuild from a fresh capture with: cwebp -q 84 -resize 1920 0 in.png -o NAME.webp
                                   cwebp -q 82 -resize 720 0 in.png -o NAME-720.webp
Dimensions in the table above are of the original captures; index.html carries the served sizes.
