# Review

Severity: CRITICAL, HIGH, MEDIUM, LOW. Lines refer to this branch.

No open CRITICAL findings. The controls below are in this port.

## Fixed

### CRITICAL — one CSRF token must not serve every visitor

The form token is a per-browser `__Host-` cookie, compared with the posted field, and accepted only when both are 64 lowercase hex characters.

- `src/http.rs:247` cookie parse
- `src/http.rs:314` `HttpOnly; Secure; SameSite=Strict; Path=/` and no `Domain`
- `src/http.rs:364` compare

### CRITICAL — request paths must not read the repo

Static files are an allow-list after one percent-decode. `..`, NUL, and controls are rejected. `src/assets.rs:88`.

### HIGH — posted notes must not come back as HTML

Field text is escaped and bidi overrides are stripped. `src/escape.rs:6`. A successful submit does not echo the note. `src/http.rs:96` treats only the exact query value `1` as the confirmation flag.

### HIGH — a flood must not mint tokens, and a reload must not resubmit

Bodies are capped at 16 KiB (`src/http.rs:19`). Past the rate limit, a request with no cookie gets a static response. Success is `303` to `/?received=1` (`src/http.rs:295`).

## Open

### HIGH — one rate bucket for the whole process

`src/http.rs:41` allows 30 posts per minute for every caller together. `src/http.rs:57` does not know who sent them. One loop can make the form return 429 for everyone else until the minute turns. The form does not store or send the note, so the damage is the form being busy.

### HIGH — the form does not work on plain HTTP off localhost

`src/main.rs:20` speaks HTTP and binds loopback unless `BIND` is set. The cookie is `Secure` (`src/http.rs:314`). Browsers store that on `http://127.0.0.1` and on HTTPS, and drop it on `http://` to any other host, so every submit then fails the token check. Put TLS in front before binding a public address.

### MEDIUM — "Read More" is not a control

`src/render.rs:220`. The cards show the whole blurb and a "Read More" label. There is no further text in the source, so this port does not invent essays. The label still promises a destination the page does not have.

### MEDIUM — social links are placeholders

`src/render.rs:283`. Instagram and Substack are `href="#"`. The previous site had the same empty targets.

### MEDIUM — email checks are ASCII only

`src/contact.rs:105`. Internationalized addresses are rejected. The check is linear. It will refuse some real addresses.

### MEDIUM — several measurements are not design tokens

`assets/site.css:107` (12px blur), `assets/site.css:167` (60px), `assets/site.css:228` (900px), `assets/site.css:298` (200px), `assets/site.css:511` (500px), and `assets/site.css:632` (768px) match the previous page. Replacing them with the nearest Fibonacci step would move the layout.

### MEDIUM — the confirmation flag is not a receipt

`src/http.rs:96`. Anyone can open `/?received=1` and see the same sentence. It does not prove a note was checked, and it contains no note.

### LOW — initial scroll state is a constant call

`src/render.rs:119` calls `is_scrolled(0)` and `src/render.rs:142` calls `menu_locks_scroll(false)`. The live scroll and menu behavior is in `assets/site.js`. The Rust functions cover the first paint.

### LOW — an unused font is in the binary

`src/assets.rs:78` embeds `New Order Regular.woff2`. No stylesheet requests it. It was a public file on the old site.

### LOW — length mismatch returns early in the token compare

`src/http.rs:364`. Different lengths return before the byte walk. Accepted tokens are fixed at 64 characters.

### LOW — no license file

The tree has no `LICENSE`. `public/fonts/` ships Stolzl, Neue Kabel, and New Order without a grant in the repo. This port did not add a license and did not remove the files the page needs.
