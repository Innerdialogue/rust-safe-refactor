use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Broken internal refactor: replaces `Arc<Mutex<_>>` with `Rc<RefCell<_>>`,
/// silently stripping `Send` and `Sync` from the public `SessionStore` type.
#[derive(Default, Clone)]
pub struct SessionStore {
    inner: Rc<RefCell<HashMap<String, String>>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, id: impl Into<String>, user: impl Into<String>) {
        self.inner.borrow_mut().insert(id.into(), user.into());
    }

    pub fn get(&self, id: &str) -> Option<String> {
        self.inner.borrow().get(id).cloned()
    }
}
