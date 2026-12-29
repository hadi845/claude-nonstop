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

## Next

- Step 2: the closed notch on Windows. Rust isn't installed on this PC yet.

## Untested

- Codex, Cursor and the Claude desktop app aren't on this PC. Their waits come from Codex's source and Anthropic's documentation, not from running them.
- Real sleep and real Wi-Fi changes. The parts that notice them are tested with a jumped clock and closed sockets.
- macOS and Linux: only by CI.
