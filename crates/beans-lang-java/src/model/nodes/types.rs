use beans_core::ranges::Spanned;
use serde::{Deserialize, Serialize};

use crate::model::references::{self, TypeRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccessLevel {
    Public,
    Protected,
    Private,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Class,
    Enum,
    Record,
    Interface,
    AnnotationInterface,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Modifier {
    Abstract,
    Static,
    Final,
    Sealed,
    NonSealed,
    Strictfp,
}

/// Represents a single type parameter used in a type declaration.
/// For example, `<A extends org.foo.Bar<String>>`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeParameter {
    /// The name of the placeholder.
    /// Often used ones are `T`, `A`, etc...
    pub name: Spanned<String>,
    /// What bounds the `name` abides to
    pub bounds: Vec<references::TypeBound>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDeclaration {
    pub name: Option<Spanned<String>>,
    pub kind: Kind,
    pub declared_superclass: Option<Spanned<TypeRef>>,
    pub declared_superinterfaces: Vec<Spanned<TypeRef>>,

    /// Plural, as nobody stops somebody writing `public public private class A`
    /// By storing multiple ones, we can diagnose and fix these cases
    pub access: Vec<AccessLevel>,
    /// Plural, as nobody stops somebody writing `abstract abstract final class A`
    /// By storing multiple ones, we can diagnose and fix these cases
    pub modifiers: Vec<Modifier>,
}

impl TypeDeclaration {
    pub fn name(&self) -> Option<&str> {
        self.name.as_ref().map(|name| name.value().as_str())
    }

    pub fn new(kind: Kind) -> Self {
        Self {
            name: None,
            kind,
            declared_superclass: None,
            declared_superinterfaces: Vec::new(),
            access: Vec::new(),
            modifiers: Vec::new(),
        }
    }
}
