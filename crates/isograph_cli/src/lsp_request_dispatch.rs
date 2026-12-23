use std::ops::ControlFlow;

use lsp_server::{ErrorCode, ResponseError};
use lsp_types::request::Request;
use prelude::Postfix;
use serde_json::Value;

use crate::event::LspRequest;
use isograph_compiler::ClientId;

use isograph_lsp::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};

pub(crate) type ResponseBody = Result<Value, ResponseError>;

pub(crate) struct LSPRequestDispatch<'state, TState> {
    client: ClientId,
    request: lsp_server::Request,
    state: &'state TState,
}

impl<'state, TState> LSPRequestDispatch<'state, TState> {
    pub(crate) fn new(incoming: LspRequest, state: &'state TState) -> Self {
        LSPRequestDispatch {
            client: incoming.client,
            request: incoming.request,
            state,
        }
    }

    /// Calls `handler` and returns `Break` when the request's method is
    /// `TRequest::METHOD`, and returns `Continue` otherwise. A chain of
    /// `on_request_sync(...)?` calls therefore runs the first matching handler.
    pub(crate) fn on_request_sync<TRequest: Request>(
        self,
        handler: impl FnOnce(&TState, ClientId, TRequest::Params) -> LSPRuntimeResult<TRequest::Result>,
    ) -> ControlFlow<ResponseBody, Self> {
        if self.request.method != TRequest::METHOD {
            return ControlFlow::Continue(self);
        }
        ControlFlow::Break(
            request_params::<TRequest>(self.request.params).and_then(|params| {
                handler_body::<TRequest>(handler(self.state, self.client, params))
            }),
        )
    }

    pub(crate) fn request(self) -> lsp_server::Request {
        self.request
    }
}

pub(crate) fn runtime_error_body(error: LSPRuntimeError) -> ResponseBody {
    match error {
        LSPRuntimeError::ExpectedError => Value::Null.wrap_ok(),
        LSPRuntimeError::RequestFailed(message) => ResponseError {
            code: ErrorCode::RequestFailed as i32,
            message,
            data: None,
        }
        .wrap_err(),
        LSPRuntimeError::UnexpectedError(message) => ResponseError {
            code: ErrorCode::UnknownErrorCode as i32,
            message,
            data: None,
        }
        .wrap_err(),
    }
}

pub(crate) fn request_params<TRequest: Request>(
    params: Value,
) -> Result<TRequest::Params, ResponseError> {
    serde_json::from_value(params).map_err(|error| {
        InvalidParams {
            method: TRequest::METHOD,
            error,
        }
        .response_error()
    })
}

#[derive(Debug, thiserror::Error)]
#[error("invalid params for `{method}`: {error}")]
struct InvalidParams {
    method: &'static str,
    error: serde_json::Error,
}

impl InvalidParams {
    fn response_error(self) -> ResponseError {
        ResponseError {
            code: ErrorCode::InvalidParams as i32,
            message: self.to_string(),
            data: None,
        }
    }
}

fn handler_body<TRequest: Request>(result: LSPRuntimeResult<TRequest::Result>) -> ResponseBody {
    result
        .and_then(|result| response_value::<TRequest>(result.reference()))
        .map_or_else(runtime_error_body, Value::wrap_ok)
}

pub(crate) fn response_value<TRequest: Request>(
    result: &TRequest::Result,
) -> LSPRuntimeResult<Value> {
    serde_json::to_value(result).map_err(|error| {
        LSPRuntimeError::UnexpectedError(format!(
            "could not serialize the `{}` response: {error}",
            TRequest::METHOD
        ))
    })
}

#[cfg(test)]
mod test {
    use std::{
        ops::ControlFlow,
        str::FromStr,
        sync::atomic::{AtomicI32, Ordering},
    };

    use lsp_types::{
        Position, TextDocumentIdentifier, TextDocumentPositionParams, Uri,
        request::{GotoDefinition, HoverRequest, Request},
    };

    use prelude::Postfix;

    use super::LSPRequestDispatch;
    use crate::event::LspRequest;
    use isograph_compiler::ClientId;
    use isograph_lsp::lsp_runtime_error::LSPRuntimeResult;

    #[test]
    fn calls_first_matching_request_handler() {
        let state: AtomicI32 = AtomicI32::new(0);
        let dispatch = LSPRequestDispatch::new(
            LspRequest {
                client: ClientId(1),
                request: lsp_server::Request {
                    id: "id".to_string().to(),
                    method: "textDocument/definition".to_string(),
                    params: serde_json::to_value(TextDocumentPositionParams {
                        text_document: TextDocumentIdentifier {
                            uri: Uri::from_str("https://example.net")
                                .expect("the literal is a valid URI"),
                        },
                        position: Position {
                            line: 0,
                            character: 0,
                        },
                    })
                    .expect("TextDocumentPositionParams serializes to JSON"),
                },
            },
            &state,
        );
        let dispatch = || {
            dispatch
                .on_request_sync::<HoverRequest>(hover_handler)?
                .on_request_sync::<GotoDefinition>(goto_definition_handler)?;
            ControlFlow::Continue(())
        };
        let result = dispatch();
        assert!(result.is_break());
        assert_eq!(state.load(Ordering::Relaxed), 2);
    }

    fn hover_handler(
        state: &AtomicI32,
        _client: ClientId,
        _params: <HoverRequest as Request>::Params,
    ) -> LSPRuntimeResult<<HoverRequest as Request>::Result> {
        state.store(1, Ordering::Relaxed);

        None.wrap_ok()
    }

    fn goto_definition_handler(
        state: &AtomicI32,
        _client: ClientId,
        _params: <GotoDefinition as Request>::Params,
    ) -> LSPRuntimeResult<<GotoDefinition as Request>::Result> {
        state.store(2, Ordering::Relaxed);

        None.wrap_ok()
    }
}
