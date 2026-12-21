# Yoin UI

Preact widgets compiled into the Rust binary: the public comment widget (`client`) and the admin console (`admin`).

## Setup

```bash
pnpm install
```

Docker and `pnpm-lock.yaml` use **pnpm**; [build.rs](../build.rs) shells out to **npm** (`npm run build`). Either package manager works locally.

## Development

- `npm run client:dev` — widget playground at http://localhost:3000/client.html, proxies `/api` to `127.0.0.1:7410`
- `npm run admin:dev` — admin playground at http://localhost:3001/admin.html

## Build and check

- `npm run build` — bundles both entries into `dist/client` and `dist/admin`
- `npm run client:build` / `npm run admin:build` — one entry only
- `npm run check` — `tsc --noEmit`
- `npm run lint` — `oxlint`
- `npm run lint:fix` — `oxlint --fix`
- `npm run fmt` — `oxfmt`
- `npm run fmt:check` — `oxfmt --check`

## UI E2E tests

Playwright tests live in `ui/e2e/`. They run the real compiled widget and admin bundles
against a real Rust backend on an isolated in-memory SQLite database (port `7420` by
default):

```bash
pnpm exec playwright install chromium
pnpm e2e
```

- `pnpm e2e` builds both UI bundles first, then starts the backend automatically.
- `pnpm e2e:headed` runs the same tests with a visible browser window.
- `E2E_PORT=7421` overrides the backend port.
- `E2E_BROWSER_CHANNEL=msedge` uses an installed Edge/Chrome channel instead of
  Playwright's bundled Chromium.

The tests serve small HTML shells at `/__e2e/client/*` and `/__e2e/admin` via
Playwright route interception. Those shells load the production `/static/client.js` and
`/static/admin.js` bundles from the backend and mount `YoinClient` / `YoinAdmin`, so no
Node dev server is needed. Failures write traces and screenshots to `ui/test-results/`;
CI also writes an HTML report to `ui/playwright-report/`.
