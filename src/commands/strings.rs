//! String command implementations.

use crate::protocol::RespValue;
use crate::storage::Store;
use std::sync::Arc;

/// Execute a string command
pub fn execute_string_command(store: &Arc<Store>, cmd: &str, args: &[RespValue]) -> RespValue {
    match cmd {
        "GET" => cmd_get(store, args),
        "SET" => cmd_set(store, args),
        "DEL" => cmd_del(store, args),
        "EXISTS" => cmd_exists(store, args),
        "INCR" => cmd_incr(store, args, 1),
        "DECR" => cmd_incr(store, args, -1),
        "INCRBY" => cmd_incrby(store, args, false),
        "DECRBY" => cmd_incrby(store, args, true),
        "APPEND" => cmd_append(store, args),
        "STRLEN" => cmd_strlen(store, args),
        "MGET" => cmd_mget(store, args),
        "MSET" => cmd_mset(store, args),
        "SETNX" => cmd_setnx(store, args),
        "SETEX" => cmd_setex(store, args),
        "GETSET" => cmd_getset(store, args),
        _ => RespValue::Error(format!("ERR unknown command '{}'", cmd)),
    }
}

fn cmd_get(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'get' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match store.get(key) {
        Some(value) => RespValue::BulkString(value),
        None => RespValue::Null,
    }
}

fn cmd_set(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'set' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let value = match &args[1] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        RespValue::Integer(n) => n.to_string(),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    // Parse optional arguments (EX, PX, NX, XX)
    let mut ttl: Option<u64> = None;
    let mut nx = false;
    let mut xx = false;

    let mut i = 2;
    while i < args.len() {
        let opt = match &args[i] {
            RespValue::BulkString(s) => s.to_uppercase(),
            RespValue::SimpleString(s) => s.to_uppercase(),
            _ => {
                i += 1;
                continue;
            }
        };

        match opt.as_str() {
            "EX" => {
                if i + 1 >= args.len() {
                    return RespValue::Error("ERR syntax error".to_string());
                }
                let seconds: i64 = match &args[i + 1] {
                    RespValue::BulkString(s) => s.parse().unwrap_or(-1),
                    RespValue::Integer(n) => *n,
                    _ => -1,
                };
                if seconds <= 0 {
                    return RespValue::Error(
                        "ERR invalid expire time in 'set' command".to_string(),
                    );
                }
                ttl = Some(seconds as u64);
                i += 2;
            }
            "PX" => {
                if i + 1 >= args.len() {
                    return RespValue::Error("ERR syntax error".to_string());
                }
                let millis: i64 = match &args[i + 1] {
                    RespValue::BulkString(s) => s.parse().unwrap_or(-1),
                    RespValue::Integer(n) => *n,
                    _ => -1,
                };
                if millis <= 0 {
                    return RespValue::Error(
                        "ERR invalid expire time in 'set' command".to_string(),
                    );
                }
                ttl = Some((millis / 1000).max(1) as u64);
                i += 2;
            }
            "NX" => {
                nx = true;
                i += 1;
            }
            "XX" => {
                xx = true;
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    // Handle NX/XX conditions
    if nx && xx {
        return RespValue::Error(
            "ERR XX and NX options at the same time are not compatible".to_string(),
        );
    }

    if nx && store.exists(&key) {
        return RespValue::Null;
    }

    if xx && !store.exists(&key) {
        return RespValue::Null;
    }

    // Set the value
    match ttl {
        Some(seconds) => store.set_with_ttl(key, value, seconds),
        None => store.set(key, value),
    }

    RespValue::SimpleString("OK".to_string())
}

fn cmd_del(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'del' command".to_string());
    }

    let keys: Vec<&str> = args
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let deleted = store.delete_many(&keys);
    RespValue::Integer(deleted as i64)
}

fn cmd_exists(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'exists' command".to_string());
    }

    let count = args
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .filter(|key| store.exists(key))
        .count();

    RespValue::Integer(count as i64)
}

fn cmd_incr(store: &Arc<Store>, args: &[RespValue], delta: i64) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'incr' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match store.incr(key, delta) {
        Ok(value) => RespValue::Integer(value),
        Err(e) => RespValue::Error(e.to_string()),
    }
}

fn cmd_incrby(store: &Arc<Store>, args: &[RespValue], negate: bool) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'incrby' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let delta: i64 = match &args[1] {
        RespValue::BulkString(s) => s.parse().unwrap_or(0),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR value is not an integer".to_string()),
    };

    let delta = if negate { -delta } else { delta };

    match store.incr(key, delta) {
        Ok(value) => RespValue::Integer(value),
        Err(e) => RespValue::Error(e.to_string()),
    }
}

fn cmd_append(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'append' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let value = match &args[1] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    let new_len = store.append(key, value);
    RespValue::Integer(new_len as i64)
}

fn cmd_strlen(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'strlen' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    RespValue::Integer(store.strlen(key) as i64)
}

fn cmd_mget(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'mget' command".to_string());
    }

    let keys: Vec<&str> = args
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let values = store.mget(&keys);
    let result: Vec<RespValue> = values
        .into_iter()
        .map(|v| match v {
            Some(s) => RespValue::BulkString(s),
            None => RespValue::Null,
        })
        .collect();

    RespValue::Array(result)
}

fn cmd_mset(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 || !args.len().is_multiple_of(2) {
        return RespValue::Error("ERR wrong number of arguments for 'mset' command".to_string());
    }

    let pairs: Vec<(&str, &str)> = args
        .chunks(2)
        .filter_map(|chunk| {
            let key = match &chunk[0] {
                RespValue::BulkString(s) => s.as_str(),
                RespValue::SimpleString(s) => s.as_str(),
                _ => return None,
            };
            let value = match &chunk[1] {
                RespValue::BulkString(s) => s.as_str(),
                RespValue::SimpleString(s) => s.as_str(),
                _ => return None,
            };
            Some((key, value))
        })
        .collect();

    store.mset(&pairs);
    RespValue::SimpleString("OK".to_string())
}

fn cmd_setnx(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'setnx' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let value = match &args[1] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    if store.set_nx(key, value) {
        RespValue::Integer(1)
    } else {
        RespValue::Integer(0)
    }
}

fn cmd_setex(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 3 {
        return RespValue::Error("ERR wrong number of arguments for 'setex' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let seconds: i64 = match &args[1] {
        RespValue::BulkString(s) => s.parse().unwrap_or(-1),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR invalid expire time".to_string()),
    };

    if seconds <= 0 {
        return RespValue::Error("ERR invalid expire time in 'setex' command".to_string());
    }

    let value = match &args[2] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    store.set_with_ttl(key, value, seconds as u64);
    RespValue::SimpleString("OK".to_string())
}

fn cmd_getset(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'getset' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let value = match &args[1] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    match store.get_set(key, value) {
        Some(old) => RespValue::BulkString(old),
        None => RespValue::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_store() -> Arc<Store> {
        Arc::new(Store::new(0, 16))
    }

    #[test]
    fn test_set_get() {
        let store = create_store();
        let set_args = vec![
            RespValue::BulkString("key".to_string()),
            RespValue::BulkString("value".to_string()),
        ];
        let result = execute_string_command(&store, "SET", &set_args);
        assert_eq!(result, RespValue::SimpleString("OK".to_string()));

        let get_args = vec![RespValue::BulkString("key".to_string())];
        let result = execute_string_command(&store, "GET", &get_args);
        assert_eq!(result, RespValue::BulkString("value".to_string()));
    }

    #[test]
    fn test_del() {
        let store = create_store();
        store.set("key1".to_string(), "value1".to_string());
        store.set("key2".to_string(), "value2".to_string());

        let args = vec![
            RespValue::BulkString("key1".to_string()),
            RespValue::BulkString("key2".to_string()),
            RespValue::BulkString("key3".to_string()),
        ];
        let result = execute_string_command(&store, "DEL", &args);
        assert_eq!(result, RespValue::Integer(2));
    }

    #[test]
    fn test_exists() {
        let store = create_store();
        store.set("key1".to_string(), "value1".to_string());

        let args = vec![
            RespValue::BulkString("key1".to_string()),
            RespValue::BulkString("key2".to_string()),
        ];
        let result = execute_string_command(&store, "EXISTS", &args);
        assert_eq!(result, RespValue::Integer(1));
    }

    #[test]
    fn test_incr_decr() {
        let store = create_store();

        let args = vec![RespValue::BulkString("counter".to_string())];
        let result = execute_string_command(&store, "INCR", &args);
        assert_eq!(result, RespValue::Integer(1));

        let result = execute_string_command(&store, "INCR", &args);
        assert_eq!(result, RespValue::Integer(2));

        let result = execute_string_command(&store, "DECR", &args);
        assert_eq!(result, RespValue::Integer(1));
    }

    #[test]
    fn test_incrby() {
        let store = create_store();
        store.set("counter".to_string(), "10".to_string());

        let args = vec![
            RespValue::BulkString("counter".to_string()),
            RespValue::BulkString("5".to_string()),
        ];
        let result = execute_string_command(&store, "INCRBY", &args);
        assert_eq!(result, RespValue::Integer(15));
    }

    #[test]
    fn test_mget_mset() {
        let store = create_store();

        let mset_args = vec![
            RespValue::BulkString("k1".to_string()),
            RespValue::BulkString("v1".to_string()),
            RespValue::BulkString("k2".to_string()),
            RespValue::BulkString("v2".to_string()),
        ];
        let result = execute_string_command(&store, "MSET", &mset_args);
        assert_eq!(result, RespValue::SimpleString("OK".to_string()));

        let mget_args = vec![
            RespValue::BulkString("k1".to_string()),
            RespValue::BulkString("k2".to_string()),
            RespValue::BulkString("k3".to_string()),
        ];
        let result = execute_string_command(&store, "MGET", &mget_args);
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
    fn test_setnx() {
        let store = create_store();

        let args = vec![
            RespValue::BulkString("key".to_string()),
            RespValue::BulkString("value".to_string()),
        ];
        let result = execute_string_command(&store, "SETNX", &args);
        assert_eq!(result, RespValue::Integer(1));

        let result = execute_string_command(&store, "SETNX", &args);
        assert_eq!(result, RespValue::Integer(0));
    }
}
