# Restling Server (Rust)

Restling Server is the multi-user backend for Restling, an API-client application.

This repository is the **Rust implementation** of Restling Server. It ports the Python implementation preserved in [`reference/python/`](reference/python/), which defines the required behaviour, security invariants, and REST API contracts.

It supports centrally hosted and privately self-hosted deployments using the same application architecture, PostgreSQL persistence, and REST API contracts.

## Project Status

**Port in progress — documentation and decisions phase.** No server code exists yet.

| Area | Status |
| --- | --- |
| Reference baseline | Frozen at `restling-server` @ `3af529e` (RS-003) |
| Governing documents | Adapted for Rust |
| Execution model | Decided: asynchronous — tokio, axum, sqlx (DEC-003) |
| Infrastructure and tooling | Planned |
| Users feature (RS-003 parity) | Planned |
| Projects, collections, environments, synchronization | Future milestones |

The first porting target is the RS-003 user-management feature of the reference: account provisioning and lifecycle, authentication, session management, account recovery, email changes, system roles, security auditing, and the administrator CLI.

A capability is considered ported only when its behaviour has been verified against the reference implementation.

### Open decisions

- Rust source layout and module structure.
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
| Language | Rust (stable, 2024 edition) |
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

Setup, build, test, and run instructions will be added with the first production code.

The planned quality checks are:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Repository Layout

```text
restling-server-rust/
├── ARCHITECTURE.md
├── ARCHITECTURE_DECISION_RECORD.md
├── CODING_STANDARDS.md
├── TECHNICAL_REQUIREMENTS.md
├── README.md
├── LICENSE
└── reference/
    ├── PROVENANCE.md
    └── python/          # frozen Python reference implementation
```

The Rust source layout will be defined in `ARCHITECTURE.md` when the first production code is introduced.

## Contributing

- Follow the governing documents above.
- Commit messages are at most 50 characters, including one of the prefixes `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, or `ci`.
- Keep changes focused; each change must keep the reference baseline untouched.

## License

This project is licensed under the GNU General Public License v3.0. See [`LICENSE`](LICENSE).

The reference implementation in `reference/python/` is licensed under the same terms.
