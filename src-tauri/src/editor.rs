use project_format::{Device, Error, Kind, Link, Port, Project};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Mutex};
use tauri::State;

#[derive(Default)]
pub struct Editor {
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
        let mut p = self.current.clone();
        match action {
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
                    Action::Update { id, name, x, y } => {
                        let d = p
                            .devices
                            .iter_mut()
                            .find(|d| d.id == id)
                            .ok_or(Error::Invalid)?;
                        d.name = name.trim().to_owned();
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
