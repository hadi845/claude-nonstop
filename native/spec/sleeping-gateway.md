# The sleeping gateway

Step 8. The gateway is the largest thing in the background: 49 MB in the Linux test, against 2.7 MB for the test notch. This stops it while nobody uses it.

## How it works

The notch program holds the gateway's public addresses. When a connection arrives, it starts the gateway if needed and passes the bytes on both ways. When the gateway has been quiet for 10 minutes, it saves what it must and exits.

- **Passing bytes, not requests.** The notch program never reads or changes traffic, so HTTPS, streaming and everything else stay in the gateway.
- Node can't take over an already open listening socket on Windows, so the bytes have to be passed on. On macOS (`launchd`) and Linux (`systemd` sockets) the system can hold the address and start the gateway itself. Prefer that there.
- Addresses to hold: `127.0.0.1` and `::1` on the main port, and 80, 443 and the SSH tunnel port where the gateway uses them today (`src/server.js`).
- The gateway listens on a private port picked at start. Its host-name check must accept the public ports (`ctx.ports`), and the notch program must refuse connections that don't come from this computer, as `createServer` does.
- While it starts, hold the connection. Never refuse it. Two connections at once must start one gateway.
- If the notch program stops, its helper or the login entry starts the gateway directly, so Claude Code never loses it.

## Starting fast on Windows

The vault key is unlocked by starting PowerShell (`dpapi()` in `src/keystore.js`), which is probably the slowest part. The notch program can unlock it itself with `CryptUnprotectData` and pass it to the gateway through its standard input. Never through the command line, the environment or a file. Keep the PowerShell way for when the notch isn't installed.

## When it must not sleep

- Any open connection, other than the notch's own stream
- A job or import running (`jobs` and `imports` in `src/ui.js`)
- A sign-in or connector sign-in waiting for its answer (`pending` in `src/mcpauth.js`)
- An SSH tunnel set up (`src/ssh.js`)
- A session open that `src/live.js` still knows about

## What must be saved before it sleeps

Kept only in memory today:

- The last 60 events and today's counts (`src/events.js`)
- Which lines are resting, and until when (`busyUntil` in `src/gateway.js`)
- What each Gemini line refused (`geminiLevelRefused` in `src/gateway.js`)
- Model lists (`src/chatgpt-models.js`, `src/google-auth.js`)
- The last live snapshot, so the notch has something to show

Go through every module-level variable in `src/` and decide for each one. This list may be missing some.

## Waking for scheduled work

Before it exits, the gateway writes the next moment it has to run, and why, to `wake.json`. The notch program sets one timer for it. Reasons to wake:

- A sign-in is about to run out (`renewExpiring`)
- An account comes back from its limit
- The daily look for an update, instead of hourly

Usage doesn't need refreshing while nothing runs. Do it when the panel or app opens and the numbers are older than 5 minutes.

A computer that was asleep fires missed timers when it wakes. Wait for the network, then do all the work in one start.
