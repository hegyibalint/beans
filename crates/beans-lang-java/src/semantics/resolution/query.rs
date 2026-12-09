use beans_core::names::Name;
use beans_platform_jvm::query as jvm;
use rusqlite::Connection;

use crate::query as java;

use super::TypeCandidate;

pub fn find_types(name: &Name, connection: &Connection) -> Result<Vec<TypeCandidate>, String> {
    let mut candidates = Vec::new();
    for handle in java::find_type(name, connection)? {
        candidates.push(TypeCandidate::Declaration {
            source: handle.source().clone(),
            node_index: handle.node_index(),
            via: None,
        });
    }

    // JVMS §4.2.1: internal names use '/'; canonical member-name conversion is not wired.
    let binary_name = name.as_slice().join("/");
    for location in jvm::find_classes(&binary_name, connection)? {
        candidates.push(TypeCandidate::Jvm { location });
    }
    Ok(candidates)
}
