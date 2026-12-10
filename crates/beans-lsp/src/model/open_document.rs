use lsp_types::{TextDocumentItem, Uri};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenDocument {
    pub uri: Uri,
    pub language_id: String,
    pub version: i32,
    pub text: String,
}

impl OpenDocument {
    pub fn new(uri: Uri, language_id: String, version: i32, text: String) -> Self {
        Self {
            uri,
            language_id,
            version,
            text,
        }
    }
}

impl From<TextDocumentItem> for OpenDocument {
    fn from(document: TextDocumentItem) -> Self {
        Self::new(
            document.uri,
            document.language_id,
            document.version,
            document.text,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_document_items_become_open_documents() {
        let item = TextDocumentItem::new(
            "file:///Example.java".parse().unwrap(),
            "java".into(),
            7,
            "class Example {}".into(),
        );

        let document = OpenDocument::from(item);

        assert_eq!(document.uri.as_str(), "file:///Example.java");
        assert_eq!(document.language_id, "java");
        assert_eq!(document.version, 7);
        assert_eq!(document.text, "class Example {}");
    }
}
