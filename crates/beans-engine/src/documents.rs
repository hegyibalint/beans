use std::path::Path;

use beans_core::location::Location;
use beans_lang_java::storage;
use rusqlite::TransactionBehavior;

use crate::Engine;

impl Engine {
    pub fn accept(&self, path: &Path) -> bool {
        self.java.accept(path)
    }

    pub fn process(&self, source: Location, contents: &str) -> Result<bool, String> {
        let Location::Filesystem(path) = &source else {
            return Ok(false);
        };
        if !path.members().is_empty() || !self.accept(path.root()) {
            return Ok(false);
        }
        self.process_document(source, "java", contents)
    }

    pub fn process_document(
        &self,
        source: Location,
        language_id: &str,
        contents: &str,
    ) -> Result<bool, String> {
        if language_id != "java" {
            return Ok(false);
        }
        let model = self.java.process(contents);
        let mut connection = self.open_connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        storage::store(&model, &source, contents, &transaction)?;
        transaction.commit().map_err(|error| error.to_string())?;
        Ok(true)
    }

    pub fn close_document(&self, source: Location) -> Result<bool, String> {
        let mut connection = self.open_connection()?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        let changed = storage::remove(&source, &transaction)?;
        transaction.commit().map_err(|error| error.to_string())?;
        Ok(changed)
    }
}
