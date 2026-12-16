# VZTracer — Agent Instructions

## Mission and scope
Build an open-source, vendor-neutral, educational network simulator for Windows 10/11. Prioritize correctness, responsiveness, simplicity and offline operation over feature count. The product is inspired by Packet Tracer, not a clone of its UI, device catalog or proprietary command syntax. English is mandatory for source code, comments, commits and technical documentation; user-facing text must support en-US and pt-BR.

Read `docs/PRODUCT_SPEC.md`, `docs/ARCHITECTURE.md` and `docs/ROADMAP.md` before implementing relevant changes. `docs/UI_REFERENCE.webp` is a visual reference, not a literal specification; vendor model names in that image must not be used. The owner’s explicit decisions override proposed defaults. Do not silently change accepted requirements.

## Non-negotiable constraints
- Rust simulation core; Tauri 2 desktop shell; React, TypeScript and Tailwind CSS frontend.
- Windows 10/11 target; initial x64 distribution proposed. No mandatory cloud, account, network access, telemetry, CDN, remote fonts or remote assets. Simulated Internet is not real Internet.
- Ship an offline-capable installer including the WebView2 offline installer; verify installation on a disconnected clean supported Windows VM. Build-time dependency retrieval is distinct from runtime offline operation.
- Generic preset devices; no manufacturer names, logos, firmware or proprietary images. Presets define capabilities; users configure supported interfaces, addresses and services rather than design hardware from scratch.
- Support real-time and event-by-event simulation with pause, resume, step and stop. Simulation state must not depend on UI rendering or wall-clock scheduling.
- Initial capacity goal: 50 devices in one active topology. Multiple topology tabs must have isolated state. Do not advertise unverified limits or protocol support.
- No plugin SDK, graded educational labs, full packet analyzer or cybersecurity-specific modules in initial scope. A lightweight event inspector remains in scope.
- Simulated network traffic stays inside the engine: no raw sockets, host network changes, external packet injection or host shell execution from device CLI.

## Repository layout (target, not existing code)
```text
VZTracer/
  AGENTS.md
  README.md
  LICENSE                 # after owner approves license
  Cargo.toml              # workspace
  package.json
  src/                    # React frontend
    app/
    features/{topology,devices,simulation,projects}/
    components/
    stores/
    i18n/
    lib/                  # typed IPC adapters
  src-tauri/              # Tauri application/IPC adapter
  crates/
    sim-core/             # scheduler, virtual clock, topology, devices, protocols
    project-format/       # schemas, migration, validation and storage
  docs/
  tests/                  # cross-component scenarios/fixtures
  benchmarks/
  examples/
  .github/workflows/
```
Keep the core independent of Tauri, React and filesystem/network I/O. Keep protocol and device modules inside sim-core until there is a demonstrated reason to split crates. Avoid circular dependencies, unnecessary abstractions and duplicated rules.

## Implementation rules
- Use strict TypeScript, idiomatic stable Rust, explicit error types and validated boundaries. Apply SOLID where it helps, not as ceremony. No unchecked `any`, unnecessary `unsafe`, panic on user input, silent errors or invented placeholder functionality.
- Recommended dependencies: React Flow, Zustand, Lucide, i18next, Serde, tracing; Tokio only for justified asynchronous I/O; Vitest and Criterion for tests/benchmarks. Validate maintenance, licensing, size and compatibility before adding dependencies. Pin reproducible lockfiles; bundle all runtime assets.
- Rust owns authoritative topology configuration and runtime state. React owns transient canvas interaction, selection, viewport and display state. Use typed, versioned IPC DTOs and validated commands; avoid duplicating protocol logic in TypeScript.
- Single-owner simulation worker with command queue; no simulation on UI thread. Use a deterministic priority queue ordered by virtual timestamp and monotonic event sequence. Seed any randomness explicitly. Parallelize only independent work after profiling and preserve deterministic results.
- Use bounded event buffers, batched UI notifications, backpressure and a documented overflow policy. Never silently drop simulation events; UI history truncation must be visible. Animation is a projection of actual engine events, not an invented packet path.
- Separate configuration from transient learned state (ARP/MAC caches, queues, sessions). Validate edits transactionally. Initial policy: topology/configuration edits require stopped simulation; allow inspection during execution.
- Use least-privilege Tauri capabilities; reject malformed IPC, unsafe paths, oversized or malformed project files. No arbitrary command execution, remote content loading or unnecessary shell permissions. Treat project input as untrusted.
- Never hide missing behavior behind success messages. Mark unsupported protocols/features explicitly; do not claim wire-level or RFC compliance unless demonstrated by tests.

## Agent autonomy and workflow
Agents may implement features within the approved architecture, choose small internal designs, refactor relevant code, write tests and documentation, and fix defects without asking for each change. Request owner approval before major architecture/stack changes, scope expansion, licensing decisions, breaking persisted format or public IPC changes without migration, or weakening offline/security guarantees. Do not publish, push, release or modify unrelated user files without authorization. Preserve unrelated changes; never reset or overwrite work indiscriminately.

1. Inspect existing code, docs, git status and applicable instructions. Identify acceptance criteria and smallest coherent change.
2. Implement the real end-to-end behavior for the current phase; avoid speculative future modules.
3. Add positive, negative and boundary tests; update documentation, localization and migration fixtures where applicable.
4. Run relevant checks and report actual outcomes, including skipped or failed checks and reasons. Do not claim tests ran when they did not.
5. Summarize changes, files, design decisions, known limitations and remaining work. Use Conventional Commits in English (e.g., `feat(sim): implement ARP resolution`).

## Development commands
These are intended commands after bootstrapping; verify actual manifests and scripts before use. Proposed package manager: npm. On Windows use PowerShell-compatible commands.
```sh
npm ci
npm run tauri dev
npm run lint
npm run format:check
npm run typecheck
npm run test -- --run
npm run build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo bench -p sim-core
npm run tauri build
```
Phase 0 must implement the matching npm scripts and configure CI. Do not assume these commands work in an empty repository. For normal changes run frontend or Rust checks as relevant; run integration and packaging checks before release. Keep benchmark fixtures deterministic; publish reference hardware and measurements.

## Definition of done
- Acceptance criteria fulfilled with actual engine behavior and coherent UI; no mock implementation presented as production functionality.
- Unit/integration tests cover success, failure and edge cases; regression tests for fixed bugs.
- Relevant formatting, lint, type and test checks pass or blockers are explicitly reported.
- Both locales and themes work for affected screens; keyboard and accessible labels are present.
- No new runtime network dependency; no host networking side effects.
- Documentation, schema version/migrations and capability matrix reflect reality.
- Performance-sensitive changes include comparative measurements; no unmeasured performance claims.

## References
- https://agents.md/
- https://v2.tauri.app/distribute/windows-installer/
- https://reactflow.dev/learn/advanced-use/performance
- https://reactflow.dev/learn/customization/custom-nodes

## Git Workflow and Commit Policy

### General Rules

- Follow Conventional Commits 1.0.0.
- Write all commit messages in English.
- Create atomic, logically independent commits.
- Each commit must have a single, clearly defined purpose.
- Keep the repository in a buildable and testable state after every commit.
- Automatically create local commits after completing and validating each logical implementation milestone.
- Do not wait until an entire development phase is completed to create commits.
- Never create empty or meaningless commits.

### Commit Format

Use the following format:

`<type>(<scope>): <description>`

- Use lowercase types and scopes.
- Use the imperative mood.
- Keep the subject line under 72 characters.
- Do not end the subject line with a period.
- Add a descriptive body when the change requires additional context.
- Document breaking changes using the appropriate footer.
- Reference GitHub issues when applicable.

### Commit Types

- `feat`: introduce a new feature.
- `fix`: resolve a defect.
- `refactor`: restructure code without changing behavior.
- `perf`: improve performance.
- `docs`: update documentation.
- `test`: add or modify tests.
- `style`: apply non-functional formatting changes.
- `build`: modify build tools or dependencies.
- `ci`: modify continuous integration workflows.
- `chore`: perform maintenance tasks.
- `revert`: revert a previous change.

### Branching Strategy

- Keep `main` stable and releasable.
- Create a dedicated branch or worktree for each independent task.
- Use descriptive branch names.
- Use `feat/`, `fix/`, `refactor/`, `perf/`, `docs/`, or `chore/` prefixes.
- Never commit directly to `main` unless explicitly authorized.
- Never merge a branch into `main` without explicit approval.

### Pre-Commit Validation

Before creating a commit:

1. Inspect the current branch and working tree.
2. Review all modified and staged files.
3. Ensure that changes are within the approved task scope.
4. Run applicable formatters and linters.
5. Run applicable unit and integration tests.
6. Verify that the affected components build successfully.
7. Inspect the staged diff.
8. Ensure that no secrets, credentials, generated artifacts, or unrelated user changes are included.
9. Create the commit only after successful validation.

If validation fails or cannot be completed, report the blocker and do not represent the task as complete.

### Git Safety

- Never overwrite or discard existing user changes.
- Never use `git reset --hard` or destructive cleanup commands without explicit authorization.
- Never rewrite published Git history.
- Never amend existing commits without authorization.
- Never force-push.
- Never bypass Git hooks.
- Never automatically push, merge, publish a release, or create a remote tag without explicit authorization.
- Never modify Git identity or authentication settings without approval.
- Stage only files and changes related to the current task.

### Task Completion Report

After completing a task, report:

- Implementation summary.
- Modified components.
- Validation commands and results.
- Commit hashes and messages.
- Current branch.
- Remaining limitations or blockers.
- Recommended next task.