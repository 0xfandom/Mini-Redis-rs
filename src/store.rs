use std::collections::HashMap;

#[derive(Debug)]
pub enum RedisValue {
    Str(String),
    Int(i64),
    List(Vec<String>),
} // The Value type 

pub struct RedisStore {
    data: HashMap<String, RedisValue>, // with this can store any of our type 
} // Its just a wrapper around hashMap
// data is private - nobody can touch it directly

impl RedisStore {
    pub fn new() -> RedisStore {
        RedisStore {
            data: HashMap::new(), // creates empty hashmap 
        } 
        // Returns a new RedisStore owning that HashMap
    }

    // SET key value — always string for now
    pub fn set(&mut self, key: String, value: String) {
        self.data.insert(key, RedisValue::Str(value));
    }

    // SET integer
    pub fn set_int(&mut self, key: String, value: i64) {
        self.data.insert(key, RedisValue::Int(value));
    }

    // GET key
    pub fn get(&self, key: &str) -> Option<&RedisValue> {
        self.data.get(key)
    }

    // DEL key
    pub fn del(&mut self, key: &str) -> bool {
        self.data.remove(key).is_some()
    }

    // EXISTS key
    pub fn exists(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    // KEYS
    pub fn keys(&self) -> Vec<&String> {
        self.data.keys().collect()
    }

    // FLUSH
    pub fn flush(&mut self) {
        self.data.clear();
    }

    // INCR key — only works on Int type
    pub fn incr(&mut self, key: &str) -> Result<i64, String> {
        let entry = self.data
            .entry(key.to_string())
            .or_insert(RedisValue::Int(0));

        match entry {
            RedisValue::Int(n) => {
                *n += 1;
                Ok(*n)
            }
            _ => Err(format!("ERR value at '{}' is not an integer", key)),
        }
    }

    // APPEND key value
    pub fn append(&mut self, key: &str, value: &str) -> Result<usize, String> {
        let entry = self.data
            .entry(key.to_string())
            .or_insert(RedisValue::Str(String::new()));

        match entry {
            RedisValue::Str(s) => {
                s.push_str(value);
                Ok(s.len())
            }
            _ => Err(format!("ERR value at '{}' is not a string", key)),
        }
    }

    // STRLEN key
    pub fn strlen(&self, key: &str) -> Result<usize, String> {
        match self.data.get(key) {
            Some(RedisValue::Str(s)) => Ok(s.len()),
            Some(_) => Err(format!("ERR value at '{}' is not a string", key)),
            None => Ok(0),
        }
    }

    // LPUSH key value — push to list
    pub fn lpush(&mut self, key: &str, value: String) -> Result<usize, String> {
        let entry = self.data
            .entry(key.to_string())
            .or_insert(RedisValue::List(Vec::new()));

        match entry {
            RedisValue::List(list) => {
                list.insert(0, value);  // insert at front like real Redis
                Ok(list.len())
            }
            _ => Err(format!("ERR value at '{}' is not a list", key)),
        }
    }

    // RPUSH key value — push to end of list
    pub fn rpush(&mut self, key: &str, value: String) -> Result<usize, String> {
        let entry = self.data
            .entry(key.to_string())
            .or_insert(RedisValue::List(Vec::new()));

        match entry {
            RedisValue::List(list) => {
                list.push(value);
                Ok(list.len())
            }
            _ => Err(format!("ERR value at '{}' is not a list", key)),
        }
    }

    // LRANGE key start stop
    pub fn lrange(&self, key: &str, start: usize, stop: usize) -> Result<Vec<&String>, String> {
        match self.data.get(key) {
            Some(RedisValue::List(list)) => {
                let end = (stop + 1).min(list.len());
                Ok(list[start..end].iter().collect())
            }
            Some(_) => Err(format!("ERR value at '{}' is not a list", key)),
            None => Ok(vec![]),
        }
    }
}