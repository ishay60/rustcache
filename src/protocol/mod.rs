//! RESP (Redis Serialization Protocol) implementation.

mod parser;
mod response;

pub use parser::{Parser, ParseError};
pub use response::RespValue;
