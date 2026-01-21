use crate::domain::SystemPowerController;
use crate::domain::errors::KeepAwakeError;
use crate::domain::{WakeDuration, WakeMode, WakeSession};
use std::collections::HashMap;
use tokio::process::{Child, Command};

pub struct CaffeinateController {
    processes: HashMap<String, Child>,
}

impl CaffeinateController {
    pub fn new() -> Self {
        Self {
            processes: HashMap::new(),
        }
    }
}

impl SystemPowerController for CaffeinateController {
    async fn start(&mut self, session: &WakeSession) -> Result<(), KeepAwakeError> {
        if self.processes.contains_key(session.id()) {
            return Err(KeepAwakeError::SessionAlreadyRunning(
                session.id().to_string(),
            ));
        }

        let mut args: Vec<String> = Vec::new();

        match session.mode() {
            WakeMode::Display => args.push("-d".to_string()),
            WakeMode::System => args.push("-i".to_string()),
            WakeMode::Disk => args.push("-m".to_string()),
        }

        match session.duration() {
            WakeDuration::Indefinite => {}
            WakeDuration::Timed(sec) => {
                args.push("-t".to_string());
                args.push(sec.as_secs().to_string());
            }
        }

        let mut command = Command::new("caffeinate");
        command.args(&args);
        command.kill_on_drop(true);

        let child = command
            .spawn()
            .map_err(|e| KeepAwakeError::ProcessStartFailure(e.to_string()))?;

        self.processes.insert(session.id().into(), child);
        Ok(())
    }

    async fn stop(&mut self, session_id: &str) -> Result<(), KeepAwakeError> {
        if let Some(mut child) = self.processes.remove(session_id) {
            child
                .kill()
                .await
                .map_err(|e| KeepAwakeError::ProcessStopFailure(e.to_string()))?;
            child
                .wait()
                .await
                .map_err(|e| KeepAwakeError::ProcessStopFailure(e.to_string()))?;
            Ok(())
        } else {
            Err(KeepAwakeError::NoActiveSession)
        }
    }
}
