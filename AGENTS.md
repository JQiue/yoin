# Agent.md

Embeddable comment system: Axum + SQLx backend, Preact widget + admin UI compiled into the binary.

## Architecture

Code is organized by business domain under [src/domains/](src/domains/), with infrastructure in [src/shared/](src/shared/). Each domain keeps its own `handler.rs`, `service.rs`, `repository.rs` (plus `repository/` SQL files), `model.rs` (plus `model/` row/DTO files), and optional `admin.rs` for admin HTTP endpoints:

- [src/domains/identity/](src/domains/identity/) — users, auth/JWT, OAuth providers + OAuth client.
- [src/domains/site/](src/domains/site/) — site CRUD, public config, in-process `SiteConfig` cache.
- [src/domains/rbac/](src/domains/rbac/) — single authorization boundary (`RbacService`), RBAC bootstrap, permissions/roles, role/binding admin.
- [src/domains/moderation/](src/domains/moderation/) — moderation provider config and pluggable LLM/noop engine.
- [src/domains/comment/](src/domains/comment/) — comments, replies, visibility, rate limiter, admin moderation queue.
- [src/domains/reaction/](src/domains/reaction/) — reaction upsert/list/summary.
- [src/domains/subscription/](src/domains/subscription/) — subscription routes/types (service remains TODO).
- [src/shared/](src/shared/) — config, DB/SQLx helpers, error/response, extractors, guest id, rate limiter primitive, avatar, pagination, assets, health.

Request flow: `handler` → `state.services.<domain>` → domain repository → model. Do not run SQLx queries from handlers. Permission checks live inside domain services through `RbacService`; handlers do not call RBAC directly. Admin HTTP routes are grouped in [src/app.rs](src/app.rs), not in a separate business domain.

`AppState` only holds `jwt_key` and the `Services` bundle. Site config cache belongs to `SiteService`, comment rate limiting to `CommentService`, and guest identity to [src/shared/guest.rs](src/shared/guest.rs). There is no parallel `AppState.is_admin` cache; super-admin checks go through RBAC.

Routes are nested under `/api` in [src/app.rs](src/app.rs). Static widgets: `/static/client.js`, `/static/admin.js`.

## API conventions

- Success: `ApiResponse::success(data)` → HTTP 200, `{ "code": "ok", "msg": "success", "data": ... }` ([src/shared/response.rs](src/shared/response.rs)).
- Client errors: `AppError::Client` helpers (`bad_request`, `forbidden`, `user_not_found`, …). `code` is a snake_case `ErrorCode` string such as `invalid_credentials` ([src/shared/constants/error_codes.rs](src/shared/constants/error_codes.rs)).
- Infra/DB errors: `.with_op("short operation")` → `AppError::Internal`. Never leak internals to clients.
- JSON bodies: `AppJson<T>`, not raw `Json<T>`.
- Auth: Bearer JWT. Public routes use `OptionnalAuth`; private/admin use `RequireAuth`.
- Permission strings live in [src/domains/rbac/permissions.rs](src/domains/rbac/permissions.rs) (`site.manage`, `comment.moderate`, …). First registered user gets global `super_admin` and a default site.

Do not “fix” `OptionnalAuth` unless the task is a rename.

## Build and test

Default DB feature is `sqlite`. Env via `envy` + optional `.env` ([src/shared/config.rs](src/shared/config.rs)): `DATABASE_URL`, `HOST`, `PORT`, `JWT_KEY` (≥32 chars). Unset `JWT_KEY` uses an ephemeral key (tokens die on restart). Default listen: `127.0.0.1:7410`.

```bash
cargo run
cargo +nightly fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Integration tests: [tests/integration_test.rs](tests/integration_test.rs) + [tests/common/mod.rs](tests/common/mod.rs) (`sqlite::memory:`, `TEST_JWT_KEY`). Run with `cargo test --test integration_test`. Each test should use `test_app()`; do not share DB state.

`cargo build` / `cargo test` compile-time `include_str!` the UI bundles ([src/shared/assets.rs](src/shared/assets.rs)). [build.rs](build.rs) runs `npm run build` in `ui/` unless `YOIN_SKIP_UI_BUILD=1`. Skip only if `ui/dist/client/client.js` and `ui/dist/admin/admin.js` already exist.

Migrations run at startup by default; `cargo run -- migrate` applies them and exits, `YOIN_MIGRATE=0` skips them on startup (containers and serverless platforms). Vercel deploys run the container image from [vercel.json](vercel.json) against Postgres — see [docs/src/dev/deployment.md](docs/src/dev/deployment.md).

Debug `cargo run` also starts the frontend dev servers and stops them on Ctrl-C ([src/ui_dev.rs](src/ui_dev.rs)): widget playground on `http://localhost:3000/client` and admin playground on `http://localhost:3001/admin`, both proxying `/api` to `127.0.0.1:7410`. `YOIN_UI_DEV=admin` (or `client,admin`) selects a subset, `YOIN_UI_DEV=0` starts the API alone. A port already in use is reused, never killed. Release builds and containers spawn nothing.

CI: [.github/workflows/check.yml](.github/workflows/check.yml) (`fmt` nightly, clippy + tests on stable). Rustfmt: [rustfmt.toml](rustfmt.toml) (`tab_spaces = 2`, edition 2024).

Migrations: SQLx migrations live in [src/shared/migrations/](src/shared/migrations/) with per-backend SQL, registered in [src/shared/migrations.rs](src/shared/migrations.rs); enums used by models live in [src/shared/enums.rs](src/shared/enums.rs). Existing databases are baselined from `seaql_migrations` automatically.

## Pitfalls

- Local UI build in `build.rs` is **npm**, not pnpm. The Docker/UI workspace uses **pnpm**, and `pnpm install` fails with `ERR_PNPM_IGNORED_BUILDS` unless [ui/pnpm-workspace.yaml](ui/pnpm-workspace.yaml) — which holds `allowBuilds` — sits next to the manifest, so the Dockerfile must `COPY` it before installing. Do **not** add a `packageManager` field to [ui/package.json](ui/package.json): pnpm 12 then wants to write `packageManagerDependencies` into the lockfile and refuses under `--frozen-lockfile` (`ERR_PNPM_FROZEN_LOCKFILE_WITH_OUTDATED_LOCKFILE`). The version comes from the pinned `node:24.14.0-slim` image via corepack.
- `TESTING.md` layout/commands are stale (`cargo test --test integration`, empty `tests/unit/`, tarpaulin). Prefer CI commands above.
- [README.md](README.md) is a stub. Product status: [CHANGELOG.md](CHANGELOG.md) (`0.0.1` draft; OAuth/moderation/admin tabs not fully E2E).
- RBAC bootstrap: [src/docs/bootstrap_rbac.md](src/docs/bootstrap_rbac.md).
- Rate limiter and site-config cache are in-process mutexes owned by `CommentService` and `SiteService` ([src/shared/rate_limit.rs](src/shared/rate_limit.rs), [src/domains/site/service.rs](src/domains/site/service.rs)); do not treat them as distributed.
- `main` leaks a `'static` `DatabaseConnection`; repositories take `&'static DatabaseConnection`.
- CORS is permissive. `RemoteIp` trusts `X-Forwarded-For` only from loopback/private peers.
- The runtime image is `scratch` and carries only the binary plus the Debian CA bundle `COPY`d in [Dockerfile](Dockerfile). Drop that line and LLM moderation silently fails (TLS to the provider cannot verify), because `async-openai`/reqwest use `rustls-native-roots` and read `/etc/ssl/certs`. sqlx (Postgres) and ureq (OAuth) bundle their own roots.

## Frontend

[ui/](ui/) is a self-contained npm package (Preact + Vite + Tailwind v4), not a folder of the Rust crate. Do not use React APIs or invent a `pnpm dev` script.

Commands, run in `ui/`:

- `npm run client:dev` — widget playground (`http://localhost:3000/client.html`; proxies `/api` to `127.0.0.1:7410`)
- `npm run admin:dev` — admin playground (`http://localhost:3001/admin.html`)
- `npm run build` — production bundles for `client` and `admin`
- `npm run lint` — `oxlint`
- `npm run fmt` — `oxfmt`
- `npm run fmt:check` — `oxfmt --check`
- `npm run check` — `tsc --noEmit`
- `pnpm exec playwright install chromium` — install the E2E browser once
- `pnpm e2e` — build UI bundles and run Playwright UI E2E against an isolated in-memory backend; use `E2E_BROWSER_CHANNEL=msedge` to run against installed Edge

Local UI builds in [build.rs](build.rs) use **npm**; Docker and `ui/pnpm-lock.yaml` use **pnpm**.

Docs: [Vite](https://vite.dev/guide/), [Oxc](https://oxc.rs/docs/guide/introduction).
