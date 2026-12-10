use beans_core::location::Location;
use beans_platform_jvm::{query, virtual_file};

use crate::Engine;

impl Engine {
    /// Serves generated text for an indexed resource. Ordinary source uses the client document.
    pub fn feature_text_document_content(
        &self,
        location: &Location,
    ) -> Result<Option<String>, String> {
        let connection = self.open_connection()?;
        let Some(class) = query::class(location, &connection)? else {
            return Ok(None);
        };
        Ok(virtual_file::generate(&class).map(|document| document.into_text()))
    }
}
