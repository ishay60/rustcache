//! Command handler - routes and executes commands.

use crate::commands::{
    execute_hash_command, execute_list_command, execute_set_command, execute_string_command,
};
use crate::protocol::RespValue;
use crate::storage::Store;
use std::sync::Arc;
use tracing::debug;

/// Handles command execution
pub struct CommandHandler {
    store: Arc<Store>,
}

impl CommandHandler {
    /// Create a new command handler
    pub fn new(store: Arc<Store>) -> Self {
        Self { store }
    }

    /// Execute a command and return the response
    pub async fn execute(&self, cmd: &[RespValue]) -> RespValue {
        if cmd.is_empty() {
            return RespValue::Error("ERR empty command".to_string());
        }

        let command = match &cmd[0] {
            RespValue::BulkString(s) => s.to_uppercase(),
            RespValue::SimpleString(s) => s.to_uppercase(),
            _ => return RespValue::Error("ERR invalid command format".to_string()),
        };

        debug!("Executing command: {}", command);

        match command.as_str() {
            // Connection commands
            "PING" => self.ping(&cmd[1..]),
            "ECHO" => self.echo(&cmd[1..]),
            "QUIT" => RespValue::SimpleString("OK".to_string()),
            "COMMAND" => RespValue::SimpleString("OK".to_string()),

            // String commands
            "GET" | "SET" | "DEL" | "EXISTS" | "INCR" | "DECR" | "INCRBY" | "DECRBY" | "APPEND"
            | "STRLEN" | "MGET" | "MSET" | "SETNX" | "SETEX" | "GETSET" => {
                execute_string_command(&self.store, &command, &cmd[1..])
            }

            // Key commands
            "KEYS" => self.keys(&cmd[1..]),
            "TTL" => self.ttl(&cmd[1..]),
            "EXPIRE" => self.expire(&cmd[1..]),
            "PERSIST" => self.persist(&cmd[1..]),
            "TYPE" => self.type_cmd(&cmd[1..]),
            "RENAME" => self.rename(&cmd[1..]),
            "DBSIZE" => self.dbsize(),
            "FLUSHDB" | "FLUSHALL" => self.flush(),

            // List commands
            "LPUSH" | "RPUSH" | "LPOP" | "RPOP" | "LRANGE" | "LLEN" | "LINDEX" | "LSET" => {
                execute_list_command(&self.store, &command, &cmd[1..])
            }

            // Set commands
            "SADD" | "SREM" | "SMEMBERS" | "SISMEMBER" | "SCARD" | "SINTER" | "SUNION"
            | "SDIFF" => execute_set_command(&self.store, &command, &cmd[1..]),

            // Hash commands
            "HSET" | "HGET" | "HGETALL" | "HDEL" | "HEXISTS" | "HLEN" | "HKEYS" | "HVALS"
            | "HMSET" | "HMGET" | "HINCRBY" => {
                execute_hash_command(&self.store, &command, &cmd[1..])
            }

            // Info commands
            "INFO" => self.info(),

            _ => RespValue::Error(format!("ERR unknown command '{}'", command)),
        }
    }

    fn ping(&self, args: &[RespValue]) -> RespValue {
        if args.is_empty() {
            RespValue::SimpleString("PONG".to_string())
        } else {
            match &args[0] {
                RespValue::BulkString(s) => RespValue::BulkString(s.clone()),
                RespValue::SimpleString(s) => RespValue::SimpleString(s.clone()),
                _ => RespValue::SimpleString("PONG".to_string()),
            }
        }
    }

    fn echo(&self, args: &[RespValue]) -> RespValue {
        if args.is_empty() {
            return RespValue::Error(
                "ERR wrong number of arguments for 'echo' command".to_string(),
            );
        }
        match &args[0] {
            RespValue::BulkString(s) => RespValue::BulkString(s.clone()),
            RespValue::SimpleString(s) => RespValue::BulkString(s.clone()),
            _ => RespValue::Error("ERR invalid argument".to_string()),
        }
    }

    fn keys(&self, args: &[RespValue]) -> RespValue {
        if args.is_empty() {
            return RespValue::Error(
                "ERR wrong number of arguments for 'keys' command".to_string(),
            );
        }

        let pattern = match &args[0] {
            RespValue::BulkString(s) => s.as_str(),
            RespValue::SimpleString(s) => s.as_str(),
            _ => return RespValue::Error("ERR invalid pattern".to_string()),
        };

        let keys = self.store.keys(pattern);
        RespValue::Array(keys.into_iter().map(RespValue::BulkString).collect())
    }

    fn ttl(&self, args: &[RespValue]) -> RespValue {
        if args.is_empty() {
            return RespValue::Error("ERR wrong number of arguments for 'ttl' command".to_string());
        }

        let key = match &args[0] {
            RespValue::BulkString(s) => s.as_str(),
            RespValue::SimpleString(s) => s.as_str(),
            _ => return RespValue::Error("ERR invalid key".to_string()),
        };

        match self.store.ttl(key) {
            Some(ttl) => RespValue::Integer(ttl),
            None => {
                if self.store.exists(key) {
                    RespValue::Integer(-1) // Key exists but no TTL
                } else {
                    RespValue::Integer(-2) // Key does not exist
                }
            }
        }
    }

    fn expire(&self, args: &[RespValue]) -> RespValue {
        if args.len() < 2 {
            return RespValue::Error(
                "ERR wrong number of arguments for 'expire' command".to_string(),
            );
        }

        let key = match &args[0] {
            RespValue::BulkString(s) => s.as_str(),
            RespValue::SimpleString(s) => s.as_str(),
            _ => return RespValue::Error("ERR invalid key".to_string()),
        };

        let seconds: i64 = match &args[1] {
            RespValue::BulkString(s) => s.parse().unwrap_or(-1),
            RespValue::Integer(n) => *n,
            _ => return RespValue::Error("ERR invalid expire time".to_string()),
        };

        if seconds < 0 {
            return RespValue::Error("ERR invalid expire time".to_string());
        }

        if self.store.expire(key, seconds as u64) {
            RespValue::Integer(1)
        } else {
            RespValue::Integer(0)
        }
    }

    fn persist(&self, args: &[RespValue]) -> RespValue {
        if args.is_empty() {
            return RespValue::Error(
                "ERR wrong number of arguments for 'persist' command".to_string(),
            );
        }

        let key = match &args[0] {
            RespValue::BulkString(s) => s.as_str(),
            RespValue::SimpleString(s) => s.as_str(),
            _ => return RespValue::Error("ERR invalid key".to_string()),
        };

        if self.store.persist(key) {
            RespValue::Integer(1)
        } else {
            RespValue::Integer(0)
        }
    }

    fn type_cmd(&self, args: &[RespValue]) -> RespValue {
        if args.is_empty() {
            return RespValue::Error(
                "ERR wrong number of arguments for 'type' command".to_string(),
            );
        }

        let key = match &args[0] {
            RespValue::BulkString(s) => s.as_str(),
            RespValue::SimpleString(s) => s.as_str(),
            _ => return RespValue::Error("ERR invalid key".to_string()),
        };

        let type_name = self.store.get_type(key);
        RespValue::SimpleString(type_name.to_string())
    }

    fn rename(&self, args: &[RespValue]) -> RespValue {
        if args.len() < 2 {
            return RespValue::Error(
                "ERR wrong number of arguments for 'rename' command".to_string(),
            );
        }

        let old_key = match &args[0] {
            RespValue::BulkString(s) => s.clone(),
            RespValue::SimpleString(s) => s.clone(),
            _ => return RespValue::Error("ERR invalid key".to_string()),
        };

        let new_key = match &args[1] {
            RespValue::BulkString(s) => s.clone(),
            RespValue::SimpleString(s) => s.clone(),
            _ => return RespValue::Error("ERR invalid key".to_string()),
        };

        if self.store.rename(&old_key, &new_key) {
            RespValue::SimpleString("OK".to_string())
        } else {
            RespValue::Error("ERR no such key".to_string())
        }
    }

    fn dbsize(&self) -> RespValue {
        RespValue::Integer(self.store.len() as i64)
    }

    fn flush(&self) -> RespValue {
        self.store.clear();
        RespValue::SimpleString("OK".to_string())
    }

    fn info(&self) -> RespValue {
        let info = format!(
            "# Server\r\nrustcache_version:{}\r\n# Keyspace\r\nkeys:{}\r\n# Memory\r\nmemory_used:{}\r\n",
            env!("CARGO_PKG_VERSION"),
            self.store.len(),
            self.store.memory_usage()
        );
        RespValue::BulkString(info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_handler() -> CommandHandler {
        let store = Arc::new(Store::new(0, 16));
        CommandHandler::new(store)
    }

    #[tokio::test]
    async fn test_ping() {
        let handler = create_handler();
        let cmd = vec![RespValue::BulkString("PING".to_string())];
        let result = handler.execute(&cmd).await;
        assert_eq!(result, RespValue::SimpleString("PONG".to_string()));
    }

    #[tokio::test]
    async fn test_ping_with_message() {
        let handler = create_handler();
        let cmd = vec![
            RespValue::BulkString("PING".to_string()),
            RespValue::BulkString("hello".to_string()),
        ];
        let result = handler.execute(&cmd).await;
        assert_eq!(result, RespValue::BulkString("hello".to_string()));
    }

    #[tokio::test]
    async fn test_echo() {
        let handler = create_handler();
        let cmd = vec![
            RespValue::BulkString("ECHO".to_string()),
            RespValue::BulkString("hello world".to_string()),
        ];
        let result = handler.execute(&cmd).await;
        assert_eq!(result, RespValue::BulkString("hello world".to_string()));
    }

    #[tokio::test]
    async fn test_unknown_command() {
        let handler = create_handler();
        let cmd = vec![RespValue::BulkString("UNKNOWNCMD".to_string())];
        let result = handler.execute(&cmd).await;
        assert!(matches!(result, RespValue::Error(_)));
    }
}
