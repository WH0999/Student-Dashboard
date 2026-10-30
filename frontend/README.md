# frontend

An Electron application with React and TypeScript

## Recommended IDE Setup

- [VSCode](https://code.visualstudio.com/) + [ESLint](https://marketplace.visualstudio.com/items?itemName=dbaeumer.vscode-eslint) + [Prettier](https://marketplace.visualstudio.com/items?itemName=esbenp.prettier-vscode)

## Project Setup

### Install

```bash
$ npm install
```

### Development

```bash
$ npm run dev
```

### Build

```bash
# For windows
$ npm run build:win

# For macOS
$ npm run build:mac

# For Linux
$ npm run build:linux
```

## Validation and CI

Run these commands from the repository root:

```bash
npm --prefix frontend ci
npm --prefix frontend run lint
npm --prefix frontend run build
```

The build command includes type checking for the Electron main process,
preload scripts, and renderer.

These checks do not launch the Electron application or verify an
installed package.

### Profile API connection

The renderer loads profiles through `window.api.getProfiles()`. The preload invokes
a dedicated IPC handler; Electron Main requests `GET http://127.0.0.1:8081/profiles`.
Only the application window's main frame at the expected renderer URL can use this
handler. The endpoint is fixed, redirects are rejected, and requests time out after
10 seconds. Profile responses are validated before reaching React.

Start the Rust backend separately with `cargo run` from its `backend/` directory,
then start Electron with `npm run dev` from this frontend directory. Opening the
renderer directly in a browser does not provide the preload API.

The dashboard shows loading, empty and error states and lets the user select a
profile. Selection is held in dashboard state and resets when profiles are reloaded
or the app is restarted. Profile creation and schedule loading are subsequent steps;
the lecture status, date and weather still use demo values.

### Profile tests

Run the HTTP client tests from the repository root:

```bash
npm --prefix frontend test
```

The tests cover populated and empty responses, HTTP/network/timeout errors,
invalid JSON and invalid profile models, including unsafe numeric IDs.

For the Electron integration test, first build the real Rust executable with
`cargo build --locked` from the backend worktree's `backend/` directory. With the
documented sibling worktree layout, run this PowerShell sequence from the frontend
repository root:

```powershell
$env:DASHBOARD_TEST_BACKEND = (Resolve-Path '../Student-Dashboard-Backend/backend/target/debug/backend.exe').Path
npm --prefix frontend run build
npm --prefix frontend run test:electron
```

Port 8081 must be free. The test starts a hidden Electron window and the actual Rust
backend using a new temporary database, creates two test profiles there, and checks
empty/populated UI states, profile selection, a backend failure and IPC sender
validation. It stops only its own backend process and removes its test database.
Existing profiles are never used or modified. These tests run locally; the current
CI workflow does not invoke them yet.

### Timetable date rollover

The timetable derives its query date from the live clock in `Europe/Berlin`.
Crossing midnight reloads the schedule. Responses are associated with their profile,
date and retry attempt, so previous-day data is hidden while the new day loads.
Window focus and visibility changes refresh the clock after returning to the app.

`npm test` includes calendar-date checks for winter/summer midnight, year and leap-day
boundaries and the autumn clock change. To test the actual UI and IPC path with a
controlled clock and backend responses, run from the repository root:

```bash
npm --prefix frontend run build
npm --prefix frontend run test:timetable
```

This test starts a hidden Electron window and mocks backend responses in its own
Main process. It does not contact the running Rust backend or modify saved profiles.
It checks automatic rollover, pending requests, stale responses, errors and retries,
and verifies that the second timer does not cause repeated requests on the same day.

### GitHub Actions

GitHub Actions runs frontend and backend checks for pull requests
targeting `main` and pushes to `main`. The required `CI gate` succeeds
only when both `Frontend checks` and `Backend checks` succeed.

Backend validation includes formatting, Clippy, automated tests,
a build, and an HTTP startup smoke test.

Merging also requires one approving review and an up-to-date branch.
Automated frontend application tests and installer packaging are
not included in this workflow yet.
