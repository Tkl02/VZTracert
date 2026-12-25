# Simulation scope

All traffic stays inside the Rust worker. A run sends one simulated echo from a PC or server. There is no host networking, real packet capture, wire encoding or device shell.

## Configuration

Schema 2 adds a network object to each device. Schema 1 files open with empty interfaces. Saving writes version 2, which older editors cannot open. Keep a separate copy for older installations.

Assign unique unicast addresses with prefixes 1–30. Network and broadcast addresses are invalid. Switches have no IP configuration. Endpoints can specify an on-link gateway. Routers accept non-overlapping interfaces and up to 32 static routes with on-link next hops. Longest prefix wins, with connected routes winning ties. A reachable next hop still requires a physical path and an ARP response.

## Model

A port identity stands in for a MAC address. Switches learn ingress ports, flood unknown or broadcast destinations and forward learned unicasts. ARP resolves the next hop. Unanswered resolution fails when the queue drains. There are no retry timers. Routers decrement TTL from 64. Missing routes, expired TTL and unreachable neighbors appear as diagnostic outcomes. Only ICMP echo requests and replies are modeled.

A step consumes exactly one routing decision or frame arrival. Each subsequent task is scheduled 1,000 virtual microseconds later. Equal timestamps use insertion order. Live playback uses a monotonic clock with 200 ms of wall time per virtual millisecond for readability. Displayed timings are illustrative.

Each run starts with empty ARP and forwarding tables. The worker accepts up to four queued commands and stops at a 4,096-task scheduling budget with an explicit limit event. The UI polls every 100 ms during playback and shows the last 256 events with an omitted count. Stop drops transient state and retains the last event history. New and Open reset history.
