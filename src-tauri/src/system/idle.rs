use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

pub struct IdleMonitor {
    last_activity: Arc<Mutex<Instant>>,
    timeout_secs: u64,
}

impl IdleMonitor {
    pub fn new(timeout_secs: u64) -> Self {
        Self {
            last_activity: Arc::new(Mutex::new(Instant::now())),
            timeout_secs,
        }
    }

    pub fn reset(&self) {
        *self.last_activity.lock().unwrap() = Instant::now();
    }

    pub fn start(self, app: AppHandle) {
        let last_activity = Arc::clone(&self.last_activity);

        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(10));

                let elapsed = last_activity.lock().unwrap().elapsed();

                if elapsed.as_secs() >= self.timeout_secs {
                    if let Some(state) = app.try_state::<crate::state::AppState>() {
                        if state.is_unlocked() {
                            state.lock();
                            let _ = app.emit("vault-locked", ());
                            *last_activity.lock().unwrap() = Instant::now();
                        }
                    }
                }
            }
        });
    }
}
