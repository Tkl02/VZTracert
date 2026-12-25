use crate::*;
use std::net::Ipv4Addr as Ip;

fn ip(n: u8, h: u8) -> Ip {
    Ip::new(10, 0, n, h)
}
fn port(device: u32, port: u8) -> Port {
    Port { device, port }
}
fn lab() -> (Vec<Device>, Vec<Link>) {
    let mut devices = vec![];
    for (id, kind, net, host) in [
        (1, Kind::Pc, 1, 10),
        (2, Kind::Switch, 0, 0),
        (3, Kind::Pc, 1, 11),
        (4, Kind::Router, 1, 1),
        (5, Kind::Switch, 0, 0),
        (6, Kind::Server, 2, 20),
    ] {
        let mut network = Network::default();
        if net != 0 {
            network.interfaces.push(Interface {
                port: 1,
                ip: ip(net, host),
                prefix: 24,
            });
            if kind == Kind::Router {
                network.interfaces.push(Interface {
                    port: 2,
                    ip: ip(2, 1),
                    prefix: 24,
                });
            } else {
                network.gateway = Some(ip(net, 1))
            }
        }
        devices.push(Device {
            id,
            kind,
            network,
            x: 0,
            y: 0,
            name: id.to_string(),
        });
    }
    let links = [
        (1, 1, 2, 1),
        (3, 1, 2, 2),
        (4, 1, 2, 3),
        (4, 2, 5, 1),
        (5, 2, 6, 1),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (a, b, c, d))| Link {
        id: i as u32 + 1,
        a: port(a, b),
        b: port(c, d),
        medium: "ethernet".into(),
    })
    .collect();
    (devices, links)
}
fn trace(devices: &[Device], links: &[Link], target: Ip) -> Vec<Event> {
    let mut engine = Simulation::ping(devices, links, 1, target).unwrap();
    let mut events = vec![];
    while let Some(e) = engine.step() {
        events.push(e)
    }
    assert!(engine.idle());
    events
}
#[test]
fn local_echo_learns_macs_and_replays_in_order() {
    let (d, l) = lab();
    let a = trace(&d, &l, ip(1, 11));
    assert_eq!(a, trace(&d, &l, ip(1, 11)));
    assert!(
        a.windows(2)
            .all(|w| w[0].seq < w[1].seq && w[0].us <= w[1].us)
    );
    assert!(a.windows(2).any(|w| w[0].us == w[1].us));
    for o in [
        Outcome::ArpRequest,
        Outcome::Flood,
        Outcome::Unicast,
        Outcome::EchoReply,
        Outcome::Success,
    ] {
        assert!(a.iter().any(|e| e.outcome == o))
    }
}
#[test]
fn routes_both_ways_and_explains_failures() {
    let (mut d, l) = lab();
    let dst = ip(2, 20);
    let a = trace(&d, &l, dst);
    assert_eq!(a.last().unwrap().outcome, Outcome::Success);
    assert!(
        a.iter()
            .any(|e| e.device == 4 && e.outcome == Outcome::Forward)
    );
    assert_eq!(
        trace(&d, &l[1..], dst).last().unwrap().outcome,
        Outcome::Disconnected
    );
    assert_eq!(
        trace(&d, &l, ip(1, 33)).last().unwrap().outcome,
        Outcome::Unreachable
    );
    d[0].network.gateway = None;
    assert_eq!(trace(&d, &l, dst).last().unwrap().outcome, Outcome::NoRoute);
    d[0].network.gateway = Some(ip(1, 99));
    assert_eq!(
        trace(&d, &l, dst).last().unwrap().outcome,
        Outcome::Unreachable
    );
}
#[test]
fn static_route_through_second_router() {
    let (mut d, mut l) = lab();
    let mut second = d[3].clone();
    second.id = 7;
    second.network.interfaces[0].ip = ip(2, 2);
    second.network.interfaces[1].ip = ip(3, 1);
    let route = |n, h| Route {
        subnet: ip(n, 0),
        prefix: 24,
        via: ip(2, h),
    };
    second.network.routes.push(route(1, 1));
    d.push(second);
    d[5].network.interfaces[0].ip = ip(3, 20);
    d[5].network.gateway = Some(ip(3, 1));
    l[4].b = port(7, 1);
    l.push(Link {
        id: 6,
        a: port(7, 2),
        b: port(6, 1),
        medium: "ethernet".into(),
    });
    assert_eq!(
        trace(&d, &l, ip(3, 20)).last().unwrap().outcome,
        Outcome::NoRoute
    );
    d[3].network.routes.push(route(3, 2));
    assert_eq!(
        trace(&d, &l, ip(3, 20)).last().unwrap().outcome,
        Outcome::Success
    );
    d[3].network.routes.push(route(4, 2));
    d[6].network.routes.push(route(4, 1));
    assert_eq!(
        trace(&d, &l, ip(4, 20)).last().unwrap().outcome,
        Outcome::Expired
    );
}
