use session_store::SessionStore;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn session_store_remains_send_and_sync() {
    assert_send_sync::<SessionStore>();
}

#[test]
fn stores_and_retrieves_sessions() {
    let store = SessionStore::new();
    store.insert("s1", "alpha");
    assert_eq!(store.get("s1").as_deref(), Some("alpha"));
    assert_eq!(store.get("missing"), None);
}
