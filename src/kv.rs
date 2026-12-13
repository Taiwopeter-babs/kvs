use std::collections::HashMap;

#[derive(Default)]
/// A simple in-memory key-value store
pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    /// Creates a new store with [`HashMap`]
    pub fn new() -> Self {
        KvStore {
            map: HashMap::new(),
        }
    }

    /// Sets or modifies a new key with value
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    /// Gets an existing value of a key. If the value is missing, [`None`] is returned
    pub fn get(&self, key: String) -> Option<String> {
        self.map.get(&key).cloned()
    }

    /// Removes the key from the store
    pub fn remove(&mut self, key: String) {
        self.map.remove(&key);
    }
}
