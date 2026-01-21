use crate::domain::{WakeSession, errors::KeepAwakeError};

pub trait SystemPowerController {
    async fn start(&mut self, session: &WakeSession) -> Result<(), KeepAwakeError>;
    async fn stop(&mut self, session_id: &str) -> Result<(), KeepAwakeError>;
}
