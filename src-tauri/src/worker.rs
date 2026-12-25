use serde::{Deserialize, Serialize};
use sim_core::{Event, Simulation};
use std::{
    sync::mpsc::{self, RecvTimeoutError, SyncSender},
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Control {
    Poll,
    Pause,
    Resume,
    Step,
    Stop,
}
#[derive(Serialize, Clone, Default)]
pub struct Playback {
    pub running: bool,
    pub active: bool,
    pub events: Vec<Event>,
    pub omitted: u32,
    pub run: u64,
    pub topology: u32,
}
type Request = (Control, SyncSender<Playback>);
pub struct Worker(SyncSender<Request>);
impl Worker {
    pub fn start(
        engine: Simulation,
        run: u64,
        topology: u32,
        paused: bool,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel::<Request>(4);
        std::thread::Builder::new()
            .name("simulation".into())
            .spawn(move || {
                let mut engine = engine;
                let mut state = Playback {
                    running: !paused,
                    active: true,
                    run,
                    topology,
                    ..Default::default()
                };
                // A millisecond of virtual time is shown over 200 ms for classroom playback.
                let mut due = Instant::now() + Duration::from_millis(200);
                loop {
                    let request = if state.running {
                        match rx.recv_timeout(due.saturating_duration_since(Instant::now())) {
                            Ok(r) => Some(r),
                            Err(RecvTimeoutError::Disconnected) => break,
                            Err(RecvTimeoutError::Timeout) => None,
                        }
                    } else {
                        match rx.recv() {
                            Ok(r) => Some(r),
                            Err(_) => break,
                        }
                    };
                    let control = request.as_ref().map(|r| r.0);
                    match control {
                        Some(Control::Pause) => state.running = false,
                        Some(Control::Resume) if state.active && !state.running => {
                            state.running = true;
                            due = Instant::now() + Duration::from_millis(200);
                        }
                        Some(Control::Stop) => {
                            state.active = false;
                            state.running = false;
                        }
                        Some(Control::Step) if !state.running && state.active => {
                            state.advance(&mut engine)
                        }
                        None => {
                            state.advance(&mut engine);
                            if let Some(us) = engine.next_delay() {
                                due += Duration::from_micros(us * 200);
                            }
                        }
                        _ => {}
                    }
                    if let Some((_, reply)) = request
                        && (reply.send(state.clone()).is_err() || !state.active)
                    {
                        break;
                    }
                }
            })?;
        Ok(Self(tx))
    }
    pub fn control(&self, control: Control) -> Option<Playback> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.0.send((control, tx)).ok()?;
        rx.recv().ok()
    }
}
impl Playback {
    fn advance(&mut self, engine: &mut Simulation) {
        if let Some(e) = engine.step() {
            if self.events.len() == 256 {
                self.events.remove(0);
                self.omitted += 1
            }
            self.events.push(e)
        }
        if engine.idle() {
            self.running = false;
            self.active = false
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::{Device, Interface, Kind, Network, Outcome};
    #[test]
    fn paused_steps_and_stop_preserve_history() {
        let host = Device {
            id: 1,
            name: "PC".into(),
            x: 0,
            y: 0,
            kind: Kind::Pc,
            network: Network {
                interfaces: vec![Interface {
                    port: 1,
                    ip: "10.0.0.2".parse().unwrap(),
                    prefix: 24,
                }],
                ..Default::default()
            },
        };
        let create = || {
            Worker::start(
                Simulation::ping(
                    std::slice::from_ref(&host),
                    &[],
                    1,
                    "10.0.0.1".parse().unwrap(),
                )
                .unwrap(),
                1,
                1,
                true,
            )
            .unwrap()
        };
        let w = create();
        assert!(w.control(Control::Poll).unwrap().events.is_empty());
        assert!(w.control(Control::Resume).unwrap().running);
        assert!(!w.control(Control::Pause).unwrap().running);
        let after = w.control(Control::Step).unwrap();
        assert_eq!(after.events.len(), 1);
        assert_eq!(after.events[0].outcome, Outcome::Disconnected);
        assert!(!after.active);
        let w = create();
        let stopped = w.control(Control::Stop).unwrap();
        assert!(!stopped.active);
        assert!(stopped.events.is_empty());
    }
}
