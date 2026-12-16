# Product specification

## Audience and distribution
Students first, accessible to other users. Open-source GitHub project; Windows 10/11; fully offline installation and runtime. License MIT is proposed, pending owner approval. No user accounts or cloud synchronization.

## Device catalog
All entries are generic presets, not vendor replicas. Initial suggested presets and their capabilities must be reviewed and documented before implementation; no arbitrary hardware design editor.

| Device family | Suggested presets / role | Phase |
|---|---|---|
| Router | Home, Enterprise, Fiber uplink | 2/3/5 |
| L2 switch | Ethernet access switch | 2 |
| Computer | Desktop endpoint | 2 |
| Server | Configurable simulated services | 2/4 |
| L3 switch | Switching plus routing | 3 |
| Access point | Wireless infrastructure | 5 |
| Repeater | Signal extension abstraction | 5 |
| Firewall | Stateful/stateless policy as documented | 5 |
| Hub | Shared medium | 3 |
| Modem | Access link abstraction | 5 |
| Bridge | Layer 2 forwarding | 3 |
| Smartphone | Wireless endpoint | 5 |
| Notebook | Wired/wireless endpoint | 5 |
| Printer | Network endpoint | 5 |
| IoT device | Generic network endpoint | 5 |
| IP camera | Generic network endpoint | 5 |

Preset definitions carry stable ID, display translation key, category, ports, supported media, capabilities and defaults. Proposed router baselines: Home (WAN + LAN switching), Enterprise (multiple routed Ethernet ports), Fiber uplink (optical uplink plus Ethernet). These are generic roles, not full hardware specifications. Exact port counts, speeds, switching/routing capabilities and fiber technology remain to be defined; do not assume fiber means GPON/ONT emulation. Only implemented capabilities may be enabled. All 16 families are product targets, not simultaneous MVP requirements.

## Protocol scope
| Layer | Target protocols | Expected educational behavior |
|---|---|---|
| Link | Ethernet, ARP, Wi-Fi (802.11) | Frames, MAC learning, broadcast, ARP resolution; Wi-Fi association and delivery abstraction |
| Network | IPv4, ICMP | Subnet/gateway selection, connected/static routes, TTL, echo and meaningful unreachable conditions |
| Transport | TCP, UDP | TCP handshake, sequence/acknowledgment, teardown and scoped retransmission; UDP datagrams |
| Application | DHCP, DNS, HTTP, HTTPS, SSH, SNMP, FTP, SMTP, Telnet | Local simulated service interactions, documented supported messages and failures |
| Security transport | TLS | Educational handshake/session and certificate validation abstraction for HTTPS; no claim of actual cryptographic security |

Protocols must be implemented progressively with documented scope and limitations. Static routing is proposed as a necessary baseline. IPv6, VLAN, STP, dynamic routing (RIP/OSPF/BGP), NAT/PAT and other unselected protocols are not implicit commitments; discuss separately. If a preset would conventionally include NAT or DHCP, expose only implemented capabilities. Until STP is implemented, reject unsupported Layer 2 loops or enforce a documented loop-safe simulation policy; never silently hang.

## Connections
Ethernet copper, optical fiber, serial, Wi-Fi, coaxial and virtual links. Validate port/media compatibility, occupancy, device power and link state. Implement Ethernet first; other media may be abstracted with documented semantics. No host NIC bridging. Configurable latency, bandwidth, MTU, congestion and loss are future advanced fidelity, not MVP promises.

## Device interaction
Centered modal when a device is opened (proposed: double-click, with single-click selecting). Show name, model preset, interfaces, IP configuration, supported services and CLI tabs as relevant. GUI and CLI must call the same validated core operations. Linux-inspired virtual CLI (e.g. `ip addr`, `ip route`, `ping`, `help`), limited to supported simulated commands. It is not a Linux shell or a real OS; no host command passthrough. Document command grammar and errors. Persist configuration, not live terminal output by default.

## Interface
Use `UI_REFERENCE.webp` as primary layout inspiration: top dark/neutral toolbar, large dotted topology canvas, collapsible bottom device palette, right simulation event panel, bottom status bar, centered device configuration dialog. Replace vendor labels from the reference with generic preset names. Light/dark/system themes and pt-BR/en-US translations bundled locally.

Top toolbar: project navigation, new/open/save, run, pause/resume, stop, next event, mode selection. Palette tabs: network, endpoints, wireless, connections. Canvas: drag/drop, zoom/pan, minimap, tabs, packet animation, port labels/status, undo/redo, keyboard shortcuts, grouping and automatic layout. Use accessible focus, contrast and reduced-motion support; no color-only state indication. Right panel: virtual timestamp, source, destination, protocol, action/outcome, filter and selected event details; no full packet analyzer yet.

## Projects and saving
Proposed `.vztracer` extension containing UTF-8 JSON with schema version, project metadata, topology IDs, device presets/configurations, links, layout/groups and optional deterministic simulation seed. Do not persist caches, transient events or sessions in initial format. Save As, Open, New, Ctrl+S and Ctrl+Z; Ctrl+Y/Ctrl+Shift+Z for redo. Autosave on Run before starting; if unnamed, prompt for path; cancellation or save failure prevents start. Use atomic replacement with recoverable errors and warn before discarding unsaved edits. Undo/redo affects editable topology/configuration, not simulation event history. Initial proposal: one active simulation across multiple isolated topology tabs; clarify before supporting concurrent simulations.

## Exclusions and future work
No third-party plugin API, educational grading/lab authoring, full packet analyzer, real OS emulation or dedicated cybersecurity modules initially. Later security-oriented scenarios may use isolated simulated segmentation, policies, monitoring and incident analysis. Firewall as a generic device remains in product scope.
