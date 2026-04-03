use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Db {
    store: Arc<Mutex<HashMap<String, String>>>,
}

impl Db {
    pub fn new() -> Self {
        Db {
            store: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn set(&self, key: String, value: String) {
        let mut map = self.store.lock().unwrap();
        map.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let map = self.store.lock().unwrap();
        map.get(key).cloned()
    }

    pub fn delete(&self, key: &str) -> bool {
        let mut map = self.store.lock().unwrap();
        map.remove(key).is_some()
    }
}
