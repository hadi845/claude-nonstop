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

## Next

- Part 1: connection problems and honest messages.

## Untested

- Nothing yet.
