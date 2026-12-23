use std::sync::{Arc, Mutex};

struct StepGuard {
    label: &'static str,
    log: Arc<Mutex<Vec<&'static str>>>,
}

impl Drop for StepGuard {
    fn drop(&mut self) {
        self.log.lock().unwrap().push(self.label);
    }
}

/// Struct fields drop in declaration order: `flusher` runs before `closer`.
pub struct ScopedSession {
    _flusher: StepGuard,
    _closer: StepGuard,
}

impl ScopedSession {
    pub fn new(log: Arc<Mutex<Vec<&'static str>>>) -> Self {
        Self {
            _flusher: StepGuard {
                label: "flush",
                log: Arc::clone(&log),
            },
            _closer: StepGuard {
                label: "close",
                log,
            },
        }
    }
}
