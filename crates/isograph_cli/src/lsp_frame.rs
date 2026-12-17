use std::io::{self, BufRead, Read};

use lsp_server::Message;
use prelude::Postfix;

#[derive(Debug, thiserror::Error)]
pub(crate) enum ReadMessageError {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("malformed header: {0:?}")]
    MalformedHeader(String),
    #[error("invalid Content-Length: {0}")]
    ContentLength(std::num::ParseIntError),
    #[error("no Content-Length")]
    NoContentLength,
    #[error("the stream ended before the end of the body")]
    TruncatedBody,
    #[error("malformed LSP payload: {0}")]
    Payload(serde_json::Error),
}

/// One LSP message: the bytes that carry it on the wire, and the message.
#[derive(Debug)]
pub(crate) struct Frame {
    pub bytes: Vec<u8>,
    pub message: Message,
}

impl Frame {
    /// Returns `None` at the end of the stream. The bytes carry only the
    /// Content-Length header.
    pub(crate) fn read(reader: &mut impl BufRead) -> Result<Option<Frame>, ReadMessageError> {
        let Some(body) = read_body(reader)? else {
            return None.wrap_ok();
        };
        let message = parse(body.as_slice())?;
        let mut bytes = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
        bytes.extend(body);
        Frame { bytes, message }.wrap_some().wrap_ok()
    }
}

/// Returns `None` at the end of the stream.
pub(crate) fn read_message(reader: &mut impl BufRead) -> Result<Option<Message>, ReadMessageError> {
    let Some(body) = read_body(reader)? else {
        return None.wrap_ok();
    };
    parse(body.as_slice()).map(Postfix::wrap_some)
}

fn parse(body: &[u8]) -> Result<Message, ReadMessageError> {
    serde_json::from_slice::<Message>(body).map_err(ReadMessageError::Payload)
}

/// Returns `None` at the end of the stream.
fn read_body(reader: &mut impl BufRead) -> Result<Option<Vec<u8>>, ReadMessageError> {
    let Some(size) = read_content_length(reader)? else {
        return None.wrap_ok();
    };
    let mut body_reader = reader.take(size);
    let mut body = Vec::new();
    body_reader.read_to_end(&mut body)?;
    if body_reader.limit() > 0 {
        return ReadMessageError::TruncatedBody.wrap_err();
    }
    body.wrap_some().wrap_ok()
}

/// Returns `None` at the end of the stream.
fn read_content_length(reader: &mut impl BufRead) -> Result<Option<u64>, ReadMessageError> {
    let mut size = None;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return None.wrap_ok();
        }
        let Some(header) = line.strip_suffix("\r\n") else {
            return ReadMessageError::MalformedHeader(line).wrap_err();
        };
        if header.is_empty() {
            return size
                .ok_or(ReadMessageError::NoContentLength)
                .map(Postfix::wrap_some);
        }
        let Some((name, value)) = header.split_once(": ") else {
            return ReadMessageError::MalformedHeader(header.to_owned()).wrap_err();
        };
        if name.eq_ignore_ascii_case("Content-Length") {
            size = value
                .parse::<u64>()
                .map_err(ReadMessageError::ContentLength)?
                .wrap_some();
        }
    }
}
