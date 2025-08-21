// src/store.rs
use std::collections::HashMap;

#[allow(dead_code)]
pub struct KVStore {
    map: HashMap<String, String>,
}

impl KVStore {
    #[allow(dead_code)]
    pub fn new() -> Self {
        KVStore {
            map: HashMap::new(),
        }
    }

    #[allow(dead_code)]
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    #[allow(dead_code)]
    pub fn get(&self, key: &str) -> Option<&String> {
        self.map.get(key)
    }
}

/*
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_and_get() {
        let mut store = KVStore::new();
        store.set("foo".to_string(), "bar".to_string());
        assert_eq!(store.get("foo"), Some(&"bar".to_string()));
    }

    #[test]
    fn test_get_none() {
        let store = KVStore::new();
        assert_eq!(store.get("missing"), None);
    }
}
*/
