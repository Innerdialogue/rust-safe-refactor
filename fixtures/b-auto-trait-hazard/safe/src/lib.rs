use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Default, Clone)]
pub struct SessionStore {
    inner: Arc<Mutex<HashMap<String, String>>>,
}

impl SessionStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&self, id: impl Into<String>, user: impl Into<String>) {
        self.inner.lock().unwrap().insert(id.into(), user.into());
    }

    pub fn get(&self, id: &str) -> Option<String> {
        self.inner.lock().unwrap().get(id).cloned()
    }
}
