use beans_core::{
    features::{DefinitionProvider, DefinitionRequest, DefinitionTarget, NavigationResult},
    location::Location,
    location_match::LocationMatcher,
    ranges::ByteRange,
    source::SourceSpan,
};
use beans_platform_jvm::{query as jvm_query, virtual_file};
use rusqlite::Connection;

use crate::{
    engine::JavaLanguage,
    model::{
        File,
        nodes::{NodeIndex, NodeKind},
        references::TypeRef,
        type_references::find_in_reference,
    },
    query,
    semantics::{
        DeclarationHandle,
        resolution::{Context, ResolutionFailure, TypeCandidate, resolve},
    },
};

use super::JavaFeatureContext;

impl<'request>
    DefinitionProvider<JavaFeatureContext<'_>, DefinitionRequest<'request>, NavigationResult>
    for JavaLanguage
{
    /// Finds a type definition at a Java source position using the visible Java and JVM types.
    fn goto_definition(
        &self,
        context: &JavaFeatureContext<'_>,
        request: &DefinitionRequest<'request>,
    ) -> Result<Option<NavigationResult>, String> {
        let source = request.source;
        let offset = request.offset;
        let Some(file) = query::file(source, context.connection)? else {
            return Ok(None);
        };
        if let Some(range) = type_parameter_declaration_at(&file, offset) {
            return Ok(Some(NavigationResult {
                origin_range: range,
                target: DefinitionTarget::Source(SourceSpan::new(source.clone(), range)),
            }));
        }
        let Some((origin_range, candidate)) = resolve_field_type_at(
            &file,
            source,
            offset,
            context.location_matcher,
            context.connection,
        ) else {
            return Ok(None);
        };
        let candidate = match candidate {
            Ok(candidate) => candidate,
            Err(ResolutionFailure::Query(error)) => return Err(error),
            Err(_) => return Ok(None),
        };
        let target = match candidate {
            TypeCandidate::Declaration {
                source, node_index, ..
            } => {
                let handle = DeclarationHandle::new(source.clone(), node_index);
                query::declaration(&handle, context.connection)?
                    .and_then(|declaration| declaration.name)
                    .map(|name| DefinitionTarget::Source(SourceSpan::new(source, name.range())))
            }
            TypeCandidate::TypeParameter { source, node_index } => {
                type_parameter_name(&source, node_index, context.connection)?
                    .map(|range| DefinitionTarget::Source(SourceSpan::new(source, range)))
            }
            TypeCandidate::Jvm { location } => {
                let Some(class) = jvm_query::class(&location, context.connection)? else {
                    return Ok(None);
                };
                virtual_file::generate(&class).map(|document| DefinitionTarget::Rendered {
                    selection: SourceSpan::new(location, document.class.name),
                    declaration: document.class.declaration,
                    text: document.into_text(),
                })
            }
        };
        Ok(target.map(|target| NavigationResult {
            origin_range,
            target,
        }))
    }
}

/// The name range of a type parameter, read from the model owning its declaration.
fn type_parameter_name(
    source: &Location,
    node_index: NodeIndex,
    connection: &Connection,
) -> Result<Option<ByteRange>, String> {
    Ok(query::file(source, connection)?.and_then(|file| {
        let parameter = file.node(node_index)?.kind().as_type_parameter()?;
        Some(parameter.name.range())
    }))
}

/// A type parameter declaration already identifies its own definition (JLS §4.4).
fn type_parameter_declaration_at(file: &File, offset: usize) -> Option<ByteRange> {
    file.iter_nodes()
        .filter_map(|entry| entry.node.kind().as_type_parameter())
        .map(|parameter| parameter.name.range())
        .find(|range| range.contains(offset) || range.end() == offset)
}

/// A missing occurrence is distinct from an occurrence whose name fails resolution.
pub(super) fn resolve_field_type_at(
    file: &File,
    source: &Location,
    offset: usize,
    location_matcher: Option<&LocationMatcher<'_>>,
    connection: &Connection,
) -> Option<(ByteRange, Result<TypeCandidate, ResolutionFailure>)> {
    // JLS §8.3: a field declares a type separately from its variable name.
    let (index, prefix, origin_range) = file.iter_nodes().find_map(|entry| {
        let NodeKind::Field(field) = entry.node.kind() else {
            return None;
        };
        let reference = &field.declared_type;
        let (prefix, origin_range) = if let Some(occurrence) = find_in_reference(reference, offset)
        {
            let mut selected_reference = occurrence.reference;
            while let TypeRef::Array { element, .. } = selected_reference {
                selected_reference = element.value();
            }
            let TypeRef::Named { segments } = selected_reference else {
                return None;
            };
            let selected = segments
                .iter()
                .position(|segment| segment.range() == occurrence.range)?;
            // JLS §6.5.5.2: resolve through this component, not a later member type.
            (
                TypeRef::Named {
                    segments: segments[..=selected].to_vec(),
                },
                occurrence.range,
            )
        } else {
            // A request just after a raw final name can still select it. Dots
            // between components are not part of either occurrence.
            let TypeRef::Named { segments } = reference.value() else {
                return None;
            };
            let last = segments.last()?;
            if !last.value().bounds.is_empty() || last.range().end() != offset {
                return None;
            }
            (
                TypeRef::Named {
                    segments: segments.clone(),
                },
                last.range(),
            )
        };
        Some((entry.index, prefix, origin_range))
    })?;

    let ctx = Context::new(file, source, index, &prefix)
        .with_connection(connection)
        .with_location_matcher(location_matcher);
    Some((origin_range, resolve(&ctx)))
}
