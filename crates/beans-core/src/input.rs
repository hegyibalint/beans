use crate::location::Location;

#[derive(Debug, Clone)]
pub struct Input<'a> {
    pub resource: Location,
    pub contents: &'a [u8],
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::location::ResourcePath;

    #[test]
    fn different_contents_can_belong_to_the_same_resource() {
        let resource = Location::from_file_path("/src/Example.java");
        let before = Input {
            resource: resource.clone(),
            contents: b"class Example {}",
        };
        let after = Input {
            resource,
            contents: b"class Example { int value; }",
        };
        assert_eq!(before.resource, after.resource);
        assert_ne!(before.contents, after.contents);
    }

    #[test]
    fn nested_resources_can_carry_binary_contents() {
        let contents = [0xca, 0xfe, 0xba, 0xbe];
        let input = Input {
            resource: Location::Filesystem(
                ResourcePath::new("/library.jar").member("Example.class"),
            ),
            contents: &contents,
        };
        assert_eq!(input.contents.as_ptr(), contents.as_ptr());
    }
}
