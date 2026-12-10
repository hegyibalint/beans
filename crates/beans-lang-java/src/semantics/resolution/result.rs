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
        /// The parameter's own declaration node.
        node_index: NodeIndex,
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

    /// The type declaring this parameter, when the candidate is one.
    pub fn declaring_type(&self, file: &File) -> Option<NodeIndex> {
        let Self::TypeParameter { node_index, .. } = self else {
            return None;
        };
        file.node(*node_index)?.parent()
    }

    /// The admission route, for candidates that are admitted through an artifact.
    pub fn via(&self) -> Option<&Location> {
        match self {
            Self::Declaration { via, .. } => via.as_ref(),
            Self::TypeParameter { .. } | Self::Jvm { .. } => None,
        }
    }

    pub fn type_parameter<'a>(&self, file: &'a File) -> Option<&'a TypeParameter> {
        let Self::TypeParameter { node_index, .. } = self else {
            return None;
        };
        file.node(*node_index)?.kind().as_type_parameter()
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
    use beans_core::location::ResourcePath;

    #[test]
    fn candidates_expose_the_location_of_their_declaration_or_class() {
        let source = Location::from_file_path("/source");
        let node_index = NodeIndex::new(1);
        let declaration = TypeCandidate::Declaration {
            source: source.clone(),
            node_index,
            via: None,
        };
        let parameter = TypeCandidate::TypeParameter {
            source: source.clone(),
            node_index,
        };
        let binary = Location::Filesystem(ResourcePath::new("/artifact").member("p/Example.class"));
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
        let source = Location::from_file_path("/source");
        let node_index = NodeIndex::new(1);

        assert_eq!(
            TypeCandidate::Declaration {
                source: source.clone(),
                node_index,
                via: Some(Location::from_file_path("/artifact")),
            }
            .via(),
            Some(&Location::from_file_path("/artifact"))
        );
        assert_eq!(
            TypeCandidate::TypeParameter {
                source: source.clone(),
                node_index,
            }
            .via(),
            None
        );
        assert_eq!(TypeCandidate::Jvm { location: source }.via(), None);
    }

    #[test]
    fn identical_candidates_do_not_manufacture_ambiguity() {
        let candidate = TypeCandidate::Jvm {
            location: Location::from_file_path("/artifact"),
        };
        assert_eq!(
            classify_candidates([candidate.clone(), candidate.clone()].into_iter()),
            Ok(Some(candidate)),
        );
    }

    #[test]
    fn routes_to_one_declaration_remain_distinct_candidates() {
        let source = Location::from_file_path("/source");
        let node_index = NodeIndex::new(1);
        let direct = TypeCandidate::Declaration {
            source: source.clone(),
            node_index,
            via: None,
        };
        let through_artifact = TypeCandidate::Declaration {
            source,
            node_index,
            via: Some(Location::from_file_path("/artifact")),
        };

        assert_eq!(
            classify_candidates([direct.clone(), through_artifact.clone()].into_iter()),
            Err(ResolutionFailure::Ambiguous(vec![direct, through_artifact]))
        );
    }
}
