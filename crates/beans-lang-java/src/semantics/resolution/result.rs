use crate::model::{
    File,
    nodes::{NodeIndex, types::TypeParameter},
};
use beans_core::location::Location;

/// A definition a type name resolves to, together with how the requester may reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeCandidate {
    /// A type declaration in a source file.
    Declaration {
        source: Location,
        node_index: NodeIndex,
        /// The artifact admitting access, not necessarily where the declaration was read.
        /// `None` means no intermediate artifact was needed.
        via: Option<Location>,
    },
    /// A type parameter of a type enclosing the occurrence (JLS §6.3).
    TypeParameter {
        source: Location,
        /// The declaring type, whose `type_parameters` holds this one.
        node_index: NodeIndex,
        /// Position in the declaring type's `type_parameters`, not in the file's nodes.
        index: usize,
    },
    /// A class known only through its compiled form.
    Jvm { location: Location },
}

impl TypeCandidate {
    /// The indexed entity's location, independent of its admission route.
    pub fn location(&self) -> &Location {
        match self {
            Self::Declaration { source, .. } | Self::TypeParameter { source, .. } => source,
            Self::Jvm { location } => location,
        }
    }

    /// The node owning this definition in its source model.
    pub fn source_index(&self) -> Option<NodeIndex> {
        match self {
            Self::Declaration { node_index, .. } | Self::TypeParameter { node_index, .. } => {
                Some(*node_index)
            }
            Self::Jvm { .. } => None,
        }
    }

    /// The admission route, for candidates that are admitted through an artifact.
    pub fn via(&self) -> Option<&Location> {
        match self {
            Self::Declaration { via, .. } => via.as_ref(),
            Self::TypeParameter { .. } | Self::Jvm { .. } => None,
        }
    }

    pub fn type_parameter<'a>(&self, file: &'a File) -> Option<&'a TypeParameter> {
        let Self::TypeParameter {
            node_index, index, ..
        } = self
        else {
            return None;
        };
        file.node(*node_index)?
            .kind()
            .as_type()?
            .type_parameters
            .get(*index)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionFailure {
    Query(String),
    NotFound,
    Partial,
    InvalidTypeRef,
    Ambiguous(Vec<TypeCandidate>),
    /// The candidate is always a `TypeCandidate::TypeParameter`.
    IllegalTypeParameterUse(TypeCandidate),
    /// The candidate is always a `TypeCandidate::TypeParameter`.
    CircularTypeParameterBound(TypeCandidate),
}

pub(crate) fn classify_candidates(
    candidates: impl Iterator<Item = TypeCandidate>,
) -> Result<Option<TypeCandidate>, ResolutionFailure> {
    let mut distinct = Vec::new();
    for candidate in candidates {
        push_unique_candidate(&mut distinct, candidate);
    }
    match distinct.len() {
        0 => Ok(None),
        1 => Ok(distinct.pop()),
        _ => Err(ResolutionFailure::Ambiguous(distinct)),
    }
}

pub(crate) fn push_unique_candidate(candidates: &mut Vec<TypeCandidate>, candidate: TypeCandidate) {
    if !candidates.contains(&candidate) {
        candidates.push(candidate);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use beans_core::location::LocationEntry;

    #[test]
    fn candidates_expose_the_location_of_their_declaration_or_class() {
        let source = Location::file("/source");
        let node_index = NodeIndex::new(1);
        let declaration = TypeCandidate::Declaration {
            source: source.clone(),
            node_index,
            via: None,
        };
        let parameter = TypeCandidate::TypeParameter {
            source: source.clone(),
            node_index,
            index: 0,
        };
        let binary =
            Location::file("/artifact").entry(LocationEntry::Container("p/Example.class".into()));
        let class = TypeCandidate::Jvm {
            location: binary.clone(),
        };

        for (candidate, expected) in [
            (&declaration, &source),
            (&parameter, &source),
            (&class, &binary),
        ] {
            assert_eq!(candidate.location(), expected);
        }
    }

    #[test]
    fn only_declarations_carry_an_admission_route() {
        let source = Location::file("/source");
        let node_index = NodeIndex::new(1);

        assert_eq!(
            TypeCandidate::Declaration {
                source: source.clone(),
                node_index,
                via: Some(Location::file("/artifact")),
            }
            .via(),
            Some(&Location::file("/artifact"))
        );
        assert_eq!(
            TypeCandidate::TypeParameter {
                source: source.clone(),
                node_index,
                index: 0,
            }
            .via(),
            None
        );
        assert_eq!(TypeCandidate::Jvm { location: source }.via(), None);
    }

    #[test]
    fn identical_candidates_do_not_manufacture_ambiguity() {
        let candidate = TypeCandidate::Jvm {
            location: Location::file("/artifact"),
        };
        assert_eq!(
            classify_candidates([candidate.clone(), candidate.clone()].into_iter()),
            Ok(Some(candidate)),
        );
    }

    #[test]
    fn routes_to_one_declaration_remain_distinct_candidates() {
        let source = Location::file("/source");
        let node_index = NodeIndex::new(1);
        let direct = TypeCandidate::Declaration {
            source: source.clone(),
            node_index,
            via: None,
        };
        let through_artifact = TypeCandidate::Declaration {
            source,
            node_index,
            via: Some(Location::file("/artifact")),
        };

        assert_eq!(
            classify_candidates([direct.clone(), through_artifact.clone()].into_iter()),
            Err(ResolutionFailure::Ambiguous(vec![direct, through_artifact]))
        );
    }
}
