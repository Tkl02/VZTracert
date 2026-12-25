# Roadmap — incremental delivery

The Windows desktop shell supports editing and saving a single [topology](EDITOR.md). Phase 2 provides [simulated IPv4 ping](SIMULATION.md) with live and stepped playback. Phases 3–6 remain planned. Implement vertical slices with real behavior. Do not start with every device or protocol.

| Phase | Scope | Acceptance criteria |
|---|---|---|
| 0 — Bootstrap | Cargo workspace, Tauri/React/TS/Tailwind, CI, themes/locales, documentation and test scripts | Desktop shell launches on Windows; both themes/locales switch locally; clean build and baseline checks; dependency/license review |
| 1 — Topology editor | Generic catalog foundation, device nodes, compatible ports, links, canvas controls, project JSON, undo/redo, centered modal | Create/edit/save/reopen topology without loss; incompatible links rejected; keyboard shortcuts work; no simulated results yet |
| 2 — Core MVP | Headless scheduler, PC/server endpoint, L2 switch, basic enterprise router, Ethernet, ARP, IPv4, ICMP, static/connected routing; real-time and step controls, event panel | Two PCs communicate through switch; separate subnets communicate through router; wrong IP/gateway or disconnected link fails with reason; one step equals one event; deterministic replay; Run saves; UI remains responsive |
| 3 — Network expansion | TCP/UDP, L3 switch, hub, bridge, remaining router presets as capabilities permit | Documented TCP handshake/teardown and UDP delivery; L2/L3 forwarding tests; loop policy verified; preset capabilities accurate |
| 4 — Services | DHCP, DNS, HTTP, HTTPS/TLS, SSH, SNMP, FTP, SMTP, Telnet in staged slices | DHCP leases and DNS resolve; each advertised service has success and failure scenarios; TLS abstraction clearly labeled; GUI/CLI parity |
| 5 — Catalog/media and UX completion | Wi-Fi, AP, repeater, modem, firewall, notebook, smartphone, printer, IoT, camera; remaining media; minimap, grouping, auto layout, tabs if not yet delivered | All 16 families available with documented capabilities; selected media validate; local wireless association; isolated tabs; policy tests; no unsupported operations shown as successful |
| 6 — Release hardening | 50-device workload, accessibility, offline installers, migration and recovery, examples, documentation | Windows 10/11 offline install verified; release tests/benchmarks documented; no runtime outbound requests; no critical known bugs; license approved |
| Future | Advanced fidelity and isolated cybersecurity scenarios | Separate requirements and acceptance criteria approved before implementation |

## MVP demonstration
Create a topology with PC-A and PC-B on one switch, a router, second switch and server on a separate subnet. Configure static addresses and gateway via GUI or CLI. Run ping, inspect ARP and ICMP forwarding, pause, step and stop. Save/reopen and reproduce the outcome. Disconnect a link and demonstrate a meaningful failure. This proves real simulation rather than a purely visual editor.

## Decisions pending owner approval
- MIT license and initial x64-only distribution.
- Exact generic preset port counts, speeds and capability matrices; fiber/modem abstractions.
- Performance reference hardware and final benchmark thresholds.
- Whether more than one topology may simulate concurrently (initial proposal: one).
- Exact command grammar and UI visual tokens after initial implementation.

No open decision blocks scaffolding except license publication; adopt reversible proposed defaults for local implementation and document them.
