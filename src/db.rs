use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Db {
    store: Arc<Mutex<HashMap<String, String>>>
}

impl Db {
    pub fn new() -> Self {
        Db { store: Arc::new(Mutex::new(HashMap::new())), }
    }

    pub fn set(&self, key: String, value: String) {
       match self.store.lock() {
        Ok(mut map) => {
            map.insert(key, value);
        },

        Err(poisoned) => {
            let mut map = poisoned.into_inner();
            map.insert(key, value);
        }

       }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        match self.store.lock() {
            Ok(map) => {
                map.get(key).cloned()
            },

            Err(_) => None
        }
    }

    pub fn delete(&self, key: &str) -> bool {
        match self.store.lock() {
            Ok(mut map) => {
                map.remove(key).is_some()
            },

            Err(poisoned) => {
                let mut map = poisoned.into_inner();
                map.remove(key).is_some()
            }
        }
    }
}