use super::*;
fn cable(id: u32, a: u32, b: u32) -> Link {
    Link {
        id,
        a: Port { device: a, port: 1 },
        b: Port { device: b, port: 2 },
        medium: "ethernet".into(),
    }
}
fn sample() -> Project {
    Project {
        devices: (1..=3)
            .map(|id| Device {
                id,
                network: Default::default(),
                name: format!("São Paulo {id}"),
                kind: Kind::Switch,
                x: -10,
                y: 0,
            })
            .collect(),
        links: vec![cable(1, 1, 2), cable(2, 2, 3)],
        ..Default::default()
    }
}
#[test]
fn round_trip_and_preserve_last_valid_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lab.vztracer");
    let mut p = sample();
    p.save(&path).unwrap();
    p.devices[0].x = 100000;
    p.save(&path).unwrap();
    assert_eq!(Project::open(&path).unwrap(), p);
    p.devices[0].x += 1;
    assert_eq!(p.save(&path), Err(Error::Invalid));
    assert_eq!(Project::open(&path).unwrap().devices[0].x, 100000);
}
#[test]
fn rejects_invalid_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lab.vztracer");
    for data in [
        "{",
        r#"{"version":1,"topology":1,"devices":[],"links":[],"extra":0}"#,
    ] {
        std::fs::write(&path, data).unwrap();
        assert_eq!(Project::open(&path), Err(Error::Invalid));
    }
    File::create(&path).unwrap().set_len(MAX_BYTES + 1).unwrap();
    assert_eq!(Project::open(&path), Err(Error::Limit));
    assert_eq!(sample().save(&dir.path().join("lab.exe")), Err(Error::File));
    assert_eq!(
        Project {
            version: 3,
            ..sample()
        }
        .validate(),
        Err(Error::Version)
    );
}
#[test]
fn rejects_cycles_occupied_and_invalid_ports() {
    let mut p = sample();
    p.links.push(cable(3, 3, 1));
    assert_eq!(p.validate(), Err(Error::Loop));
    p.devices[0].kind = Kind::Router;
    assert_eq!(p.validate(), Ok(()));
    p.links[2].b.port = 1;
    assert_eq!(p.validate(), Err(Error::Occupied));
    p.links[2].b.port = 3;
    assert_eq!(p.validate(), Err(Error::Port));
    p.links[2].b.device = 99;
    assert_eq!(p.validate(), Err(Error::Port));
    p.links[2].b.device = 3;
    assert_eq!(p.validate(), Err(Error::Port));
}
#[test]
fn rejects_duplicate_ids_and_unknown_media() {
    let mut p = sample();
    p.devices[1].id = 1;
    assert_eq!(p.validate(), Err(Error::Invalid));
    let mut p = sample();
    p.links[0].medium = "wifi".into();
    assert_eq!(p.validate(), Err(Error::Port));
}

#[test]
fn migrate_legacy_and_round_trip_ipv4() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("original.vztracer");
    std::fs::write(&path,r#"{"version":1,"topology":1,"devices":[{"id":1,"name":"Desk","kind":"pc","x":0,"y":1}],"links":[]}"#).unwrap();
    let mut p = Project::open(&path).unwrap();
    assert_eq!(p.version, 2);
    let interface = sim_core::Interface {
        port: 1,
        ip: "192.168.1.10".parse().unwrap(),
        prefix: 24,
    };
    p.devices[0].network.interfaces.push(interface);
    p.devices[0].network.gateway = Some("192.168.1.1".parse().unwrap());
    p.save(&path).unwrap();
    assert_eq!(Project::open(&path).unwrap(), p);
    p.devices[0].network.gateway = Some("192.168.2.1".parse().unwrap());
    assert_eq!(p.validate(), Err(Error::Address));
    p.devices[0].network.gateway = None;
    p.devices[0].network.interfaces[0].prefix = 255;
    assert_eq!(p.validate(), Err(Error::Address));
}
