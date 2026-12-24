<img src="logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# Remote access

Check on your agents and steer them from another machine or your phone (SPEC §16, ROADMAP M9).
There are two ways in:

| From | How | Auth | Encryption |
|---|---|---|---|
| Another computer | `ptyro --remote host …` (the CLI and the TUI) | your ssh login | ssh |
| A phone or any browser | `ptyro web on` + the web app | a paired device token | HTTPS: ptyro's own certificate, or Tailscale's, or your proxy's |

Everything is off until you turn it on. The daemon's clients reach it through a local socket;
it opens a TCP port of its own only for approve/deny links in notifications, when you set
`[notifications.callback] listen` (loopback or Tailscale unless `insecure = true`).

## From another computer: `--remote`

```bash
ptyro --remote me@workbox            # the TUI, on workbox's daemon
ptyro --remote me@workbox ls         # any command
export PTYRO_REMOTE=ssh://me@workbox:2222   # or for every command in this shell
```

ptyro runs `ssh -T -o BatchMode=yes host ptyro proxy`, which bridges ssh's stdio to the remote
daemon's socket (starting it if needed). Frames are compressed (zstd) on this path.

- **Login without a prompt.** It needs key-based login (or an ssh agent): the TUI owns your
  terminal, so ssh can't ask for a password. `ssh workbox ptyro --version` should just work.
- **Where ptyro is.** ptyro must be installed there. It's found in `~/.cargo/bin`,
  `~/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin` or the remote `PATH`. Set
  `PTYRO_REMOTE_BIN` to name another path.
- **A Windows host.** ptyro runs inside WSL2 there (native Windows was removed on 2026-11-18):
  ssh into the WSL distro (its own sshd), where ptyro is installed.
- **Another transport.** `PTYRO_SSH` replaces the ssh command, e.g. `PTYRO_SSH="tailscale ssh"`.
- **Files stay local.** Commands that read files on *this* machine still read them here:
  `config`, `setup`, and paths you pass to `project add`. Use them on the remote machine
  (`ssh workbox ptyro config …`).

## Several machines: `ptyro machine`

Another machine's workspaces can sit beside yours, everywhere: the TUI's sidebar, every CLI
command and the web app (so a phone paired with this machine sees them too).

```bash
ptyro machine add ssh://me@laptop2   # over ssh, as --remote (keys or an agent)
ptyro machine pair                   # on laptop2: a code, for when there's no ssh …
ptyro machine add 'https://laptop2…/#machine=ptp_…&ca=…&name=laptop2'   # … added here
ptyro machine ls                     # how each link stands, its workspaces
ptyro ls                             # yours, and laptop2:fix-flaky-test
ptyro send laptop2:fix-flaky-test "run the tests"
ptyro machine hide laptop2 old       # not shown here (nothing changes there); unhide shows it
ptyro machine rm laptop2
```

- **Names.** Everything of laptop2's carries its name: workspaces `laptop2:work` (shown
  `laptop2 / work`), sessions `laptop2:fix-flaky-test`, worktrees `laptop2:myrepo/feat`, profiles
  `laptop2:work`. A name only laptop2 has works bare too; one both have needs the machine.
- **It lives there.** A mirrored workspace's projects, worktrees, profiles and logins are
  laptop2's: things started in it run there. `+ new workspace` asks which machine.
- **Both ways, no hub.** Add each machine on the other and pair your phone with each: whichever
  is awake shows everything it can reach. A machine only ever offers its own workspaces, so
  two machines adding each other don't echo.
- **One code per machine.** A code from `machine pair` works once, for 10 minutes, on the machine
  you add it on (not the one that made it). Make one for each machine: codes don't cancel each
  other, and each machine that claims one is a device of its own there, named after itself
  (`ptyro devices ls` marks it `[machine link]`; `ptyro devices revoke bear` cuts just that one).
  `machine add` checks first (its own code, already added, a bad name) and spends the code only
  when it can keep it. `machine rm` revokes its own device there while the link is up; if the
  link was down it stays until revoked there (`ptyro devices revoke bear`), and pairing again then
  comes back as `bear-2`.
- **Offline.** An unreachable machine's workspaces stay listed as they were, marked "offline since
  14:02"; anything that would change them says so. The link retries by itself (up to every
  minute); `ptyro machine retry` (or the row menu) tries now.
- **Same version.** Linked machines must run the same ptyro. A link to another version stays down
  and says which machine to update and what to run there.
- **Alerts** of laptop2's agents reach you through the machine you're connected to (its
  desktop notifications, sinks and your paired devices), under its notification settings. A phone
  paired with both shows one notification for one alert.
- **Trust.** A machine added with a code holds a token with `full` scope on the other: it can do
  everything there. It is listed under `ptyro devices` there by its own name, marked `[machine link]`; revoke
  it there (`ptyro devices revoke bear`), and the link here says so and how to pair again. A code
  works once, for 10 minutes, and pins the other machine's certificate (its own HTTPS); ssh needs
  nothing new.
- **What stays per machine:** the agents and editors offered in the new-task wizard.
- **One web app, several machines, no link between them** (web only). More → Machines → *Pair with
  another machine's app*: run `ptyro pair` on the other machine and paste its link. The page keeps
  that machine's address and its own device token, watches it, and shows its sessions in the one
  list (who needs you first, a machine chip on each row, Allow / Deny on its blocked ones); the
  chips over the list show a machine's whole app. The machine that serves the page has to be up
  to open the app, but once it is open, either machine asleep leaves the other reachable. Needs
  the other machine's address to be one this browser trusts (open it once), `https` (or
  `http` to this computer / Tailscale), and a `full` device here to add it. Notifications stay
  the serving machine's (a browser keeps one push subscription per app); link the machines
  (`machine add`) to have the other's alerts pushed through it. Removing a machine revokes the
  device it made there.
- **Behind a reverse proxy on this computer** (Caddy, nginx): the login lockout counts each client
  by the last `X-Forwarded-For` entry the proxy appended, believed only from loopback. There is
  nothing to set in ptyro, but the proxy must append the header (their default). A plain TCP forwarder
  on this computer (`ssh -L`, `tailscale serve --tcp`, `socat`) passes on whatever the client
  wrote there, so a client behind one can choose the address it is counted and logged as.

## From your phone: `ptyro web on`

### 1. Turn it on, over HTTPS

`ptyro web on` is the one switch: the daemon runs the web app's server, now and whenever it
starts (`ptyro web off` stops it; `ptyro web` says how it is). Phones need HTTPS to install the
app and to show notifications, so the server is **always HTTPS**, with a certificate it makes (or
one of your own, below). There is no plain-HTTP mode.

You choose two things, and each is one setting (Settings → remote in the TUI and the web app,
`ptyro config set` on the command line):

| `remote.access` | who can reach the web app |
|---|---|
| `tailscale` (what `ptyro web on` picks when Tailscale is running) | this computer and your Tailscale network: it listens on loopback and this computer's Tailscale addresses, nothing else, so the Wi-Fi never sees it. If Tailscale comes up after the server, it starts listening there by itself |
| `localhost` (the default otherwise; turning `remote.serve` on in Settings picks `tailscale` the same way) | this computer only (`127.0.0.1`) |
| `open` (only when you choose it) | every network interface (`0.0.0.0`): the Wi-Fi or LAN too, and anything else that reaches this computer. Devices still need a pairing token |

`remote.port` is the port, `7091` unless you change it. The address phones open is
`https://<this computer>:<port>`: its Tailscale name for `tailscale`, its LAN address for `open`.

```bash
ptyro web on                     # Tailscale if it is running here, else this computer only
ptyro web on --access open       # or choose: tailscale, localhost, open (the Wi-Fi too)
ptyro config set remote.port 8443
```

**Tailscale's certificate (nothing to install).** With `access = tailscale`, and "HTTPS
Certificates" turned on for your tailnet (admin console → DNS → HTTPS Certificates), ptyro asks
Tailscale for a real certificate for this computer's name (`box.<tailnet>.ts.net`) with
`tailscale cert`, and uses it for that name. It is a Let's Encrypt certificate, so every phone and
browser already trusts it: **Android, which won't install the app or allow notifications on a
certificate it doesn't trust, needs no CA step at all.** `ptyro pair` and `ptyro web` say when
it is in use.

- **Nothing to turn on.** It is automatic whenever the web app is shared over Tailscale. The
  computer's name goes into public certificate logs (every Let's Encrypt certificate does); to
  avoid that, share another way (`remote.access`) or use your own certificate.
- **It starts at once.** The server comes up with its own certificate and switches the tailnet
  name over when Tailscale's has arrived (a few seconds the first time); it asks again every 12
  hours, and Tailscale renews it when it is close to its end.
- **Other addresses are unchanged.** A Let's Encrypt certificate can't name an IP address, so
  `https://192.168.1.5:7091`, `<name>.local` and `localhost` still show ptyro's own certificate
  (below). The server picks by the name the client asked for.
- **If it can't.** ptyro keeps its own certificate and `ptyro web` / `ptyro doctor` say why and
  how to fix it: HTTPS Certificates aren't on for the tailnet, Tailscale isn't connected, or on
  Linux `sudo tailscale set --operator=$USER` lets your user ask for one. `ptyro pair` (and the
  web's Devices ＋) says so too, since its link would open on a certificate warning and the
  browser wouldn't install the app.
- **Machines.** `ptyro machine add` accepts a `*.ts.net` machine's Tailscale certificate (checked
  against the public roots) as well as the CA pinned in its code.
- **A phone that used ptyro's certificate before (Android Chrome).** After the switch, Chrome can
  keep showing "Connection is not secure", or ptyro's old certificate in the certificate details,
  and say "This app cannot be installed", although the server now sends Tailscale's certificate (an
  Incognito tab shows it). Chrome remembers how the site was secured until Chrome itself stops,
  and deleting cookies doesn't clear it. **Force-stop Chrome** (Settings → Apps → Chrome → Force
  stop), open the address again, and Install is offered. Once nothing uses ptyro's CA on that
  phone, you can remove it (Settings → Security → Encryption & credentials → Trusted credentials
  → User).

**ptyro's certificate.** The first time, the server makes a small certificate authority (CA)
and a certificate it signs for this machine: `localhost`, its name (and `<name>.local`), its LAN
and Tailscale addresses. They're kept in `~/.local/share/ptyro/serve/tls/` (the keys `0600`); the
certificate is renewed before it ends, and when the machine's addresses change, and the CA stays
the same. A phone trusts the CA once. `ptyro pair` says where it is (`https://<address>/ca.crt`)
and its SHA-256, so you can check it's yours:

- **iPhone, iPad:** open `https://<address>/ca.crt` in Safari and allow the download. Then
  Settings → General → VPN & Device Management → *ptyro local CA* → Install, and Settings →
  General → About → Certificate Trust Settings → turn on *ptyro local CA*.
- **Android:** download it from the same address, then Settings → Security (or Security &
  privacy) → More → Encryption & credentials → Install a certificate → CA certificate.
- **A desktop browser:** add `ca.crt` to the system's trusted roots (macOS: Keychain Access →
  System → drag it in → Always Trust), or accept the warning once. On this computer, `ptyro pair
  --open` does it for you: inside WSL it offers to add the CA to Windows' store, and on Linux to
  Chrome's, Chromium's and Firefox's own stores (with `certutil`: `libnss3-tools` on Debian and
  Ubuntu, `nss-tools` on Fedora).

Then open the address `ptyro pair` shows. Anyone who could reach the server still needs a paired
device's token; the certificate only keeps it private on the way.

**What trusting the CA means.** A device that trusts `ca.crt` trusts that CA for *every* site, not
only yours: whoever can read its key (`~/.local/share/ptyro/serve/tls/ca-key.pem`, mode 0600,
valid ten years) could make a certificate for any site that such a device would accept. So keep
that directory out of backups and synced folders. To start over, `ptyro web off`, delete
`~/.local/share/ptyro/serve/tls/`, `ptyro web on` again, and trust the new `ca.crt` on each device
(then remove the old one). Prefer your own certificate when you can: it needs no CA on your
phone.

**Your own certificate.** (It takes the place of Tailscale's too.) `tls_cert` and `tls_key` under
`[remote]` (Settings → remote) use a certificate you have, from Let's Encrypt or
your company's CA, say: phones that trust its issuer need nothing installed, and there's no
`/ca.crt`. The files are read again every 12 hours, so a renewed certificate is picked up.

**On and off.** `ptyro web on` (or the question in `ptyro setup`, More → Web app in the web app,
or `remote.web_on` in the TUI) sets `[remote] serve = true` in `~/.config/ptyro/config.toml`. The
daemon then runs the server itself, restarts it if it dies, and keeps it through live upgrades
and restarts. Its log is `~/.local/state/ptyro/serve.log`.

```bash
ptyro web on                    # on: your Tailscale network if it is running here, else this computer only
ptyro web on --access open      # or choose: tailscale, localhost, open (the Wi-Fi too)
ptyro web                       # how it is: up at <address>, since when, who runs it, what's wrong
ptyro pair                      # then a QR code for the phone (or `ptyro web on --pair`)
ptyro web off                   # stop it; paired devices stay paired
```

What turning it on changes: the daemon runs a web server that listens where `[remote] access` says, on
`[remote] port`, and it comes back whenever the daemon does. Install
the login service (`ptyro daemon install-service`) and it is up after a reboot too; the phone is
paired once and stays paired. Nothing opens to anyone until a device is paired, and each can be
revoked. Turning it off from the web app ends the page you are looking at, so it asks first.

If it won't start, `ptyro web` and `ptyro doctor` say why: most often the port is taken (a
server started by hand, which `ptyro web` names with its pid; or another program).
Stop it, or set another `remote.port`; the daemon tries again on its own.

```toml
[remote]
serve = true
access = "tailscale"        # localhost (this computer), tailscale (and your tailnet) or open (every network)
port = 7091
# tls_cert = "~/certs/fullchain.pem"   # your own certificate instead of ptyro's (with tls_key)
# tls_key = "~/certs/privkey.pem"
# public_url = "https://workbox.example.com:7091"   # what QR codes point at, if it isn't found automatically
approval_wait = "10m"       # how long a held Claude permission prompt waits for your phone
push = true                 # Web Push for the kinds in notifications.on
# push_hosts = ["ntfy.example.com"]   # a self-hosted push service, besides the browsers' own
```

**Older config files.** `listen`, `tailscale`, `local`, `insecure` and `trusted_proxy` under
`[remote]` are gone: five settings that had to agree became `access` and `port`. A file that
still has them is read as what they meant (`tailscale` or a tailnet `listen` is `tailscale`,
`local` or a `0.0.0.0` listen is `open`, the port of `listen` is `port`), `ptyro web on` rewrites
the file, and `ptyro config check` says what changed. Two things went with them: ptyro no longer
runs `tailscale serve` for you (the phone opens `https://<name>.<tailnet>.ts.net:7091`, which
shows Tailscale's own certificate, or else ptyro's, trusted once; `tailscale serve reset` removes an old mapping), and plain HTTP
and reverse-proxy modes are not offered. To put your own TLS proxy in front, point it at the
HTTPS port, set `public_url` to the proxy's address, and use your own certificate for it.

**Host names.** The server answers only requests addressed to an IP address, `localhost`, the
`public_url` host, this computer's own name (`box`, `box.local`), or its Tailscale name
(`box.tailnet.ts.net`); anything else gets `421`. That stops DNS rebinding: a web page whose own name is made to resolve to
127.0.0.1 can't talk to ptyro under that name. A proxy that rewrites `Host` to its upstream
(nginx's default, `127.0.0.1:7091`) works too.

### 2. Pair the phone

```bash
ptyro pair -n phone              # a one-time QR code; scan it with the phone's camera
                                 # (full control: it warns you; --scope approve for less)
ptyro pair -n tablet --scope control
ptyro devices                    # what's paired, last seen, from where, push on/off
ptyro devices revoke 3f9a1c2b7e04  # the token stops working at once; open connections close
```

The web app must be on (`ptyro web on`) when the phone opens the link. The QR code carries a **pairing
code**, not the device's token, in the URL's fragment (`#pair=ptp_…`). Browsers never send
fragments to a server, so it doesn't reach logs or proxies. The app trades the code for the
device's token once (`POST /api/pair`), stores the token, and removes the code from the address
bar.

A pairing code works **once, and for 10 minutes**. That matters because what `ptyro pair`
prints stays wherever it was printed: in a ptyro pane, that is the scrollback and the session
recording, which agents and `read` devices can see. Once claimed or expired, the printed code is
worthless. `ptyro pair` waits and tells you when the device signed in, and from where; if that
wasn't your phone, revoke it. Until then, `ptyro devices` lists the device as `unclaimed`. Run
`ptyro pair` in a plain terminal when you can.

Tokens are 256 random bits; the daemon keeps only their SHA-256 (and the code's, until it is
used).

**The link always has its port** (`https://192.168.1.9:7091/#pair=…`, `https://[::1]:7091/…`,
`https://box.tail1234.ts.net:443/…`), never `0.0.0.0`. If `--url` names a port ptyro isn't
listening on, `ptyro pair` says so and prints the `--url` that works.

**Pairing a name again replaces it.** `ptyro pair -n phone --scope full` when `phone` exists makes a
new link; when it is opened, the old token stops working, its connections close, and the device
has the scope you asked for now (higher or lower). `ptyro pair` says "Replacing the existing
device 'phone' (was approve, now full)". Until the new link is opened, the old one keeps working.

**Scopes.** Each includes the ones before it:

| Scope | Can |
|---|---|
| `read` | see sessions, screens, transcripts, status |
| `approve` | also answer permission prompts, clear attention, mute |
| `control` | also type into sessions, stop/resume/rename them, start *configured* agents |
| `full` (default, with a warning) | everything a local client can (any command line, worktrees and shipping, the config, upgrades, pairing devices): what the whole web app needs |

Pairing and revoking work from the machine itself, and from a device paired with `--scope full` (the web app's Devices page).

### 3. Use it

On iPhone: Share → Add to Home Screen, then open it from the home screen (iOS only allows push
notifications there). iOS keeps the Home Screen app's sign-in apart from Safari's, so it opens on
the pairing screen until it has a pairing of its own: in Safari tap **Pair the Home Screen app**
(the Sessions tab's banner, or More → This device), Copy, add ptyro to the Home Screen, open it
and tap **Paste link**. It's paired as `iphone-app` or `ipad-app`, so Safari stays signed in. From
the computer instead: `ptyro pair --name iphone-app` (or `ipad-app`), copy its link onto the
device (Universal Clipboard does it from a Mac) and paste it into the app; don't scan the code,
which opens it in Safari. A name ending in `-app` prints the link without the scan prompt. Tap 🔔 in the header (or More → This device → Notifications) to turn
notifications on; a test notification arrives. The 🔔 goes once they are on.

- **The list.** Blocked agents are at the top, with Allow / Deny right on the card.
- **A session.** Its live screen is drawn from the daemon's own frames, at the session's size:
  your phone never resizes it. It is a terminal you type straight into (on a phone tap ⌨ Type),
  with keys (Esc, Tab, arrows, ⏎, ^C), ✎ Compose for a long prompt or dictation, and the
  permission card with its context.
- **Notifications** for a blocked agent have Allow / Deny buttons on platforms that show actions
  (Android, desktop Chrome). Tapping one answers without opening the app.
- **"Offline: reconnecting…"** means the page (kept on the phone) can't reach the server. Opened
  at a `*.ts.net` name or a Tailscale address, it adds a hint, because the usual cause is
  Tailscale being off on the phone: turn it on and the page reconnects by itself.

### A terminal in the browser

With a device of `control` scope or more, the session page's screen takes keys. On a computer
just type: the terminal has the keys when the page opens and when you come back to the window,
and a key pressed anywhere on the page goes to it (Tab still moves between the buttons). On a
phone tap **⌨ Type** (or the screen) to bring the keyboard up, and **⌨ Done** to put it away; the
page never pops the keyboard up by itself. It is the daemon's own terminal, so `vim`, `htop`, `claude` and your shell behave as
they do in the TUI: arrows, Ctrl and Alt combinations, F-keys, bracketed paste, the mouse when the
program wants it (hold Shift to select instead).

- **On a phone**, the row under the screen has Esc, Tab, Ctrl, Alt and ⇧ (tap one for the next key,
  tap again to hold it), arrows (hold to repeat), Home/End/PgUp/PgDn, Ctrl-C/D/Z/L/R, punctuation,
  F1–F12 and Paste. **Aa** has text size, fit or 1:1, the on-screen keyboard on or off (off keeps a
  hardware keyboard's keys without covering the screen), *Plain keys*, *Predict typing*, find, and *Resize the session
  to this screen* (everyone attached sees the new size; whoever types last decides).
- **A phone's keyboard.** Letters arrive as you type them, even while the keyboard is still
  composing the word, and an autocorrect arrives as a correction (backspaces, then the right
  word). Curly quotes, `--` turned into a dash and the double-space full stop come out as you typed
  them. Chinese, Japanese and Korean input methods send the converted text, not the romaji.
  **Aa → Plain keys (no suggestions)** makes the keyboard send exactly what you press, with no
  predictions or autocorrect. It also turns dictation (the mic) off on most keyboards. On a Mac
  it stops other apps' hotkeys while the terminal has focus.
- **✎ Compose** opens a box under the screen for a long prompt: write it (or dictate it, with
  the keyboard's mic, macOS dictation or Superwhisper: it is an ordinary text box), read it over,
  and send it as one. Enter sends, Shift+Enter is a new line, Esc or ✕ closes it and keeps the
  draft (✎ shows a dot). Sending works like `ptyro send`: a multi-line prompt arrives as one paste,
  then Enter.
- **Dictation** (the keyboard's mic, iOS or macOS dictation, Superwhisper, Wispr Flow) shows dim at
  the cursor while you speak, then goes to the session once you pause, as one paste. A spoken "new
  line" never presses Enter (without bracketed paste it becomes a space). Tap ✕ to drop it.
- **Zoom.** Pinch the screen to make the text bigger or smaller (pinch all the way in to fit the
  whole width); drag sideways or up and down to move around; tap with two fingers to switch
  between fitted and full size. On a computer, Ctrl and the wheel, or a trackpad pinch. A wide
  session opens at a size you can read on a phone and whole on a laptop; once you zoom, this
  device keeps your choice (**Aa → Size it automatically** goes back). Zoom is only on this device:
  the session and everyone else's view stay as they are.
- **History.** Scroll with the wheel or a drag; **↓ Live** returns (any key does too).
- **Selecting.** Drag with a mouse, double-click a word, triple-click a line; on a touch screen
  hold, then drag. The bar copies, selects everything, opens a link, or steps through find
  results. A program that copies to the clipboard (OSC 52) puts it on yours, or offers a Copy
  button when the browser wants a tap.
- **Every key exactly once.** If the connection drops while you type (Wi-Fi to cellular, the
  screen locked, the server or the daemon restarting), what you type meanwhile waits, and the
  screen says "3 keys waiting". When the connection is back they go, each exactly once, even if
  some had already arrived. They go only if you were away at most 5 seconds and nothing changed in
  the session meanwhile: no new question or permission prompt, no command started or finished, the
  same program on the screen. Otherwise none of them is typed (a `y⏎` meant for one question never
  answers the next), and the screen says so: "4 keys weren't sent: the session changed while you
  were away". **Show** lists them, hidden as dots until you press **Reveal** (they may be a
  password typed where nothing echoes; ⏎ is Enter, ⌫ Backspace, ^C Ctrl-C), to copy, or to type
  again on purpose once you have looked. Keys a dying connection delivers late (a phone in a
  tunnel) are held to the same rule: more than 5 seconds late they go only if nothing changed,
  more than 10 not at all. Keys a stuck session can't take are said not sent, never typed later.
  ✎ Compose waits for the keys typed before it, and isn't sent if one of them wasn't. It is safe
  to send again too: if the connection dropped mid-send, the page says it isn't sure it was sent,
  and sending again never types it twice.
  (An older ptyro, before protocol 1.52, can't check this: keys typed offline are dropped and said, as before.)
- **Predicted typing.** On a slow connection (cellular, a VPN across the world) each letter
  would wait a round trip before it shows. Instead, what you type shows at once, faint and
  underlined, and turns into the session's own text when its echo arrives; a wrong guess (the
  program printed something else, or moved the cursor) disappears with the very next screen
  update. It only switches on when the echo is slow (over about 50 ms; never on a LAN), only
  after the session has echoed at least two of the letters you just typed, and starts over after
  Enter, Tab, an arrow or a Ctrl key, so a password prompt (which echoes nothing) never shows
  what you type. It is only drawn on your screen: what is sent is exactly what you type.
  **Aa → Predict typing: auto / off** (kept on this device). Programs that hide the cursor and
  draw their own get no predictions.
- **Below `control`** the screen is still live and you can scroll, select and copy, but nothing
  you type reaches the session.

## The whole app

Everything the CLI does, the web app does, in tabs along the bottom (the list of commands and
where each lives is [`parity.md`](parity.md)). `ptyro pair --scope full` gives a device all of it;
a device with less sees the pages and is told what it lacks.

- **Home**: every project ranked, as in the TUI's home: what needs you, what was left hanging,
  what is being worked on, what is quiet.
- **Sessions**: ＋ starts a task (the task, the agent, and where: a new worktree, from a PR, an
  issue or a branch; an existing one; a shell). A session's **⋯**: stop,
  restart, rename (its name and title), hibernate, scrollback, events. ☑ types one
  thing into several.
- **Projects**: the sidebar's tree. A worktree's page has its sessions and status, its
  **Checkpoints** (what changed since each, and putting one back), remove.
- **More**: health (each finding with its fix), usage, devices (pair another with a link and a QR
  code), profiles and logins, the config editor (checked as you save, applied at once),
  the daemon (logs, upgrade, restart, login service), and first-run setup.

Changing the machine (the config file, profiles, the login service, the daemon's restart) goes
through `POST /api/host`, which the server accepts from a `full` device only, and
only when it runs on the same machine as the daemon (not with `--remote`).

### Remote approvals

While a device is paired, Claude's permission prompts are *held*: Claude's `PermissionRequest`
hook waits (up to `approval_wait`) for an answer from any client. A phone's Allow or Deny then
reaches Claude as an exact decision, not keystrokes.

Holding costs nothing at the terminal. Claude keeps showing its own permission dialog while
the hook waits, and whoever answers first wins: answer in the dialog and Claude ignores the
hook (verified on Claude Code 2.1.305). Other agents are answered with their dialog's keys.

## Threat model

| Threat | Mitigation |
|---|---|
| Someone on the network reaches the web app's server | Nothing gets past the first message without a valid device token; static files only otherwise. It listens on loopback, or loopback and Tailscale, unless you set `remote.access = "open"`. |
| Token theft from logs or proxies | Tokens travel only in the WebSocket's first message or a request header, never a URL. The link `ptyro pair` prints holds a pairing code instead, in the fragment (never sent). Stored hashed. |
| The pairing link read off a screen, scrollback or recording | It is a code, not the token: claimed once, within 10 minutes, then worthless. `ptyro pair` reports who claimed it and from where; failed claims count toward the lockout. During those minutes it *is* a credential, so prefer a plain terminal. |
| Token guessing | 256-bit tokens and codes; 10 failed logins or pairing claims from one address lock it out for 10 minutes, at most 4 logins from one address are in flight at once, and the server takes at most 256 connections, 32 from one address (192 through a proxy on this computer). IPv6 addresses count by their /64. |
| A stale notification or link approving a newer prompt | Every answer names the prompt it was shown (its `since`); if the agent asks something else by then, the answer is refused ("that prompt changed") instead of approving it. Approve/deny links carry it too. |
| Keys typed while offline answering a prompt that appeared meanwhile, or typed twice | Keys are numbered: the daemon types each number at most once. Each key carries what the session was waiting for on the screen its page had drawn, and when it was typed; keys sent again after a reconnect, or arriving late, are typed only within 5 seconds and if that is still so (never more than 10 seconds late), else none of them, and the page says so. Numbering changes nothing about who may type: every message is checked against the device's scope. |
| A paired phone changing the machine | The config file, profiles, the login service, and the daemon's restart need a `full` device (`POST /api/host` checks that with the daemon, which is the authority on scopes). A `control` device can type, answer and stop what it started; it can't start any command, write the config or pair a device. |
| A lost phone | `ptyro devices revoke ID`: immediate, and live connections close. |
| A browser posing as a local client | The server rewrites every Hello to `kind: web` with its real origin; the daemon holds web clients to their device's scope. |
| A device doing more than intended | Scopes, enforced in the daemon for every request and keystroke. Unknown requests need `full`. Remote actions on a session go to its event log (`ptyro events --session S`) with the device's name. |
| Cross-site WebSocket hijacking | No cookies: authentication is in-band, so a hostile page has nothing to ride on. |
| DNS rebinding (a page whose name resolves to your machine) | Requests must be addressed to an IP, `localhost`, `public_url`'s host, this computer's name or its tailnet name; others get 421. |
| Forged `X-Forwarded-For` to dodge the lockout, or to lock out another client | Only believed from a loopback address (a reverse proxy on this computer), and only its last entry, the one the proxy appended; from any other address it is ignored. Behind such a proxy each client has its own lockout. Not covered: a TCP forwarder on this computer, or any program running on it, can pass on a forged header; what then stands against guessing is the 256-bit token. |
| Another machine's web app (several machines in one app) reaching this server | A page of another origin is refused unless it claimed a one-time code of this server (its origin is then kept as long as that device lives); it still needs that device's token. Which machines a page may reach is its own server's choice (`full` scope), written into its policy. |
| Clickjacking, injected scripts | A strict CSP (`default-src 'none'`, scripts only from the app itself), `X-Frame-Options: DENY`, no third-party requests. |
| Push payload snooping | Web Push is end-to-end encrypted (RFC 8291) for the device; push services see ciphertext. VAPID (RFC 8292) identifies your daemon. Subscriptions are accepted only for the browsers' push services (and the hosts in `[remote] push_hosts`), so a device can't make the daemon post elsewhere. |
| An agent approving prompts, or pairing a device for itself | An agent can't answer permission prompts, type into a session that is blocked on one, pair or revoke devices, or trust a repository's scripts, from any client. See below for what this does and doesn't stop. Devices can't pair devices, except one paired with `--scope full`, which can run any command as you anyway. |

Remote input is equivalent to running commands as you. Pair only devices you control. `full` is the default because the whole web app needs it, and `ptyro pair` warns you in plain
words; pair with `--scope approve` for notifications and approvals only, or `--scope control` to
type from the phone.

**What the agent rules are for.** They stop an agent's mistake, or a prompt injection talking
it into casual misuse ("run `ptyro send other --raw 1`", "pair a device and print the link").
They are not a boundary against code determined to get around them: an agent runs as you, so
it can do anything you can, by means ptyro never sees. ptyro tells an agent's request apart by
the requesting process (its ancestry, its POSIX session, the environment it was started with);
a process that leaves all three looks like you at a plain shell, and is treated like you
(SPEC §17).
