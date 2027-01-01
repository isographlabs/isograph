use std::collections::BTreeMap;
use std::io::{self, BufRead, Read};

use lsp_server::{Message, RequestId};
use prelude::Postfix;
use serde_json::value::{RawValue, to_raw_value};

const CONTENT_LENGTH: &str = "Content-Length";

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

#[derive(Debug)]
pub(crate) struct Frame {
    pub bytes: Vec<u8>,
    pub message: Message,
}

impl Frame {
    pub(crate) fn read(reader: &mut impl BufRead) -> Result<Option<Frame>, ReadMessageError> {
        let Some(body) = read_body(reader)? else {
            return None.wrap_ok();
        };
        let message = parse(body.as_slice())?;
        let bytes = frame_bytes(body);
        Frame { bytes, message }.wrap_some().wrap_ok()
    }

    pub(crate) fn with_id(self, id: RequestId) -> Result<Vec<u8>, ReadMessageError> {
        let body = read_body(&mut self.bytes.as_slice())?.ok_or(ReadMessageError::TruncatedBody)?;
        let mut fields: BTreeMap<String, &RawValue> =
            serde_json::from_slice(body.as_slice()).map_err(ReadMessageError::Payload)?;
        let id = to_raw_value(id.reference()).map_err(ReadMessageError::Payload)?;
        fields.insert("id".to_owned(), id.as_ref());
        let body = serde_json::to_vec(fields.reference()).map_err(ReadMessageError::Payload)?;
        frame_bytes(body).wrap_ok()
    }
}

pub(crate) fn frame_bytes(body: Vec<u8>) -> Vec<u8> {
    let mut bytes = format!("{CONTENT_LENGTH}: {}\r\n\r\n", body.len()).into_bytes();
    bytes.extend(body);
    bytes
}

pub(crate) fn read_message(reader: &mut impl BufRead) -> Result<Option<Message>, ReadMessageError> {
    let Some(body) = read_body(reader)? else {
        return None.wrap_ok();
    };
    parse(body.as_slice()).map(Some)
}

fn parse(body: &[u8]) -> Result<Message, ReadMessageError> {
    serde_json::from_slice::<Message>(body).map_err(ReadMessageError::Payload)
}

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
            return size.ok_or(ReadMessageError::NoContentLength).map(Some);
        }
        let Some((name, value)) = header.split_once(": ") else {
            return ReadMessageError::MalformedHeader(header.to_owned()).wrap_err();
        };
        if name.eq_ignore_ascii_case(CONTENT_LENGTH) {
            size = value
                .parse::<u64>()
                .map_err(ReadMessageError::ContentLength)?
                .wrap_some();
        }
    }
}
