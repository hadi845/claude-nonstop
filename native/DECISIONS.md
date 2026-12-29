# Decisions

Made without asking, as `native/BRIEF.md` says. Newest last.

1. **The handoff folder moved to the top of the repository.** `PROMPTS.md` says its contents belong beside `src`. They were one level too deep, in `claude-nonstop-handoff/`.
2. **Fixed the tests before starting.** Eight failed on this PC before any change, so "tests pass" would have meant nothing. Two of the causes were real bugs, not test problems (see `PROGRESS.md`).
3. **`CLAUDE.md` says the rules in the brief win over its own.** It says "ask me" in several places, and the brief says not to.

## Part 1

4. **503 after the wait, as the brief says, though 408 would read a little better.** Both are sent again by Claude Code and both show our text. At the very end Claude Code adds "This is a server-side issue, usually temporary" after a 503, and nothing after a 408. The brief asks for a 503 by name, and it's also what Codex sends again. To change it: the first `return` with `connection` in `reply()` in `src/causes.js`.
5. **424 for "fix something first".** Signed out, a key not accepted, everything paused. With 401 or 403, Claude Code adds "Failed to authenticate" and VS Code offers its own sign-in, which isn't the one that's missing.
6. **No Stop hook for VS Code.** Tested with the extension's own program (2.1.358): Claude Code already continues a reply that was cut off. A Stop hook made it continue twice and showed "stop hook problem".
7. **Token counting isn't held.** Claude Code estimates the count by itself when it can't get it, so waiting would only slow it down.
8. **Another service may take over only while the first one really can't be reached.** The brief wants other lines tried, and no conversation moved by being offline. So the first service is checked again right before a request goes to another one.
9. **A key that isn't accepted has its own verdict, `refused`.** It rests like one without credit, but is never called "out of credit".
10. **A server error (5xx) keeps the service's own status.** Claude Code picks its waiting time by it, and it isn't the account's fault, so no other line is tried. This is as before; only the words are new.
11. **The supervisor listens to more failures.** Claude Code reports a key without credit as `unknown`, which the old hook didn't match, so a session on API keys never moved on. Every failure is still confirmed before anything moves.
12. **The reply of a finished turn is no longer written to the supervisor's event file.** It was there for a moment on every turn and nothing used it.

## Step 1

13. **`fs.watch` alone, without a POST from each process that writes `state.json`.** See `architecture.md`.
14. **Other tools are `thinking` during a request and `working` between a tool call and the next request.** The spec had `working` for any request. This way the states mean the same as with hooks. For it, a reply that passes through is searched for the few fixed words that mark a tool call, and nothing else.
15. **A request is cancelled when its client leaves before the answer starts.** It used to run on, which spent usage on an answer nobody got. It's also how a stopped turn is seen before Claude Code 2.1.335.
16. **A session on API keys looks for a free account while a turn runs,** not every 5 minutes around the clock.
