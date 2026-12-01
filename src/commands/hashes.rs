//! Hash command implementations.

use crate::protocol::RespValue;
use crate::storage::Store;
use std::sync::Arc;

/// Execute a hash command
pub fn execute_hash_command(store: &Arc<Store>, cmd: &str, args: &[RespValue]) -> RespValue {
    match cmd {
        "HSET" => cmd_hset(store, args),
        "HGET" => cmd_hget(store, args),
        "HGETALL" => cmd_hgetall(store, args),
        "HDEL" => cmd_hdel(store, args),
        "HEXISTS" => cmd_hexists(store, args),
        "HLEN" => cmd_hlen(store, args),
        "HKEYS" => cmd_hkeys(store, args),
        "HVALS" => cmd_hvals(store, args),
        "HMSET" => cmd_hmset(store, args),
        "HMGET" => cmd_hmget(store, args),
        "HINCRBY" => cmd_hincrby(store, args),
        _ => RespValue::Error(format!("ERR unknown command '{}'", cmd)),
    }
}

fn cmd_hset(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 3 || !(args.len() - 1).is_multiple_of(2) {
        return RespValue::Error("ERR wrong number of arguments for 'hset' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let mut added = 0;
    for chunk in args[1..].chunks(2) {
        let field = match &chunk[0] {
            RespValue::BulkString(s) => s.clone(),
            RespValue::SimpleString(s) => s.clone(),
            _ => continue,
        };
        let value = match &chunk[1] {
            RespValue::BulkString(s) => s.clone(),
            RespValue::SimpleString(s) => s.clone(),
            RespValue::Integer(n) => n.to_string(),
            _ => continue,
        };

        if store.hset(key, field, value) {
            added += 1;
        }
    }

    RespValue::Integer(added)
}

fn cmd_hget(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'hget' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let field = match &args[1] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid field".to_string()),
    };

    match store.hget(key, field) {
        Some(value) => RespValue::BulkString(value),
        None => RespValue::Null,
    }
}

fn cmd_hgetall(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'hgetall' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let pairs = store.hgetall(key);
    let mut result = Vec::with_capacity(pairs.len() * 2);

    for (field, value) in pairs {
        result.push(RespValue::BulkString(field));
        result.push(RespValue::BulkString(value));
    }

    RespValue::Array(result)
}

fn cmd_hdel(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'hdel' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let fields: Vec<&str> = args[1..]
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let deleted = store.hdel(key, &fields);
    RespValue::Integer(deleted as i64)
}

fn cmd_hexists(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'hexists' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let field = match &args[1] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid field".to_string()),
    };

    if store.hexists(key, field) {
        RespValue::Integer(1)
    } else {
        RespValue::Integer(0)
    }
}

fn cmd_hlen(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'hlen' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    RespValue::Integer(store.hlen(key) as i64)
}

fn cmd_hkeys(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'hkeys' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let keys = store.hkeys(key);
    RespValue::Array(keys.into_iter().map(RespValue::BulkString).collect())
}

fn cmd_hvals(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'hvals' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let values = store.hvals(key);
    RespValue::Array(values.into_iter().map(RespValue::BulkString).collect())
}

fn cmd_hmset(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 3 || !(args.len() - 1).is_multiple_of(2) {
        return RespValue::Error("ERR wrong number of arguments for 'hmset' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let pairs: Vec<(&str, &str)> = args[1..]
        .chunks(2)
        .filter_map(|chunk| {
            let field = match &chunk[0] {
                RespValue::BulkString(s) => s.as_str(),
                RespValue::SimpleString(s) => s.as_str(),
                _ => return None,
            };
            let value = match &chunk[1] {
                RespValue::BulkString(s) => s.as_str(),
                RespValue::SimpleString(s) => s.as_str(),
                _ => return None,
            };
            Some((field, value))
        })
        .collect();

    store.hmset(key, &pairs);
    RespValue::SimpleString("OK".to_string())
}

fn cmd_hmget(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'hmget' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let fields: Vec<&str> = args[1..]
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let values = store.hmget(key, &fields);
    let result: Vec<RespValue> = values
        .into_iter()
        .map(|v| match v {
            Some(s) => RespValue::BulkString(s),
            None => RespValue::Null,
        })
        .collect();

    RespValue::Array(result)
}

fn cmd_hincrby(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 3 {
        return RespValue::Error("ERR wrong number of arguments for 'hincrby' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let field = match &args[1] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid field".to_string()),
    };

    let delta: i64 = match &args[2] {
        RespValue::BulkString(s) => s.parse().unwrap_or(0),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR value is not an integer".to_string()),
    };

    match store.hincrby(key, field, delta) {
        Ok(value) => RespValue::Integer(value),
        Err(e) => RespValue::Error(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_store() -> Arc<Store> {
        Arc::new(Store::new(0, 16))
    }

    #[test]
    fn test_hset_hget() {
        let store = create_store();

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("field1".to_string()),
            RespValue::BulkString("value1".to_string()),
        ];
        let result = execute_hash_command(&store, "HSET", &args);
        assert_eq!(result, RespValue::Integer(1));

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("field1".to_string()),
        ];
        let result = execute_hash_command(&store, "HGET", &args);
        assert_eq!(result, RespValue::BulkString("value1".to_string()));
    }

    #[test]
    fn test_hset_multiple() {
        let store = create_store();

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("f1".to_string()),
            RespValue::BulkString("v1".to_string()),
            RespValue::BulkString("f2".to_string()),
            RespValue::BulkString("v2".to_string()),
        ];
        let result = execute_hash_command(&store, "HSET", &args);
        assert_eq!(result, RespValue::Integer(2));

        assert_eq!(store.hlen("myhash"), 2);
    }

    #[test]
    fn test_hgetall() {
        let store = create_store();
        store.hset("myhash", "f1".to_string(), "v1".to_string());
        store.hset("myhash", "f2".to_string(), "v2".to_string());

        let args = vec![RespValue::BulkString("myhash".to_string())];
        let result = execute_hash_command(&store, "HGETALL", &args);
        if let RespValue::Array(items) = result {
            assert_eq!(items.len(), 4);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn test_hdel() {
        let store = create_store();
        store.hset("myhash", "f1".to_string(), "v1".to_string());
        store.hset("myhash", "f2".to_string(), "v2".to_string());

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("f1".to_string()),
            RespValue::BulkString("f3".to_string()),
        ];
        let result = execute_hash_command(&store, "HDEL", &args);
        assert_eq!(result, RespValue::Integer(1));
    }

    #[test]
    fn test_hexists() {
        let store = create_store();
        store.hset("myhash", "f1".to_string(), "v1".to_string());

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("f1".to_string()),
        ];
        let result = execute_hash_command(&store, "HEXISTS", &args);
        assert_eq!(result, RespValue::Integer(1));

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("f2".to_string()),
        ];
        let result = execute_hash_command(&store, "HEXISTS", &args);
        assert_eq!(result, RespValue::Integer(0));
    }

    #[test]
    fn test_hlen() {
        let store = create_store();
        store.hset("myhash", "f1".to_string(), "v1".to_string());
        store.hset("myhash", "f2".to_string(), "v2".to_string());

        let args = vec![RespValue::BulkString("myhash".to_string())];
        let result = execute_hash_command(&store, "HLEN", &args);
        assert_eq!(result, RespValue::Integer(2));
    }

    #[test]
    fn test_hkeys_hvals() {
        let store = create_store();
        store.hset("myhash", "f1".to_string(), "v1".to_string());
        store.hset("myhash", "f2".to_string(), "v2".to_string());

        let args = vec![RespValue::BulkString("myhash".to_string())];
        let result = execute_hash_command(&store, "HKEYS", &args);
        if let RespValue::Array(keys) = result {
            assert_eq!(keys.len(), 2);
        } else {
            panic!("Expected array");
        }

        let result = execute_hash_command(&store, "HVALS", &args);
        if let RespValue::Array(vals) = result {
            assert_eq!(vals.len(), 2);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn test_hmset_hmget() {
        let store = create_store();

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("f1".to_string()),
            RespValue::BulkString("v1".to_string()),
            RespValue::BulkString("f2".to_string()),
            RespValue::BulkString("v2".to_string()),
        ];
        let result = execute_hash_command(&store, "HMSET", &args);
        assert_eq!(result, RespValue::SimpleString("OK".to_string()));

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("f1".to_string()),
            RespValue::BulkString("f2".to_string()),
            RespValue::BulkString("f3".to_string()),
        ];
        let result = execute_hash_command(&store, "HMGET", &args);
        assert_eq!(
            result,
            RespValue::Array(vec![
                RespValue::BulkString("v1".to_string()),
                RespValue::BulkString("v2".to_string()),
                RespValue::Null,
            ])
        );
    }

    #[test]
    fn test_hincrby() {
        let store = create_store();
        store.hset("myhash", "counter".to_string(), "10".to_string());

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("counter".to_string()),
            RespValue::BulkString("5".to_string()),
        ];
        let result = execute_hash_command(&store, "HINCRBY", &args);
        assert_eq!(result, RespValue::Integer(15));

        let args = vec![
            RespValue::BulkString("myhash".to_string()),
            RespValue::BulkString("counter".to_string()),
            RespValue::BulkString("-3".to_string()),
        ];
        let result = execute_hash_command(&store, "HINCRBY", &args);
        assert_eq!(result, RespValue::Integer(12));
    }
}
