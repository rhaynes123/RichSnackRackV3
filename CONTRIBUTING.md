# Contributing

People and coding agents follow the same steps. The code rules are in [AGENTS.md](AGENTS.md).

1. Set up the app with [README.md](README.md#run-it).
2. Create a branch from `main`, such as `feat/order-notes`.
3. Write the new behavior as a numbered criterion in the feature's `SPEC.md`.
4. Write a test for the criterion, then the code.
5. Run the checks that CI runs:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

6. If pages changed, follow the smoke test in `AGENTS.md`.
7. Add a line under `[Unreleased]` in `CHANGELOG.md`.
8. Open a pull request that says why the change is needed and how you checked it.

## Add a feature

1. Create `src/features/<name>/mod.rs` with the handlers, and add the module to `src/features/mod.rs`.
2. Name handlers after what they do to a resource: `index`, `create`, `store`, `show`, `edit`, `update` or `destroy`. When none fits, add a resource. Submitting an order is `submissions::store`.
3. Add the URLs to `src/routes.rs`.
4. Put the views in `resources/views/<name>`.
5. Write `src/features/<name>/SPEC.md` and `tests/<name>.rs`.

## Commit messages

Use `type(scope): subject`, such as `fix(orders): refuse guest checkout on a closed order`.
