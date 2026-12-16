# Architecture — proposed baseline

## Decision: purpose-built simulation engine
Use a native Rust discrete-event simulator rather than embedding a real network emulator or a C++ simulator by default. This best fits the selected stack, offline packaging, generic equipment, deterministic debugging and incremental educational fidelity. This is a recommendation, not a measured comparison; reassess via an architecture decision record if performance or protocol correctness cannot meet requirements. External Rust libraries may be used after evaluation.

## Data flow
```text
React/TypeScript UI (React Flow, Tailwind, local state)
  -> typed Tauri commands -> validation/application coordinator
  -> simulation worker (single authoritative owner)
  -> scheduler -> link/device/protocol handlers -> state changes/events
  -> bounded event projection -> Tauri IPC -> UI
Project format crate <-> application coordinator <-> local filesystem
```
Core is headless and testable without desktop runtime. Use explicit identifiers for topology/device/port/link/packet/event; never use display names as keys. Preset catalog is bundled, versioned and immutable at runtime; instantiated configuration is separate. Model link media separately from protocols; devices process frames/packets using capabilities and interfaces rather than a giant device-type conditional. Represent protocol payloads with typed structures and scoped encodings; full wire serialization is not required initially.

## Scheduler and lifecycle
Use integer virtual time (proposed microseconds), checked arithmetic, priority queue sorted by `(time, sequence)`, deterministic ID generation/seed and explicit timers. Real-time mode maps virtual time to monotonic wall time with pacing; pause freezes virtual time; Step processes exactly one scheduled event and may enqueue later events; stop cancels timers, clears transient runtime state, retains configuration and exposes last run history until next run or close. Starting a fresh run validates and saves the configuration first. Pause/resume/step transitions must be tested; empty queue reports idle without spinning. Document event granularity. Bounded execution/event limits protect against cyclic topologies and malformed input; failures must remain visible.

A dedicated simulation worker processes commands and events in bounded batches so pause/stop remain responsive. Do not spawn a thread per simulated packet or device. No cross-thread nondeterministic mutation. Profile before introducing parallelism; pure independent computations may run in parallel with deterministic merge ordering. No Tokio dependency solely for the scheduler.

## Persistence and IPC
Version the project envelope and DTO contracts. Reject unsupported newer versions safely; test migrations for older versions when introduced. Validate unique IDs, references, ports, addresses, sizes and supported capabilities. Save via temporary file in the same directory and Windows-compatible atomic replacement; retain old valid file if save fails. No implicit execution on open. Tauri commands return structured errors; frontend localizes error codes. Event stream carries sequence, topology/run IDs, virtual timestamp and relevant metadata. Batch updates; apply explicit history retention and gap markers. Protect project paths and grant only required file/dialog capabilities.

## Verification strategy
Unit: scheduler order, seeded repeatability, IP/subnet, ARP, MAC table, routing, protocol state machines, link compatibility, file validation. Integration: two hosts via switch; routed subnets; DHCP/DNS and transport flows; disconnect/wrong gateway/TTL/unreachable; GUI-to-CLI parity; stop/pause/step; save/open roundtrip and malformed input. Frontend: topology operations, dialogs, locale/theme, event filter and IPC error paths. Windows packaging: offline install/start/open/save/run on clean Windows 10 and 11 x64 test environments. CI should run core/frontend checks and Windows build checks; manual or automated offline VM verification before release.

## Performance goals (proposed, unmeasured)
Benchmark 50-node mixed topology with 49+ links, idle and traffic workloads. Record hardware, OS, release build, traffic pattern, event count and repetitions. Initial goals: p95 UI interaction latency <=100 ms, simulation control response <=200 ms, >=50 FPS during representative pan/zoom on reference hardware, idle process-tree memory <=250 MiB (including WebView2, measured consistently). Establish baseline before enforcing numerical thresholds; adjust only with evidence and owner agreement. Track event throughput, queue depth, memory, startup time and installer size. Use memoized nodes/edges, selective store subscriptions, virtualized event list and batched notifications. Do not sacrifice protocol correctness or deterministic state for animation speed.
