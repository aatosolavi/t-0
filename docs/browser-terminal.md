# Browser Terminal Notes

Agent install playbook: [for-coding-agents.md](./for-coding-agents.md) · skill: [`.agents/skills/install-t0`](../.agents/skills/install-t0/SKILL.md).

**T-0** is a real local shell inside a browser tab:

- HTML server: `http://127.0.0.1:4321` (bind host configurable via `MC_BIND_HOST`)
- PTY broker: `ws://127.0.0.1:4322` (Node); the browser connects **same-origin at `/pty`**, which the Bun server proxies to the broker
- Standard URL: **`https://t0.localhost`** via [portless](https://portless.sh/) — `install.sh` sets it up (`alias t0 4321` + proxy service). `http://127.0.0.1:4321` always works without it. If only the HTTPS name is down: `bun run portless:repair` (and `bunx portless service install` once so it survives reboot).
- Entry command: `bun run terminal`
- Accent: orange (`#f97316` / `#fb923c`)
- Themes: **system / light / dark** — `?theme=system|light|dark`, or **⌘/Ctrl+Shift+L** to cycle (stored in `localStorage`)
- Font size: **⌘/Ctrl +/−/0** (stored in `localStorage`)
- URLs in output are clickable; a bell in a hidden tab flags the title with 🔔
- Dropped connections reconnect automatically with backoff; the broker replays session history
- Workspace root: `MC_WORKSPACE_ROOT` (default `~/dev` if present, else `$HOME`)
- State dir: `MC_DATA_DIR` → `~/.t-0` (legacy `~/.mission-control` / `~/.grok-mission-control` auto-migrated once)

The PTY broker is a Node process because `@lydell/node-pty` is more reliable there than under Bun on macOS. The Bun process only serves the HTML and attachment upload endpoint. Both bind to **127.0.0.1** by default.

## Known Rendering Issue

Codex/Grok TUI input surfaces can show renderer-sensitive issues: bottom-row clipping, cursor/background mismatch with a blinking block cursor, and broken-looking box drawing.

Current understanding:

- Moving `.xterm-screen` with CSS can desync xterm's internal geometry from the actual rendered viewport and clip the final row.
- xterm renders the block cursor over the actual terminal buffer cell. When the cursor blinks off, xterm reveals the cell underneath.
- Some TUIs appear to paint the grey input surface around the cursor but leave the blank cursor cell itself with the default terminal background.
- In that case, the cursor cell looks like it changes background on blink-off, but the browser is showing the real underlying buffer state.
- The DOM renderer draws box characters through the browser font. xterm's `customGlyphs` option only helps on canvas/WebGL renderers.

Current browser-side mitigation:

- xterm and its addons are bundled locally (`terminal/vendor.ts` → `terminal/dist/`, built by `bun run terminal:vendor:build`); nothing executable loads from a CDN.
- The **WebGL renderer is the default**; it falls back to the DOM renderer when no GPU context is available. Force with `?renderer=dom` or `?renderer=canvas`.
- `.xterm-screen` is not translated; fitting is handled by `FitAddon.fit()`.
- `lineHeight` is slightly relaxed.
- Block cursor blinking is off by default to avoid blink-off background flicker. Use `?blink=1` to test blinking.

Preferred future fixes:

1. Best: fix the TUI output so the input surface paints every cell, including the cursor cell.
2. Keep the browser terminal identified as `TERM=xterm-256color`; do not advertise Ghostty-specific terminfo to xterm.js.
3. If the DOM renderer has browser-specific issues, use `?renderer=canvas` as a fallback and expect custom glyphs to be renderer-dependent.

## macOS Login Startup

The install script records `WorkingDirectory` and `ProgramArguments` from the checkout you run it in.

```bash
./terminal/install-launch-agent.sh
# or: bun run terminal:install  (also rebuilds the `t0` launcher)
```

It installs `~/Library/LaunchAgents/com.mission-control.terminal.plist` (and removes the legacy `com.grok-mission-control.terminal` agent if present). Logs go to `$MC_DATA_DIR/logs/` (usually `~/.t-0/logs`).

Manual control:

```bash
launchctl kickstart -k gui/$(id -u)/com.mission-control.terminal
launchctl bootout gui/$(id -u) ~/Library/LaunchAgents/com.mission-control.terminal.plist
```

## Launcher

The browser page stays a terminal surface. Workspace/app selection lives in a native TUI that runs inside the PTY:

- Ratatui launcher crate: `terminal/launcher-ratatui`
- Install command: `bun run terminal:launcher:install`
- Installed command: `$MC_DATA_DIR/bin/t0` (default `~/.t-0/bin/t0`; legacy `mc` alias)
- Dev fallback path: `terminal/launcher-ratatui/target/release/t0`
- The PTY broker automatically starts the installed binary when it exists.
- If the binary is missing, the broker falls back to the normal login shell.
- Set `MC_USE_LAUNCHER=0` (or `GROK_TERMINAL_USE_LAUNCHER=0`) to force shell-first behavior.
- Quitting the launcher (`esc` with an empty filter) leaves a plain shell in the last folder; run `t0` there to reopen it, or open a new tab.

The TUI scans `MC_WORKSPACE_ROOT` (default `~/dev` or `$HOME`), shows repos centered in the terminal, and supports keyboard and mouse input through terminal events. App choices include **Claude**, **Codex**, **Cursor**, **Grok**, **Pi**, **Devin**, **Droid**, **Amp**, and **Shell** (keys `1`–`9`, or Tab). Missing CLIs are dimmed; **hover** (or enter / number key) starts a background install with a progress bar under the panel when a recipe is known.

### List sections

Top to bottom (live discovery and **demo mode** share this order):

| Section | Badge / label |
|---|---|
| **★ favorites** | `★` |
| **recent** | recents from `$MC_DATA_DIR/recent-workspaces.txt` + state |
| **last** | last session / last cwd |
| **root** | the workspace root itself when it is a repo |
| **scan** | peers under the workspace root — section label is the root path |

Selection: full-width surface + `▌` accent bar. Paint lists workspaces first; git badges (branch / dirty / ahead) fill in async so dead mounts cannot hang the UI.

**Demo / screenshots:** `MC_DEMO=1 t0` or `MC_MOCK=1 t0` — fake public-looking workspaces under `~/work/…`, skips splash, no real FS discovery. Section order matches the table above.

### Keys (summary)

| Key | Action |
|---|---|
| `enter` | Open selected workspace with agent |
| `.` | Resume last workspace + agent (filter closed) |
| `space` | Toggle favorite `★` (filter closed) |
| `1`–`9` | Pick agent chip |
| `n` | **New Project** — scaffold + optional headless agent init (stays in TUI; job bar streams init) |
| `s` | Settings — splash, default agent, IDE for `e`, UI theme, workspace root |
| `?` | Full keymap overlay |
| `/` | Filter by name/path (every key is text); `esc` closes filter, then closes launcher |
| `e` / `f` / `c` / `g` | IDE / Finder / copy path / open origin (filter closed) |

App chip **Cursor** launches the **Cursor Agent** CLI (`agent` / `cursor-agent`). The shell command `cursor` on many installs is only a shim and does not open the IDE. Full map: [launcher-ratatui/README.md](../terminal/launcher-ratatui/README.md).

### Cold-start splash

On **process start** of `t0` (new tab / new PTY), a short **T-0** splash uses the same bordered panel + orange accent as the picker. It does **not** reappear when an agent exits back to the launcher. Any key skips. Disable: `MC_SPLASH=0` (or Settings).

### Motion (silence at rest)

One live status region only: idle tips (~30 s, preemptible), flashes, and job copy share that slot. Braille spinner only while install/init jobs run. No per-row idle animation.

### Memory

Stored in `$MC_DATA_DIR/launcher-state.json`:

| Key | Behavior |
|---|---|
| (auto) | Last agent per workspace — re-selects when you highlight a repo |
| `space` | Toggle favorite (filter must be closed); favorites sort first with `★` |
| `.` | Continue last workspace + agent (filter must be closed) |

## Branding

User-facing name: **T-0** (launch countdown — liftoff is now).  
GitHub repo: `t-0`. CLI: **`t0`** (legacy alias `mc`). State dir: `~/.t-0`. LaunchAgent label remains `com.mission-control.terminal` for continuity.

### Git row metadata

Each git workspace shows **branch**, **`*`** when dirty, and **`↑N`** commits ahead of upstream when available. Remembered agent name is shown on the row in the accent color.

Recents still also write:

```text
$MC_DATA_DIR/recent-workspaces.txt
```

`/` opens the filter, which matches workspace names and paths live. While it is open every printable key is text, so names like `concierge` or `web-2` work. `Backspace` edits the filter, and `Esc` closes it before closing the launcher. From a shell, run `t0` to open T-0 again.

`?cwd=/absolute/path` still bypasses the launcher and starts a shell directly in that path. That keeps direct deep links useful.

Each browser tab gets a generated session id in `sessionStorage`, so reloading the page reattaches to the same PTY session and replays recent terminal output. A new tab gets a new session. Disconnected tabs are retained for **6 hours** by default so laptop sleep or temporary network/browser disconnects do not immediately kill running sessions. Override with `MC_SESSION_RETAIN_MS` (alias `GROK_TERMINAL_SESSION_RETAIN_MS`). After upgrading the browser page or broker, do a **hard reload** so the tab picks up the new client and reconnects cleanly; retained sessions still reattach when the session id matches.

### Web paint / sessions (0.2.2+)

- The launcher does **not** call `terminal.clear()` at startup (ratatui 0.30 cursor-position query under history replay could exit the process and respawn in a loop).
- PTY broker **coalesces** output; the page batches `term.write` on `requestAnimationFrame` so one full paint is one write, not dozens of ~1 KB frames.
- Cursor DOM probe is light (no per-message sync).

Stable named local addresses are supported:

```text
http://localhost:4321/t/main
http://localhost:4321/?session=main
```

Those attach to the same named local session from any tab.

Bun is only the script runner and HTML server here. The launcher is a native Rust binary built by Cargo and installed into the app-owned bin directory.
