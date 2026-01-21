use thiserror::Error;

#[derive(Error, Debug)]
pub enum KeepAwakeError {
    #[error("A session is already running with ID: {0}")]
    SessionAlreadyRunning(String),

    #[error("No active session found")]
    NoActiveSession,

    #[error("Failed to start process: {0}")]
    ProcessStartFailure(String),

    #[error("Failed to stop process: {0}")]
    ProcessStopFailure(String),

    #[error("System IO error: {0}")]
    IoError(#[from] std::io::Error), // Automatically wraps std::io::Error
}
