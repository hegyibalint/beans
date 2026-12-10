use fluent_uri::Uri;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

use super::{BEANS_SCHEME, ResourcePath};
const PATH_ESCAPE: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'/')
    .remove(b'!');

impl ResourcePath {
    /// Encodes the physical address only; the rendered document range is separate.
    pub(super) fn to_uri(&self) -> Result<String, &'static str> {
        let root = self
            .root()
            .to_str()
            .ok_or("expected a UTF-8 filesystem path")?;
        if root.is_empty() || self.members().iter().any(String::is_empty) {
            return Err("expected a nonempty root and nonempty member names");
        }

        let address = std::iter::once(root)
            .chain(self.members().iter().map(String::as_str))
            .map(|part| part.replace('!', "!!"))
            .collect::<Vec<_>>()
            .join("!/");
        // A leading `//` would be parsed as a URI authority, not as path data.
        if address.starts_with("//") {
            return Ok(format!(
                "{BEANS_SCHEME}:%2F{}",
                utf8_percent_encode(&address[1..], PATH_ESCAPE)
            ));
        }
        Ok(format!(
            "{BEANS_SCHEME}:{}",
            utf8_percent_encode(&address, PATH_ESCAPE)
        ))
    }

    pub(super) fn from_uri(uri: &str) -> Result<Self, &'static str> {
        let uri = Uri::parse(uri).map_err(|_| "invalid URI")?;
        if !uri
            .scheme()
            .is_some_and(|scheme| scheme.as_str().eq_ignore_ascii_case(BEANS_SCHEME))
            || uri.authority().is_some()
            || uri.query().is_some()
            || uri.fragment().is_some()
        {
            return Err("expected a beans URI without authority, query, or fragment");
        }
        let address = uri
            .path()
            .as_estr()
            .decode()
            .into_string()
            .map_err(|_| "expected a UTF-8 resource address")?;

        // Interpret container crossings only after URI decoding, so both `!` and `%21`
        // work without depending on the exact spelling returned by the client.
        let mut parts = Vec::new();
        let mut part = String::new();
        let mut characters = address.chars();
        while let Some(character) = characters.next() {
            if character != '!' {
                part.push(character);
                continue;
            }
            match characters.next() {
                Some('!') => part.push('!'),
                Some('/') if !part.is_empty() => parts.push(std::mem::take(&mut part)),
                _ => return Err("invalid bang or empty step in resource address"),
            }
        }
        if part.is_empty() {
            return Err("expected a nonempty root and nonempty member names");
        }
        parts.push(part);
        let mut parts = parts.into_iter();
        Ok(Self {
            root: parts.next().unwrap().into(),
            members: parts.collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_nested_resources_and_literal_bangs() {
        let path = ResourcePath::new("/work/wow!/app.zip")
            .member("lib/api!.jar")
            .member("/p/Foo.class");
        let uri = "beans:/work/wow!!/app.zip!/lib/api!!.jar!//p/Foo.class";
        assert_eq!(path.to_uri().unwrap(), uri);
        assert_eq!(ResourcePath::from_uri(uri), Ok(path.clone()));
        assert_eq!(ResourcePath::from_uri(&uri.replace('!', "%21")), Ok(path));
    }

    #[test]
    fn uri_escaping_does_not_change_address_data() {
        let path = ResourcePath::new("//work/a b.jar").member("p/É%21?#.class");
        let uri = "beans:%2F/work/a%20b.jar!/p/%C3%89%2521%3F%23.class";
        assert_eq!(path.to_uri().unwrap(), uri);
        assert_eq!(ResourcePath::from_uri(uri), Ok(path));
    }

    #[test]
    fn rejects_invalid_resource_uris() {
        for uri in [
            "file:///work/Foo.class",
            "beans+class:/work/Foo.class",
            "beans://host/work/Foo.class",
            "beans:/work/Foo.class?line=42",
            "beans:/work/Foo.class#L42",
            "beans:/work/a!b.jar",
            "beans:!/Foo.class",
            "beans:/work/a.jar!/",
            "beans:/work/a.jar!/!/Foo.class",
            "beans:/work/%FF.class",
            "beans:",
        ] {
            assert!(ResourcePath::from_uri(uri).is_err(), "{uri}");
        }
    }
}
