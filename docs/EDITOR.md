# Topology editor contract

Phase 1 proposes the following reversible catalog for schema 1. Counts support small classroom layouts and are provisional pending owner review. They describe physical editing capabilities only. A router can join two segments and a switch can fan out to several peers. Endpoints need one attachment. No preset forwards traffic.

| ID | Label | Copper Ethernet ports |
| --- | --- | --- |
| pc | Computer | 1 |
| server | Server | 1 |
| switch | L2 switch | 8 |
| router | Router | 2 |

Number ports from 1 per device. Each port accepts one cable. Reject self-links, missing devices, out-of-range ports, unsupported media and cycles made only of switches. Devices have no power or runtime model yet.

Use one topology per UTF-8 JSON project. Store schema version, topology ID, device IDs, labels, preset IDs, coordinates and links with unique IDs and port references. Keep selection, viewport and undo history out of the file. Reject unknown fields and unsupported versions to prevent accidental data loss. Only native file dialogs may supply paths.
