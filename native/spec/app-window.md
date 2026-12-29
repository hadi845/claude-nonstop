# The app window

Pictures: `native/design/screens/app-*.jpg`. Source: `Main.dc.html`, `Sessions.dc.html`, `Apps.dc.html`, `Settings.dc.html`.

Two separate steps: first the page gets its new look (step 5), then it gets its own window (step 6). The page must keep working in a normal browser, for people without the native parts.

## Step 5: the look

Restyle `src/ui/index.html`. It stays one file served by the gateway.

- **Keep every feature.** Before you change anything, list each dialog, form, state and message in the current page, and tick them off at the end. Anything with no picture gets the same materials.
- **Colours: black, white and orange only.** No green, red or blue anywhere in this window. Say "Back 7:00 PM" or "Sign in again" in words.
- **Font:** Archivo, from `native/design/fonts`. The page's security policy blocks outside files, so copy the two web font files into `src/ui`, serve them from the gateway and add `font-src 'self'`. Keep the rest of the policy as strict as it is.
- **Contrast:** text on glass must reach 4.5 to 1 on the brightest wallpaper behind it. Check over a white window.

### Materials

| Name | Value |
|---|---|
| Orange | `#FF7A1A`, hover `#FF9A4D`, black text on it |
| Window | `rgba(7,5,4,.7)`, blur 30 px, saturation 150%, border white 20%, top highlight white 28% |
| Card | white 6.5%, border white 12% |
| Button | white 11%, 40 high (34 small), radius 10 |
| Selected tab | white 20% |
| Meter | 6 high (4 in the list), track white 16%. Orange for the active line, `#E9E2DB` for the others |
| Text | `#FFFFFF`, second level `#D8D0C9`, third `#CFC7C0` |

All of it is in the `<style>` block at the top of `Main.dc.html`.

### Lines screen

- The cable starts at the socket on the top card's left edge, never at the globe or timer. It ends in the active line's port. Drag the plug to another port to use that line.
- The globe turns into the timer dot by dot, and back. The dots are the same ones: they move.
- `native/design/code/cable.js` and `globe.js` hold both, taken from your current page and changed. `Main.dc.html` shows how they are called. Keep the current page's own way of finding the user's and the server's location: the design uses fixed places.
- Stop both when the window is hidden or minimised, and when nothing moves. With reduced motion, show them still.

### Settings

Three sections: Notch and widget, General, Models and apps. The picture at the top of the first shows the choices live. Read the real models from `modelChoices` in the snapshot: the names in the design are examples.

Account names, numbers and times in the pictures are made up.

**Light theme.** The page has one today, but it hasn't been designed for the new look. Keep it usable with the same layout and materials in light tones, and show me before you finish.

Update `DESIGN.md` and `PRODUCT.md` to describe the new look when it is done.

## Step 6: the window

`native/app`, Tauri 2.

- It loads the gateway's page at its local address. It asks the gateway for a one-time link with the notch token (`POST /api/app-link`), and opens that. The link works once, for 30 seconds, and sets the same cookie as `claude-nonstop ui`. The token never appears in the address, on a command line or in a log.
- The page may use four window functions: minimise, maximise, close, drag. Nothing else from Tauri is open to it. Limit them to the gateway's address.
- No system title bar. The page draws its own, only when it runs in the window.
- **Glass.** The desktop must show through. Use Acrylic on Windows and vibrancy on macOS. Tauri's documentation warns that Acrylic can be slow while dragging and resizing on some Windows versions, so test it. If it is, switch to Mica while moving. On Linux, use a transparent window where the desktop supports it, and a solid dark one elsewhere.
- **Closing ends the process.** Not hidden, not in the tray. The gateway, notch and widget keep running.
- One window only: opening again brings it forward. It remembers its size and place.
- It opens from the Start menu, "Open app" in the panel, and `claude-nonstop ui`. `claude-nonstop ui --browser` keeps the old way, and is used by itself when the app isn't installed.
- If the gateway isn't answering, start it and show a plain "Starting" screen. After 10 seconds, say what is wrong and offer Try again.
