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

## Implementation and verification

The `editor_v1` command owns the active document, last saved snapshot and up to 64 undo steps. Editing after undo clears redo. New and Open reset history. Closing a modified document requires confirmation. Local files use the `.vztracer` extension and a 1 MiB input limit. The schema rejects more than 512 devices, 2048 links, names over 48 characters or coordinates outside ±100000. These are input guards, not simulation capacity claims.

Run `npm run validate`. For a desktop smoke test, connect a computer to a switch, rename and move the computer, save, start a new document and reopen the file. Verify both endpoints, label and coordinates. Delete the switch and undo to restore the cable. Try connecting two ports on one switch and verify rejection without changing the topology.
