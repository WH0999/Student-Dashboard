# Backend tests

Run from `backend/`:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo build --locked
```

Rustup selects the toolchain defined in `../rust-toolchain.toml`.

## Test structure

- `api.rs`: entry point for HTTP API integration tests.
- `api/profiles.rs`: profile requests, validation, and error handling.
- `api/subjects.rs`: subject, link, note, and schedule request validation.
- `storage.rs`: entry point for database integration tests.
- `storage/profiles.rs`: profile persistence, updates, and SQL parameters.
- `storage/subjects.rs`: links, notes, profile isolation, and foreign keys.
- `profile.rs`: campus and course normalization.
- `schedule.rs`: day and ISO week selection, sorting, and lecture JSON.
- `common/mod.rs`: isolated in-memory SQLite databases with production migrations.

API tests send requests directly through the production Axum router
using Tower. Database tests use isolated in-memory databases rather
than the application's `dashboard.db`.

The Rust test suites do not require a running backend server or
access to the external Rapla service.

## CI HTTP smoke test

The CI workflow separately starts the compiled backend binary in a
temporary working directory. Its SQLite database is created there.

The smoke test waits for startup and requests
`http://127.0.0.1:8081/`. It requires HTTP 200 and this response:

```text
Dashboard API by Kristian & Julian
```

Cleanup terminates and waits for the backend process before deleting
the temporary directory. The server log is printed for diagnosis.

The smoke test verifies startup and the root endpoint. It does not
replace the API and database integration tests or validate a packaged
desktop application.