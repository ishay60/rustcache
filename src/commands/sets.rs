//! Set command implementations.

use crate::protocol::RespValue;
use crate::storage::Store;
use std::sync::Arc;

/// Execute a set command
pub fn execute_set_command(store: &Arc<Store>, cmd: &str, args: &[RespValue]) -> RespValue {
    match cmd {
        "SADD" => cmd_sadd(store, args),
        "SREM" => cmd_srem(store, args),
        "SMEMBERS" => cmd_smembers(store, args),
        "SISMEMBER" => cmd_sismember(store, args),
        "SCARD" => cmd_scard(store, args),
        "SINTER" => cmd_sinter(store, args),
        "SUNION" => cmd_sunion(store, args),
        "SDIFF" => cmd_sdiff(store, args),
        _ => RespValue::Error(format!("ERR unknown command '{}'", cmd)),
    }
}

fn cmd_sadd(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'sadd' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let members: Vec<String> = args[1..]
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.clone()),
            RespValue::SimpleString(s) => Some(s.clone()),
            RespValue::Integer(n) => Some(n.to_string()),
            _ => None,
        })
        .collect();

    if members.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'sadd' command".to_string());
    }

    let added = store.sadd(key, members);
    RespValue::Integer(added as i64)
}

fn cmd_srem(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error("ERR wrong number of arguments for 'srem' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let members: Vec<&str> = args[1..]
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    if members.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'srem' command".to_string());
    }

    let removed = store.srem(key, &members);
    RespValue::Integer(removed as i64)
}

fn cmd_smembers(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error(
            "ERR wrong number of arguments for 'smembers' command".to_string(),
        );
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let members = store.smembers(key);
    RespValue::Array(members.into_iter().map(RespValue::BulkString).collect())
}

fn cmd_sismember(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.len() < 2 {
        return RespValue::Error(
            "ERR wrong number of arguments for 'sismember' command".to_string(),
        );
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    let member = match &args[1] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid member".to_string()),
    };

    if store.sismember(key, member) {
        RespValue::Integer(1)
    } else {
        RespValue::Integer(0)
    }
}

fn cmd_scard(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'scard' command".to_string());
    }

    let key = match &args[0] {
        RespValue::BulkString(s) => s.as_str(),
        RespValue::SimpleString(s) => s.as_str(),
        _ => return RespValue::Error("ERR invalid key".to_string()),
    };

    RespValue::Integer(store.scard(key) as i64)
}

fn cmd_sinter(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'sinter' command".to_string());
    }

    let keys: Vec<&str> = args
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let result = store.sinter(&keys);
    RespValue::Array(result.into_iter().map(RespValue::BulkString).collect())
}

fn cmd_sunion(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'sunion' command".to_string());
    }

    let keys: Vec<&str> = args
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let result = store.sunion(&keys);
    RespValue::Array(result.into_iter().map(RespValue::BulkString).collect())
}

fn cmd_sdiff(store: &Arc<Store>, args: &[RespValue]) -> RespValue {
    if args.is_empty() {
        return RespValue::Error("ERR wrong number of arguments for 'sdiff' command".to_string());
    }

    let keys: Vec<&str> = args
        .iter()
        .filter_map(|arg| match arg {
            RespValue::BulkString(s) => Some(s.as_str()),
            RespValue::SimpleString(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();

    let result = store.sdiff(&keys);
    RespValue::Array(result.into_iter().map(RespValue::BulkString).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_store() -> Arc<Store> {
        Arc::new(Store::new(0, 16))
    }

    #[test]
    fn test_sadd_smembers() {
        let store = create_store();

        let args = vec![
            RespValue::BulkString("myset".to_string()),
            RespValue::BulkString("a".to_string()),
            RespValue::BulkString("b".to_string()),
            RespValue::BulkString("c".to_string()),
        ];
        let result = execute_set_command(&store, "SADD", &args);
        assert_eq!(result, RespValue::Integer(3));

        let args = vec![RespValue::BulkString("myset".to_string())];
        let result = execute_set_command(&store, "SMEMBERS", &args);
        if let RespValue::Array(members) = result {
            assert_eq!(members.len(), 3);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn test_srem() {
        let store = create_store();
        store.sadd(
            "myset",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );

        let args = vec![
            RespValue::BulkString("myset".to_string()),
            RespValue::BulkString("a".to_string()),
            RespValue::BulkString("d".to_string()),
        ];
        let result = execute_set_command(&store, "SREM", &args);
        assert_eq!(result, RespValue::Integer(1));
    }

    #[test]
    fn test_sismember() {
        let store = create_store();
        store.sadd("myset", vec!["a".to_string(), "b".to_string()]);

        let args = vec![
            RespValue::BulkString("myset".to_string()),
            RespValue::BulkString("a".to_string()),
        ];
        let result = execute_set_command(&store, "SISMEMBER", &args);
        assert_eq!(result, RespValue::Integer(1));

        let args = vec![
            RespValue::BulkString("myset".to_string()),
            RespValue::BulkString("c".to_string()),
        ];
        let result = execute_set_command(&store, "SISMEMBER", &args);
        assert_eq!(result, RespValue::Integer(0));
    }

    #[test]
    fn test_scard() {
        let store = create_store();
        store.sadd("myset", vec!["a".to_string(), "b".to_string()]);

        let args = vec![RespValue::BulkString("myset".to_string())];
        let result = execute_set_command(&store, "SCARD", &args);
        assert_eq!(result, RespValue::Integer(2));
    }

    #[test]
    fn test_sinter() {
        let store = create_store();
        store.sadd(
            "set1",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );
        store.sadd(
            "set2",
            vec!["b".to_string(), "c".to_string(), "d".to_string()],
        );

        let args = vec![
            RespValue::BulkString("set1".to_string()),
            RespValue::BulkString("set2".to_string()),
        ];
        let result = execute_set_command(&store, "SINTER", &args);
        if let RespValue::Array(members) = result {
            assert_eq!(members.len(), 2);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn test_sunion() {
        let store = create_store();
        store.sadd("set1", vec!["a".to_string(), "b".to_string()]);
        store.sadd("set2", vec!["c".to_string(), "d".to_string()]);

        let args = vec![
            RespValue::BulkString("set1".to_string()),
            RespValue::BulkString("set2".to_string()),
        ];
        let result = execute_set_command(&store, "SUNION", &args);
        if let RespValue::Array(members) = result {
            assert_eq!(members.len(), 4);
        } else {
            panic!("Expected array");
        }
    }

    #[test]
    fn test_sdiff() {
        let store = create_store();
        store.sadd(
            "set1",
            vec!["a".to_string(), "b".to_string(), "c".to_string()],
        );
        store.sadd(
            "set2",
            vec!["b".to_string(), "c".to_string(), "d".to_string()],
        );

        let args = vec![
            RespValue::BulkString("set1".to_string()),
            RespValue::BulkString("set2".to_string()),
        ];
        let result = execute_set_command(&store, "SDIFF", &args);
        if let RespValue::Array(members) = result {
            assert_eq!(members.len(), 1);
            assert!(members.contains(&RespValue::BulkString("a".to_string())));
        } else {
            panic!("Expected array");
        }
    }
}
