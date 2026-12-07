# Architecture Decision Record (ADR)

This document records significant engineering decisions made during the development of Restling Server.

Its purpose is to preserve the reasoning behind architectural, security, implementation, and operational choices, including the alternatives considered and their associated trade-offs.

This document complements the existing architecture and technical requirements. It does not override them.

DEC-001 and DEC-002 were made for the Python implementation, preserved in `reference/python/` (see `reference/PROVENANCE.md`). Their **Status** describes the Python reference implementation. The **Rust port** column describes how each decision applies to this repository. Decisions from DEC-003 onwards are specific to the Rust port.

## Decision index

| ID | Decision | Status | Rust port |
| --- | --- | --- | --- |
| DEC-001 | Mitigate account enumeration through login timing differences | Accepted — Implemented | Applies — to be ported |
| DEC-002 | Cohesive application modules without additional layers | Accepted — Implementation deferred | Applies from the start of the port |
| DEC-003 | Asynchronous execution model for the Rust port | Accepted — Documentation | Applies |

---

## DEC-001 — Mitigate account enumeration through login timing differences

**Date:** 2026-12-03

**Status:** Accepted — Implemented

**Category:** Security

**Reference:** RS-003 security review, F-13

### Context

The authentication endpoint returns a generic error response for invalid credentials, regardless of whether the submitted email address belongs to an existing account.

However, authentication attempts against existing accounts perform computationally expensive Argon2id password verification, while attempts against nonexistent accounts or accounts without a stored password hash may return immediately.

This difference introduces a potential timing side channel through which account existence may be inferred.

### Alternatives considered

**1. Rely exclusively on generic authentication responses**

Simple to implement and avoids unnecessary computation. However, identical response content does not address timing-based account enumeration.

**2. Introduce artificial response delays**

Attempts to reduce observable timing differences but introduces arbitrary latency, does not reliably reproduce password-verification costs, and may behave inconsistently across deployment environments.

**3. Perform dummy Argon2id password verification**

Performs comparable password-verification work when no actual password hash exists, reducing the dominant computational difference between authentication failure paths.

### Decision

Perform password verification against a fixed dummy Argon2id hash when the account does not exist or has no stored password hash.

The verification result must be discarded. Authentication must be rejected unconditionally, even when the submitted password matches the dummy hash.

Use the same Argon2id parameters as actual password verification. Do not generate a new dummy hash for each authentication request.

The fixed hash in `passwords.py` is synthetic and public, not an account credential.
Regenerate it when the hashing policy changes. Regression tests compare its
parameters against a newly generated real hash. Malformed email input rejected
before account lookup and non-login password verification are outside F-13.

### Rationale

This approach provides a focused, defence-in-depth security improvement without introducing artificial delays, additional dependencies, database schema changes, or architectural complexity.

Although timing-based account enumeration may be difficult under practical network conditions, reducing the underlying computational discrepancy is preferable to relying exclusively on generic response messages.

### Consequences and trade-offs

- Reduces password-verification-related timing differences.
- Increases computational cost for authentication attempts against nonexistent accounts.
- Does not guarantee perfectly constant response times.
- Requires appropriate request-abuse protection to mitigate computational resource exhaustion.
- Preserves existing authentication contracts.
- Requires no database migrations or additional dependencies.

### Security invariants

- Dummy password verification must never authenticate a caller.
- Its verification result must not influence authorization or credential issuance.
- Invalid authentication attempts must not create sessions or recovery credentials.
- Generic invalid-credential responses must remain unchanged.

### Verification

Focused regression tests must demonstrate that:

- Nonexistent accounts execute dummy password-verification work.
- Accounts without stored password hashes execute dummy verification.
- Matching the dummy password cannot result in successful authentication.
- Existing valid and invalid authentication behaviour remains unchanged.

### Affected implementation

- `src/restling_server/users/passwords.py`
- `src/restling_server/users/service.py`
- Relevant authentication regression tests


## DEC-002 — Cohesive application modules without additional layers

**Date:** 2026-12-03

**Status:** Accepted — Implementation deferred

**Category:** Architecture and maintainability

**References:** F-15, F-16, DW-003

### Context

During RS-003 implementation, the users feature accumulated several independently evolving application responsibilities within `service.py`.

Additionally, some application-level decisions and workflow orchestration were introduced into HTTP route handlers.

The architectural concern is not file size itself, but insufficient functional cohesion and misplaced responsibilities.

### Alternatives considered

**1. Retain a single application service module**

Continue implementing application operations in `service.py`. This avoids immediate structural changes but increases the concentration of unrelated responsibilities.

**2. Introduce an additional orchestration layer**

Create a separate layer between HTTP adapters and application services to coordinate workflows. This introduces unnecessary architectural boundaries because workflow orchestration is already an application-layer responsibility.

**3. Organize the existing application layer into cohesive modules**

Group related application operations into focused modules within the existing feature boundary.

### Decision

Adopt cohesive, responsibility-oriented application modules within the existing application service layer.

The application service layer is an architectural responsibility, not a requirement to maintain a single file named `service.py`.

Existing modules such as `invitations.py`, `password_recovery.py`, and `email_change.py` demonstrate this approach.

Application-level responsibilities currently residing in HTTP adapters must be relocated to the appropriate application modules.

No additional orchestration, facade, intermediary, or generic service layer is required.

### Rationale

- Improve functional cohesion and maintainability.
- Establish clearer responsibility boundaries.
- Keep application operations independent of HTTP-specific concerns.
- Enable application-operation reuse across external adapters.
- Reduce unnecessary coupling without increasing architectural complexity.
- Preserve the existing modular-monolith architecture.

### Architectural principles

- Refactor based on functional responsibilities, not arbitrary file-size limits.
- Application modules own business invariants, authorization, workflow orchestration, and transaction boundaries.
- HTTP adapters own request validation, dependency resolution, application invocation, and response mapping.
- Introduce abstractions only when concrete requirements justify them.
- Preserve existing feature ownership and dependency direction.

### Consequences and trade-offs

- Application responsibilities will become easier to locate and maintain.
- Internal module dependencies must be carefully managed to prevent circular imports.
- Existing transaction boundaries, locking order, and concurrency guarantees must be preserved.
- The refactoring requires regression validation to demonstrate unchanged external behaviour.
- The precise module structure will be determined during implementation rather than prescribed prematurely.

### Implementation timing

Implementation is deferred under DW-003 until approved remediation, automated regression testing, Postman API validation, and initial frontend integration have been completed.

### Affected implementation

- `src/restling_server/users/service.py`
- `src/restling_server/users/routes.py`
- `src/restling_server/users/invitations.py`
- Other relevant application modules within the users feature.
- Associated automated tests.

**References:** F-15, F-16, F-17, DW-003

### External adapter boundaries

The responsibility separation applies equally to HTTP, CLI, and any future external application adapters.

External adapters translate inputs and outputs between their respective interfaces and application operations.

Business rules, authorization decisions, feature-specific persistence queries, workflow orchestration, and transaction ownership belong to the appropriate application modules.

External adapters may initialize and wire infrastructure dependencies but must not independently implement application policies or feature-specific persistence operations.

Shared application behaviour must be reused across adapters where appropriate without weakening adapter-specific security requirements.


## DEC-003 — Asynchronous execution model for the Rust port

**Date:** 2026-12-07

**Status:** Accepted — Documentation

**Category:** Architecture and execution model

**References:** `reference/python/ARCHITECTURE.md` §2 principle 7 and §7–§8; `reference/python/TECHNICAL_REQUIREMENTS.md` §4

### Context

The Python reference implementation is synchronous by design. Its architecture requires synchronous SQLAlchemy sessions, ordinary `def` FastAPI handlers executed on a thread pool, and no speculative asynchronous layer.

The Rust port must reproduce the reference behaviour, security invariants, and API contracts. It is not required to reproduce the reference's internal execution model.

The mainstream Rust web and PostgreSQL ecosystem (tokio, axum, sqlx) is asynchronous. Synchronous alternatives exist but are less widely used for HTTP APIs and have fewer maintained integrations.

### Alternatives considered

**1. Synchronous execution**

Closest to the reference architecture and simpler to learn. However, it places the port on a less common path in the Rust ecosystem, with fewer suitable web frameworks, libraries, and examples.

**2. Hybrid: asynchronous HTTP with synchronous database access**

Mirrors FastAPI's thread-pool execution of synchronous handlers. However, every boundary between asynchronous and blocking code requires explicit bridging, which adds friction throughout the codebase without a corresponding benefit.

**3. Fully asynchronous execution**

Uses the tokio runtime, axum for HTTP, and sqlx for PostgreSQL. Aligns with the mainstream ecosystem. Requires discipline to keep blocking and CPU-intensive work off asynchronous worker threads.

### Decision

The Rust port uses a fully asynchronous execution model:

- tokio as the asynchronous runtime.
- axum for HTTP.
- sqlx for PostgreSQL access, transactions, and migrations.

The following rules apply:

- Do not perform blocking I/O or CPU-intensive work directly on asynchronous worker threads.
- Execute Argon2id password hashing and verification, including DEC-001 dummy verification, through `tokio::task::spawn_blocking` or an equivalent blocking-execution facility.
- Application use cases continue to own their transaction boundaries. A transaction must be committed explicitly; an uncommitted transaction is rolled back when dropped.
- Do not hold a database transaction or connection across unrelated slow operations, including SMTP delivery.
- Preserve the reference implementation's row-locking order and advisory-lock semantics.
- Do not share a database connection or transaction between concurrently executing tasks.
- Post-response background work, such as password-recovery processing, uses explicitly spawned tasks with the same transactional and error-handling rules as request processing.

### Rationale

- Aligns the port with the most widely used and maintained Rust libraries and documentation.
- Avoids the friction of a hybrid model.
- Database connection capacity, rather than the execution model, remains the primary throughput constraint; the decision is not made for speculative performance gains.
- The reference behaviour, API contracts, and locking semantics are independent of the execution model and can be preserved.

### Consequences and trade-offs

- Deliberately deviates from the reference's synchronous execution requirement. The deviation concerns internal execution only; externally observable behaviour must remain unchanged.
- `ARCHITECTURE.md` and `TECHNICAL_REQUIREMENTS.md` must describe the asynchronous model in place of the reference's synchronous model.
- Asynchronous Rust has a steeper learning curve, including `.await` semantics and compiler constraints on values held across `.await` points.
- Accidentally blocking an asynchronous worker thread degrades the responsiveness of unrelated requests; code review must check for it.
- Database integration tests run asynchronously and use one isolated database per test.

### Security invariants

- Moving password verification to a blocking-execution facility must not change DEC-001 behaviour: dummy verification must still execute on the same paths and must never authenticate a caller.
- Transaction scope, lock ordering, refresh-token replay handling, and commit-before-error behaviour must remain equivalent to the reference implementation.

### Verification

- Concurrency and locking tests derived from the reference test suite must pass against the Rust implementation.
- Authentication tests must demonstrate unchanged DEC-001 behaviour.
- Code review must confirm that password hashing and other blocking operations do not run directly on asynchronous worker threads.

### Affected documentation

- `ARCHITECTURE.md`
- `TECHNICAL_REQUIREMENTS.md`
- `CODING_STANDARDS.md`
