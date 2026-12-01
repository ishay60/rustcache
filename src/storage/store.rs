//! Thread-safe concurrent storage with sharding.

use super::eviction::LruEvictor;
use super::expiry::ExpiryManager;
use dashmap::DashMap;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::debug;

/// Value types supported by the cache
#[derive(Debug, Clone, PartialEq)]
pub enum ValueType {
    String(String),
    List(VecDeque<String>),
    Set(HashSet<String>),
    Hash(HashMap<String, String>),
}

impl ValueType {
    /// Get the type name as a string
    pub fn type_name(&self) -> &'static str {
        match self {
            ValueType::String(_) => "string",
            ValueType::List(_) => "list",
            ValueType::Set(_) => "set",
            ValueType::Hash(_) => "hash",
        }
    }

    /// Estimate memory usage in bytes
    pub fn memory_size(&self) -> usize {
        match self {
            ValueType::String(s) => s.len() + std::mem::size_of::<String>(),
            ValueType::List(list) => {
                std::mem::size_of::<VecDeque<String>>()
                    + list
                        .iter()
                        .map(|s| s.len() + std::mem::size_of::<String>())
                        .sum::<usize>()
            }
            ValueType::Set(set) => {
                std::mem::size_of::<HashSet<String>>()
                    + set
                        .iter()
                        .map(|s| s.len() + std::mem::size_of::<String>())
                        .sum::<usize>()
            }
            ValueType::Hash(hash) => {
                std::mem::size_of::<HashMap<String, String>>()
                    + hash
                        .iter()
                        .map(|(k, v)| k.len() + v.len() + 2 * std::mem::size_of::<String>())
                        .sum::<usize>()
            }
        }
    }
}

/// A stored value with metadata
#[derive(Debug, Clone)]
pub struct Value {
    pub data: ValueType,
    pub expires_at: Option<u64>, // Unix timestamp in milliseconds
    pub last_access: u64,        // Unix timestamp in milliseconds for LRU
}

impl Value {
    /// Create a new string value
    pub fn string(s: String) -> Self {
        Self {
            data: ValueType::String(s),
            expires_at: None,
            last_access: current_time_millis(),
        }
    }

    /// Create a new string value with TTL
    pub fn string_with_ttl(s: String, ttl_seconds: u64) -> Self {
        let expires_at = current_time_millis() + (ttl_seconds * 1000);
        Self {
            data: ValueType::String(s),
            expires_at: Some(expires_at),
            last_access: current_time_millis(),
        }
    }

    /// Create a new list value
    pub fn list(items: VecDeque<String>) -> Self {
        Self {
            data: ValueType::List(items),
            expires_at: None,
            last_access: current_time_millis(),
        }
    }

    /// Create a new set value
    pub fn set(items: HashSet<String>) -> Self {
        Self {
            data: ValueType::Set(items),
            expires_at: None,
            last_access: current_time_millis(),
        }
    }

    /// Create a new hash value
    pub fn hash(items: HashMap<String, String>) -> Self {
        Self {
            data: ValueType::Hash(items),
            expires_at: None,
            last_access: current_time_millis(),
        }
    }

    /// Check if the value has expired
    pub fn is_expired(&self) -> bool {
        match self.expires_at {
            Some(expires) => current_time_millis() > expires,
            None => false,
        }
    }

    /// Update last access time
    pub fn touch(&mut self) {
        self.last_access = current_time_millis();
    }

    /// Get memory size estimate
    pub fn memory_size(&self) -> usize {
        std::mem::size_of::<Self>() + self.data.memory_size()
    }

    /// Get TTL in seconds, or None if no expiry
    pub fn ttl_seconds(&self) -> Option<i64> {
        self.expires_at.map(|expires| {
            let now = current_time_millis();
            if expires > now {
                // Round to nearest second like Redis, so a fresh 1s TTL reports 1, not 0
                ((expires - now + 500) / 1000) as i64
            } else {
                0
            }
        })
    }
}

/// Get current time in milliseconds since Unix epoch
pub fn current_time_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Thread-safe concurrent storage
pub struct Store {
    data: DashMap<String, Value>,
    max_memory: usize,
    memory_used: AtomicUsize,
    expiry_manager: ExpiryManager,
    evictor: LruEvictor,
}

impl Store {
    /// Create a new store
    pub fn new(max_memory: usize, num_shards: usize) -> Self {
        Self {
            data: DashMap::with_capacity_and_shard_amount(10000, num_shards),
            max_memory,
            memory_used: AtomicUsize::new(0),
            expiry_manager: ExpiryManager::new(),
            evictor: LruEvictor::new(5), // Sample 5 keys for approximated LRU
        }
    }

    /// Get the number of keys
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Check if the store is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Get memory usage estimate
    pub fn memory_usage(&self) -> usize {
        self.memory_used.load(Ordering::Relaxed)
    }

    /// Check if a key exists (with lazy expiration)
    pub fn exists(&self, key: &str) -> bool {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                return false;
            }
            true
        } else {
            false
        }
    }

    /// Get a string value (with lazy expiration)
    pub fn get(&self, key: &str) -> Option<String> {
        let entry = self.data.get_mut(key)?;

        if entry.is_expired() {
            drop(entry);
            self.delete(key);
            return None;
        }

        match &entry.data {
            ValueType::String(s) => {
                let result = s.clone();
                drop(entry);
                // Update last access
                if let Some(mut entry) = self.data.get_mut(key) {
                    entry.touch();
                }
                Some(result)
            }
            _ => None,
        }
    }

    /// Set a string value
    pub fn set(&self, key: String, value: String) {
        self.evict_if_needed();

        let mem_size = key.len() + value.len() + std::mem::size_of::<Value>();

        // Remove old value's memory
        if let Some(old) = self.data.get(&key) {
            let old_size = key.len() + old.memory_size();
            self.memory_used.fetch_sub(old_size, Ordering::Relaxed);
        }

        self.data.insert(key, Value::string(value));
        self.memory_used.fetch_add(mem_size, Ordering::Relaxed);
    }

    /// Set a string value with TTL in seconds
    pub fn set_with_ttl(&self, key: String, value: String, ttl_seconds: u64) {
        self.evict_if_needed();

        let mem_size = key.len() + value.len() + std::mem::size_of::<Value>();

        if let Some(old) = self.data.get(&key) {
            let old_size = key.len() + old.memory_size();
            self.memory_used.fetch_sub(old_size, Ordering::Relaxed);
        }

        let expires_at = current_time_millis() + (ttl_seconds * 1000);
        self.expiry_manager.schedule(&key, expires_at);
        self.data
            .insert(key, Value::string_with_ttl(value, ttl_seconds));
        self.memory_used.fetch_add(mem_size, Ordering::Relaxed);
    }

    /// Set if not exists
    pub fn set_nx(&self, key: String, value: String) -> bool {
        if self.exists(&key) {
            return false;
        }
        self.set(key, value);
        true
    }

    /// Get and set (returns old value)
    pub fn get_set(&self, key: String, value: String) -> Option<String> {
        let old = self.get(&key);
        self.set(key, value);
        old
    }

    /// Delete a key
    pub fn delete(&self, key: &str) -> bool {
        if let Some((k, v)) = self.data.remove(key) {
            let mem_size = k.len() + v.memory_size();
            self.memory_used.fetch_sub(mem_size, Ordering::Relaxed);
            self.expiry_manager.remove(&k);
            true
        } else {
            false
        }
    }

    /// Delete multiple keys
    pub fn delete_many(&self, keys: &[&str]) -> usize {
        keys.iter().filter(|k| self.delete(k)).count()
    }

    /// Get TTL in seconds
    pub fn ttl(&self, key: &str) -> Option<i64> {
        self.data.get(key).and_then(|v| {
            if v.is_expired() {
                None
            } else {
                v.ttl_seconds()
            }
        })
    }

    /// Set expiration time
    pub fn expire(&self, key: &str, seconds: u64) -> bool {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                return false;
            }
            let expires_at = current_time_millis() + (seconds * 1000);
            entry.expires_at = Some(expires_at);
            self.expiry_manager.schedule(key, expires_at);
            true
        } else {
            false
        }
    }

    /// Remove expiration (make key persistent)
    pub fn persist(&self, key: &str) -> bool {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.expires_at.is_some() {
                entry.expires_at = None;
                self.expiry_manager.remove(key);
                return true;
            }
        }
        false
    }

    /// Get the type of a key
    pub fn get_type(&self, key: &str) -> &'static str {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                "none"
            } else {
                entry.data.type_name()
            }
        } else {
            "none"
        }
    }

    /// Rename a key
    pub fn rename(&self, old_key: &str, new_key: &str) -> bool {
        if let Some((_, value)) = self.data.remove(old_key) {
            if value.is_expired() {
                return false;
            }
            self.data.insert(new_key.to_string(), value);
            true
        } else {
            false
        }
    }

    /// Get all keys matching a pattern
    pub fn keys(&self, pattern: &str) -> Vec<String> {
        let glob_pattern = glob::Pattern::new(pattern).ok();

        self.data
            .iter()
            .filter_map(|entry| {
                let key = entry.key();
                if entry.is_expired() {
                    return None;
                }

                match &glob_pattern {
                    Some(p) => {
                        if p.matches(key) {
                            Some(key.clone())
                        } else {
                            None
                        }
                    }
                    None => {
                        // If pattern is invalid, do simple matching
                        if pattern == "*" || key.contains(pattern.trim_matches('*')) {
                            Some(key.clone())
                        } else {
                            None
                        }
                    }
                }
            })
            .collect()
    }

    /// Increment a value
    pub fn incr(&self, key: &str, delta: i64) -> Result<i64, &'static str> {
        // First check if key exists and get its current value
        let current = if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                None
            } else {
                match &entry.data {
                    ValueType::String(s) => Some(
                        s.parse::<i64>()
                            .map_err(|_| "ERR value is not an integer")?,
                    ),
                    _ => {
                        return Err(
                            "WRONGTYPE Operation against a key holding the wrong kind of value",
                        )
                    }
                }
            }
        } else {
            None
        };

        let new_value = current.unwrap_or(0) + delta;
        self.set(key.to_string(), new_value.to_string());
        Ok(new_value)
    }

    /// Append to a string value
    pub fn append(&self, key: &str, value: &str) -> usize {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                self.set(key.to_string(), value.to_string());
                return value.len();
            }

            match &mut entry.data {
                ValueType::String(s) => {
                    s.push_str(value);
                    self.memory_used.fetch_add(value.len(), Ordering::Relaxed);
                    s.len()
                }
                _ => 0,
            }
        } else {
            self.set(key.to_string(), value.to_string());
            value.len()
        }
    }

    /// Get string length
    pub fn strlen(&self, key: &str) -> usize {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return 0;
            }
            match &entry.data {
                ValueType::String(s) => s.len(),
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Get multiple values
    pub fn mget(&self, keys: &[&str]) -> Vec<Option<String>> {
        keys.iter().map(|k| self.get(k)).collect()
    }

    /// Set multiple values
    pub fn mset(&self, pairs: &[(&str, &str)]) {
        for (key, value) in pairs {
            self.set(key.to_string(), value.to_string());
        }
    }

    // List operations

    /// Push to the left of a list
    pub fn lpush(&self, key: &str, values: Vec<String>) -> usize {
        self.evict_if_needed();

        let count = values.len();
        let mem_add: usize = values
            .iter()
            .map(|v| v.len() + std::mem::size_of::<String>())
            .sum();

        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                let mut list = VecDeque::new();
                for v in values {
                    list.push_front(v);
                }
                self.data.insert(key.to_string(), Value::list(list));
                self.memory_used.fetch_add(
                    mem_add + std::mem::size_of::<VecDeque<String>>(),
                    Ordering::Relaxed,
                );
                return count;
            }

            let e = &mut *entry;
            match &mut e.data {
                ValueType::List(list) => {
                    for v in values {
                        list.push_front(v);
                    }
                    e.last_access = current_time_millis();
                    self.memory_used.fetch_add(mem_add, Ordering::Relaxed);
                    list.len()
                }
                _ => 0,
            }
        } else {
            let mut list = VecDeque::new();
            for v in values {
                list.push_front(v);
            }
            self.data.insert(key.to_string(), Value::list(list));
            self.memory_used.fetch_add(
                mem_add + std::mem::size_of::<VecDeque<String>>(),
                Ordering::Relaxed,
            );
            count
        }
    }

    /// Push to the right of a list
    pub fn rpush(&self, key: &str, values: Vec<String>) -> usize {
        self.evict_if_needed();

        let count = values.len();
        let mem_add: usize = values
            .iter()
            .map(|v| v.len() + std::mem::size_of::<String>())
            .sum();

        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                let list: VecDeque<String> = values.into_iter().collect();
                self.data.insert(key.to_string(), Value::list(list));
                self.memory_used.fetch_add(
                    mem_add + std::mem::size_of::<VecDeque<String>>(),
                    Ordering::Relaxed,
                );
                return count;
            }

            let e = &mut *entry;
            match &mut e.data {
                ValueType::List(list) => {
                    for v in values {
                        list.push_back(v);
                    }
                    e.last_access = current_time_millis();
                    self.memory_used.fetch_add(mem_add, Ordering::Relaxed);
                    list.len()
                }
                _ => 0,
            }
        } else {
            let list: VecDeque<String> = values.into_iter().collect();
            self.data.insert(key.to_string(), Value::list(list));
            self.memory_used.fetch_add(
                mem_add + std::mem::size_of::<VecDeque<String>>(),
                Ordering::Relaxed,
            );
            count
        }
    }

    /// Pop from the left of a list
    pub fn lpop(&self, key: &str) -> Option<String> {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                return None;
            }

            let e = &mut *entry;
            match &mut e.data {
                ValueType::List(list) => {
                    let item = list.pop_front()?;
                    self.memory_used.fetch_sub(
                        item.len() + std::mem::size_of::<String>(),
                        Ordering::Relaxed,
                    );
                    e.last_access = current_time_millis();

                    // Clean up empty list
                    if list.is_empty() {
                        drop(entry);
                        self.delete(key);
                    }

                    Some(item)
                }
                _ => None,
            }
        } else {
            None
        }
    }

    /// Pop from the right of a list
    pub fn rpop(&self, key: &str) -> Option<String> {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                return None;
            }

            let e = &mut *entry;
            match &mut e.data {
                ValueType::List(list) => {
                    let item = list.pop_back()?;
                    self.memory_used.fetch_sub(
                        item.len() + std::mem::size_of::<String>(),
                        Ordering::Relaxed,
                    );
                    e.last_access = current_time_millis();

                    if list.is_empty() {
                        drop(entry);
                        self.delete(key);
                    }

                    Some(item)
                }
                _ => None,
            }
        } else {
            None
        }
    }

    /// Get a range of elements from a list
    pub fn lrange(&self, key: &str, start: i64, stop: i64) -> Vec<String> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return vec![];
            }

            match &entry.data {
                ValueType::List(list) => {
                    let len = list.len() as i64;
                    if len == 0 {
                        return vec![];
                    }

                    // Convert negative indices
                    let start = if start < 0 {
                        (len + start).max(0) as usize
                    } else {
                        (start as usize).min(list.len())
                    };

                    let stop = if stop < 0 {
                        (len + stop + 1).max(0) as usize
                    } else {
                        ((stop + 1) as usize).min(list.len())
                    };

                    if start >= stop {
                        return vec![];
                    }

                    list.iter()
                        .skip(start)
                        .take(stop - start)
                        .cloned()
                        .collect()
                }
                _ => vec![],
            }
        } else {
            vec![]
        }
    }

    /// Get list length
    pub fn llen(&self, key: &str) -> usize {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return 0;
            }
            match &entry.data {
                ValueType::List(list) => list.len(),
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Get element at index
    pub fn lindex(&self, key: &str, index: i64) -> Option<String> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return None;
            }
            match &entry.data {
                ValueType::List(list) => {
                    let len = list.len() as i64;
                    let idx = if index < 0 {
                        (len + index) as usize
                    } else {
                        index as usize
                    };
                    list.get(idx).cloned()
                }
                _ => None,
            }
        } else {
            None
        }
    }

    /// Set element at index
    pub fn lset(&self, key: &str, index: i64, value: String) -> bool {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                return false;
            }
            match &mut entry.data {
                ValueType::List(list) => {
                    let len = list.len() as i64;
                    let idx = if index < 0 {
                        (len + index) as usize
                    } else {
                        index as usize
                    };
                    if idx < list.len() {
                        if let Some(old) = list.get(idx) {
                            let old_len = old.len();
                            self.memory_used.fetch_sub(old_len, Ordering::Relaxed);
                        }
                        list[idx] = value.clone();
                        self.memory_used.fetch_add(value.len(), Ordering::Relaxed);
                        entry.touch();
                        true
                    } else {
                        false
                    }
                }
                _ => false,
            }
        } else {
            false
        }
    }

    // Set operations

    /// Add members to a set
    pub fn sadd(&self, key: &str, members: Vec<String>) -> usize {
        self.evict_if_needed();

        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                let mut set = HashSet::new();
                let count = members.len();
                let mem_add: usize = members
                    .iter()
                    .map(|m| m.len() + std::mem::size_of::<String>())
                    .sum();
                for m in members {
                    set.insert(m);
                }
                self.data.insert(key.to_string(), Value::set(set));
                self.memory_used.fetch_add(
                    mem_add + std::mem::size_of::<HashSet<String>>(),
                    Ordering::Relaxed,
                );
                return count;
            }

            match &mut entry.data {
                ValueType::Set(set) => {
                    let mut added = 0;
                    for m in members {
                        if set.insert(m.clone()) {
                            added += 1;
                            self.memory_used.fetch_add(
                                m.len() + std::mem::size_of::<String>(),
                                Ordering::Relaxed,
                            );
                        }
                    }
                    entry.touch();
                    added
                }
                _ => 0,
            }
        } else {
            let mut set = HashSet::new();
            let count = members.len();
            let mem_add: usize = members
                .iter()
                .map(|m| m.len() + std::mem::size_of::<String>())
                .sum();
            for m in members {
                set.insert(m);
            }
            self.data.insert(key.to_string(), Value::set(set));
            self.memory_used.fetch_add(
                mem_add + std::mem::size_of::<HashSet<String>>(),
                Ordering::Relaxed,
            );
            count
        }
    }

    /// Remove members from a set
    pub fn srem(&self, key: &str, members: &[&str]) -> usize {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                return 0;
            }

            let e = &mut *entry;
            match &mut e.data {
                ValueType::Set(set) => {
                    let mut removed = 0;
                    for m in members {
                        if set.remove(*m) {
                            removed += 1;
                            self.memory_used.fetch_sub(
                                m.len() + std::mem::size_of::<String>(),
                                Ordering::Relaxed,
                            );
                        }
                    }
                    e.last_access = current_time_millis();

                    if set.is_empty() {
                        drop(entry);
                        self.delete(key);
                    }

                    removed
                }
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Get all members of a set
    pub fn smembers(&self, key: &str) -> Vec<String> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return vec![];
            }

            match &entry.data {
                ValueType::Set(set) => set.iter().cloned().collect(),
                _ => vec![],
            }
        } else {
            vec![]
        }
    }

    /// Check if member exists in set
    pub fn sismember(&self, key: &str, member: &str) -> bool {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return false;
            }

            match &entry.data {
                ValueType::Set(set) => set.contains(member),
                _ => false,
            }
        } else {
            false
        }
    }

    /// Get set cardinality
    pub fn scard(&self, key: &str) -> usize {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return 0;
            }

            match &entry.data {
                ValueType::Set(set) => set.len(),
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Intersection of sets
    pub fn sinter(&self, keys: &[&str]) -> Vec<String> {
        if keys.is_empty() {
            return vec![];
        }

        let mut sets: Vec<HashSet<String>> = vec![];

        for key in keys {
            if let Some(entry) = self.data.get(*key) {
                if entry.is_expired() {
                    return vec![];
                }
                match &entry.data {
                    ValueType::Set(set) => sets.push(set.clone()),
                    _ => return vec![],
                }
            } else {
                return vec![];
            }
        }

        if sets.is_empty() {
            return vec![];
        }

        let mut result = sets.remove(0);
        for set in sets {
            result = result.intersection(&set).cloned().collect();
        }

        result.into_iter().collect()
    }

    /// Union of sets
    pub fn sunion(&self, keys: &[&str]) -> Vec<String> {
        let mut result = HashSet::new();

        for key in keys {
            if let Some(entry) = self.data.get(*key) {
                if !entry.is_expired() {
                    if let ValueType::Set(set) = &entry.data {
                        for m in set {
                            result.insert(m.clone());
                        }
                    }
                }
            }
        }

        result.into_iter().collect()
    }

    /// Difference of sets
    pub fn sdiff(&self, keys: &[&str]) -> Vec<String> {
        if keys.is_empty() {
            return vec![];
        }

        let first_key = keys[0];
        let mut result: HashSet<String> = if let Some(entry) = self.data.get(first_key) {
            if entry.is_expired() {
                return vec![];
            }
            match &entry.data {
                ValueType::Set(set) => set.clone(),
                _ => return vec![],
            }
        } else {
            return vec![];
        };

        for key in &keys[1..] {
            if let Some(entry) = self.data.get(*key) {
                if !entry.is_expired() {
                    if let ValueType::Set(set) = &entry.data {
                        for m in set {
                            result.remove(m);
                        }
                    }
                }
            }
        }

        result.into_iter().collect()
    }

    // Hash operations

    /// Set a field in a hash
    pub fn hset(&self, key: &str, field: String, value: String) -> bool {
        self.evict_if_needed();

        let mem_add = field.len() + value.len() + 2 * std::mem::size_of::<String>();

        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                drop(entry);
                self.delete(key);
                let mut hash = HashMap::new();
                hash.insert(field, value);
                self.data.insert(key.to_string(), Value::hash(hash));
                self.memory_used.fetch_add(
                    mem_add + std::mem::size_of::<HashMap<String, String>>(),
                    Ordering::Relaxed,
                );
                return true;
            }

            match &mut entry.data {
                ValueType::Hash(hash) => {
                    let is_new = !hash.contains_key(&field);
                    if let Some(old) = hash.insert(field, value) {
                        self.memory_used.fetch_sub(old.len(), Ordering::Relaxed);
                    }
                    if is_new {
                        self.memory_used.fetch_add(mem_add, Ordering::Relaxed);
                    }
                    entry.touch();
                    is_new
                }
                _ => false,
            }
        } else {
            let mut hash = HashMap::new();
            hash.insert(field, value);
            self.data.insert(key.to_string(), Value::hash(hash));
            self.memory_used.fetch_add(
                mem_add + std::mem::size_of::<HashMap<String, String>>(),
                Ordering::Relaxed,
            );
            true
        }
    }

    /// Get a field from a hash
    pub fn hget(&self, key: &str, field: &str) -> Option<String> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return None;
            }

            match &entry.data {
                ValueType::Hash(hash) => hash.get(field).cloned(),
                _ => None,
            }
        } else {
            None
        }
    }

    /// Get all fields and values from a hash
    pub fn hgetall(&self, key: &str) -> Vec<(String, String)> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return vec![];
            }

            match &entry.data {
                ValueType::Hash(hash) => hash.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
                _ => vec![],
            }
        } else {
            vec![]
        }
    }

    /// Delete a field from a hash
    pub fn hdel(&self, key: &str, fields: &[&str]) -> usize {
        if let Some(mut entry) = self.data.get_mut(key) {
            if entry.is_expired() {
                return 0;
            }

            let e = &mut *entry;
            match &mut e.data {
                ValueType::Hash(hash) => {
                    let mut deleted = 0;
                    for field in fields {
                        if let Some(old) = hash.remove(*field) {
                            deleted += 1;
                            self.memory_used.fetch_sub(
                                field.len() + old.len() + 2 * std::mem::size_of::<String>(),
                                Ordering::Relaxed,
                            );
                        }
                    }
                    e.last_access = current_time_millis();

                    if hash.is_empty() {
                        drop(entry);
                        self.delete(key);
                    }

                    deleted
                }
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Check if a field exists in a hash
    pub fn hexists(&self, key: &str, field: &str) -> bool {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return false;
            }

            match &entry.data {
                ValueType::Hash(hash) => hash.contains_key(field),
                _ => false,
            }
        } else {
            false
        }
    }

    /// Get the number of fields in a hash
    pub fn hlen(&self, key: &str) -> usize {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return 0;
            }

            match &entry.data {
                ValueType::Hash(hash) => hash.len(),
                _ => 0,
            }
        } else {
            0
        }
    }

    /// Get all field names in a hash
    pub fn hkeys(&self, key: &str) -> Vec<String> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return vec![];
            }

            match &entry.data {
                ValueType::Hash(hash) => hash.keys().cloned().collect(),
                _ => vec![],
            }
        } else {
            vec![]
        }
    }

    /// Get all values in a hash
    pub fn hvals(&self, key: &str) -> Vec<String> {
        if let Some(entry) = self.data.get(key) {
            if entry.is_expired() {
                return vec![];
            }

            match &entry.data {
                ValueType::Hash(hash) => hash.values().cloned().collect(),
                _ => vec![],
            }
        } else {
            vec![]
        }
    }

    /// Set multiple fields in a hash
    pub fn hmset(&self, key: &str, pairs: &[(&str, &str)]) {
        for (field, value) in pairs {
            self.hset(key, field.to_string(), value.to_string());
        }
    }

    /// Get multiple fields from a hash
    pub fn hmget(&self, key: &str, fields: &[&str]) -> Vec<Option<String>> {
        fields.iter().map(|f| self.hget(key, f)).collect()
    }

    /// Increment a hash field by an integer
    pub fn hincrby(&self, key: &str, field: &str, delta: i64) -> Result<i64, &'static str> {
        let current = self.hget(key, field);
        let value: i64 = match current {
            Some(s) => s.parse().map_err(|_| "ERR hash value is not an integer")?,
            None => 0,
        };
        let new_value = value + delta;
        self.hset(key, field.to_string(), new_value.to_string());
        Ok(new_value)
    }

    /// Clear all data
    pub fn clear(&self) {
        self.data.clear();
        self.memory_used.store(0, Ordering::Relaxed);
        self.expiry_manager.clear();
    }

    /// Run active expiration
    pub fn expire_keys(&self) {
        let keys_to_expire = self.expiry_manager.get_expired();
        for key in keys_to_expire {
            self.delete(&key);
        }

        // Also sample random keys for lazy expiration
        self.sample_and_expire(20);
    }

    /// Sample random keys and expire them if needed
    fn sample_and_expire(&self, sample_size: usize) {
        let keys: Vec<String> = self
            .data
            .iter()
            .take(sample_size)
            .filter_map(|entry| {
                if entry.is_expired() {
                    Some(entry.key().clone())
                } else {
                    None
                }
            })
            .collect();

        for key in keys {
            self.delete(&key);
        }
    }

    /// Evict keys if memory limit is reached
    fn evict_if_needed(&self) {
        if self.max_memory == 0 {
            return;
        }

        while self.memory_used.load(Ordering::Relaxed) > self.max_memory {
            // Sample keys and find the one with oldest last_access
            let keys: Vec<(String, u64)> = self
                .data
                .iter()
                .take(self.evictor.sample_size())
                .map(|entry| (entry.key().clone(), entry.last_access))
                .collect();

            if keys.is_empty() {
                break;
            }

            // Find the oldest
            if let Some((key, _)) = keys.into_iter().min_by_key(|(_, access)| *access) {
                debug!("Evicting key due to memory pressure: {}", key);
                self.delete(&key);
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_get() {
        let store = Store::new(0, 16);
        store.set("key".to_string(), "value".to_string());
        assert_eq!(store.get("key"), Some("value".to_string()));
    }

    #[test]
    fn test_delete() {
        let store = Store::new(0, 16);
        store.set("key".to_string(), "value".to_string());
        assert!(store.delete("key"));
        assert_eq!(store.get("key"), None);
    }

    #[test]
    fn test_exists() {
        let store = Store::new(0, 16);
        store.set("key".to_string(), "value".to_string());
        assert!(store.exists("key"));
        assert!(!store.exists("nonexistent"));
    }

    #[test]
    fn test_incr() {
        let store = Store::new(0, 16);
        assert_eq!(store.incr("counter", 1), Ok(1));
        assert_eq!(store.incr("counter", 1), Ok(2));
        assert_eq!(store.incr("counter", 5), Ok(7));
        assert_eq!(store.incr("counter", -3), Ok(4));
    }

    #[test]
    fn test_append() {
        let store = Store::new(0, 16);
        store.set("key".to_string(), "hello".to_string());
        assert_eq!(store.append("key", " world"), 11);
        assert_eq!(store.get("key"), Some("hello world".to_string()));
    }

    #[test]
    fn test_list_operations() {
        let store = Store::new(0, 16);
        assert_eq!(
            store.lpush("list", vec!["b".to_string(), "a".to_string()]),
            2
        );
        assert_eq!(store.rpush("list", vec!["c".to_string()]), 3);
        assert_eq!(store.lrange("list", 0, -1), vec!["a", "b", "c"]);
        assert_eq!(store.lpop("list"), Some("a".to_string()));
        assert_eq!(store.rpop("list"), Some("c".to_string()));
        assert_eq!(store.llen("list"), 1);
    }

    #[test]
    fn test_set_operations() {
        let store = Store::new(0, 16);
        assert_eq!(
            store.sadd(
                "set1",
                vec!["a".to_string(), "b".to_string(), "c".to_string()]
            ),
            3
        );
        assert!(store.sismember("set1", "a"));
        assert!(!store.sismember("set1", "d"));
        assert_eq!(store.scard("set1"), 3);
        assert_eq!(store.srem("set1", &["a"]), 1);
        assert_eq!(store.scard("set1"), 2);
    }

    #[test]
    fn test_set_intersection_union() {
        let store = Store::new(0, 16);
        store.sadd(
            "set1",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );
        store.sadd(
            "set2",
            vec!["b".to_string(), "c".to_string(), "d".to_string()],
        );

        let inter = store.sinter(&["set1", "set2"]);
        assert_eq!(inter.len(), 2);
        assert!(inter.contains(&"b".to_string()));
        assert!(inter.contains(&"c".to_string()));

        let union = store.sunion(&["set1", "set2"]);
        assert_eq!(union.len(), 4);
    }

    #[test]
    fn test_hash_operations() {
        let store = Store::new(0, 16);
        assert!(store.hset("hash", "field1".to_string(), "value1".to_string()));
        assert_eq!(store.hget("hash", "field1"), Some("value1".to_string()));
        assert!(store.hexists("hash", "field1"));
        assert!(!store.hexists("hash", "field2"));
        assert_eq!(store.hlen("hash"), 1);

        store.hset("hash", "field2".to_string(), "value2".to_string());
        assert_eq!(store.hlen("hash"), 2);

        let all = store.hgetall("hash");
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_keys_pattern() {
        let store = Store::new(0, 16);
        store.set("user:1".to_string(), "a".to_string());
        store.set("user:2".to_string(), "b".to_string());
        store.set("post:1".to_string(), "c".to_string());

        let keys = store.keys("user:*");
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&"user:1".to_string()));
        assert!(keys.contains(&"user:2".to_string()));
    }

    #[test]
    fn test_ttl_expiration() {
        let store = Store::new(0, 16);
        store.set_with_ttl("key".to_string(), "value".to_string(), 1);
        assert!(store.exists("key"));

        // TTL should be positive, even after some ms have elapsed (coarse clocks on Windows)
        std::thread::sleep(std::time::Duration::from_millis(20));
        assert_eq!(store.ttl("key"), Some(1));
    }

    #[test]
    fn test_mget_mset() {
        let store = Store::new(0, 16);
        store.mset(&[("k1", "v1"), ("k2", "v2"), ("k3", "v3")]);

        let results = store.mget(&["k1", "k2", "k4"]);
        assert_eq!(
            results,
            vec![Some("v1".to_string()), Some("v2".to_string()), None]
        );
    }
}
