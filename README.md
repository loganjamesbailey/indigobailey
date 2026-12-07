# Indigo Bailey

The personal site of Indigo Bailey, writer and creative. One page: navigation, an introduction, selected writing, and a contact form.

## Run

```bash
cargo test
cargo run
```

The server listens on `http://127.0.0.1:3000`. `PORT` chooses the port. `BIND` chooses the address and defaults to loopback.

## Contact form

The form checks the name, email, and message, then drops the note. Nothing is stored or emailed. For a real reply, write to hello@indigobailey.life.

## Design

Spacing, type, and color follow `CLAUDE.md`. The tokens live in `src/styles/` and are served with the page.
