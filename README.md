# RichSnackRack V3

SnackRack is a small snack shop: browse and search products, build an order, check out as a guest or a user, and review what you bought. This repository is the Rust port of [RichSnackRackV2](https://github.com/rhaynes123/RichSnackRackV2), which is written in C# with ASP.NET Core.

It is a sandbox for trying [Laravel for Rust](https://crates.io/crates/laravel-rust), a beta framework. It isn't meant for production. Read [Known gaps](#known-gaps) before you put it on a public server.

## Run it

You need Docker and Rust 1.99 or later.

```sh
docker compose up -d                # Postgres with pgvector, Ollama and the embedding model
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed
cargo run
```

Open <http://localhost:8000>. To turn on search by meaning, open **Admin**, then **Backfill Embeddings**, and select **Generate Missing Embeddings**.

To run the app in Docker too:

```sh
export APP_KEY=$(cargo run -q -- key:generate --show)
docker compose --profile app up -d --build
```

Run the tests with `cargo test`. They need the Postgres container. They don't need Ollama.

## What V2 became

| V2 | V3 |
| --- | --- |
| Razor Pages | MiniJinja views in `resources/views` |
| `fetch` and hand-written rendering for "Add" | [HTMX](https://htmx.org), which swaps in the server's markup |
| EF Core | Laravel models and queries |
| Marten event store and projection | An `order_events` table, written in the same transaction as the order |
| ASP.NET Identity | Laravel session authentication |
| `OllamaSharp` | `laravel::ai` |
| Hot Chocolate | [async-graphql](https://crates.io/crates/async-graphql) |
| Hosted service that expires orders | A Laravel tick inside the server process |
| xUnit, Testcontainers and Playwright | `cargo test` against real Postgres |

There is no Node build. Bootstrap and HTMX are files in `public/vendor`.

## How the code is laid out

Each feature is one folder in `src/features`, with its handlers, its rules and a `SPEC.md` that numbers its acceptance criteria.

| Path | Holds |
| --- | --- |
| `src/features/orders` | The order commands, the event types and the status rules |
| `src/features/products` | The menu, both kinds of search, and embeddings |
| `src/features/customers` | Guest checkout |
| `src/features/reviews` | Writing and listing reviews |
| `src/features/admin` | Backfill, search logs and sales |
| `src/features/accounts` | Register, log in and log out |
| `src/graphql` | The API at `/graphql` |
| `src/models` | One file per table |
| `src/routes.rs` | Every URL |

Every change to an order goes through `src/features/orders/commands.rs`. A command locks the order's row, checks the move with `OrderStatus::after`, then stores the event and the new state in one transaction. In V2, submitting, cancelling and expiring skipped the event store, so its events could disagree with the order.

## What works differently from V2

- URLs are resources, such as `/orders/{order}/items`, and not page handlers.
- Opening the order page never writes. V2's `?productId=` link added the product. Here the link selects it, and you select **Add**.
- An order starts with its first product, so an empty order can't exist.
- Guest checkout refuses an order that isn't pending. V2 would submit a cancelled order again.
- Adding to a closed or unknown order, or adding an unavailable product, is an error. V2 returned the old items, created the order, or returned an empty list.
- Changing a closed order returns 409. V2 returned 400.
- Logging in or registering from checkout returns you to the order.
- A guest who opens **Write a review** is sent to the login page. V2 answered 403.
- Review search finds text inside titles, comments and product names. V2 needed an exact match.
- Public pages and the API show the part of an email before the `@`. V2 showed the whole address.
- GraphQL pages go forward only, with `first` and `after`. `where` filters on `name` and `price`, and `order` takes one field. Decimals are strings.
- A database failure shows the error page. V2 redirected back with a message.

## Known gaps

V2 has these gaps too. They are kept because this is a sandbox:

- The admin pages have no login. Anyone can read sales, with customer emails, and start a backfill.
- The home page lists every order, with customer names, to everyone.
- Anyone who has an order's ID can change it while it is pending.
- Registering claims guest orders with the same email and phone number, and nothing checks that you own the email address.

## License

[Apache 2.0](LICENSE). Bootstrap (MIT) and HTMX (0BSD) keep their own licenses.
