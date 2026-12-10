use std::{borrow::Cow, fs};

use beans_core::{location::Location, source::SourceSpan};
use lsp_types::{Location as LspLocation, Uri};
use url::Url;

use super::Features;
use crate::coordinates::to_lsp_range;

impl Features {
    /// Finds the URI and text for a source location, preferring the open buffer
    /// over the workspace snapshot. Only standalone files can fall back to disk.
    pub(super) fn source_document(&self, resource: &Location) -> Option<(Uri, Cow<'_, str>)> {
        let standalone_path = match resource {
            Location::Filesystem(path) if path.members().is_empty() => Some(path.root()),
            Location::Filesystem(_) => return None,
            Location::Virtual(_) => None,
        };
        let document = self
            .open_documents
            .values()
            .chain(self.workspace_documents.values())
            .find(|document| resource_for_uri(&document.uri) == *resource);
        if let Some(document) = document {
            return Some((document.uri.clone(), Cow::Borrowed(&document.text)));
        }

        let path = standalone_path?;
        let uri = Url::from_file_path(path).ok()?.as_str().parse().ok()?;
        Some((uri, Cow::Owned(fs::read_to_string(path).ok()?)))
    }
}

/// Builds an LSP location from an already chosen URI and a Beans source span.
/// The supplied text must be the same text the span's byte range was measured against.
pub(super) fn to_lsp_location(span: &SourceSpan, uri: Uri, text: &str) -> Option<LspLocation> {
    Some(LspLocation::new(uri, to_lsp_range(text, span.range)?))
}

pub(super) fn resource_for_uri(uri: &Uri) -> Location {
    if let Some(path) = Url::parse(uri.as_str())
        .ok()
        .filter(|uri| uri.scheme() == "file")
        .and_then(|uri| uri.to_file_path().ok())
    {
        return Location::from_file_path(path);
    }
    Location::from_virtual_uri(uri.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_uris_become_file_resources() {
        let uri = "file:///src/My%20Type.java".parse().unwrap();
        assert_eq!(
            resource_for_uri(&uri),
            Location::from_file_path("/src/My Type.java")
        );
    }

    #[test]
    fn virtual_uris_keep_the_clients_spelling() {
        let uri: Uri = "BEANS-jvm:///library/Use.class".parse().unwrap();
        assert_eq!(
            resource_for_uri(&uri),
            Location::from_virtual_uri(uri.as_str())
        );
    }
}
