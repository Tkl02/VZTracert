use crate::worker::{Control, Playback, Worker};
use project_format::{Device, Error, Kind, Link, Port, Project};
use serde::{Deserialize, Serialize};
use sim_core::{Network, Simulation};
use std::{path::PathBuf, sync::Mutex};
use tauri::State;

#[derive(Default)]
pub struct Editor {
    worker: Option<Worker>,
    playback: Playback,
    current: Project,
    saved: Project,
    path: Option<PathBuf>,
    past: Vec<Project>,
    future: Vec<Project>,
    pt: bool,
}
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    Ping {
        source: u32,
        destination: String,
        paused: bool,
    },
    Control {
        command: Control,
    },
    Read,
    New,
    Open,
    Save {
        choose: bool,
    },
    Undo,
    Redo,
    Add {
        kind: Kind,
        x: i32,
        y: i32,
    },
    Update {
        #[serde(default)]
        network: Option<Network>,
        id: u32,
        name: String,
        x: i32,
        y: i32,
    },
    Remove {
        id: u32,
    },
    Connect {
        a: Port,
        b: Port,
    },
    Disconnect {
        id: u32,
    },
}
#[derive(Serialize)]
pub struct View {
    playback: Playback,
    project: Project,
    dirty: bool,
    undo: bool,
    redo: bool,
    file: Option<String>,
    catalog: Vec<(Kind, u8)>,
}
fn next(ids: impl Iterator<Item = u32>) -> u32 {
    let used: std::collections::HashSet<_> = ids.collect();
    (1..).find(|n| !used.contains(n)).unwrap_or(0)
}
impl Editor {
    pub fn discard(&self) -> bool {
        self.current == self.saved
            || rfd::MessageDialog::new()
                .set_title("VZTracer")
                .set_description(if self.pt {
                    "Descartar alterações não salvas?"
                } else {
                    "Discard unsaved changes?"
                })
                .set_buttons(rfd::MessageButtons::YesNo)
                .show()
                == rfd::MessageDialogResult::Yes
    }
    fn view(&self) -> View {
        View {
            playback: self.playback.clone(),
            project: self.current.clone(),
            dirty: self.current != self.saved,
            undo: !self.past.is_empty(),
            redo: !self.future.is_empty(),
            file: self
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|s| s.to_string_lossy().into_owned()),
            catalog: [Kind::Router, Kind::Switch, Kind::Pc, Kind::Server]
                .map(|k| (k, k.ports()))
                .to_vec(),
        }
    }
    fn apply(&mut self, action: Action) -> Result<View, Error> {
        if self.worker.is_some() && !matches!(action, Action::Read | Action::Control { .. }) {
            return Err(Error::Active);
        }
        let mut p = self.current.clone();
        match action {
            Action::Ping {
                source,
                destination,
                paused,
            } => {
                p.validate()?;
                let engine = Simulation::ping(
                    &p.devices,
                    &p.links,
                    source,
                    destination.parse().map_err(|_| Error::Address)?,
                )
                .ok_or(Error::Address)?;
                self.apply(Action::Save { choose: false })?;
                let run = self.playback.run.checked_add(1).ok_or(Error::Limit)?;
                let worker =
                    Worker::start(engine, run, p.topology, paused).map_err(|_| Error::Worker)?;
                self.playback = worker.control(Control::Poll).ok_or(Error::Worker)?;
                self.worker = Some(worker);
            }
            Action::Control { command } => {
                if let Some(worker) = self.worker.take() {
                    self.playback = worker.control(command).ok_or_else(|| {
                        self.playback.active = false;
                        self.playback.running = false;
                        Error::Worker
                    })?;
                    if self.playback.active {
                        self.worker = Some(worker)
                    }
                }
            }
            Action::Read => {}
            Action::New | Action::Open => {
                if !self.discard() {
                    return Err(Error::Cancelled);
                }
                let path = if matches!(action, Action::Open) {
                    Some(dialog().pick_file().ok_or(Error::Cancelled)?)
                } else {
                    None
                };
                let current = path
                    .as_deref()
                    .map(Project::open)
                    .transpose()?
                    .unwrap_or_default();
                *self = Self {
                    saved: current.clone(),
                    current,
                    path,
                    pt: self.pt,
                    ..Default::default()
                };
            }
            Action::Save { choose } => {
                let path = if choose || self.path.is_none() {
                    dialog().set_file_name("Lab.vztracer").save_file()
                } else {
                    self.path.clone()
                }
                .ok_or(Error::Cancelled)?;
                p.save(&path)?;
                self.saved = p;
                self.path = Some(path);
                return Ok(self.view());
            }
            Action::Undo | Action::Redo => {
                let (from, to) = if matches!(action, Action::Undo) {
                    (&mut self.past, &mut self.future)
                } else {
                    (&mut self.future, &mut self.past)
                };
                if let Some(previous) = from.pop() {
                    to.push(std::mem::replace(&mut self.current, previous));
                }
            }
            edit => {
                match edit {
                    Action::Add { kind, x, y } => {
                        let id = next(p.devices.iter().map(|d| d.id));
                        let prefix = match kind {
                            Kind::Pc => "PC",
                            Kind::Switch => "SW",
                            Kind::Router => "R",
                            Kind::Server => "SRV",
                        };
                        p.devices.push(Device {
                            id,
                            kind,
                            network: Default::default(),
                            name: format!("{prefix}-{id:02}"),
                            x,
                            y,
                        });
                    }
                    Action::Update {
                        id,
                        name,
                        x,
                        y,
                        network,
                    } => {
                        let d = p
                            .devices
                            .iter_mut()
                            .find(|d| d.id == id)
                            .ok_or(Error::Invalid)?;
                        d.name = name.trim().to_owned();
                        if let Some(config) = network {
                            d.network = config
                        }
                        d.x = x;
                        d.y = y;
                    }
                    Action::Remove { id } => {
                        p.devices.retain(|d| d.id != id);
                        p.links.retain(|l| l.a.device != id && l.b.device != id);
                    }
                    Action::Connect { a, b } => p.links.push(Link {
                        id: next(p.links.iter().map(|l| l.id)),
                        a,
                        b,
                        medium: "ethernet".into(),
                    }),
                    Action::Disconnect { id } => p.links.retain(|l| l.id != id),
                    _ => return Err(Error::Invalid),
                }
                p.validate()?;
                if p != self.current {
                    if self.past.len() == 64 {
                        self.past.remove(0);
                    }
                    self.past.push(std::mem::replace(&mut self.current, p));
                    self.future.clear();
                }
            }
        }
        Ok(self.view())
    }
}
fn dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("VZTracer", &["vztracer"])
}

#[tauri::command]
pub fn editor_v1(state: State<'_, Mutex<Editor>>, action: Action, pt: bool) -> Result<View, Error> {
    let mut editor = state.try_lock().map_err(|_| Error::File)?;
    editor.pt = pt;
    editor.apply(action)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn run_saves_before_stepping_and_locks_edits() {
        let dir = tempfile::tempdir().unwrap();
        let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("examples/two-subnets.vztracer");
        let path = dir.path().join("copy.vztracer");
        let mut e = Editor {
            current: Project::open(&fixture).unwrap(),
            path: Some(path.clone()),
            ..Default::default()
        };
        let ping = || Action::Ping {
            source: 1,
            destination: "10.0.2.20".into(),
            paused: true,
        };
        let control = |command| Action::Control { command };
        assert!(e.apply(ping()).unwrap().playback.active);
        assert_eq!(e.current, Project::open(&path).unwrap());
        assert!(matches!(e.apply(Action::Undo), Err(Error::Active)));
        assert_eq!(
            e.apply(control(Control::Step))
                .unwrap()
                .playback
                .events
                .len(),
            1
        );
        assert_eq!(
            e.apply(control(Control::Stop))
                .unwrap()
                .playback
                .events
                .len(),
            1
        );
        e.apply(ping()).unwrap();
        while e.playback.active {
            e.apply(control(Control::Step)).unwrap();
        }
        assert_eq!(
            e.playback.events.last().unwrap().outcome,
            sim_core::Outcome::Success
        );
        e.path = Some(dir.path().join("bad.txt"));
        assert!(matches!(e.apply(ping()), Err(Error::File)));
        assert!(e.worker.is_none());
    }
    #[test]
    fn transaction_history_and_cascade() {
        let mut e = Editor::default();
        for kind in [Kind::Pc, Kind::Switch] {
            e.apply(Action::Add { kind, x: 0, y: 0 }).unwrap();
        }
        let a = Port { device: 1, port: 1 };
        let b = Port { device: 2, port: 1 };
        e.apply(Action::Connect { a, b }).unwrap();
        let linked = e.current.clone();
        assert!(matches!(
            e.apply(Action::Connect { a, b }),
            Err(Error::Occupied)
        ));
        assert_eq!(e.current, linked);
        e.apply(Action::Remove { id: 1 }).unwrap();
        assert!(e.current.links.is_empty());
        assert_eq!(e.apply(Action::Undo).unwrap().project, linked);
        assert_eq!(e.apply(Action::Redo).unwrap().project.devices.len(), 1);
        e.apply(Action::Undo).unwrap();
        assert!(!e.apply(Action::Disconnect { id: 1 }).unwrap().redo);
    }
}
