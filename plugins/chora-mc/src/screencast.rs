//! The task card "Record a chora screencast" (playbook beat 2) and the
//! methods of the screencast door (`chora_kit::screencast`). The card
//! offers Start while no recording runs and Stop while one does. A click
//! on Start (or the key of the look) asks a helper to do it: the helper
//! asks the person before it records, through the question card of the
//! HUD host, and starts the recording with `screencast.start`. Stop needs
//! no question and runs at once, by a click, by the key, or by voice
//! (`screencast.stop`).

use chora_kit::screencast::{self, State};
use chora_scene::ipc::RpcError;
use serde_json::{Value, json};

use crate::Mc;

/// What mc asks a helper to do when the person starts the task.
const TASK: &str = "Please record a screencast of the screen: ask me first, then call the \
                    method screencast.start of the client mc and tell me the file. I stop it \
                    with the key Super+Shift+Print, the Stop door of mc or by voice.";

impl Mc {
    /// A method of the screencast door: the shared script runs, and the
    /// card shows what it answered.
    pub(crate) fn screencast_method(&mut self, method: &str) -> Result<Value, RpcError> {
        let state = screencast::call(method)?;
        let answer = serde_json::to_value(&state).unwrap_or(Value::Null);
        self.recording = state;
        self.render()
            .map_err(|e| RpcError::new(RpcError::REJECTED, e.to_string()))?;
        Ok(answer)
    }

    /// A click on the door of the task card, or the key of the look:
    /// Stop ends a recording at once, Start asks a helper.
    pub(crate) fn screencast_door(&mut self, what: &str) {
        let stop = match what {
            "stop" => true,
            "start" => false,
            _ => self.recording.recording,
        };
        if stop {
            self.screencast_run(screencast::STOP);
        } else {
            self.screencast_ask();
        }
    }

    /// Runs a method of the door for a click or a key; a failure shows as
    /// a notice, not only in the log.
    fn screencast_run(&mut self, method: &str) {
        if let Err(err) = self.screencast_method(method) {
            tracing::warn!("{method}: {}", err.message);
            self.notice("Screencast", &err.message);
        }
    }

    /// Asks the first helper to record: it asks before it acts.
    fn screencast_ask(&mut self) {
        if let Ok(state) = screencast::call(screencast::STATE)
            && state.recording
        {
            self.recording = state;
            let _ = self.render();
            return;
        }
        let Some(name) = self.agents.first().map(|a| a.name.clone()) else {
            self.notice(
                "Screencast",
                "No helper is set up to start the recording. Ask the person who set up this computer.",
            );
            return;
        };
        let call = json!({"client": crate::VOICE, "method": "agent",
            "params": {"tool": "agent_say", "name": name, "text": TASK}});
        if let Err(err) = self.rt.conn.call::<_, Value>("methods.call", call) {
            tracing::warn!("screencast: agent_say {name}: {err}");
            self.notice("Screencast", "The helper does not answer.");
        }
    }

    /// The words of the state line of the card.
    pub(crate) fn screencast_words(&self) -> &'static str {
        if self.recording.recording {
            "Recording the screen"
        } else {
            "Not recording"
        }
    }

    /// The state that the card shows.
    pub(crate) fn recording(&self) -> &State {
        &self.recording
    }
}
