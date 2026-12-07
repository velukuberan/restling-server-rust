# Restling Server (Rust) — Technical Requirements

- **Status:** Adopted technical requirements baseline for the Rust port — actively maintained
- **Repository:** `velukuberan/restling-server-rust`
- **Parity baseline:** `reference/python/` (see `reference/PROVENANCE.md`)
- **Last reviewed:** 2026-12-07

## 1. Purpose

Restling Server is the multi-user backend for Restling, an API-client application. It supports centrally hosted and privately self-hosted deployments using the same application architecture, technical foundation, and REST API contracts.

This repository is the Rust implementation of Restling Server. The Python implementation in `reference/python/` defines the required behaviour, security invariants, and API contracts.

The server provides APIs and persistent storage for user accounts and authentication. Projects, collections, environments, resource permissions, and synchronization are introduced progressively as their requirements and contracts are established.

This document records **technical requirements and selected technologies**. It does not define the source-code directory structure, detailed module boundaries, authorization matrix, database schema, or full API contract. Those belong in the relevant architecture and feature specifications.

Technical requirements must remain consistent with `ARCHITECTURE.md` and distinguish established requirements, implemented capabilities, approved pending changes, and intentionally deferred functionality.

## 2. Engineering Principles

- Build modular, cohesive, maintainable components with clearly defined responsibilities.
- Prefer readable and explicit code over clever or terse implementations.
- Keep dependencies intentional and avoid unnecessary coupling between concerns.
- Implement current, demonstrable needs; do not create speculative abstractions, compatibility layers, or infrastructure for hypothetical future requirements.
- Do not change production design solely to accommodate tests or mocking tools.
- Keep infrastructure choices proportionate to the project's present scale and requirements.
- Revisit architectural and performance decisions when evidence justifies doing so, rather than pre-optimizing.
- Match the externally observable behaviour of the reference implementation unless a deliberate, documented difference is agreed.

## 3. Required Technology Stack

| Area | Selected technology | Requirement |
| --- | --- | --- |
| Language | Rust 1.100.1 (stable toolchain, 2024 edition), pinned in `rust-toolchain.toml` | Language baseline. The pinned version is the development and CI toolchain and the minimum supported version (`rust-version` in `Cargo.toml`); changing it requires explicit review. |
| Asynchronous runtime | tokio | Asynchronous execution model (DEC-003). |
| Web framework | axum | HTTP API framework. |
| Database | PostgreSQL | Primary server-side relational datastore. |
| Database access | sqlx (PostgreSQL) | Asynchronous SQL access, connection pooling, and transactions using parameterized queries. |
| Database migrations | sqlx migrations | Version-controlled schema changes. The baseline is derived from the reference schema. |
| Configuration management | serde with environment-variable and `.env` loading | Validated application configuration loaded from environment variables, using the reference setting names. |
| Password hashing | Argon2id (`argon2` crate) | One-way password hashing and verification compatible with reference-generated hashes. |
| Entity identifiers | UUIDv7 (`uuid` crate) | Server-generated identifiers for persisted application entities. |
| Timestamps | chrono | Timezone-aware UTC timestamps. |
| Email delivery | lettre | SMTP delivery with STARTTLS or TLS where required. |
| API documentation | utoipa | OpenAPI specification and interactive documentation. |
| Error types | thiserror | Explicit application and infrastructure error types. |
| Logging and diagnostics | tracing | Structured diagnostic output without sensitive data. |
| Administrator CLI | clap, rpassword | Argument parsing and non-echoing password input. |
| Build and dependency management | Cargo | Builds, dependency resolution, and the committed `Cargo.lock`. |
| Formatting and linting | rustfmt, Clippy | Canonical formatter and linter. |
| Testing | cargo test, `#[sqlx::test]` | Automated unit, HTTP, and PostgreSQL integration tests. |

Email-address normalization compatible with data created by the reference implementation remains an open decision. It must be resolved and verified against the reference before the users feature is ported.

Supporting test libraries and developer tools may be added when their need is established. This table is the baseline, not a prohibition on all additional dependencies.

## 4. Execution and Concurrency Model

- **The server implementation is asynchronous** (DEC-003). Use the tokio runtime, asynchronous axum handlers, and asynchronous sqlx database access.
- Do not perform blocking I/O or CPU-intensive work directly on asynchronous worker threads. Run Argon2id hashing and verification, and any other blocking operation, through `tokio::task::spawn_blocking` or an equivalent blocking-execution facility.
- Asynchronous execution does not change the reference concurrency semantics: concurrent requests must observe the same transactional, locking, and invariant behaviour as in the reference implementation.
- Database connections and transactions must not be shared across concurrently executing tasks.
- Connection acquisition, transaction ownership, commit, and rollback must be explicit and consistently implemented. An uncommitted transaction is rolled back when dropped.
- Keep transactions appropriately short; avoid holding database locks, transactions, or connections across unrelated slow operations, including SMTP delivery.
- Use connection pooling with limits appropriate to deployment capacity and measured usage; do not assume unlimited connections.
- Post-response background work uses explicitly spawned tasks with the same transactional and error-handling rules as request processing.

## 5. Persistence and Schema Management

- PostgreSQL is the primary persistent store for both centrally hosted and privately self-hosted Restling Server deployments.
- Use explicit SQL through sqlx with typed row mapping for persistence operations.
- Use sqlx migrations for all production schema changes. Do not use ad hoc runtime table creation as the production migration strategy.
- Review migrations before committing them; confirm constraints, indexes, data migrations, and destructive operations.
- Treat migrations as a controlled deployment activity, not an action automatically executed independently by every server process.
- The initial migration baseline must reproduce the reference schema. Adoption of databases created and migrated by the reference implementation remains an open decision.
- Define transaction boundaries for operations that modify multiple related records; ensure failure produces consistent rollback behavior.
- Apply database constraints where needed to protect integrity, including uniqueness and referential integrity.
- Never concatenate untrusted input into SQL. Use sqlx parameter binding.
- Test migration application and important persistence behaviors against PostgreSQL.
- Use server-generated UUIDv7 identifiers for persisted application entities.
- Use timezone-aware UTC timestamps for persisted lifecycle, expiration, and audit information.
- Persist authentication credentials and session state so that ordinary application restarts do not invalidate or restore credentials incorrectly.
- Store authentication credential digests rather than raw bearer credentials.
- Enforce credential expiration independently of scheduled maintenance and physical record deletion.
- Preserve historical security audit records according to the applicable retention policy, independently of the deletion of associated user accounts.
- Use explicit concurrency controls where database constraints alone cannot enforce business invariants, preserving the reference row-locking order and advisory-lock semantics.
- Verify schema consistency and migration readiness as part of operational validation.

## 6. Server Responsibilities and Initial Functional Scope

Restling Server implements its capabilities incrementally.

### 6.1 Parity target

The RS-003 users feature of the reference implementation is the first porting target. It provides:

- Administrator-controlled account provisioning and activation.
- Account lifecycle and profile management.
- Password-based authentication and password management.
- Persistent authentication credentials and session management.
- Session-limit recovery.
- Verified email-address changes.
- System-role authorization and administrative account-management safeguards.
- Security audit recording and authentication-data retention.
- Administrator CLI operations and authentication-data maintenance through an externally schedulable command.

None of these capabilities is implemented in this repository yet. A capability is considered ported only when its behaviour has been verified against the reference implementation.

### 6.2 Future capability areas

- **Resource-scoped authorization:** Enforce access according to resource ownership, membership, and effective permissions.
- **Projects and collections:** Persist and serve user-accessible API-client resources.
- **Environments:** Persist environment data and enforce its visibility, scope, and secret-access policies.
- **Synchronization:** Support exchanging persistent Restling state between authorized clients and Restling Server.

Initial system and project roles are defined in `reference/python/docs/architecture/USER_ROLE_MANAGEMENT.md`. Detailed project capability permissions, ownership cardinality, membership workflows, and resource-sharing policies remain subject to further design.

Implementation must proceed incrementally according to `ARCHITECTURE.md`. A capability listed here is not automatically a requirement to implement it in the current milestone.

Intentionally deferred functionality in the reference is tracked in `reference/python/DEFERRED_WORK.md`.

## 7. HTTP API Requirements

- Expose functionality through axum HTTP endpoints using explicit request validation and response types where appropriate.
- Return meaningful HTTP status codes and predictable, structured error responses.
- Keep API behavior consistent across endpoints, including input validation and error handling.
- Document public API behavior through an OpenAPI specification produced with utoipa, supplemented where behavior is not self-evident.
- Expose versioned application API endpoints under `/api/v1`. Review compatibility implications before introducing breaking changes to externally consumed contracts.
- Never expose raw internal errors, panics, database errors, secrets, or unintended credentials in API responses.
- Enforce authentication and authorization on protected operations, including individual-resource access, not only route-level authentication.
- Endpoint paths, methods, status codes, request and response bodies, error codes, and response headers must match the reference implementation.

Structured application errors use a consistent error envelope containing a stable error code and a human-readable message.

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable error message."
  }
}
```

Malformed or invalid request input must produce the reference `VALIDATION_ERROR` response rather than framework-default rejection responses.

Authentication-sensitive responses must use appropriate cache-control headers to prevent unintended storage of sensitive response data.

Authentication and one-time credentials may be returned only through their explicitly authorized issuance or manual-delivery workflows. They must not be exposed through unrelated API responses or diagnostic output.

The process-liveness endpoint `/health` remains outside the versioned feature API. The separate database-readiness endpoint `/ready` remains outside the versioned feature API. It checks PostgreSQL connectivity and basic SQL execution independently of `/health`, returning HTTP 200 or a sanitized HTTP 503 with non-cacheable responses.

Deliberate differences from the reference caused by the sqlx connection pool:

- One deadline, the pool timeout (`RESTLING_DATABASE_POOL_TIMEOUT_SECONDS`), bounds both waiting for a pooled connection and opening a new one. `RESTLING_DATABASE_CONNECT_TIMEOUT_SECONDS` is validated as in the reference but has no separate effect.
- While PostgreSQL refuses connections, sqlx retries until the pool timeout, so `/ready` reports HTTP 503 after the pool timeout instead of immediately. The response is identical.

Future feature contracts, pagination requirements, idempotency semantics, and compatibility policies must be established before implementing the dependent capabilities.

## 8. Security Requirements

### 8.1 General security requirements

- Enforce server-side authentication and authorization for protected resources.
- Treat all client-provided data as untrusted; validate it at the HTTP boundary and enforce business invariants within the appropriate application logic.
- Enforce account and resource ownership restrictions on every relevant data operation.
- Manage secrets through configuration or secret-management facilities. Never hardcode operational secrets or commit them to source control.
- Use TLS for externally exposed production HTTP traffic.
- Use parameterized database operations and least-privilege database credentials.
- Review threat-sensitive changes, including authentication, authorization, secret storage, and synchronization, with appropriate automated tests.

### 8.2 Account identity and passwords

- Use email addresses as account login identifiers with consistent normalization and case-insensitive uniqueness.
- Email normalization must produce results identical to the reference implementation for data compatibility.
- Restrict account provisioning to authorized administrative workflows. Public self-registration is outside the RS-003 scope.
- Store passwords using Argon2id password hashing.
- Password hashes produced by the reference implementation must verify successfully, and vice versa.
- Never store plaintext or reversibly encrypted passwords.
- Apply the established password policy consistently across account activation, password changes, password recovery, and administrator bootstrap.
- Use generic authentication-failure responses to prevent unauthorized account enumeration.
- Do not disclose account existence or eligibility through unauthenticated password-recovery responses.
- Where a login restriction is disclosed after successful password verification, follow the established authentication contract.

### 8.3 Authentication credentials and sessions

- Use cryptographically secure random opaque credentials for authentication.
- Persist credential digests rather than raw bearer credentials.
- Enforce configurable credential lifetimes and concurrent active-session limits.
- Rotate refresh credentials and detect replay of previously consumed refresh credentials.
- Enforce an absolute refresh-session lifetime.
- Persist session revocation and credential invalidation.
- Apply account-state and password-reset-required restrictions consistently.
- Ensure restricted session-recovery credentials cannot authorize ordinary authenticated application operations.

### 8.4 One-time credentials

- Use purpose-specific, expiring, single-use credentials for account activation, password recovery, and email-address verification.
- Validate credential purpose, expiry, consumption state, and associated account eligibility.
- Perform credential consumption and the associated account mutation atomically.
- Invalidate superseded credentials according to the relevant workflow policy.
- Generate credential-bearing links using explicitly configured, trusted application URLs.
- Do not derive trusted credential-bearing URLs from arbitrary incoming request headers.
- Deliver credentials only through the authorized delivery mechanisms defined by the corresponding workflow.

### 8.5 Abuse prevention

- Establish rate limiting and abuse protection for sensitive endpoints as part of their feature design.
- Production deployments must enforce authentication and credential-recovery abuse protection at a trusted reverse proxy or API gateway.
- Application-level abuse controls must supplement rather than replace deployment-level protection.
- Password-recovery and email-change abuse controls must remain effective across concurrent requests and server processes.
- Use validated client IP information obtained through the direct connection or trusted deployment infrastructure.
- Do not trust arbitrary client-supplied forwarding headers.
- Application-level login rate limiting remains intentionally deferred under DW-001 in `reference/python/DEFERRED_WORK.md`.

### 8.6 Security auditing and sensitive information

- Record security-relevant account-management and authentication events according to the established audit policy.
- Preserve historical audit records independently of associated account deletion.
- Apply configurable audit retention and controlled maintenance procedures.
- Avoid logging passwords, password hashes, raw authentication credentials, credential digests, API keys, environment secrets, or sensitive request and response payloads.
- Prevent sensitive configuration input and database statement parameters from appearing unnecessarily in diagnostic output.
- Never expose internal error details, database errors, panics, or stack traces through public API responses.

### 8.7 Implementation and acceptance status

Detailed account policies, credential lifetimes, session behavior, authorization rules, and security invariants are defined in `reference/python/docs/architecture/USER_ROLE_MANAGEMENT.md`.

Significant security decisions and their rationale are recorded in `ARCHITECTURE_DECISION_RECORD.md`.

Approved security requirements may have outstanding implementation or verification work. Their inclusion in this document does not establish that they have been implemented or operationally validated in this repository.

Environment-secret encryption, key management, and resource-specific secret-access policies remain future design requirements.

## 9. Configuration and Deployment

### 9.1 Supported deployment models

Restling Server supports:

- Centrally hosted, multi-user deployments.
- Privately self-hosted, multi-user deployments.

Both deployment models use the same application architecture, technology stack, REST API contracts, and server-side identity, authentication, authorization, and resource-ownership semantics.

Deployment-specific infrastructure must not alter application-level security invariants.

Restling Desktop's local SQLite mode is a separate implementation and is not a deployment mode of Restling Server.

Independent third-party server implementations may use different internal technologies and architecture. Their interoperability requirements must be established through the relevant published REST API contracts and synchronization specifications.

### 9.2 Application configuration

- Separate local, test, and production configuration without hardcoded environment-specific credentials.
- Load and validate application configuration explicitly at startup.
- Use the same environment-variable names, defaults, and validation rules as the reference implementation, so that one configuration file can serve both implementations.
- Supply operational secrets outside source control.
- Maintain documented configuration examples in `.env.example`.
- Document configurable database connection settings, authentication lifetimes, session limits, credential retention, abuse controls, trusted application URLs, and optional SMTP settings.
- Reject invalid or incomplete required configuration.
- Ensure configuration validation failures do not unnecessarily disclose sensitive input values.

### 9.3 Database configuration and capacity

- Configure PostgreSQL connectivity explicitly for the intended environment.
- Use appropriately restricted database credentials.
- Ensure database migrations can be applied before deploying application code that depends on them.
- Configure connection pooling against deployment capacity and measured usage.
- Account for server processes, administrative CLI operations, migrations, and scheduled maintenance when evaluating database connection requirements.
- Document deployment-specific connection pool limits and timeout policies.
- Do not prescribe arbitrary pool sizes or process counts without established deployment requirements.

### 9.4 Administrator provisioning and email delivery

- Provision the first system administrator through a secure, interactive server-side CLI operation.
- Public self-registration and web-based initial administrator provisioning are outside the RS-003 scope.
- Support deployments with or without SMTP.
- When SMTP is configured, use validated configuration and appropriate transport security.
- When SMTP is unavailable, support authorized administrator-assisted manual invitation and password-recovery workflows.
- Do not falsely report successful email delivery when email delivery is unavailable.
- Do not require SMTP for unrelated account-management and authentication operations.

### 9.5 Secure deployment

- Require HTTPS for externally exposed production application endpoints.
- Require explicitly configured, trusted application URLs for credential-bearing links.
- Permit unencrypted HTTP and SMTP only under the established local development restrictions.
- Require encrypted SMTP transport for non-local deployments where SMTP is enabled.
- Configure trusted reverse proxies and forwarding-header handling explicitly where applicable.
- Enforce production authentication and credential-recovery abuse protection through a trusted reverse proxy or API gateway.
- Prevent untrusted clients from bypassing required deployment-level security controls.

### 9.6 Application lifecycle and operational safeguards

- Support clean application startup and graceful shutdown.
- Provide a process-liveness endpoint independently of database connectivity.
- Provide a separate database-readiness capability.
- Ensure authentication and session state survive ordinary application restarts.
- Ensure application restarts do not restore revoked, consumed, or expired credentials.
- Perform database migrations as controlled deployment steps rather than automatically within individual server processes.
- Execute scheduled authentication-data maintenance through an external scheduler invoking the dedicated administrator CLI operation.
- Keep credential expiration and security enforcement independent of maintenance execution.
- Record production failures and operationally useful events without exposing secrets or unnecessarily sensitive data.
- Establish appropriate database backup and recovery procedures for production deployments.

### 9.7 Deployment-specific decisions and validation

Deployment topology, hosting provider, process counts, containerization, connection pool sizing, backup infrastructure, and monitoring stack are not prescribed by this document.

These decisions must be proportionate to actual deployment requirements and supported by operational evidence.

The reference operational acceptance procedures are maintained in [`reference/python/OPERATIONAL_VALIDATION.md`](reference/python/OPERATIONAL_VALIDATION.md). Equivalent procedures for this repository will be established before release.

Successful automated regression testing does not replace verification of deployment configuration, infrastructure failure handling, maintenance scheduling, or database recovery procedures.

## 10. Code Quality and Testing Requirements

- rustfmt is the canonical formatter; Clippy is the canonical linter. Clippy warnings are treated as errors.
- Do not use `unwrap()` or `expect()` in production code paths; handle errors explicitly.
- Do not use `unsafe` code without a recorded justification.
- Tests must be deterministic, independently runnable, and named by observable behavior.
- Cover successful behavior, important failures, edge cases, and security-sensitive access boundaries.
- Keep most business-logic tests fast; use integration tests for real persistence, HTTP contracts, and external boundaries.
- Test transactions, locking, and migration behavior against PostgreSQL where correctness depends on database behavior.
- Verify behavioural parity with the reference implementation for API contracts and security-sensitive behaviour.
- Do not reshape production code solely to satisfy testing tools. Do not add traits, generic parameters, widened visibility, or test-only hooks solely for tests. Use real collaborators where practical; replace only genuine external systems or infrastructure boundaries.
- Run formatting checks, linting, and tests in CI before merging changes.

Recommended baseline checks:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The concrete commands may be consolidated in a Makefile or equivalent workflow without changing their responsibilities. Detailed coding conventions and test organization belong in `CODING_STANDARDS.md`.

## 11. Documentation and Change Control

Project documents have these distinct purposes:

1. `ARCHITECTURE.md` — modules, responsibilities, dependency direction, boundaries, and architectural decisions.
2. `TECHNICAL_REQUIREMENTS.md` — selected stack, technical constraints, and required capabilities.
3. `CODING_STANDARDS.md` — code style, implementation discipline, test conventions, and enforcement.
4. `README.md` — project overview, setup, and routine developer commands.

When these documents conflict, follow the order above and explicitly resolve the inconsistency.

### 11.1 Supporting documentation

The following documents complement the governing requirements without changing their precedence:

- [`ARCHITECTURE_DECISION_RECORD.md`](ARCHITECTURE_DECISION_RECORD.md) — significant engineering decisions, rationale, alternatives, and consequences.
- [`reference/PROVENANCE.md`](reference/PROVENANCE.md) — the reference baseline and its update procedure.
- [`reference/python/docs/architecture/USER_ROLE_MANAGEMENT.md`](reference/python/docs/architecture/USER_ROLE_MANAGEMENT.md) — user identity, account management, authentication, roles, and authorization design.
- [`reference/python/DEFERRED_WORK.md`](reference/python/DEFERRED_WORK.md) — intentionally postponed functionality and architectural refinement in the reference.
- [`reference/python/OPERATIONAL_VALIDATION.md`](reference/python/OPERATIONAL_VALIDATION.md) — reference operational acceptance procedures and deployment verification requirements.

Supporting documents must remain consistent with the governing documents.

Implementation changes must be reflected in the relevant documentation when they affect established technical requirements, architectural decisions, security policies, public contracts, or operational procedures.

Documentation must distinguish implemented functionality from approved pending changes and intentionally deferred implementation.

### 11.2 Change control

Changes to the toolchain baseline, primary database, database access library, execution model, or deployment model require an explicit decision and corresponding documentation update. Do not silently substitute technologies or change public contracts.

Significant engineering decisions and their rationale must be recorded in `ARCHITECTURE_DECISION_RECORD.md` where appropriate.

Changes affecting architectural boundaries, dependency direction, or module responsibilities must follow the change-control requirements established in `ARCHITECTURE.md`.

## 12. Deliberately Undecided

The following decisions remain open and must not be inferred as already approved:

- Email-address normalization compatible with reference-created data.
- Adoption of databases created and migrated by the reference implementation.
- Detailed project-role capability mappings, resource-scoped permissions, ownership cardinality, and sharing behavior.
- Project, collection, and environment data relationships.
- Environment-variable scope, inheritance, precedence, resolution, and visibility.
- Environment-secret storage, encryption, key management, and access policies.
- Synchronization protocol, versioning, conflict resolution, deletion semantics, idempotency, and offline behavior.
- API endpoint contracts, pagination strategies, and compatibility requirements for future capabilities.
- Database connection pool sizes, process counts, deployment infrastructure, and operational service-level objectives.
- Additional infrastructure and ancillary dependencies where concrete implementation requirements have not yet been established.

Detailed source-code organization and module responsibility boundaries belong to `ARCHITECTURE.md`.

Established identity, authentication, password-hashing, credential-management, and session-management decisions are no longer open technical decisions.

Intentionally deferred implementation must not be confused with undecided design. Deferred functionality and architectural refinement are tracked in `reference/python/DEFERRED_WORK.md`.

Resolve remaining decisions through focused design discussions and record them in the appropriate documents before implementing dependent features.
