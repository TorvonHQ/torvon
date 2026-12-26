//! Enums whose values have one fixed text each in a rule file.

use torvon_cbom::{AssetKind, Family, MaterialType, Pqc, Primitive};

/// A value written as fixed text in a rule file.
pub(crate) trait TextValue: Sized + Copy + 'static {
    /// Every value, in a fixed order.
    fn all() -> &'static [Self];
    /// The text form.
    fn text(self) -> &'static str;
    /// Reads the text form.
    fn from_text(text: &str) -> Option<Self>;
}

macro_rules! text_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name {
            $($(#[$vmeta])* $variant),+
        }

        impl $name {
            /// Every value, in a fixed order.
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The text form used in rule files and in listings.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $($name::$variant => $text),+
                }
            }

            /// Reads the text form; `None` for anything else.
            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                match text {
                    $($text => Some($name::$variant),)+
                    _ => None,
                }
            }
        }

        impl $crate::text_enum::TextValue for $name {
            fn all() -> &'static [Self] {
                $name::ALL
            }

            fn text(self) -> &'static str {
                self.as_str()
            }

            fn from_text(text: &str) -> Option<Self> {
                $name::parse(text)
            }
        }
    };
}

pub(crate) use text_enum;

impl TextValue for AssetKind {
    fn all() -> &'static [Self] {
        AssetKind::ALL
    }

    fn text(self) -> &'static str {
        self.as_str()
    }

    fn from_text(text: &str) -> Option<Self> {
        AssetKind::parse(text)
    }
}

impl TextValue for Primitive {
    fn all() -> &'static [Self] {
        Primitive::ALL
    }

    fn text(self) -> &'static str {
        self.as_str()
    }

    fn from_text(text: &str) -> Option<Self> {
        Primitive::parse(text)
    }
}

impl TextValue for Pqc {
    fn all() -> &'static [Self] {
        Pqc::ALL
    }

    fn text(self) -> &'static str {
        self.as_str()
    }

    fn from_text(text: &str) -> Option<Self> {
        Pqc::parse(text)
    }
}

impl TextValue for Family {
    fn all() -> &'static [Self] {
        Family::ALL
    }

    fn text(self) -> &'static str {
        self.as_str()
    }

    fn from_text(text: &str) -> Option<Self> {
        Family::parse(text)
    }
}

impl TextValue for MaterialType {
    fn all() -> &'static [Self] {
        MaterialType::ALL
    }

    fn text(self) -> &'static str {
        self.as_str()
    }

    fn from_text(text: &str) -> Option<Self> {
        MaterialType::parse(text)
    }
}
