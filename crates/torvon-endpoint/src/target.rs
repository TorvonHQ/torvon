//! A target: what the user asked to scan, and how its text is read (FR-001, FR-005).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The port used when a target names none.
const DEFAULT_PORT: u16 = 443;
/// The longest host name, in bytes (RFC 1035).
const MAX_HOST_BYTES: usize = 253;
/// The longest label of a host name, in bytes.
const MAX_LABEL_BYTES: usize = 63;

/// Where a target came from, kept for reporting an invalid one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetOrigin {
    /// The n-th command line argument, counted from 0.
    Argument(usize),
    /// A line of a targets file, counted from 1.
    File {
        /// The 1-based line number.
        line: usize,
    },
}

/// The server name sent in the handshake.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SniChoice {
    /// A name given with `--sni` or `sni=NAME`.
    Name(String),
    /// The host name of the target itself.
    FromHost,
    /// No name: the target is an IP address and none was given. The result says so.
    None,
}

/// Why a target text was refused. Each value has a fixed sentence, never the text itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetError {
    /// Nothing but white space.
    Empty,
    /// A scheme other than `https`.
    Scheme,
    /// A user name or password before the host.
    UserInfo,
    /// Not a host name, IPv4 address or bracketed IPv6 address.
    Host,
    /// A port that is not a number from 1 to 65535.
    Port,
    /// An IPv6 address written without brackets.
    Ipv6NeedsBrackets,
    /// A server name that is not a host name.
    Sni,
}

impl TargetError {
    /// The fixed sentence for this error.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::Empty => "the target is empty",
            Self::Scheme => "only the https scheme is accepted",
            Self::UserInfo => "a user name or password is not accepted",
            Self::Host => "the host is not a valid host name or IP address",
            Self::Port => "the port is not a number from 1 to 65535",
            Self::Ipv6NeedsBrackets => "an IPv6 address must be written in brackets",
            Self::Sni => "the server name is not a valid host name",
        }
    }
}

/// One endpoint to scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    host: String,
    port: u16,
    sni: SniChoice,
    origin: TargetOrigin,
    invalid: Option<&'static str>,
}

impl Target {
    /// The host name or IP address, lower case, IPv6 without brackets.
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The port.
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// The server name choice.
    pub const fn sni(&self) -> &SniChoice {
        &self.sni
    }

    /// Where the target was read from.
    pub const fn origin(&self) -> &TargetOrigin {
        &self.origin
    }

    /// A line of a targets file that could not be read, named by its number only.
    pub(crate) fn invalid_line(line: usize, reason: &'static str) -> Self {
        Self {
            host: format!("targets-file-line-{line}"),
            port: 0,
            sni: SniChoice::None,
            origin: TargetOrigin::File { line },
            invalid: Some(reason),
        }
    }

    /// Why the target could not be read; such a target is never probed.
    pub const fn invalid_reason(&self) -> Option<&'static str> {
        self.invalid
    }

    /// `host:port`, with brackets around an IPv6 address. An invalid line has its name only.
    pub fn host_port(&self) -> String {
        if self.invalid.is_some() {
            self.host.clone()
        } else if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    /// The server name that will be sent, or `None` when none is sent.
    pub fn effective_sni(&self) -> Option<&str> {
        match &self.sni {
            SniChoice::Name(name) => Some(name),
            SniChoice::FromHost => Some(&self.host),
            SniChoice::None => None,
        }
    }

    /// The same target with the server name `name`.
    pub fn with_sni(mut self, name: &str) -> Result<Self, TargetError> {
        let name = name.trim();
        if name.parse::<IpAddr>().is_ok() {
            return Err(TargetError::Sni);
        }
        let name = host_name(name).ok_or(TargetError::Sni)?;
        self.sni = SniChoice::Name(name);
        Ok(self)
    }
}

/// Reads one target from `text`: a host name, IPv4 address or bracketed IPv6 address, with an
/// optional port, or an `https://` URL whose scheme and path are ignored.
pub fn parse_target(text: &str, origin: TargetOrigin) -> Result<Target, TargetError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(TargetError::Empty);
    }
    let authority = authority_of(text)?;
    if authority.contains('@') {
        return Err(TargetError::UserInfo);
    }
    let (host, port) = split_host_port(authority)?;
    let sni = if host.parse::<IpAddr>().is_ok() {
        SniChoice::None
    } else {
        SniChoice::FromHost
    };
    Ok(Target {
        host,
        port,
        sni,
        origin,
        invalid: None,
    })
}

/// The part of `text` between the scheme and the path.
fn authority_of(text: &str) -> Result<&str, TargetError> {
    let Some((scheme, rest)) = text.split_once("://") else {
        return Ok(text);
    };
    if !scheme.eq_ignore_ascii_case("https") {
        return Err(TargetError::Scheme);
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Ok(&rest[..end])
}

fn split_host_port(authority: &str) -> Result<(String, u16), TargetError> {
    if let Some(inner) = authority.strip_prefix('[') {
        return split_bracketed(inner);
    }
    match authority.matches(':').count() {
        0 => Ok((host_or_address(authority)?, DEFAULT_PORT)),
        1 => {
            let (host, port) = authority.split_once(':').unwrap_or((authority, ""));
            Ok((host_or_address(host)?, parse_port(port)?))
        }
        _ => Err(TargetError::Ipv6NeedsBrackets),
    }
}

/// `inner` is what follows the opening bracket: `addr]` or `addr]:port`.
fn split_bracketed(inner: &str) -> Result<(String, u16), TargetError> {
    let (address, rest) = inner.split_once(']').ok_or(TargetError::Host)?;
    let address: Ipv6Addr = address.parse().map_err(|_| TargetError::Host)?;
    let port = match rest {
        "" => DEFAULT_PORT,
        _ => parse_port(rest.strip_prefix(':').ok_or(TargetError::Host)?)?,
    };
    Ok((address.to_string(), port))
}

fn parse_port(text: &str) -> Result<u16, TargetError> {
    match text.parse::<u16>() {
        Ok(port) if port > 0 && text.bytes().all(|b| b.is_ascii_digit()) => Ok(port),
        _ => Err(TargetError::Port),
    }
}

/// An IPv4 address in its canonical form, or a valid host name.
fn host_or_address(text: &str) -> Result<String, TargetError> {
    if let Ok(address) = text.parse::<Ipv4Addr>() {
        return Ok(address.to_string());
    }
    host_name(text).ok_or(TargetError::Host)
}

/// A host name in lower case without one trailing dot, or `None` when it is not one.
fn host_name(text: &str) -> Option<String> {
    let name = text.strip_suffix('.').unwrap_or(text).to_ascii_lowercase();
    if name.is_empty() || name.len() > MAX_HOST_BYTES {
        return None;
    }
    name.split('.').all(is_label).then_some(name)
}

fn is_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= MAX_LABEL_BYTES
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
