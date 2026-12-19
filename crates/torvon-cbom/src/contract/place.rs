//! What a finding is about: a place in a file, or a network endpoint.

use super::location::Location;

/// A network endpoint as `host:port`, with an IPv6 host in brackets. Never holds anything a
/// server sent.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EndpointRef(String);

impl EndpointRef {
    /// The endpoint named by `text`, or `None` when the text is empty.
    pub fn new(text: impl Into<String>) -> Option<Self> {
        let text = text.into();
        if text.trim().is_empty() {
            None
        } else {
            Some(Self(text))
        }
    }

    /// The endpoint as `host:port`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where a finding was made: in a file of a scanned repository, or on a scanned endpoint.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Place {
    /// A file, and a line when known.
    File(Location),
    /// A network endpoint.
    Endpoint(EndpointRef),
}

impl Place {
    /// The place as an asset location: the file itself, or the endpoint text without a line.
    pub fn as_location(&self) -> Location {
        match self {
            Self::File(location) => location.clone(),
            Self::Endpoint(endpoint) => Location::new(endpoint.as_str(), None),
        }
    }

    /// The file, or the endpoint as `host:port`.
    pub fn path(&self) -> &str {
        match self {
            Self::File(location) => &location.file,
            Self::Endpoint(endpoint) => endpoint.as_str(),
        }
    }

    /// The line, when the finding is about a file and the line is known.
    pub fn line(&self) -> Option<u32> {
        self.file().and_then(|location| location.line)
    }

    /// The file location, when the finding is about a file.
    pub fn file(&self) -> Option<&Location> {
        match self {
            Self::File(location) => Some(location),
            Self::Endpoint(_) => None,
        }
    }
}

impl From<Location> for Place {
    fn from(location: Location) -> Self {
        Self::File(location)
    }
}

#[cfg(test)]
mod tests {
    use super::{EndpointRef, Place};
    use crate::contract::Location;

    #[test]
    fn an_endpoint_needs_text() {
        assert!(EndpointRef::new("").is_none());
        assert!(EndpointRef::new(" \t").is_none());
        assert_eq!(
            EndpointRef::new("a.example:443").map(|e| e.as_str().to_string()),
            Some("a.example:443".to_string())
        );
    }

    #[test]
    fn the_location_of_an_endpoint_is_its_text_without_a_line() {
        let place = Place::Endpoint(EndpointRef::new("[2001:db8::1]:8443").expect("endpoint"));
        assert_eq!(
            place.as_location(),
            Location::new("[2001:db8::1]:8443", None)
        );
        assert!(place.file().is_none());
    }

    #[test]
    fn a_file_place_is_its_own_location() {
        let place = Place::from(Location::new("a.go", Some(3)));
        assert_eq!(place.as_location(), Location::new("a.go", Some(3)));
        assert_eq!(place.file(), Some(&Location::new("a.go", Some(3))));
    }
}
