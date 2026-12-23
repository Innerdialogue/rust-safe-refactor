use scoped_audit::ScopedSession;
use std::sync::{Arc, Mutex};

#[test]
fn flushes_before_closing_on_drop() {
    let log = Arc::new(Mutex::new(Vec::new()));
    {
        let _session = ScopedSession::new(Arc::clone(&log));
    }
    assert_eq!(*log.lock().unwrap(), vec!["flush", "close"]);
}
