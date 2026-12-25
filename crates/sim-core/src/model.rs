use serde::{Deserialize, Serialize};
use std::net::Ipv4Addr;
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Pc,
    Server,
    Switch,
    Router,
}
impl Kind {
    pub fn ports(self) -> u8 {
        match self {
            Self::Pc | Self::Server => 1,
            Self::Router => 2,
            Self::Switch => 8,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    pub x: i32,
    pub y: i32,
    #[serde(default)]
    pub network: Network,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Port {
    pub device: u32,
    pub port: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub id: u32,
    pub a: Port,
    pub b: Port,
    pub medium: String,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Network {
    pub interfaces: Vec<Interface>,
    pub gateway: Option<Ipv4Addr>,
    pub routes: Vec<Route>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interface {
    pub port: u8,
    pub ip: Ipv4Addr,
    pub prefix: u8,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub subnet: Ipv4Addr,
    pub prefix: u8,
    pub via: Ipv4Addr,
}

pub(crate) fn subnet(ip: Ipv4Addr, prefix: u8) -> u32 {
    u32::from(ip)
        & u32::MAX
            .checked_shl(32 - prefix.min(32) as u32)
            .unwrap_or(0)
}
impl Interface {
    pub(crate) fn contains(&self, ip: Ipv4Addr) -> bool {
        subnet(self.ip, self.prefix) == subnet(ip, self.prefix)
    }
    fn host(&self, ip: Ipv4Addr) -> bool {
        let n = subnet(self.ip, self.prefix);
        self.contains(ip)
            && unicast(ip)
            && u32::from(ip) != n
            && u32::from(ip) != n | (u32::MAX >> self.prefix)
    }
}
pub fn unicast(ip: Ipv4Addr) -> bool {
    !matches!(ip.octets()[0], 0 | 127 | 224..=255)
}
pub fn valid_addresses(devices: &[Device]) -> bool {
    let mut ips = std::collections::HashSet::new();
    for d in devices {
        let net = &d.network;
        if d.kind == Kind::Switch && net != &Network::default() {
            return false;
        }
        if net.interfaces.len() > d.kind.ports() as usize || net.routes.len() > 32 {
            return false;
        }
        for (index, i) in net.interfaces.iter().enumerate() {
            if !(1..=30).contains(&i.prefix)
                || !(1..=d.kind.ports()).contains(&i.port)
                || !i.host(i.ip)
                || !ips.insert(i.ip)
                || net.interfaces[..index]
                    .iter()
                    .any(|j| j.port == i.port || j.contains(i.ip) || i.contains(j.ip))
            {
                return false;
            }
        }
        let reachable = |ip| net.interfaces.iter().any(|i| i.ip != ip && i.host(ip));
        if let Some(g) = net.gateway
            && (d.kind == Kind::Router || !reachable(g))
        {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        for r in &net.routes {
            if d.kind != Kind::Router
                || r.prefix > 32
                || subnet(r.subnet, r.prefix) != u32::from(r.subnet)
                || !reachable(r.via)
                || !seen.insert((r.subnet, r.prefix))
            {
                return false;
            }
        }
    }
    true
}
