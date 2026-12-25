use crate::{Device, Kind, Link, Port, model::subnet, unicast, valid_addresses};
use serde::Serialize;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    net::Ipv4Addr as Ip,
};

const LIMIT: u32 = 4096;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Echo {
    src: Ip,
    dst: Ip,
    ttl: u8,
    reply: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Payload {
    Request(Ip, Ip),
    Answer(Ip),
    Data(Echo),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Frame {
    src: Port,
    dst: Option<Port>,
    body: Payload,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Task {
    Route(u32, Echo),
    Receive(Port, Port, Frame),
}

#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    EchoRequest,
    EchoReply,
    Respond,
    Forward,
    Send,
    ArpRequest,
    ArpReply,
    Learn,
    Flood,
    Unicast,
    Ignore,
    Success,
    Disconnected,
    NoRoute,
    Expired,
    Unreachable,
    Limit,
}
#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub seq: u32,
    pub us: u64,
    pub device: u32,
    pub from: Option<u32>,
    pub target: Ip,
    pub outcome: Outcome,
}
type Queue = BinaryHeap<Reverse<(u64, u32, Task)>>;
pub struct Simulation {
    devices: HashMap<u32, Device>,
    peers: HashMap<Port, Port>,
    queue: Queue,
    now: u64,
    sequence: u32,
    arp: HashMap<(Port, Ip), Port>,
    mac: HashMap<(u32, Port), Port>,
    pending: Option<(Port, Ip, Echo)>,
    overflow: bool,
}
impl Simulation {
    pub fn ping(devices: &[Device], links: &[Link], source: u32, dst: Ip) -> Option<Self> {
        if !valid_addresses(devices) || !unicast(dst) {
            return None;
        }
        let host = devices
            .iter()
            .find(|d| d.id == source && matches!(d.kind, Kind::Pc | Kind::Server))?;
        let src = host.network.interfaces.first()?.ip;
        let mut s = Self {
            devices: devices.iter().map(|d| (d.id, d.clone())).collect(),
            peers: HashMap::new(),
            queue: Queue::new(),
            now: 0,
            sequence: 0,
            arp: HashMap::new(),
            mac: HashMap::new(),
            pending: None,
            overflow: false,
        };
        for l in links {
            for (a, b) in [(l.a, l.b), (l.b, l.a)] {
                if !(1..=s.devices.get(&a.device)?.kind.ports()).contains(&a.port)
                    || s.peers.insert(a, b).is_some()
                {
                    return None;
                }
            }
        }
        s.schedule(Task::Route(
            source,
            Echo {
                src,
                dst,
                ttl: 64,
                reply: false,
            },
        ));
        Some(s)
    }
    fn schedule(&mut self, task: Task) {
        if self.sequence >= LIMIT {
            self.overflow = true;
            return;
        }
        self.sequence += 1;
        // The event budget bounds both virtual time and the sequence counter.
        self.queue
            .push(Reverse((self.now + 1000, self.sequence, task)));
    }
    fn transmit(&mut self, out: Port, f: Frame) {
        if let Some(&next) = self.peers.get(&out) {
            self.schedule(Task::Receive(out, next, f))
        }
    }
    fn route(&mut self, id: u32, packet: Echo) -> Outcome {
        use Outcome::*;
        let net = &self.devices[&id].network;
        if net.interfaces.iter().any(|i| i.ip == packet.dst) {
            return Success;
        }
        let direct = net.interfaces.iter().find(|i| i.contains(packet.dst));
        let route = net
            .routes
            .iter()
            .filter(|r| subnet(packet.dst, r.prefix) == u32::from(r.subnet))
            .max_by_key(|r| r.prefix);
        let hop = match (direct, route) {
            (Some(i), Some(r)) if r.prefix > i.prefix => r.via,
            (Some(_), _) => packet.dst,
            (_, Some(r)) => r.via,
            _ => match net.gateway {
                Some(g) => g,
                None => return NoRoute,
            },
        };
        let Some(interface) = net.interfaces.iter().find(|i| i.contains(hop)) else {
            return NoRoute;
        };
        let out = Port {
            device: id,
            port: interface.port,
        };
        if !self.peers.contains_key(&out) {
            return Disconnected;
        }
        if let Some(&dst) = self.arp.get(&(out, hop)) {
            self.transmit(
                out,
                Frame {
                    src: out,
                    dst: Some(dst),
                    body: Payload::Data(packet),
                },
            );
            if self.devices[&id].kind == Kind::Router {
                Send
            } else if packet.reply {
                EchoReply
            } else {
                EchoRequest
            }
        } else {
            self.pending = Some((out, hop, packet));
            self.transmit(
                out,
                Frame {
                    src: out,
                    dst: None,
                    body: Payload::Request(interface.ip, hop),
                },
            );
            ArpRequest
        }
    }
    fn receive(&mut self, at: Port, f: Frame) -> Outcome {
        use Outcome::*;
        let d = &self.devices[&at.device];
        if d.kind == Kind::Switch {
            self.mac.insert((d.id, f.src), at);
            if let Some(&exit) = f.dst.and_then(|mac| self.mac.get(&(d.id, mac))) {
                if exit == at {
                    return Ignore;
                }
                self.transmit(exit, f);
                return Unicast;
            }
            for n in 1..=Kind::Switch.ports() {
                let exit = Port {
                    device: at.device,
                    port: n,
                };
                if exit != at {
                    self.transmit(exit, f)
                }
            }
            return Flood;
        }
        if f.dst.is_some_and(|dst| dst != at) {
            return Ignore;
        }
        let Some(i) = d.network.interfaces.iter().find(|i| i.port == at.port) else {
            return Ignore;
        };
        match f.body {
            Payload::Request(sender, target) if i.ip == target => {
                self.arp.insert((at, sender), f.src);
                self.transmit(
                    at,
                    Frame {
                        src: at,
                        dst: Some(f.src),
                        body: Payload::Answer(target),
                    },
                );
                ArpReply
            }
            Payload::Answer(ip) => {
                let Some((out, hop, p)) = self.pending else {
                    return Ignore;
                };
                if (out, hop) != (at, ip) {
                    return Ignore;
                }
                self.pending = None;
                self.arp.insert((out, hop), f.src);
                self.schedule(Task::Route(at.device, p));
                Learn
            }
            Payload::Data(mut p) => {
                if d.network.interfaces.iter().any(|i| i.ip == p.dst) {
                    if p.reply {
                        return Success;
                    }
                    self.schedule(Task::Route(
                        at.device,
                        Echo {
                            src: p.dst,
                            dst: p.src,
                            ttl: 64,
                            reply: true,
                        },
                    ));
                    Respond
                } else if d.kind != Kind::Router {
                    NoRoute
                } else if p.ttl <= 1 {
                    Expired
                } else {
                    p.ttl -= 1;
                    self.schedule(Task::Route(at.device, p));
                    Forward
                }
            }
            _ => Ignore,
        }
    }
    pub fn next_delay(&self) -> Option<u64> {
        self.queue.peek().map(|item| item.0.0 - self.now)
    }
    pub fn idle(&self) -> bool {
        self.queue.is_empty()
    }
    pub fn step(&mut self) -> Option<Event> {
        use Outcome::*;
        let Reverse((us, seq, task)) = self.queue.pop()?;
        self.now = us;
        let (mut device, mut from, mut target, mut outcome) = match task {
            Task::Route(id, p) => (id, None, p.dst, self.route(id, p)),
            Task::Receive(prev, at, f) => {
                let ip = match f.body {
                    Payload::Data(p) => p.dst,
                    Payload::Request(_, ip) | Payload::Answer(ip) => ip,
                };
                (at.device, Some(prev.device), ip, self.receive(at, f))
            }
        };
        if self.overflow {
            outcome = Limit
        }
        if matches!(outcome, Success | Disconnected | NoRoute | Expired | Limit) {
            self.queue.clear()
        } else if self.queue.is_empty()
            && let Some((at, ip, _)) = self.pending
        {
            outcome = Unreachable;
            device = at.device;
            from = None;
            target = ip
        }
        Some(Event {
            us,
            seq,
            device,
            from,
            target,
            outcome,
        })
    }
}
