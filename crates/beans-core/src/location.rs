use std::path::{Path, PathBuf};

use fluent_uri::Uri;
use serde::{Deserialize, Serialize};

mod uri;

pub const BEANS_SCHEME: &str = "beans";

/// Identifies a resource, either by a path from the host filesystem or by a client-supplied key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Location {
    /// Describes how to reach _something_ on a filesystem.
    /// Its URI representation uses the `beans:` scheme.
    ///
    /// See [`ResourcePath`] for examples of what the path can express.
    Filesystem(ResourcePath),

    /// Opaque client-supplied key for in-memory unsaved editor buffer.
    Virtual(VirtualUri),
}

impl Location {
    /// Describes a filesystem path directly, without opening it.
    pub fn from_file_path(path: impl Into<PathBuf>) -> Self {
        ResourcePath::new(path).into()
    }

    /// Preserves a client-supplied virtual identity without normalizing it.
    pub fn from_virtual_uri(uri: impl Into<String>) -> Self {
        Self::Virtual(VirtualUri { uri: uri.into() })
    }

    /// Encodes a filesystem location as a `beans:` URI, or returns a client URI unchanged.
    pub fn to_uri(&self) -> Result<String, &'static str> {
        match self {
            Self::Filesystem(path) => path.to_uri(),
            Self::Virtual(uri) => {
                let scheme = uri_scheme(uri.as_str())?;
                if scheme.eq_ignore_ascii_case(BEANS_SCHEME) || scheme.eq_ignore_ascii_case("file")
                {
                    return Err("a virtual location cannot use a filesystem URI scheme");
                }
                Ok(uri.as_str().to_owned())
            }
        }
    }

    /// Decodes `beans:` as a filesystem location and preserves client virtual URIs.
    /// Callers must translate `file:` URIs to host paths before constructing a location.
    pub fn from_uri(uri: &str) -> Result<Self, &'static str> {
        let scheme = uri_scheme(uri)?;
        if scheme.eq_ignore_ascii_case(BEANS_SCHEME) {
            return ResourcePath::from_uri(uri).map(Self::Filesystem);
        }
        if scheme.eq_ignore_ascii_case("file") {
            return Err("convert a file URI to a host path before constructing a location");
        }
        Ok(Self::from_virtual_uri(uri))
    }

    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string(self)
    }

    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

impl From<ResourcePath> for Location {
    fn from(path: ResourcePath) -> Self {
        Self::Filesystem(path)
    }
}

/// A (possibly nested) host filesystem path.
///
/// ## Structure
///
/// Every path starts at a `root` and can have zero or more `members`.
/// Each member is resolved inside the container named by the previous step.
/// A member can itself name a container, so the address can describe nested archives.
///
/// ### Example
///
/// For a class inside a dependency JAR bundled in a Spring Boot application,
/// the structure looks like this (shown as TOML):
///
/// ```toml
/// root = "/work/app.jar"
/// members = [
///     "BOOT-INF/lib/api.jar",  # Select the dependency JAR inside app.jar.
///     "com/example/Foo.class", # Select the class inside api.jar.
/// ]
/// ```
///
/// ## String representation
///
/// [`Location::to_uri`] writes a filesystem address as a `beans:` URI:
///
/// | Resource                                    | URI                                                                |
/// | ------------------------------------------- | ------------------------------------------------------------------ |
/// | Standalone file (root only)                 | `beans:/work/Foo.java`                                             |
/// | Class in the outer JAR (one member)         | `beans:/work/app.jar!/BOOT-INF/classes/com/example/Foo.class`      |
/// | Class in a dependency JAR (two members)     | `beans:/work/app.jar!/BOOT-INF/lib/api.jar!/com/example/Foo.class` |
/// | Standalone file in a directory named `wow!` | `beans:/work/wow!!/Foo.java`                                       |
///
/// - `!/` enters a container.
/// - `!!` represents a literal bang.
/// - After assembling the address, apply URI path percent-encoding to the whole
///   address. The `!/` and `!!` sequences stay readable; for example, `My File.java`
///   becomes `My%20File.java`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ResourcePath {
    root: PathBuf,
    members: Vec<String>,
}

impl ResourcePath {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            members: Vec::new(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn members(&self) -> &[String] {
        &self.members
    }

    pub fn member(mut self, name: impl Into<String>) -> Self {
        self.members.push(name.into());
        self
    }
}

/// The original spelling of a client-owned virtual URI.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VirtualUri {
    uri: String,
}

impl VirtualUri {
    pub fn as_str(&self) -> &str {
        &self.uri
    }
}

fn uri_scheme(uri: &str) -> Result<&str, &'static str> {
    Uri::parse(uri)
        .map_err(|_| "invalid URI")?
        .scheme()
        .map(|scheme| scheme.as_str())
        .ok_or("expected an absolute URI")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_boundaries_are_part_of_identity() {
        let root = ResourcePath::new("/work/app.zip");
        let nested = root.clone().member("lib/api.jar").member("p/Foo.class");
        assert_eq!(nested.root(), Path::new("/work/app.zip"));
        assert_eq!(nested.members(), ["lib/api.jar", "p/Foo.class"]);
        assert_ne!(nested, root.member("lib/api.jar/p/Foo.class"));
    }

    #[test]
    fn json_preserves_filesystem_and_virtual_locations() {
        for (location, json) in [
            (
                ResourcePath::new("relative/../sources.jar")
                    .member("p/C.java")
                    .into(),
                r#"{"type":"filesystem","root":"relative/../sources.jar","members":["p/C.java"]}"#,
            ),
            (
                Location::from_virtual_uri("UNTITLED:My%20Type😀\"\\\n.java"),
                r#"{"type":"virtual","uri":"UNTITLED:My%20Type😀\"\\\n.java"}"#,
            ),
        ] {
            assert_eq!(location.to_json().unwrap(), json);
            assert_eq!(Location::from_json(json).unwrap(), location);
        }
    }

    #[test]
    fn uris_dispatch_between_filesystem_and_virtual_locations() {
        let nested = Location::Filesystem(ResourcePath::new("/work/api.jar").member("p/Foo.class"));
        let uri = "beans:/work/api.jar!/p/Foo.class";
        assert_eq!(nested.to_uri().unwrap(), uri);
        assert_eq!(Location::from_uri(uri), Ok(nested));

        let uri = "UNTITLED:My%20Type.java";
        let virtual_location = Location::from_virtual_uri(uri);
        assert_eq!(virtual_location.to_uri().unwrap(), uri);
        assert_eq!(Location::from_uri(uri), Ok(virtual_location));
    }

    #[test]
    fn a_host_path_constructs_a_location_without_resolving_it() {
        let path = "missing.java";
        assert_eq!(
            Location::from_file_path(path),
            Location::Filesystem(ResourcePath::new(path))
        );
        assert!(Location::from_uri("file:///work/My%20Type.java").is_err());
    }

    #[test]
    fn invalid_beans_uris_are_not_treated_as_virtual() {
        assert!(Location::from_uri("beans:/work/api.jar!/").is_err());
        assert!(Location::from_uri("p/Foo.class").is_err());
        assert!(
            Location::from_virtual_uri("beans:/work/api.jar")
                .to_uri()
                .is_err()
        );
    }
}
