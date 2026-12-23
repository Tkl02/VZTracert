//! Schema and storage for editable topologies.
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{Read, Write},
    path::Path,
};

#[derive(Debug, Serialize, PartialEq)]
pub enum Error {
    Invalid,
    Version,
    Port,
    Occupied,
    Loop,
    Limit,
    File,
    Cancelled,
}
type Result<T> = std::result::Result<T, Error>;
const MAX_BYTES: u64 = 1024 * 1024;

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub version: u32,
    pub topology: u32,
    pub devices: Vec<Device>,
    pub links: Vec<Link>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            version: 1,
            topology: 1,
            devices: vec![],
            links: vec![],
        }
    }
}

impl Project {
    pub fn validate(&self) -> Result<()> {
        if self.version != 1 {
            return Err(Error::Version);
        }
        if self.topology == 0 {
            return Err(Error::Invalid);
        }
        if self.devices.len() > 512 || self.links.len() > 2048 {
            return Err(Error::Limit);
        }
        let mut kinds = HashMap::new();
        let mut groups = HashMap::new();
        for d in &self.devices {
            if d.id == 0
                || kinds.insert(d.id, d.kind).is_some()
                || d.name.trim().is_empty()
                || d.name.chars().count() > 48
                || d.name.chars().any(char::is_control)
                || d.x.unsigned_abs() > 100000
                || d.y.unsigned_abs() > 100000
            {
                return Err(Error::Invalid);
            }
            if d.kind == Kind::Switch {
                groups.insert(d.id, d.id);
            }
        }
        let mut ids = HashSet::new();
        let mut used = HashSet::new();
        for l in &self.links {
            if l.id == 0 || !ids.insert(l.id) {
                return Err(Error::Invalid);
            }
            if l.a.device == l.b.device || l.medium != "ethernet" {
                return Err(Error::Port);
            }
            for p in [l.a, l.b] {
                if p.port == 0 || p.port > kinds.get(&p.device).ok_or(Error::Port)?.ports() {
                    return Err(Error::Port);
                }
                if !used.insert(p) {
                    return Err(Error::Occupied);
                }
            }
            // Joining switches already in the same component creates a layer-2 cycle.
            if let (Some(&a), Some(&b)) = (groups.get(&l.a.device), groups.get(&l.b.device)) {
                if a == b {
                    return Err(Error::Loop);
                }
                for group in groups.values_mut() {
                    if *group == b {
                        *group = a
                    }
                }
            }
        }
        Ok(())
    }
    pub fn open(path: &Path) -> Result<Self> {
        check_path(path)?;
        let mut data = Vec::new();
        File::open(path)
            .map_err(|_| Error::File)?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut data)
            .map_err(|_| Error::File)?;
        if data.len() as u64 > MAX_BYTES {
            return Err(Error::Limit);
        }
        let project: Self = serde_json::from_slice(&data).map_err(|_| Error::Invalid)?;
        project.validate()?;
        Ok(project)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        check_path(path)?;
        self.validate()?;
        let data = serde_json::to_vec(self).map_err(|_| Error::Invalid)?;
        if data.len() as u64 > MAX_BYTES {
            return Err(Error::Limit);
        }
        let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or(Error::File)?)
            .map_err(|_| Error::File)?;
        tmp.write_all(&data)
            .and_then(|_| tmp.as_file().sync_all())
            .map_err(|_| Error::File)?;
        tmp.persist(path).map_err(|_| Error::File)?;
        Ok(())
    }
}
fn check_path(path: &Path) -> Result<()> {
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("vztracer"))
        || path.is_symlink()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(Error::File);
    }
    #[cfg(windows)]
    if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)|std::path::Prefix::VerbatimDisk(_)))
        || path
            .file_name()
            .is_none_or(|n| n.to_string_lossy().contains(':'))
    {
        return Err(Error::File);
    }
    Ok(())
}
#[cfg(test)]
mod tests;
