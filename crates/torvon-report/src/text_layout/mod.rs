//! Headings, severity colors and wrapping shared by the text reports.

mod heading;
mod paint;
mod wrap;

pub(crate) use heading::heading;
pub(crate) use paint::{Marker, Paint};
pub(crate) use wrap::{paragraph, wrapped};
