//! RESP protocol parser.

use super::RespValue;
use std::str;
use thiserror::Error;

/// Parse errors
#[derive(Debug, Error, PartialEq)]
pub enum ParseError {
    #[error("incomplete data")]
    Incomplete,
    #[error("invalid format: {0}")]
    InvalidFormat(String),
    #[error("invalid type byte: {0}")]
    InvalidType(u8),
    #[error("invalid integer: {0}")]
    InvalidInteger(String),
    #[error("invalid utf8")]
    InvalidUtf8,
}

/// RESP protocol parser
pub struct Parser<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    /// Create a new parser for the given data
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Get the current position in the buffer
    pub fn position(&self) -> usize {
        self.pos
    }

    /// Check if we have data left
    pub fn is_empty(&self) -> bool {
        self.pos >= self.data.len()
    }

    /// Parse a RESP value
    pub fn parse(&mut self) -> Result<RespValue, ParseError> {
        if self.is_empty() {
            return Err(ParseError::Incomplete);
        }

        let type_byte = self.data[self.pos];
        self.pos += 1;

        match type_byte {
            b'+' => self.parse_simple_string(),
            b'-' => self.parse_error(),
            b':' => self.parse_integer(),
            b'$' => self.parse_bulk_string(),
            b'*' => self.parse_array(),
            _ => Err(ParseError::InvalidType(type_byte)),
        }
    }

    /// Read until CRLF
    fn read_line(&mut self) -> Result<&'a [u8], ParseError> {
        let start = self.pos;

        while self.pos < self.data.len() - 1 {
            if self.data[self.pos] == b'\r' && self.data[self.pos + 1] == b'\n' {
                let line = &self.data[start..self.pos];
                self.pos += 2; // Skip CRLF
                return Ok(line);
            }
            self.pos += 1;
        }

        // Need more data
        self.pos = start;
        Err(ParseError::Incomplete)
    }

    /// Parse a line as a string
    fn read_line_as_string(&mut self) -> Result<String, ParseError> {
        let line = self.read_line()?;
        str::from_utf8(line)
            .map(|s| s.to_string())
            .map_err(|_| ParseError::InvalidUtf8)
    }

    /// Parse a line as an integer
    fn read_line_as_int(&mut self) -> Result<i64, ParseError> {
        let line = self.read_line()?;
        let s = str::from_utf8(line).map_err(|_| ParseError::InvalidUtf8)?;
        s.parse()
            .map_err(|_| ParseError::InvalidInteger(s.to_string()))
    }

    /// Parse simple string: +OK\r\n
    fn parse_simple_string(&mut self) -> Result<RespValue, ParseError> {
        let s = self.read_line_as_string()?;
        Ok(RespValue::SimpleString(s))
    }

    /// Parse error: -ERR message\r\n
    fn parse_error(&mut self) -> Result<RespValue, ParseError> {
        let s = self.read_line_as_string()?;
        Ok(RespValue::Error(s))
    }

    /// Parse integer: :1000\r\n
    fn parse_integer(&mut self) -> Result<RespValue, ParseError> {
        let n = self.read_line_as_int()?;
        Ok(RespValue::Integer(n))
    }

    /// Parse bulk string: $5\r\nhello\r\n
    fn parse_bulk_string(&mut self) -> Result<RespValue, ParseError> {
        let len = self.read_line_as_int()?;

        if len < 0 {
            return Ok(RespValue::Null);
        }

        let len = len as usize;

        // Check if we have enough data
        if self.pos + len + 2 > self.data.len() {
            return Err(ParseError::Incomplete);
        }

        let s = str::from_utf8(&self.data[self.pos..self.pos + len])
            .map_err(|_| ParseError::InvalidUtf8)?
            .to_string();

        self.pos += len;

        // Verify and skip CRLF
        if self.pos + 2 > self.data.len()
            || self.data[self.pos] != b'\r'
            || self.data[self.pos + 1] != b'\n'
        {
            return Err(ParseError::InvalidFormat(
                "expected CRLF after bulk string".to_string(),
            ));
        }
        self.pos += 2;

        Ok(RespValue::BulkString(s))
    }

    /// Parse array: *2\r\n$3\r\nfoo\r\n$3\r\nbar\r\n
    fn parse_array(&mut self) -> Result<RespValue, ParseError> {
        let len = self.read_line_as_int()?;

        if len < 0 {
            return Ok(RespValue::Null);
        }

        let len = len as usize;
        let mut items = Vec::with_capacity(len);

        for _ in 0..len {
            items.push(self.parse()?);
        }

        Ok(RespValue::Array(items))
    }
}

/// Parse inline command (non-RESP format, like telnet)
pub fn parse_inline(data: &[u8]) -> Result<(RespValue, usize), ParseError> {
    // Find CRLF or LF
    let mut end = 0;
    while end < data.len() {
        if data[end] == b'\n' {
            break;
        }
        end += 1;
    }

    if end >= data.len() {
        return Err(ParseError::Incomplete);
    }

    let line_end = if end > 0 && data[end - 1] == b'\r' {
        end - 1
    } else {
        end
    };

    let line = str::from_utf8(&data[..line_end]).map_err(|_| ParseError::InvalidUtf8)?;

    let parts: Vec<RespValue> = line
        .split_whitespace()
        .map(|s| RespValue::BulkString(s.to_string()))
        .collect();

    if parts.is_empty() {
        return Err(ParseError::InvalidFormat("empty command".to_string()));
    }

    Ok((RespValue::Array(parts), end + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_string() {
        let mut parser = Parser::new(b"+OK\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::SimpleString("OK".to_string()));
        assert_eq!(parser.position(), 5);
    }

    #[test]
    fn test_parse_error() {
        let mut parser = Parser::new(b"-ERR unknown command\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::Error("ERR unknown command".to_string()));
    }

    #[test]
    fn test_parse_integer() {
        let mut parser = Parser::new(b":1000\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::Integer(1000));
    }

    #[test]
    fn test_parse_negative_integer() {
        let mut parser = Parser::new(b":-1\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::Integer(-1));
    }

    #[test]
    fn test_parse_bulk_string() {
        let mut parser = Parser::new(b"$5\r\nhello\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::BulkString("hello".to_string()));
    }

    #[test]
    fn test_parse_empty_bulk_string() {
        let mut parser = Parser::new(b"$0\r\n\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::BulkString("".to_string()));
    }

    #[test]
    fn test_parse_null_bulk_string() {
        let mut parser = Parser::new(b"$-1\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::Null);
    }

    #[test]
    fn test_parse_array() {
        let mut parser = Parser::new(b"*2\r\n$3\r\nfoo\r\n$3\r\nbar\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(
            result,
            RespValue::Array(vec![
                RespValue::BulkString("foo".to_string()),
                RespValue::BulkString("bar".to_string()),
            ])
        );
    }

    #[test]
    fn test_parse_empty_array() {
        let mut parser = Parser::new(b"*0\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(result, RespValue::Array(vec![]));
    }

    #[test]
    fn test_parse_nested_array() {
        let mut parser = Parser::new(b"*2\r\n*2\r\n:1\r\n:2\r\n*1\r\n:3\r\n");
        let result = parser.parse().unwrap();
        assert_eq!(
            result,
            RespValue::Array(vec![
                RespValue::Array(vec![RespValue::Integer(1), RespValue::Integer(2)]),
                RespValue::Array(vec![RespValue::Integer(3)]),
            ])
        );
    }

    #[test]
    fn test_parse_incomplete() {
        let mut parser = Parser::new(b"$5\r\nhel");
        let result = parser.parse();
        assert_eq!(result, Err(ParseError::Incomplete));
    }

    #[test]
    fn test_parse_invalid_type() {
        let mut parser = Parser::new(b"?invalid\r\n");
        let result = parser.parse();
        assert!(matches!(result, Err(ParseError::InvalidType(_))));
    }

    #[test]
    fn test_parse_inline() {
        let (result, consumed) = parse_inline(b"PING\r\n").unwrap();
        assert_eq!(
            result,
            RespValue::Array(vec![RespValue::BulkString("PING".to_string())])
        );
        assert_eq!(consumed, 6);
    }

    #[test]
    fn test_parse_inline_with_args() {
        let (result, _) = parse_inline(b"SET foo bar\r\n").unwrap();
        assert_eq!(
            result,
            RespValue::Array(vec![
                RespValue::BulkString("SET".to_string()),
                RespValue::BulkString("foo".to_string()),
                RespValue::BulkString("bar".to_string()),
            ])
        );
    }

    #[test]
    fn test_parse_ping_command() {
        let data = b"*1\r\n$4\r\nPING\r\n";
        let mut parser = Parser::new(data);
        let result = parser.parse().unwrap();
        assert_eq!(
            result,
            RespValue::Array(vec![RespValue::BulkString("PING".to_string())])
        );
    }

    #[test]
    fn test_parse_set_command() {
        let data = b"*3\r\n$3\r\nSET\r\n$3\r\nkey\r\n$5\r\nvalue\r\n";
        let mut parser = Parser::new(data);
        let result = parser.parse().unwrap();
        assert_eq!(
            result,
            RespValue::Array(vec![
                RespValue::BulkString("SET".to_string()),
                RespValue::BulkString("key".to_string()),
                RespValue::BulkString("value".to_string()),
            ])
        );
    }
}
