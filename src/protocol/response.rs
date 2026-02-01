//! RESP value types and serialization.

use bytes::BytesMut;

/// RESP protocol value types
#[derive(Debug, Clone, PartialEq)]
pub enum RespValue {
    /// Simple string: +OK\r\n
    SimpleString(String),
    /// Error: -ERR message\r\n
    Error(String),
    /// Integer: :1000\r\n
    Integer(i64),
    /// Bulk string: $5\r\nhello\r\n
    BulkString(String),
    /// Null bulk string: $-1\r\n
    Null,
    /// Array: *2\r\n...
    Array(Vec<RespValue>),
}

impl RespValue {
    /// Serialize the value to RESP format
    pub fn serialize(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        self.serialize_into(&mut buf);
        buf
    }

    /// Serialize into a buffer
    pub fn serialize_into(&self, buf: &mut Vec<u8>) {
        match self {
            RespValue::SimpleString(s) => {
                buf.push(b'+');
                buf.extend_from_slice(s.as_bytes());
                buf.extend_from_slice(b"\r\n");
            }
            RespValue::Error(s) => {
                buf.push(b'-');
                buf.extend_from_slice(s.as_bytes());
                buf.extend_from_slice(b"\r\n");
            }
            RespValue::Integer(n) => {
                buf.push(b':');
                buf.extend_from_slice(n.to_string().as_bytes());
                buf.extend_from_slice(b"\r\n");
            }
            RespValue::BulkString(s) => {
                buf.push(b'$');
                buf.extend_from_slice(s.len().to_string().as_bytes());
                buf.extend_from_slice(b"\r\n");
                buf.extend_from_slice(s.as_bytes());
                buf.extend_from_slice(b"\r\n");
            }
            RespValue::Null => {
                buf.extend_from_slice(b"$-1\r\n");
            }
            RespValue::Array(arr) => {
                buf.push(b'*');
                buf.extend_from_slice(arr.len().to_string().as_bytes());
                buf.extend_from_slice(b"\r\n");
                for item in arr {
                    item.serialize_into(buf);
                }
            }
        }
    }

    /// Try to convert to a string
    pub fn as_str(&self) -> Option<&str> {
        match self {
            RespValue::SimpleString(s) | RespValue::BulkString(s) => Some(s),
            _ => None,
        }
    }

    /// Try to convert to an integer
    pub fn as_int(&self) -> Option<i64> {
        match self {
            RespValue::Integer(n) => Some(*n),
            RespValue::BulkString(s) | RespValue::SimpleString(s) => s.parse().ok(),
            _ => None,
        }
    }

    /// Check if the value is null
    pub fn is_null(&self) -> bool {
        matches!(self, RespValue::Null)
    }

    /// Create an OK response
    pub fn ok() -> Self {
        RespValue::SimpleString("OK".to_string())
    }

    /// Create an error response
    pub fn error(msg: impl Into<String>) -> Self {
        RespValue::Error(msg.into())
    }

    /// Create a null bulk string array (for MGET with missing keys)
    pub fn null_array(size: usize) -> Self {
        RespValue::Array(vec![RespValue::Null; size])
    }
}

impl From<String> for RespValue {
    fn from(s: String) -> Self {
        RespValue::BulkString(s)
    }
}

impl From<&str> for RespValue {
    fn from(s: &str) -> Self {
        RespValue::BulkString(s.to_string())
    }
}

impl From<i64> for RespValue {
    fn from(n: i64) -> Self {
        RespValue::Integer(n)
    }
}

impl From<usize> for RespValue {
    fn from(n: usize) -> Self {
        RespValue::Integer(n as i64)
    }
}

impl From<bool> for RespValue {
    fn from(b: bool) -> Self {
        RespValue::Integer(if b { 1 } else { 0 })
    }
}

impl<T: Into<RespValue>> From<Option<T>> for RespValue {
    fn from(opt: Option<T>) -> Self {
        match opt {
            Some(v) => v.into(),
            None => RespValue::Null,
        }
    }
}

impl<T: Into<RespValue>> From<Vec<T>> for RespValue {
    fn from(v: Vec<T>) -> Self {
        RespValue::Array(v.into_iter().map(Into::into).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_simple_string() {
        let val = RespValue::SimpleString("OK".to_string());
        assert_eq!(val.serialize(), b"+OK\r\n");
    }

    #[test]
    fn test_serialize_error() {
        let val = RespValue::Error("ERR unknown command".to_string());
        assert_eq!(val.serialize(), b"-ERR unknown command\r\n");
    }

    #[test]
    fn test_serialize_integer() {
        let val = RespValue::Integer(1000);
        assert_eq!(val.serialize(), b":1000\r\n");
    }

    #[test]
    fn test_serialize_negative_integer() {
        let val = RespValue::Integer(-1);
        assert_eq!(val.serialize(), b":-1\r\n");
    }

    #[test]
    fn test_serialize_bulk_string() {
        let val = RespValue::BulkString("hello".to_string());
        assert_eq!(val.serialize(), b"$5\r\nhello\r\n");
    }

    #[test]
    fn test_serialize_null() {
        let val = RespValue::Null;
        assert_eq!(val.serialize(), b"$-1\r\n");
    }

    #[test]
    fn test_serialize_array() {
        let val = RespValue::Array(vec![
            RespValue::BulkString("foo".to_string()),
            RespValue::BulkString("bar".to_string()),
        ]);
        assert_eq!(val.serialize(), b"*2\r\n$3\r\nfoo\r\n$3\r\nbar\r\n");
    }

    #[test]
    fn test_serialize_empty_array() {
        let val = RespValue::Array(vec![]);
        assert_eq!(val.serialize(), b"*0\r\n");
    }

    #[test]
    fn test_serialize_nested_array() {
        let val = RespValue::Array(vec![
            RespValue::Array(vec![RespValue::Integer(1), RespValue::Integer(2)]),
            RespValue::Array(vec![RespValue::Integer(3)]),
        ]);
        assert_eq!(
            val.serialize(),
            b"*2\r\n*2\r\n:1\r\n:2\r\n*1\r\n:3\r\n"
        );
    }

    #[test]
    fn test_as_str() {
        let val = RespValue::BulkString("test".to_string());
        assert_eq!(val.as_str(), Some("test"));

        let val = RespValue::Integer(42);
        assert_eq!(val.as_str(), None);
    }

    #[test]
    fn test_as_int() {
        let val = RespValue::Integer(42);
        assert_eq!(val.as_int(), Some(42));

        let val = RespValue::BulkString("123".to_string());
        assert_eq!(val.as_int(), Some(123));
    }

    #[test]
    fn test_from_conversions() {
        assert_eq!(RespValue::from("hello"), RespValue::BulkString("hello".to_string()));
        assert_eq!(RespValue::from(42i64), RespValue::Integer(42));
        assert_eq!(RespValue::from(true), RespValue::Integer(1));
        assert_eq!(RespValue::from(false), RespValue::Integer(0));
    }
}
