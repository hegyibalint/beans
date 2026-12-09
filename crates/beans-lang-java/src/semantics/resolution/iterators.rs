use crate::model::{nodes::NodeIndex, references::TypeRef};

use super::{Context, TypeCandidate};

pub(super) fn iter_enclosing_types<'ctx>(
    ctx: &'ctx Context<'_>,
) -> impl Iterator<Item = TypeCandidate> + 'ctx {
    ctx.file
        .iter_ancestors(ctx.node_index)
        .filter_map(move |entry| local_type_candidate(ctx, entry.index))
}

pub(super) fn iter_direct_supertype_refs<'ctx>(
    ctx: &'ctx Context<'_>,
    owner: &TypeCandidate,
) -> impl Iterator<Item = &'ctx TypeRef> + 'ctx {
    local_declaration_index(ctx, owner)
        .and_then(|owner| ctx.file.node(owner))
        .and_then(|node| node.kind().as_type())
        .into_iter()
        .flat_map(|declaration| {
            declaration
                .declared_superclass
                .iter()
                .chain(&declaration.declared_superinterfaces)
                .map(|reference| reference.value())
        })
}

pub(super) fn iter_type_parameters(
    ctx: &Context<'_>,
    owner: &TypeCandidate,
) -> impl Iterator<Item = TypeCandidate> {
    let Some(owner) = local_declaration_index(ctx, owner) else {
        return Vec::new().into_iter();
    };
    let Some(declaration) = ctx.file.node(owner).and_then(|node| node.kind().as_type()) else {
        return Vec::new().into_iter();
    };

    let count = declaration.type_parameters.len();
    let source = ctx.source.clone();
    (0..count)
        .map(|index| TypeCandidate::TypeParameter {
            source: source.clone(),
            node_index: owner,
            index,
        })
        .collect::<Vec<_>>()
        .into_iter()
}

pub(super) fn iter_types_below<'ctx>(
    ctx: &'ctx Context<'_>,
    parent: NodeIndex,
) -> impl Iterator<Item = TypeCandidate> + 'ctx {
    ctx.file
        .iter_children(parent)
        .filter_map(move |entry| local_type_candidate(ctx, entry.index))
}

pub(super) fn iter_declared_member_types<'ctx>(
    ctx: &'ctx Context<'_>,
    owner: &TypeCandidate,
) -> impl Iterator<Item = TypeCandidate> + 'ctx {
    local_declaration_index(ctx, owner)
        .into_iter()
        .flat_map(move |owner| iter_types_below(ctx, owner))
}

/// The owner's node, when the candidate is a declaration in the requesting file.
pub(super) fn local_declaration_index(
    ctx: &Context<'_>,
    candidate: &TypeCandidate,
) -> Option<NodeIndex> {
    let TypeCandidate::Declaration {
        source, node_index, ..
    } = candidate
    else {
        return None;
    };
    (source == ctx.source).then_some(*node_index)
}

pub(super) fn local_type_candidate(ctx: &Context<'_>, index: NodeIndex) -> Option<TypeCandidate> {
    // Unnamed types can own lexical scopes but cannot be selected by a type name.
    ctx.file.node(index)?.kind().as_type()?;
    Some(TypeCandidate::Declaration {
        source: ctx.source.clone(),
        node_index: index,
        via: None,
    })
}
