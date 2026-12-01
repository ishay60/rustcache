//! RESP (Redis Serialization Protocol) implementation.

mod parser;
mod response;

pub use parser::{parse_inline, ParseError, Parser};
pub use response::RespValue;
