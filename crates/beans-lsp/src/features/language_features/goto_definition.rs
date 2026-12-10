use beans_core::features::{DefinitionProvider, DefinitionRequest, DefinitionTarget};
use lsp_types::{GotoDefinitionParams, GotoDefinitionResponse, LocationLink};

use super::super::{
    Features,
    source_locations::{resource_for_uri, to_lsp_location},
};
use crate::coordinates::{to_byte_offset, to_lsp_range};

impl DefinitionProvider<(), GotoDefinitionParams, GotoDefinitionResponse> for Features {
    fn goto_definition(
        &self,
        _context: &(),
        params: &GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>, String> {
        let position = &params.text_document_position_params;
        let Some(document) = self.open_documents.get(position.text_document.uri.as_str()) else {
            return Ok(None);
        };
        let Some(offset) = to_byte_offset(&document.text, position.position) else {
            return Ok(None);
        };
        let source = resource_for_uri(&document.uri);
        let Some(definition) = self.engine.feature_goto_definition(&DefinitionRequest {
            source: &source,
            offset,
        })?
        else {
            return Ok(None);
        };
        // Use the source text or the rendered text that the target spans describe.
        let (location, target_range) = match &definition.target {
            DefinitionTarget::Source(span) => {
                let Some((uri, text)) = self.source_document(&span.resource) else {
                    return Ok(None);
                };
                let Some(location) = to_lsp_location(span, uri, &text) else {
                    return Ok(None);
                };
                let range = location.range;
                (location, range)
            }
            DefinitionTarget::Rendered {
                selection,
                declaration,
                text,
            } => {
                let uri = selection.resource.to_uri()?;
                let uri = uri
                    .parse()
                    .map_err(|error| format!("invalid target URI: {error}"))?;
                let Some(location) = to_lsp_location(selection, uri, text) else {
                    return Ok(None);
                };
                let Some(range) = to_lsp_range(text, *declaration) else {
                    return Ok(None);
                };
                (location, range)
            }
        };
        // LSP 3.17 #textDocument_definition: links require client support.
        let link_support = self
            .client_capabilities
            .text_document
            .as_ref()
            .and_then(|documents| documents.definition.as_ref())
            .and_then(|definition| definition.link_support)
            .unwrap_or(false);
        if !link_support {
            return Ok(Some(GotoDefinitionResponse::Scalar(location)));
        }

        let origin_selection_range = to_lsp_range(&document.text, definition.origin_range);
        Ok(Some(GotoDefinitionResponse::Link(vec![LocationLink {
            origin_selection_range,
            target_uri: location.uri,
            target_range,
            target_selection_range: location.range,
        }])))
    }
}
