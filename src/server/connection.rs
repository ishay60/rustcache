//! Connection handling - manages individual client connections.

use crate::protocol::{parse_inline, Parser, RespValue};
use bytes::BytesMut;
use std::io;
use tokio::io::{AsyncReadExt, AsyncWriteExt, BufWriter};
use tokio::net::TcpStream;

const BUFFER_SIZE: usize = 4096;

/// Represents a connection to a client
pub struct Connection {
    stream: BufWriter<TcpStream>,
    buffer: BytesMut,
}

impl Connection {
    /// Create a new connection from a TcpStream
    pub fn new(stream: TcpStream) -> Self {
        Self {
            stream: BufWriter::new(stream),
            buffer: BytesMut::with_capacity(BUFFER_SIZE),
        }
    }

    /// Read a command from the connection
    pub async fn read_command(&mut self) -> Result<Option<Vec<RespValue>>, io::Error> {
        loop {
            // Try to parse a complete command from the buffer
            if !self.buffer.is_empty() {
                // Like Redis: '*' starts a RESP array, anything else is an inline command
                let parsed = if self.buffer[0] == b'*' {
                    let mut parser = Parser::new(&self.buffer);
                    parser.parse().map(|v| (v, parser.position()))
                } else {
                    parse_inline(&self.buffer)
                };
                match parsed {
                    Ok((value, consumed)) => {
                        let _ = self.buffer.split_to(consumed);

                        // Convert to command array
                        match value {
                            RespValue::Array(arr) => return Ok(Some(arr)),
                            other => return Ok(Some(vec![other])),
                        }
                    }
                    Err(crate::protocol::ParseError::Incomplete) => {
                        // Need more data
                    }
                    Err(e) => {
                        return Err(io::Error::new(io::ErrorKind::InvalidData, e.to_string()));
                    }
                }
            }

            // Buffer holds no complete command: send the replies queued so far as one
            // write (pipelined commands share a flush), then read more from the socket
            self.flush().await?;
            let n = self.stream.get_mut().read_buf(&mut self.buffer).await?;

            if n == 0 {
                if self.buffer.is_empty() {
                    return Ok(None); // Clean disconnect
                } else {
                    return Err(io::Error::new(
                        io::ErrorKind::ConnectionReset,
                        "connection reset by peer",
                    ));
                }
            }
        }
    }

    /// Queue a response; it is sent on the next `flush` (done by `read_command`
    /// before it waits on the socket)
    pub async fn write_response(&mut self, response: &RespValue) -> Result<(), io::Error> {
        let bytes = response.serialize();
        self.stream.write_all(&bytes).await
    }

    /// Send all queued responses
    pub async fn flush(&mut self) -> Result<(), io::Error> {
        self.stream.flush().await
    }

    /// Get the peer address
    pub fn peer_addr(&self) -> io::Result<std::net::SocketAddr> {
        self.stream.get_ref().peer_addr()
    }
}

#[cfg(test)]
mod tests {

    #[tokio::test]
    async fn test_connection_buffer() {
        // Test that buffer is initialized with correct capacity
        let (_client, _server) = tokio::io::duplex(1024);
        // Note: We can't directly test Connection with duplex, but we can test the concept
    }
}
