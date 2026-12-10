use beans_core::location::Location;
use lsp_server::{ErrorCode, Request, Response};
use serde_json::json;

use super::Server;

pub(super) const METHOD: &str = "workspace/textDocumentContent";

impl Server {
    pub(super) fn text_document_content(&self, request: Request) -> Response {
        let Some(location @ Location::Filesystem(_)) = request
            .params
            .get("uri")
            .and_then(|uri| uri.as_str())
            .and_then(|uri| Location::from_uri(uri).ok())
        else {
            return Response::new_err(
                request.id,
                ErrorCode::InvalidParams as i32,
                "Expected params.uri to be a beans: document URI".into(),
            );
        };

        match self.features.as_ref().unwrap().text_document_content(&location) {
            Ok(Some(text)) => Response::new_ok(request.id, json!({ "text": text })),
            Ok(None) => Response::new_err(
                request.id,
                ErrorCode::RequestFailed as i32,
                "No indexed preview at this location. If JDK indexing is running, try again when it finishes.".into(),
            ),
            Err(error) => Response::new_err(request.id, ErrorCode::RequestFailed as i32, error),
        }
    }
}
