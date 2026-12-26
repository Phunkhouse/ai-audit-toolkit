use std::sync::Mutex;
use std::time::{Duration, SystemTime};

const MAX_MINUTES: u32 = 365 * 24 * 60;

/// Reminders use wall-clock time so that they stay correct when the machine sleeps.
#[derive(Default)]
pub struct Reminders {
    pending: Mutex<Vec<(SystemTime, String)>>,
}

impl Reminders {
    pub fn add(&self, now: SystemTime, id: &str, minutes: u32) -> Result<(), &'static str> {
        if minutes == 0 || minutes > MAX_MINUTES {
            return Err("reminders can be set up to one year ahead");
        }
        let delay = Duration::from_millis(u64::from(minutes * 60 * 1000));
        self.pending.lock().unwrap().push((now + delay, id.to_string()));
        Ok(())
    }

    /// Removes and returns the notes whose reminder time has passed.
    pub fn take_due(&self, now: SystemTime) -> Vec<String> {
        let mut pending = self.pending.lock().unwrap();
        let (due, later) = pending.drain(..).partition(|(at, _)| *at <= now);
        *pending = later;
        let due: Vec<(SystemTime, String)> = due;
        due.into_iter().map(|(_, id)| id).collect()
    }
}
