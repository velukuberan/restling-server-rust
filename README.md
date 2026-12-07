# Restling Server (Rust)

Restling Server is the multi-user backend for Restling, an API-client application.

This repository is the **Rust implementation** of Restling Server. It ports the Python implementation preserved in [`reference/python/`](reference/python/), which defines the required behaviour, security invariants, and REST API contracts.

It supports centrally hosted and privately self-hosted deployments using the same application architecture, PostgreSQL persistence, and REST API contracts.

## Project Status

**Port in progress.** The server runs with configuration, the database pool, and the `/health` and `/ready` endpoints; features are ported next.

| Area | Status |
| --- | --- |
| Reference baseline | Frozen at `restling-server` @ `3af529e` (RS-003) |
| Governing documents | Adapted for Rust |
| Execution model | Decided: asynchronous — tokio, axum, sqlx (DEC-003) |
| Infrastructure and tooling | In progress — CI, settings, database pool, `/health`, `/ready` |
| Users feature (RS-003 parity) | Planned |
| Projects, collections, environments, synchronization | Future milestones |

The first porting target is the RS-003 user-management feature of the reference: account provisioning and lifecycle, authentication, session management, account recovery, email changes, system roles, security auditing, and the administrator CLI.

A capability is considered ported only when its behaviour has been verified against the reference implementation.

### Open decisions

- Email-address normalization compatible with data created by the reference.
- Adoption of databases created and migrated by the reference.

## Reference Baseline

[`reference/python/`](reference/python/) is a frozen, read-only copy of the Python implementation. Its origin and update procedure are recorded in [`reference/PROVENANCE.md`](reference/PROVENANCE.md).

- Do not edit files in `reference/python/`.
- The Rust implementation must match the reference behaviour — API contracts, status codes, error envelopes, headers, and security behaviour — unless a deliberate difference is agreed and documented.

Until the corresponding Rust features exist, the reference [`README.md`](reference/python/README.md) describes the API, configuration settings, and account workflows that this implementation will provide.

## Technology Stack

| Area | Technology |
| --- | --- |
| Language | Rust 1.100.1 (pinned in `rust-toolchain.toml`), 2024 edition |
| Asynchronous runtime | tokio |
| HTTP API | axum |
| Database | PostgreSQL |
| Database access and migrations | sqlx |
| Password hashing | Argon2id |
| Entity identifiers | UUIDv7 |
| Email delivery | lettre |
| API documentation | utoipa |
| Formatting and linting | rustfmt, Clippy |
| Testing | cargo test, `#[sqlx::test]` |

Detailed technology requirements are maintained in [`TECHNICAL_REQUIREMENTS.md`](TECHNICAL_REQUIREMENTS.md).

## Documentation

Governing documents, in order of precedence:

1. [`ARCHITECTURE.md`](ARCHITECTURE.md) — modules, responsibilities, dependency direction, and boundaries.
2. [`TECHNICAL_REQUIREMENTS.md`](TECHNICAL_REQUIREMENTS.md) — selected stack, technical constraints, and required capabilities.
3. [`CODING_STANDARDS.md`](CODING_STANDARDS.md) — code style, implementation discipline, test conventions, and enforcement.
4. `README.md` — project overview, setup, and routine developer commands.

Supporting documents:

- [`ARCHITECTURE_DECISION_RECORD.md`](ARCHITECTURE_DECISION_RECORD.md) — significant engineering decisions and their rationale.
- [`reference/python/docs/architecture/USER_ROLE_MANAGEMENT.md`](reference/python/docs/architecture/USER_ROLE_MANAGEMENT.md) — identity, account management, roles, and authorization design.
- [`reference/python/DEFERRED_WORK.md`](reference/python/DEFERRED_WORK.md) — intentionally postponed work in the reference.
- [`reference/python/OPERATIONAL_VALIDATION.md`](reference/python/OPERATIONAL_VALIDATION.md) — reference operational acceptance procedures.

## Getting Started

Set up the toolchain and the local database, then run the checks and the server.

### Prerequisites

- [rustup](https://rustup.rs/). The toolchain version is pinned in `rust-toolchain.toml`; install it from the repository root:

  ```bash
  rustup install
  ```

- Docker with the Compose plugin.

### Local database

The local PostgreSQL 17 server runs in a Docker container defined in `compose.yml`. It listens on `127.0.0.1:5433`, so it can run alongside the reference implementation's database on the default port 5432.

1. Create your private `.env` from the template and replace `POSTGRES_PASSWORD` with a strong local password. `.env` is git-ignored; never commit it.

   ```bash
   cp .env.example .env
   ```

2. Start the database and wait until it reports `healthy`:

   ```bash
   docker compose up -d
   docker compose ps
   ```

   This creates the `rust_restling` role and the `rust_restling_dev` database.

3. Create the test database (first time only):

   ```bash
   docker compose exec db createdb -U rust_restling rust_restling_test
   ```

Everyday commands:

| Task | Command |
| --- | --- |
| Start | `docker compose up -d` |
| Stop (data kept) | `docker compose stop` |
| Open a SQL shell | `docker compose exec db psql -U rust_restling -d rust_restling_dev` |
| Remove the container (data kept) | `docker compose down` |

`docker compose down -v` also deletes the database volume and all local data.

### Quality checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The PostgreSQL tests use `#[sqlx::test]`, which reads `DATABASE_URL` (set in `.env.example`) and creates and drops one database per test, based on `rust_restling_test`. The local database must be running. CI runs the same checks against a PostgreSQL 17 service container.

### Run the server

```bash
cargo run
```

The server reads `.env` and listens on `RESTLING_BIND_ADDRESS` (`127.0.0.1:8001` in `.env.example`; default `127.0.0.1:8000`). Stop it with Ctrl-C.

| Endpoint | Purpose |
| --- | --- |
| `GET /health` | Process liveness; never touches the database |
| `GET /ready` | Database readiness: HTTP 200, or HTTP 503 `DATABASE_UNAVAILABLE` |

## Repository Layout

```text
restling-server-rust/
├── ARCHITECTURE.md
├── ARCHITECTURE_DECISION_RECORD.md
├── CODING_STANDARDS.md
├── TECHNICAL_REQUIREMENTS.md
├── README.md
├── LICENSE
├── Cargo.toml
├── rust-toolchain.toml  # pinned Rust toolchain
├── compose.yml          # local PostgreSQL container
├── .env.example         # configuration template (copy to .env)
├── .github/workflows/   # CI quality checks
├── src/                 # server (layout: ARCHITECTURE.md §4)
├── tests/               # HTTP-level integration tests
└── reference/
    ├── PROVENANCE.md
    └── python/          # frozen Python reference implementation
```

The Rust source layout is defined in [`ARCHITECTURE.md`](ARCHITECTURE.md) §4.

## Contributing

- Follow the governing documents above.
- Commit messages are at most 50 characters, including one of the prefixes `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, or `ci`.
- Keep changes focused; each change must keep the reference baseline untouched.

## License

This project is licensed under the GNU General Public License v3.0. See [`LICENSE`](LICENSE).

The reference implementation in `reference/python/` is licensed under the same terms.
