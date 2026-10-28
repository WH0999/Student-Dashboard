# Backend tests

Run from `backend/`:

```sh
cargo test
cargo test --test api
cargo test --test storage
```

Structure:

- `api.rs`: integration test entry point for the HTTP API.
- `api/profiles.rs`: requests through the production Axum router, checking status codes, JSON responses, validation and error handling.
- `storage.rs`: integration test entry point for database operations.
- `storage/profiles.rs`: generated IDs, persistence, independent updates and parameterized SQL with special characters.
- `common/mod.rs`: isolated in-memory SQLite database with production migrations for each test.

API tests cover create/load/update, trimmed values, missing profiles, invalid IDs, blank fields, malformed JSON, missing/unknown/wrongly typed fields, unsupported content types and database failures. Failed writes must leave stored profiles unchanged.

No test opens a network port or accesses `dashboard.db`. The API suite uses Tower to send requests directly through the same router used by the server.

The backend modules are exposed through `src/lib.rs` so integration tests can import them. `HttpServer::router` builds the router separately from starting the listener, and `AppState::from_database` accepts the database pool supplied by the caller.

When adding another feature, add its API tests under `api/` and its persistence tests under `storage/`, then register each module in the corresponding entry point.

## Extended coverage (2026-10-28)

- `api/subjects.rs`: links, notes, course checks, request limits, schedule input errors and regression tests for missing subjects routing / incorrectly wired link updates.
- `storage/subjects.rs`: link CRUD and profile isolation, note upserts, subject synchronization, foreign keys and cascading profile deletion.
- `schedule.rs`: day filtering/sorting, ISO week year boundaries and lecture JSON defaults.

Two active API regression tests currently fail against the production router. See `../BACKEND_REVIEW.md` for findings and test results. If `target/debug/backend.exe` is locked by a running server, use `cargo test --target-dir target/review`.

## Clean-code refactoring

See `../CLEAN_CODE_REVIEW.md` for the current review and renamed Rust APIs. The routing defects described above were fixed before that refactoring; all 26 tests now pass. `profile.rs` tests campus/course normalization, and `schedule.rs` also covers borrowed optional lecture metadata.
