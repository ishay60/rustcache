//! Integration tests for RustCache
//!
//! These tests verify end-to-end functionality with actual TCP connections.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

/// Helper to send RESP command and read response
fn send_command(stream: &mut TcpStream, command: &str) -> String {
    let parts: Vec<&str> = command.split_whitespace().collect();
    let mut resp = format!("*{}\r\n", parts.len());

    for part in parts {
        resp.push_str(&format!("${}\r\n{}\r\n", part.len(), part));
    }

    stream.write_all(resp.as_bytes()).unwrap();
    stream.flush().unwrap();

    let mut response = vec![0u8; 1024];
    let n = stream.read(&mut response).unwrap_or(0);
    String::from_utf8_lossy(&response[..n]).to_string()
}

/// Test basic PING command
#[test]
#[ignore] // Requires running server
fn test_ping() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    let response = send_command(&mut stream, "PING");
    assert!(response.contains("PONG"));
}

/// Test inline (non-RESP) commands, as sent by `echo PING | nc` in the Docker healthcheck
#[test]
#[ignore] // Requires running server
fn test_inline_ping() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    stream.write_all(b"PING\n").unwrap();
    let mut response = [0u8; 64];
    let n = stream.read(&mut response).unwrap_or(0);
    assert!(String::from_utf8_lossy(&response[..n]).contains("PONG"));
}

/// Pipelined commands in one write all get answered (replies are flushed per batch)
#[test]
#[ignore] // Requires running server
fn test_pipelined_commands() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    stream
        .write_all(b"SET pipekey 42\r\nGET pipekey\r\nPING\r\n")
        .unwrap();
    let mut got = String::new();
    let mut buf = [0u8; 256];
    while !got.contains("PONG") {
        let n = stream.read(&mut buf).expect("missing pipelined replies");
        assert!(n > 0, "connection closed early: {got:?}");
        got.push_str(&String::from_utf8_lossy(&buf[..n]));
    }
    assert_eq!(got, "+OK\r\n$2\r\n42\r\n+PONG\r\n");
}

/// Unparseable input gets one error reply and the connection is closed,
/// instead of the server re-reading the same bad bytes forever
#[test]
#[ignore] // Requires running server
fn test_malformed_input_closes_connection() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    stream.write_all(b"\xff\xfe\r\n").unwrap(); // invalid UTF-8 inline command
    let mut got = Vec::new();
    let mut buf = [0u8; 256];
    loop {
        let n = stream
            .read(&mut buf)
            .expect("server neither replied nor closed");
        if n == 0 {
            break;
        }
        got.extend_from_slice(&buf[..n]);
        assert!(got.len() < 1024, "server kept sending errors");
    }
    assert!(String::from_utf8_lossy(&got).starts_with("-ERR"));
}

/// Test SET and GET commands
#[test]
#[ignore] // Requires running server
fn test_set_get() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    let response = send_command(&mut stream, "SET testkey testvalue");
    assert!(response.contains("OK"));

    let response = send_command(&mut stream, "GET testkey");
    assert!(response.contains("testvalue"));
}

/// Test DEL command
#[test]
#[ignore] // Requires running server
fn test_del() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "SET delkey value");
    let response = send_command(&mut stream, "DEL delkey");
    assert!(response.contains(":1"));

    let response = send_command(&mut stream, "GET delkey");
    assert!(response.contains("$-1"));
}

/// Test EXISTS command
#[test]
#[ignore] // Requires running server
fn test_exists() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "SET existskey value");
    let response = send_command(&mut stream, "EXISTS existskey");
    assert!(response.contains(":1"));

    let response = send_command(&mut stream, "EXISTS nonexistent");
    assert!(response.contains(":0"));
}

/// Test INCR/DECR commands
#[test]
#[ignore] // Requires running server
fn test_incr_decr() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    let response = send_command(&mut stream, "INCR counter");
    assert!(response.contains(":1"));

    let response = send_command(&mut stream, "INCR counter");
    assert!(response.contains(":2"));

    let response = send_command(&mut stream, "DECR counter");
    assert!(response.contains(":1"));
}

/// Test list operations
#[test]
#[ignore] // Requires running server
fn test_list_operations() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "DEL mylist");
    let response = send_command(&mut stream, "LPUSH mylist a");
    assert!(response.contains(":1"));

    let response = send_command(&mut stream, "RPUSH mylist b");
    assert!(response.contains(":2"));

    let response = send_command(&mut stream, "LRANGE mylist 0 -1");
    assert!(response.contains("a") && response.contains("b"));
}

/// Test set operations
#[test]
#[ignore] // Requires running server
fn test_set_operations() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "DEL myset");
    let response = send_command(&mut stream, "SADD myset a b c");
    assert!(response.contains(":3"));

    let response = send_command(&mut stream, "SCARD myset");
    assert!(response.contains(":3"));

    let response = send_command(&mut stream, "SISMEMBER myset a");
    assert!(response.contains(":1"));
}

/// Test hash operations
#[test]
#[ignore] // Requires running server
fn test_hash_operations() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "DEL myhash");
    let response = send_command(&mut stream, "HSET myhash field1 value1");
    assert!(response.contains(":1"));

    let response = send_command(&mut stream, "HGET myhash field1");
    assert!(response.contains("value1"));

    let response = send_command(&mut stream, "HLEN myhash");
    assert!(response.contains(":1"));
}

/// Test MGET/MSET
#[test]
#[ignore] // Requires running server
fn test_mget_mset() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    let response = send_command(&mut stream, "MSET k1 v1 k2 v2 k3 v3");
    assert!(response.contains("OK"));

    let response = send_command(&mut stream, "MGET k1 k2 k3");
    assert!(response.contains("v1") && response.contains("v2") && response.contains("v3"));
}

/// Test TTL/EXPIRE
#[test]
#[ignore] // Requires running server
fn test_ttl_expire() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "SET ttlkey value");
    let response = send_command(&mut stream, "EXPIRE ttlkey 100");
    assert!(response.contains(":1"));

    let response = send_command(&mut stream, "TTL ttlkey");
    // TTL should be positive
    assert!(!response.contains(":-1") && !response.contains(":-2"));
}

/// Test KEYS pattern matching
#[test]
#[ignore] // Requires running server
fn test_keys_pattern() {
    let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    send_command(&mut stream, "SET user:1 a");
    send_command(&mut stream, "SET user:2 b");
    send_command(&mut stream, "SET post:1 c");

    let response = send_command(&mut stream, "KEYS user:*");
    assert!(response.contains("user:1") || response.contains("user:2"));
}

/// Test concurrent connections
#[test]
#[ignore] // Requires running server
fn test_concurrent_connections() {
    let handles: Vec<_> = (0..10)
        .map(|i| {
            thread::spawn(move || {
                let mut stream = TcpStream::connect("127.0.0.1:6379").unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();

                let key = format!("concurrent_key_{}", i);
                let value = format!("value_{}", i);

                send_command(&mut stream, &format!("SET {} {}", key, value));
                let response = send_command(&mut stream, &format!("GET {}", key));

                assert!(response.contains(&value));
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }
}
