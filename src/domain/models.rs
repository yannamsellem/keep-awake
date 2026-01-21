use chrono::{DateTime, Local};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WakeMode {
    Display,
    Disk,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WakeDuration {
    Indefinite,
    Timed(Duration),
}

#[derive(Debug, Clone)]
pub struct WakeSession {
    id: String,
    started_at: DateTime<Local>,
    duration: WakeDuration,
    mode: WakeMode,
}

impl WakeSession {
    pub fn new(id: impl Into<String>, mode: WakeMode, duration: WakeDuration) -> Self {
        Self {
            id: id.into(),
            started_at: Local::now(),
            mode,
            duration,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn mode(&self) -> WakeMode {
        self.mode
    }

    pub fn duration(&self) -> WakeDuration {
        self.duration
    }

    pub fn is_expired(&self) -> bool {
        match self.duration {
            WakeDuration::Indefinite => false,
            WakeDuration::Timed(limit) => {
                let elapsed = Local::now().signed_duration_since(self.started_at);
                elapsed.num_seconds() > limit.as_secs() as i64
            }
        }
    }
}
