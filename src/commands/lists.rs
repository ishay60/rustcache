//! List command implementations.

use crate::protocol::RespValue;
use crate::storage::Store;
use std::sync::Arc;

/// Execute a list command
pub fn execute_list_command(store: &Arc<Store>, cmd: &str, args: &[RespValue]) -> RespValue {
    match cmd {
        "LPUSH" => cmd_lpush(store, args),
        "RPUSH" => cmd_rpush(store, args),
        "LPOP" => cmd_lpop(store, args),
        "RPOP" => cmd_rpop(store, args),
        "LRANGE" => cmd_lrange(store, args),
        "LLEN" => cmd_llen(store, args),
        "LINDEX" => cmd_lindex(store, args),
        "LSET" => cmd_lset(store, args),
        _ => RespValue::Error(format!("ERR unknown command '{}'", cmd)),
    }
}

fn cmd_lpush(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'lpush' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let values: Vec<String> = args[1..]
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.clone()),
            RespValue::SimpleString(s) => Some(s.clone()),
            RespValue::Integer(n) => Some(n.to_string()),
            _ => None,
        })
        .collect();

    if values.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'lpush' command".to_string());
    }

    let len = store.lpush(key, values);
    RespValue::Integer(len as i64)
}

fn cmd_rpush(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'rpush' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let values: Vec<String> = args[1..]
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.clone()),
            RespValue::SimpleString(s) => Some(s.clone()),
            RespValue::Integer(n) => Some(n.to_string()),
            _ => None,
        })
        .collect();

    if values.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'rpush' command".to_string());
    }

    let len = store.rpush(key, values);
    RespValue::Integer(len as i64)
}

fn cmd_lpop(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'lpop' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match store.lpop(key) {
        Some(value) => RespValue::BulkString(value),
        None => RespValue::Null,
    }
}

fn cmd_rpop(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'rpop' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    match store.rpop(key) {
        Some(value) => RespValue::BulkString(value),
        None => RespValue::Null,
    }
}

fn cmd_lrange(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 3 {
        return RespValue::Error("ERR wrong number of arguments for 'lrange' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let start: i64 = match &args[1] {
        RespValue::BulkString(s) => s.parse().unwrap_or(0),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR value is not an integer".to_string()),
    };

    let stop: i64 = match &args[2] {
        RespValue::BulkString(s) => s.parse().unwrap_or(-1),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR value is not an integer".to_string()),
    };

    let values = store.lrange(key, start, stop);
    RespValue::Array(values.into_iter().map(RespValue::BulkString).collect())
}

fn cmd_llen(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'llen' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    RespValue::Integer(store.llen(key) as i64)
}

fn cmd_lindex(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'lindex' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let index: i64 = match &args[1] {
        RespValue::BulkString(s) => s.parse().unwrap_or(0),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR value is not an integer".to_string()),
    };

    match store.lindex(key, index) {
        Some(value) => RespValue::BulkString(value),
        None => RespValue::Null,
    }
}

fn cmd_lset(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 3 {
        return RespValue::Error("ERR wrong number of arguments for 'lset' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let index: i64 = match &args[1] {
        RespValue::BulkString(s) => s.parse().unwrap_or(0),
        RespValue::Integer(n) => *n,
        _ => return RespValue::Error("ERR value is not an integer".to_string()),
    };

    let value = match &args[2] {
        RespValue::BulkString(s) => s.clone(),
        RespValue::SimpleString(s) => s.clone(),
        RespValue::Integer(n) => n.to_string(),
        _ => return RespValue::Error("ERR invalid value".to_string()),
    };

    if store.lset(key, index, value) {
        RespValue::SimpleString("OK".to_string())
    } else {
        RespValue::Error("ERR index out of range".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_store() -> Arc<Store> {
        Arc::new(Store::new(0, 16))
    }

    #[test]
    fn test_lpush_rpush() {
        let store = create_store();

        let args = vec![
            RespValue::BulkString("mylist".to_string()),
            RespValue::BulkString("a".to_string()),
            RespValue::BulkString("b".to_string()),
        ];
        let result = execute_list_command(&store, "LPUSH", &args);
        assert_eq!(result, RespValue::Integer(2));

        let args = vec![
            RespValue::BulkString("mylist".to_string()),
            RespValue::BulkString("c".to_string()),
        ];
        let result = execute_list_command(&store, "RPUSH", &args);
        assert_eq!(result, RespValue::Integer(3));
    }

    #[test]
    fn test_lpop_rpop() {
        let store = create_store();
        store.lpush(
            "mylist",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );

        let args = vec![RespValue::BulkString("mylist".to_string())];
        let result = execute_list_command(&store, "LPOP", &args);
        assert_eq!(result, RespValue::BulkString("c".to_string()));

        let result = execute_list_command(&store, "RPOP", &args);
        assert_eq!(result, RespValue::BulkString("a".to_string()));
    }

    #[test]
    fn test_lrange() {
        let store = create_store();
        store.rpush(
            "mylist",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );

        let args = vec![
            RespValue::BulkString("mylist".to_string()),
            RespValue::BulkString("0".to_string()),
            RespValue::BulkString("-1".to_string()),
        ];
        let result = execute_list_command(&store, "LRANGE", &args);
        assert_eq!(
            result,
            RespValue::Array(vec![
                RespValue::BulkString("a".to_string()),
                RespValue::BulkString("b".to_string()),
                RespValue::BulkString("c".to_string()),
            ])
        );
    }

    #[test]
    fn test_llen() {
        let store = create_store();
        store.rpush("mylist", vec!["a".to_string(), "b".to_string()]);

        let args = vec![RespValue::BulkString("mylist".to_string())];
        let result = execute_list_command(&store, "LLEN", &args);
        assert_eq!(result, RespValue::Integer(2));
    }

    #[test]
    fn test_lindex() {
        let store = create_store();
        store.rpush(
            "mylist",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );

        let args = vec![
            RespValue::BulkString("mylist".to_string()),
            RespValue::BulkString("1".to_string()),
        ];
        let result = execute_list_command(&store, "LINDEX", &args);
        assert_eq!(result, RespValue::BulkString("b".to_string()));

        // Negative index
        let args = vec![
            RespValue::BulkString("mylist".to_string()),
            RespValue::BulkString("-1".to_string()),
        ];
        let result = execute_list_command(&store, "LINDEX", &args);
        assert_eq!(result, RespValue::BulkString("c".to_string()));
    }

    #[test]
    fn test_lset() {
        let store = create_store();
        store.rpush(
            "mylist",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );

        let args = vec![
            RespValue::BulkString("mylist".to_string()),
            RespValue::BulkString("1".to_string()),
            RespValue::BulkString("B".to_string()),
        ];
        let result = execute_list_command(&store, "LSET", &args);
        assert_eq!(result, RespValue::SimpleString("OK".to_string()));

        assert_eq!(store.lindex("mylist", 1), Some("B".to_string()));
    }
}
