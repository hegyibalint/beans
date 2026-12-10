use beans_core::{
    features::{DefinitionProvider, HoverProvider},
    location::BEANS_SCHEME,
};
use lsp_server::{ErrorCode, Request, Response};
use lsp_types::{
    GotoDefinitionParams, HoverParams, InitializeParams, InitializeResult, OneOf,
    SemanticTokenType, SemanticTokensFullOptions, SemanticTokensLegend, SemanticTokensOptions,
    SemanticTokensParams, ServerCapabilities, ServerInfo, TextDocumentSyncKind,
    TextDocumentSyncOptions,
    request::{GotoDefinition, HoverRequest, Request as _},
};

use super::{Lifecycle, Server, document_content};
use crate::features::Features;

impl Server {
    pub(super) fn respond(&mut self, request: Request) -> Response {
        let error = match (&self.lifecycle, request.method.as_str()) {
            (Lifecycle::Uninitialized, "initialize") => {
                match serde_json::from_value::<InitializeParams>(request.params) {
                    Ok(params) => {
                        let features = match Features::initialize(&params) {
                            Ok(features) => features,
                            Err(error) => {
                                log::error!("Initialization failed: {error}");
                                return Response::new_err(
                                    request.id,
                                    ErrorCode::RequestFailed as i32,
                                    error,
                                );
                            }
                        };
                        self.features = Some(features);
                        self.lifecycle = Lifecycle::Running;
                        let result = InitializeResult {
                            capabilities: ServerCapabilities {
                                #[cfg(feature = "sidecar")]
                                execute_command_provider: Some(lsp_types::ExecuteCommandOptions {
                                    commands: vec![super::commands::IMPORT_GRADLE.into()],
                                    ..Default::default()
                                }),
                                definition_provider: Some(OneOf::Left(true)),
                                hover_provider: Some(true.into()),
                                semantic_tokens_provider: Some(
                                    SemanticTokensOptions {
                                        legend: SemanticTokensLegend {
                                            token_types: vec![SemanticTokenType::TYPE],
                                            token_modifiers: Vec::new(),
                                        },
                                        full: Some(SemanticTokensFullOptions::Bool(true)),
                                        ..SemanticTokensOptions::default()
                                    }
                                    .into(),
                                ),
                                text_document_sync: Some(
                                    TextDocumentSyncOptions {
                                        open_close: Some(true),
                                        change: Some(TextDocumentSyncKind::FULL),
                                        ..TextDocumentSyncOptions::default()
                                    }
                                    .into(),
                                ),
                                ..ServerCapabilities::default()
                            },
                            server_info: Some(ServerInfo {
                                name: "beans".into(),
                                version: Some(env!("CARGO_PKG_VERSION").into()),
                            }),
                        };
                        // lsp-types 0.97 does not model the LSP 3.18 capability.
                        let mut result = serde_json::json!(result);
                        result["capabilities"]["workspace"]["textDocumentContent"] =
                            serde_json::json!({ "schemes": [BEANS_SCHEME] });
                        return Response::new_ok(request.id, result);
                    }
                    Err(error) => {
                        return Response::new_err(
                            request.id,
                            ErrorCode::InvalidParams as i32,
                            error.to_string(),
                        );
                    }
                }
            }
            (Lifecycle::Uninitialized, _) => {
                (ErrorCode::ServerNotInitialized, "server is not initialized")
            }
            // LSP #shutdown requires InvalidRequest for all subsequent requests.
            (Lifecycle::Shutdown, _) => (ErrorCode::InvalidRequest, "server has shut down"),
            (Lifecycle::Running, "initialize") => {
                (ErrorCode::InvalidRequest, "server is already initialized")
            }
            (Lifecycle::Running, "shutdown") => {
                self.lifecycle = Lifecycle::Shutdown;
                return Response::new_ok(request.id, ());
            }
            (Lifecycle::Running, GotoDefinition::METHOD) => {
                return match serde_json::from_value::<GotoDefinitionParams>(request.params) {
                    Ok(params) => match self
                        .features
                        .as_ref()
                        .unwrap()
                        .goto_definition(&(), &params)
                    {
                        Ok(result) => Response::new_ok(request.id, result),
                        Err(error) => {
                            Response::new_err(request.id, ErrorCode::RequestFailed as i32, error)
                        }
                    },
                    Err(error) => Response::new_err(
                        request.id,
                        ErrorCode::InvalidParams as i32,
                        error.to_string(),
                    ),
                };
            }
            (Lifecycle::Running, HoverRequest::METHOD) => {
                return match serde_json::from_value::<HoverParams>(request.params) {
                    Ok(params) => match self.features.as_ref().unwrap().hover(&(), &params) {
                        Ok(result) => Response::new_ok(request.id, result),
                        Err(error) => {
                            Response::new_err(request.id, ErrorCode::RequestFailed as i32, error)
                        }
                    },
                    Err(error) => Response::new_err(
                        request.id,
                        ErrorCode::InvalidParams as i32,
                        error.to_string(),
                    ),
                };
            }
            (Lifecycle::Running, "textDocument/semanticTokens/full") => {
                return match serde_json::from_value::<SemanticTokensParams>(request.params) {
                    Ok(params) => match self.features.as_ref().unwrap().semantic_tokens(&params) {
                        Ok(result) => Response::new_ok(request.id, result),
                        Err(error) => {
                            Response::new_err(request.id, ErrorCode::RequestFailed as i32, error)
                        }
                    },
                    Err(error) => Response::new_err(
                        request.id,
                        ErrorCode::InvalidParams as i32,
                        error.to_string(),
                    ),
                };
            }
            (Lifecycle::Running, document_content::METHOD) => {
                return self.text_document_content(request);
            }
            (Lifecycle::Running, _) => (ErrorCode::MethodNotFound, "unsupported method"),
        };
        Response::new_err(request.id, error.0 as i32, error.1.into())
    }
}
