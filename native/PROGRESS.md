# Progress

Kept up to date while the work in `native/BRIEF.md` is under way. Read this and the brief after any context compaction.

## Rules that are easy to forget

- Never touch the gateway on port 43117, the real `~/.claude-nonstop` or the real `~/.claude`. This session runs through them.
- Every test uses a temporary home and another port (`test/helpers.js`, `isolate()`).
- The person's PC may be running other work. At most 4 test files at once.
- Working files have CRLF line endings here (git `autocrlf`); the repository has LF.

## Before the work: state of the tests

At `a64a8bf`, 8 tests failed on this PC, and the suite took 132 s. All fixed, and it takes about 33 s now:

- `findClaude()` took another copy's `claude` shortcut for Claude Code, which then started itself again and again until something stopped it. Fixed in `src/claude.js`, with a test.
- The live stream sent nothing, not even its headers, until its first ping 25 s later. Fixed in `src/ui.js`.
- The rest were tests that assumed macOS or Linux, or a fixed time.

## Done

- Base: specs in place, tests green on Windows.
- **Part 1**: connection problems and honest messages. Behaviour in `native/spec/connection.md`. 36 new tests (`test/connection.test.js`, `test/reconnect.test.js`). Also run with the real Claude Code 2.1.332 and the VS Code extension's program 2.1.358 against a service that breaks: away for 5 s, 3 min and 6 min, and cut off partway, in `-p` mode, in a real terminal and in the extension's mode.

- **Step 1**: live state (`src/live.js`), hooks, tokens, stream, settings, one-time app links. No file is checked on a timer any more (`src/watch.js`); a test starts the real gateway and counts. Tried with the real Claude Code 2.1.332 in a terminal: thinking, idle, and Esc.

- **Step 2**: the closed notch on Windows (`native/core`, `native/notch`, `native/measure`). All states, four edges, thin line, numbers, dragging, shrinking and hiding, dropping down for 5 s, full screen, lock, battery saver, reduced motion, reconnecting. `--demo` shows it without a gateway. Compared with the design at 100% on the screen and at 125% and 150% in drawn pictures.

- **Step 3**: the open panel (`core/src/panel.rs`, `notch/src/win/open.rs`), with real data and working buttons, the right-click menu, Windows + Alt + C, Tab and Escape, screen reader support, and the notch's settings on the Settings page. Compared with the design on all four edges, and in these cases: no accounts, one account, eight lines, an API key active, signed out, long and non-Latin names, no sessions, four sessions, checking, one service down, no gateway.

- **Step 4**: the taskbar widget (`core/src/widget.rs`, `notch/src/win/{bar,glass}.rs`): three looks, numbers, left or right side, the glass panel above it, opening by itself, the tray icon as a choice and where there's no room, its right-click menu and its settings. Checked with pictures: centred and left-aligned, 100, 150 and 200%, hiding itself, light theme, many apps, over a white window; and on this PC's real taskbar, left and right, with the real tray icon.

- **Step 5**: the new look (`src/ui/index.html`, `DESIGN.md`, `PRODUCT.md`). Everything the page could do is listed in `spec/page-features.md` and was tried in a real browser, 50 checks, with made-up data. New: Sessions, the timer, usage that comes back, switches for starting at login and the claude command, checking for updates. Compared with the seven pictures; light mode, dialogs, narrow windows and reduced motion looked at.

- **Step 6**: the app's own window (`native/app`, wry and tao). Visible after 0.14 s. Dragged, resized, maximised, restored and closed with a real mouse; at most 8 pixels behind the pointer. Pictures over a bright and a dark wallpaper and over a white window. A second start brings the first one forward. Nothing is left 5 seconds after closing (`native/app/tests/window.rs`). Used and old links are refused (`test/live.test.js`).

- **Step 7**: installing, updating and removing (`src/native.js`, `spec/install.md`). Tried with the real programs in a folder of its own: signed download, start with the gateway, replacing a running notch, both switched off and on, removal without a trace (`test/native-real.test.js`). Refused: not signed, signed for another version or another kind of computer, changed afterwards. `test/uninstall.test.js` removes a whole installation.

### Building the native parts here

    source /tmp/rust.sh      (or set these by hand)
    CARGO_HOME, RUSTUP_HOME and CARGO_TARGET_DIR: %LOCALAPPDATA%\claude-nonstop-build\{cargo,rustup,target}
    PATH for this shell only: ...\cargo\bin and ...\mingw\bin
    RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnullvm
    CARGO_BUILD_JOBS=1       (with more, this PC runs out of memory while other work is going on)
    WebView2Loader.dll       has to lie beside the app here. Builds with Microsoft's tools, as in CI, have it inside

### Measured on this PC (i5-10210U, Windows 11, 1920×1080 at 100%)

| Notch, 30 s | CPU | Wake-ups | Private memory | Limit (60 s) |
|---|---|---|---|---|
| Nothing happening | 0.0 ms | 0 | 1.5 MB | 5 ms, 5, 10 MB |
| Icon moving | 0.13 ms | 0 | 1.4 MB | 30 ms, 10 MB |
| Hidden | 0.48 ms | 0 | 1.4 MB | 5 ms, 5, 10 MB |
| Thin line | 0.16 ms | 0 | 1.4 MB | 5 ms, 5, 10 MB |
| No gateway | 0.14 ms | 0 | 1.4 MB | 5 ms, 5, 10 MB |
| Notch and widget | 1.7 ms | 0 | 2.3 MB | 5 ms, 5, 10 MB |
| Both, moving | 1.6 ms | 5 | 2.5 MB | 30 ms, 10 MB |
| Panel open | | | 1.9 MB | 40 MB |
| Glass panel open | | | 2.6 MB | 40 MB |
| Closed again ten times | | | 1.9 MB, 2.5 MB with the glass | 10 MB |

## Next

- Step 8: the sleeping gateway.

## Untested

- Codex, Cursor and the Claude desktop app aren't on this PC. Their waits come from Codex's source and Anthropic's documentation, not from running them.
- Real sleep and real Wi-Fi changes. The parts that notice them are tested with a jumped clock and closed sockets.
- macOS and Linux: only by CI.
- The window manager's share at 8 steps a second is worked out from the measured line (about 4 ms/s), not measured by itself: other programs on this PC keep it busy.
- An administrator's window under the thin line: the code is there, but starting one needs a prompt only a person can answer.
- Two screens, and a real 150% screen.
- The widget after a real restart of Explorer, a real light or left-aligned taskbar, and one that really hides itself: tested with a taskbar of our own that does the same.
- Windows 10.
- The page against real cloud chats, a real desktop app and a real Codex. They aren't on this PC; the tests use stand-ins.
- `install.ps1` and `install.sh` themselves, and `claude-nonstop uninstall` for real: they change startup entries, PATH and certificates, which mustn't happen on this PC. CI runs both.
- The CI changes: nothing was pushed. The builds for ARM64, macOS and Linux have never run.
- `scripts/release.js` with real archives from CI.
- A PC with Smart App Control on, and what an antivirus says to the programs.
- A PC without Microsoft's web view (some Windows 10). The window then opens the page in the browser.
- The page with a screen reader. Names, roles and live regions are there; nobody has listened to it.
