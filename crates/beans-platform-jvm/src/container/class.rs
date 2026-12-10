use std::io::{Read, Seek};

use beans_core::location::ResourcePath;

use crate::ProcessedResource;

pub fn process(
    id: &ResourcePath,
    mut reader: impl Read + Seek,
) -> Result<Option<ProcessedResource>, String> {
    if super::magic(&mut reader).map_err(|error| format!("{id:?}: {error}"))?
        != Some([0xCA, 0xFE, 0xBA, 0xBE])
    {
        return Ok(None);
    }

    let entry = crate::parser::parse(reader)
        .and_then(|class| class.ok_or_else(|| "invalid class magic".into()))
        .map(|class| (id.clone().into(), class))
        .map_err(|error| (id.clone().into(), error));
    Ok(Some(super::collect(id, Ok(std::iter::once(entry)))))
}
