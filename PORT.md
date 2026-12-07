# Port

The Next.js site is now a Rust server. `cargo test` is the check. `cargo run` serves the page on `127.0.0.1:3000`.

## What moved

| Before | Now |
| --- | --- |
| `src/app` and `src/components` (React) | `src/render.rs` plus `assets/site.css` |
| Client scroll and mobile menu | `assets/site.js`, threshold from `src/nav.rs` |
| Contact form that cancelled submit | `POST /contact` validates, then discards the note |
| `public/` fonts, portrait, favicon | Compiled into the binary and served by allow-list |
| Design tokens in `src/styles` | Same files, served at `/styles/` |

Copy, section order, palette, and type are the same. The four pieces are still The Quiet Between, Pressed Flowers, On Borrowed Light, and Midnight Correspondences.

## What changed on purpose

- The form used to do nothing. It now checks the fields on the server and answers in the page. The note is not stored, logged, or emailed.
- A successful submit returns `303` to `/?received=1` so a reload does not send the note again.
- The navigation scroll threshold is one Rust constant written into the page. The script does not keep its own copy.
- Focus outlines and a skip link were added. Work cards no longer use a pointer cursor, because they are not actions.
- The email address is a `mailto:` link.
- Instagram and Substack still go nowhere. The old site had no real URLs.

## Run

```bash
cargo test
cargo run
```

`PORT` sets the port. `BIND` sets the address and defaults to `127.0.0.1`.
