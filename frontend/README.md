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

GitHub Actions runs these checks for pull requests targeting `main`
and pushes to `main`. The required `CI gate` succeeds only when
`Frontend checks` succeeds.

Merging also requires one approving review and an up-to-date branch.
Backend checks, automated application tests, and installer packaging
are not included in this workflow yet.
