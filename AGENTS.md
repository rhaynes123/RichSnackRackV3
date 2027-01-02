# Guide for coding agents

SnackRack V3 is a Rust port of a C# app, built with Laravel for Rust (`laravel-rust` 0.7). It is a sandbox and a way to learn Rust, so prefer code that reads plainly over clever code. `README.md` has the setup and the layout.

## Before you change code

1. Read the `SPEC.md` in the feature's folder.
2. Read the framework guide for any API you use. Don't guess from Laravel PHP or from Axum. The guides for the installed version are Markdown files:

   ```sh
   ls ~/.cargo/registry/src/*/laravel-rust-0.7.*/docs
   ```

## Commands

| Task | Command |
| --- | --- |
| Start Postgres and Ollama | `docker compose up -d` |
| Run the app | `cargo run` |
| Run a framework command | `cargo run -- route:list` |
| Test | `cargo test` |
| Test one feature | `cargo test --test orders` |
| Format | `cargo fmt` |
| Lint, as CI does | `cargo clippy --all-targets -- -D warnings` |
| Update `schema.graphql` | `UPDATE_SCHEMA=1 cargo test --test graphql` |

Run format, lint and tests after every change.

## Rules

- Change orders only through `src/features/orders/commands.rs`. It holds the row lock and writes the history.
- Put a new status move in `OrderStatus::after` and nowhere else.
- Never change the stored shape of an `OrderEvent`. Old rows must still load. Add a variant.
- Web pages and GraphQL resolvers call the same functions. Don't write a rule twice.
- Prices are `Decimal`. Never convert one to a float.
- Add a migration for a schema change. Don't edit a migration that is on `main`.
- Load relationships with `.with(..)`. Reading one that isn't loaded panics.
- In GraphQL, turn unexpected errors into `internal(..)`, so clients never see their details.
- Don't put a user's email on a public page. Use `User::display_name`.
- Return early. Write a comment only for a reason that the code can't show.
- Test through HTTP and check stored state. Don't mock the database. Fake Ollama with `support::embed_as`.
- Use model factories, such as `Product::factory()`, only in tests and seeders. They save made-up rows.
- Update `SPEC.md` when behavior changes, and add a line to `CHANGELOG.md`.

## Traps

- `{% for x in list if thing %}` still evaluates `list` when `thing` is false. Write `(list if thing else [])`.
- Error pages in `resources/views/errors` must not use `session()`. An error can happen before the session starts.
- Each test request starts without cookies. Chain `.with_cookies_from(&response)` to keep a session.
- Ollama's vectors must have 768 numbers. Another model needs a migration, a new `DIMENSIONS` value and a new backfill.

## Smoke test

Run this in a browser when a change touches pages. Start with `docker compose up -d` and `cargo run`.

1. Select **Generate Missing Embeddings** in the admin pages. The count drops to 0.
2. Search products for `citrus fruit`. The result is Orange.
3. Create an order. Add Snickers twice and Orange once. The URL changes to `/orders/{id}/edit` and the total is $4.75.
4. Submit as a guest. You reach the details page.
5. Register from that page. You return to the order.
6. Submit. The order shows as submitted.
7. Open **My Orders** and write a review. The review replaces the link.
8. Post `{ me { userId } }` to `/graphql` without a session. The error code is `AUTH_NOT_AUTHENTICATED`.

## Git

- Branch from `main`. Don't force-push `main`, and don't skip hooks.
- Never commit `.env`.
