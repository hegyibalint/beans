use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{location::Location, paths::normalize};

/// A filesystem root, admitting filesystem descendants and direct container contents.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileResourceFilter {
    root: PathBuf,
}

impl FileResourceFilter {
    /// The root must be absolute, but need not exist.
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref();
        assert!(root.is_absolute(), "resource filter roots must be absolute");
        Self {
            root: normalize(root),
        }
    }

    pub fn contains(&self, resource: &Location) -> bool {
        let Location::Filesystem(path) = resource else {
            return false;
        };
        if !path.root().is_absolute() {
            return false;
        }
        match path.members() {
            [] => normalize(path.root()).starts_with(&self.root),
            [_] => normalize(path.root()) == self.root,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::location::ResourcePath;

    #[test]
    fn standalone_files_match_without_admitting_siblings() {
        let filter = FileResourceFilter::new("/classes/p/C.class");
        let resource = Location::from_file_path("/classes/p/C.class");
        assert!(filter.contains(&resource));

        for path in ["/classes/p/D.class", "/classes/p/C.class.bak"] {
            let resource = Location::from_file_path(path);
            assert!(!filter.contains(&resource));
        }
    }

    #[test]
    fn directories_match_descendants_by_path_components() {
        let filter = FileResourceFilter::new("/classes");
        for path in [
            "/classes/C.class",
            "/classes/p/q/C.class",
            "/classes/p/C.java",
        ] {
            let resource = Location::from_file_path(path);
            assert!(filter.contains(&resource));
        }
        for path in [
            "/classes-other/C.class",
            "/other/C.class",
            "classes/C.class",
        ] {
            let resource = Location::from_file_path(path);
            assert!(!filter.contains(&resource));
        }
    }

    #[test]
    fn containers_admit_only_direct_entries_from_the_exact_root() {
        let filter = FileResourceFilter::new("/libs/example.jar");
        for name in ["C.class", "p/q/C.class", "p/C.java"] {
            let resource =
                Location::Filesystem(ResourcePath::new("/libs/example.jar").member(name));
            assert!(filter.contains(&resource));
        }
        for path in [
            "/libs/other.jar",
            "/libs/example.jar.bak",
            "libs/example.jar",
        ] {
            let resource = Location::Filesystem(ResourcePath::new(path).member("p/C.class"));
            assert!(!filter.contains(&resource));
        }
    }

    #[test]
    fn directories_do_not_expose_contained_archives() {
        let filter = FileResourceFilter::new("/classes");
        let resource =
            Location::Filesystem(ResourcePath::new("/classes/lib.jar").member("p/C.class"));
        assert!(!filter.contains(&resource));
    }

    #[test]
    fn unsupported_location_shapes_are_rejected() {
        let filter = FileResourceFilter::new("/libs/example.jar");
        for resource in [
            Location::from_virtual_uri("file:///libs/example.jar"),
            ResourcePath::new("/libs/example.jar")
                .member("lib/nested.jar")
                .member("p/C.class")
                .into(),
        ] {
            assert!(!filter.contains(&resource));
        }
    }

    #[test]
    fn directory_roots_and_resources_are_lexically_normalized() {
        let filter = FileResourceFilter::new("/project/out/../classes/.");
        let resource = Location::from_file_path("/project/classes/p/../C.class");
        assert!(filter.contains(&resource));

        let outside = Location::from_file_path("/project/classes/../outside/C.class");
        assert!(!filter.contains(&outside));
    }

    #[test]
    fn container_roots_and_outer_paths_are_lexically_normalized() {
        let filter = FileResourceFilter::new("/libs/old/../example.jar");
        let resource =
            Location::Filesystem(ResourcePath::new("/libs/./example.jar").member("p/C.class"));
        assert!(filter.contains(&resource));
    }

    #[test]
    #[should_panic(expected = "resource filter roots must be absolute")]
    fn relative_roots_are_rejected() {
        FileResourceFilter::new("classes");
    }
}
