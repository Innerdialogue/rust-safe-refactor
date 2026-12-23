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

/// Broken refactor: reordering struct fields silently flips drop order so
/// `closer` runs before `flusher`.
pub struct ScopedSession {
    _closer: StepGuard,
    _flusher: StepGuard,
}

impl ScopedSession {
    pub fn new(log: Arc<Mutex<Vec<&'static str>>>) -> Self {
        Self {
            _closer: StepGuard {
                label: "close",
                log: Arc::clone(&log),
            },
            _flusher: StepGuard {
                label: "flush",
                log,
            },
        }
    }
}
