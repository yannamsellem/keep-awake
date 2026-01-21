use crate::domain::SystemPowerController;
use crate::domain::errors::KeepAwakeError;
use crate::domain::{WakeDuration, WakeMode, WakeSession};

pub struct KeepAwakeService<T: SystemPowerController> {
    controller: T,
    active_session_id: Option<String>,
}

impl<T: SystemPowerController> KeepAwakeService<T> {
    pub fn new(controller: T) -> Self {
        Self {
            controller,
            active_session_id: None,
        }
    }

    pub async fn start_session(
        &mut self,
        mode: WakeMode,
        duration: WakeDuration,
    ) -> Result<String, KeepAwakeError> {
        if self.is_running() {
            let id = self.active_session_id.as_ref().unwrap();
            return Err(KeepAwakeError::SessionAlreadyRunning(id.clone()));
        }

        let id = chrono::Local::now().to_rfc3339();
        let session = WakeSession::new(&id, mode, duration);
        self.controller.start(&session).await?;
        self.active_session_id = Some(id.clone());

        Ok(id)
    }

    pub async fn stop_current_session(&mut self) -> Result<(), KeepAwakeError> {
        if let Some(id) = self.active_session_id.take() {
            self.controller.stop(&id).await?;
        }

        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.active_session_id.is_some()
    }
}
