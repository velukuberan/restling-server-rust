# Restling Server (Rust) — Coding Standards

**Status:** Initial baseline for the Rust port  
**Repository:** `velukuberan/restling-server-rust`  
**Parity baseline:** `reference/python/` (see `reference/PROVENANCE.md`)  
**Last reviewed:** 2026-12-07

## 1. Purpose and precedence

These rules govern how Restling Server code is written, tested, reviewed, and maintained. They complement rather than replace the architecture and technical requirements.

When documents conflict, use this order:

1. `ARCHITECTURE.md` — boundaries, responsibilities, and dependency direction.
2. `TECHNICAL_REQUIREMENTS.md` — technologies, constraints, and capabilities.
3. `CODING_STANDARDS.md` — implementation and quality practices.
4. `README.md` — overview and developer instructions.

Identify and resolve conflicts explicitly; do not silently reinterpret a higher-priority document. The Rust source layout is defined in `ARCHITECTURE.md` §4; do not treat any other example module layout or layer name as an established directory contract.

The Python implementation in `reference/python/` defines required behaviour. Its coding standards describe Python practices and do not govern this repository.

## 2. General engineering principles

- Prefer readable, explicit, maintainable code over clever shortcuts or unnecessary brevity.
- Keep modules cohesive, responsibilities focused, and dependencies intentional.
- Apply SOLID pragmatically. Create an abstraction only when a present architectural need justifies it.
- Avoid hidden state, global mutable state, service locators, and unrelated side effects.
- Do not engineer for alternate storage engines, alternate runtimes, or speculative scale.
- Keep changes focused; do not combine unrelated refactoring with feature work.
- Preserve documented module ownership, contracts, and dependency direction.
- Never change production design solely to accommodate tests or mocking tools.
- Match the externally observable behaviour of the reference implementation unless a deliberate, documented difference is agreed.

Before proposing a change to established directories, module ownership, dependencies, or public contracts, describe the reason, affected paths, architectural consequences, and smallest compatible change.

## 3. Rust style and naming

- Target the stable Rust toolchain and the 2024 edition, as required by `TECHNICAL_REQUIREMENTS.md`.
- rustfmt is the canonical formatter. Formatter-controlled details must not be debated or manually enforced outside rustfmt.
- Follow the Rust API Guidelines naming conventions: `snake_case` for modules, files, functions, methods, and variables; `UpperCamelCase` for types, traits, and enum variants; `SCREAMING_SNAKE_CASE` for constants and statics.
- Keep items private by default. Use `pub(crate)` or `pub` only where another module genuinely requires access. Do not widen visibility for tests.
- Prefer descriptive names reflecting responsibility; avoid catch-all names such as `helper`, `common`, `misc`, `utils`, or vague `manager` types.
- Keep imports explicit. Do not use glob imports outside test modules and well-established preludes; avoid circular module dependencies.
- Avoid global mutable state, including mutable statics and lazily initialized mutable globals. Pass dependencies explicitly.
- Prefer straightforward control flow, early returns, and the `?` operator where they improve clarity; do not impose arbitrary limits on function or module length.
- Use the standard library when it adequately serves the requirement; add crates deliberately and review their maintenance status and features.
- Enable only the crate features the project needs.

## 4. Types, ownership, and safety

- Let the type system express invariants. Prefer dedicated types and enums over loosely typed strings, booleans, or integers where they prevent misuse, such as account status, system role, or credential purpose.
- Reflect genuine optionality with `Option` and genuine failure with `Result`; do not claim a value is present when it may be absent.
- Do not use `unwrap()` or `expect()` in production code paths. Handle errors explicitly. They are acceptable in tests and in provably infallible cases documented at the point of use.
- Do not use `panic!`, `unreachable!`, or `todo!` as a substitute for error handling in production code.
- Do not use `unsafe` code without a recorded justification reviewed with the change.
- Avoid unnecessary cloning and allocation, but prefer clarity over premature optimization.
- Do not introduce traits or generic parameters solely for static typing, tests, or mocking.
- Use `#[allow(...)]` for Clippy or compiler lints only for justified, narrowly scoped cases, and document the reason at the point of use. Do not add crate-wide lint suppressions to make checks pass.

## 5. Documentation and comments

- Give public items clear names and document non-obvious contracts, behavior, invariants, errors, and side effects with `///` documentation comments.
- Explain **why** a decision was made rather than narrating what obvious statements do.
- Where Rust behaviour intentionally reproduces a reference rule, name the relevant reference document or decision, for example DEC-001.
- Keep examples, configuration instructions, and OpenAPI documentation synchronized with implemented behavior.
- Do not document proposed behavior as though it already exists.

## 6. axum and HTTP boundaries

- Keep handlers focused on HTTP input/output, extraction, invoking application behavior, and mapping results to responses.
- Use dedicated request and response types for defined API boundaries; do not expose database row types as the public contract by default.
- Validate untrusted request data at the HTTP boundary and enforce business invariants in the responsible application logic.
- Keep domain and business rules independent of axum types, HTTP request and response types, and HTTP status codes.
- Use axum extractors and shared application state at the framework boundary, not as hidden domain dependencies.
- Map application errors to HTTP responses in one consistent place. Responses must use the reference error envelope, error codes, status codes, and headers.
- Replace framework-default rejection responses for malformed input with the reference `VALIDATION_ERROR` response.
- Avoid leaking internal errors, panics, database details, credentials, or secrets to clients.
- Keep externally consumed API contracts intentional and identical to the reference unless a documented difference is approved.

### Asynchronous execution policy

- The application is **asynchronous** (DEC-003): tokio runtime, asynchronous axum handlers, and asynchronous sqlx database access.
- Do not perform blocking I/O or CPU-intensive work directly in asynchronous code. Run Argon2id hashing and verification, and any other blocking operation, through `tokio::task::spawn_blocking` or an equivalent blocking-execution facility.
- Do not use blocking synchronization primitives across `.await` points. Keep lock scopes short.
- Do not hold a database transaction or connection across unrelated slow `.await` points, including SMTP delivery.
- Spawned tasks must handle their own errors and must not silently discard failures.

## 7. sqlx and PostgreSQL

- Use **sqlx** with PostgreSQL for asynchronous database access through an application-wide connection pool.
- Write explicit SQL with bound parameters. Never build SQL by concatenating untrusted input.
- Prefer compile-time-checked queries where practical; document the reason when a runtime-checked query is used.
- Map rows to explicit types; keep row types internal to the persistence and application code of their feature.
- Do not share a connection or transaction between concurrently executing tasks.
- Define transaction ownership at the application-operation boundary. Persistence functions execute within the transaction they receive and must not commit independently unless their documented contract expressly owns the transaction.
- Commit transactions explicitly. Rely on drop-time rollback only for error paths, never as a substitute for a deliberate commit or rollback decision.
- Preserve the reference row-locking order (`SELECT … FOR UPDATE`) and advisory-lock keys and semantics.
- Keep transactions short; do not hold them open across unrelated slow network operations.
- Use database constraints for integrity, including foreign keys and uniqueness where required.
- Avoid unnecessary queries and N+1 retrieval patterns when relevant to a feature.
- Configure connection pools based on database capacity and observed workloads, not arbitrary assumptions.
- Keep persistence-specific behavior out of domain logic according to the architecture, without requiring a repository trait for every entity.

## 8. Database migrations

- Use **sqlx migrations** for all production schema changes; do not create tables at application startup as a production migration mechanism.
- Keep migrations in version control and review them before committing.
- Review constraints, indexes, defaults, data backfills, destructive changes, and compatibility with existing data.
- The migration baseline must reproduce the reference schema. Changes to it require an explicit, documented decision.
- Migrations must be deterministic, safe to operate, and clearly named; document migration steps needing special operational care.
- Apply migrations as a controlled deployment step, not automatically and independently from each server process.
- Test migration application against PostgreSQL when schema behavior or existing data may be affected.
- Never edit an already-applied shared migration; use a follow-up migration.

## 9. Authentication, authorization, and secrets

- Treat every request as untrusted, including identifiers, ownership claims, roles, and permission assertions.
- Authenticate protected operations and authorize access to each affected resource server-side.
- Test cross-user and cross-project isolation wherever ownership or sharing rules apply.
- Never store plaintext passwords. Use Argon2id with the parameters established by the reference implementation.
- Preserve the reference security invariants, including dummy password verification (DEC-001), hashed opaque credentials, refresh-token replay handling, and the last authentication-eligible administrator safeguard.
- Never invent custom cryptography or commit passwords, tokens, database credentials, or environment secrets.
- Do not log secrets or expose them in errors, API responses, examples, or test fixtures committed to Git. Do not derive `Debug` or `Display` output that reveals secret values; use redacting wrapper types for secrets.
- Use least-privilege database credentials and parameterized data access.
- Require secure transport in production and design abuse protection for sensitive endpoints.
- Treat synchronization and environment-secret access as security-sensitive operations; do not assume client-provided scopes are authoritative.

The authentication mechanism and roles follow the reference implementation. The environment-secret policy and synchronization protocol remain feature/architecture decisions, not conventions to invent in implementation code.

## 10. Error handling and logging

- Represent expected application outcomes deliberately with specific error types; do not use a generic catch-all error as a substitute for clear behavior.
- Propagate genuine failures with `Result` and `?`. Handle an error only to recover, translate, clean up, or add context.
- Never silently discard errors, for example with `let _ =` on a `Result`, unless the reason is documented at the point of use.
- Translate internal failures to stable, safe HTTP responses at the HTTP boundary.
- Use `tracing` for structured diagnostics. Include enough context to investigate failures without logging personal data or secrets unnecessarily.
- Keep logs actionable. Do not log complete request bodies, authorization headers, or bound query parameters by default.

## 11. Test-first development and cargo test

For new behavior:

1. Define observable behavior, edge cases, and failure modes, starting from the reference implementation and its tests.
2. Add or update the smallest meaningful test.
3. Implement the minimum code needed to satisfy the test.
4. Refactor while tests remain green.
5. Run the relevant checks.

A test-first mindset is expected; ceremony is not.

- Use **cargo test** as the test runner and `#[sqlx::test]` for PostgreSQL integration tests.
- Tests must be deterministic, independent, and runnable in any order.
- Name tests by behavior and observable outcome.
- Cover successful paths, failures, boundaries, regressions, concurrency, and authorization/ownership rules as appropriate.
- Port the intent of the corresponding reference tests; record any reference test intentionally not ported and the reason.
- Prefer testing public behavior and contracts over asserting incidental internal call sequences.
- Use real concrete collaborators where practical; replace only external systems and genuine infrastructure boundaries, for example a local SMTP sink, not arbitrary internal types for convenience.
- Never add traits, generic parameters, widened visibility, or test-only hooks to production code solely to facilitate tests.
- Keep pure business-logic tests independent of axum and PostgreSQL when those dependencies are irrelevant to the behavior under test.
- Use HTTP-level tests for endpoint contracts, and **real PostgreSQL integration tests** for persistence, transactions, locking, constraints, and migration behavior.
- Do not substitute SQLite for PostgreSQL when validating PostgreSQL-specific behavior.
- Keep ordinary automated tests independent of live third-party services; use controlled responses at external boundaries.
- Treat coverage as a diagnostic aid, not as a replacement for meaningful assertions or a reason to write low-value tests.

## 12. Tooling and enforcement

The standard development toolchain is Cargo, rustfmt, Clippy, cargo test, sqlx, and sqlx migrations. Keep project configuration in `Cargo.toml` where supported and commit the `Cargo.lock` file.

Required checks once the project tooling is configured:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- Run the same substantive checks locally and in CI.
- Formatting, linting, and relevant tests must pass before merging.
- CI validates code; it should not silently rewrite committed code.
- Do not introduce crate-wide lint suppressions or exclusions merely to make CI green. Document narrow justified exceptions.
- Add a `make check` or equivalent convenience target if useful; it must delegate to the canonical checks rather than implementing divergent rules.
- Additional test and security tools, such as dependency auditing, may be adopted when needed; avoid overlapping enforcement without a clear benefit.

## 13. Change completion criteria

A change is ready for review or merge only when:

- Relevant behavior and regression tests pass.
- rustfmt and Clippy checks pass.
- `Cargo.lock` is consistent with `Cargo.toml`; applicable migration checks pass.
- Transactions, locking, schema constraints, and data ownership are correct where affected.
- Authorization, input validation, and secret handling are reviewed where relevant.
- No blocking or CPU-intensive work runs directly on asynchronous worker threads.
- Behaviour matches the reference implementation, or documented differences have been explicitly approved.
- Documented architecture boundaries, dependencies, and public API contracts remain intact or changes have been explicitly approved.
- Documentation and configuration examples reflect any changed behavior.
- No unrelated refactoring or unrelated files are included.

## 14. Scope and open architectural decisions

This document intentionally does **not** prescribe a module tree, compulsory repository pattern, service traits, authorization matrix, sync conflict strategy, or API version identifier. Those choices belong to `ARCHITECTURE.md`, `TECHNICAL_REQUIREMENTS.md`, or focused feature specifications.

The execution model is **asynchronous** (DEC-003). Revisit it only on evidence, through a recorded decision.
