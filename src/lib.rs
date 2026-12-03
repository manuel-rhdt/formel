//! MathML layout for HTML/CSS engines and standalone use.
//!
//! - [`host`]: For using formel embedded in another application that supplies the required DOM and styling information (i.e. not using the integrated mathml parser)
//! - [`standalone`]: a minimal MathML DOM with a built-in user agent stylesheet.
//! - [`mathmlparser`]: an XML parser that produces a [`standalone::MathDocument`] (requires Cargo feature `mathml_parser`)
//! - [`svg_renderer`] : draws a finished math formula as SVG (requires Cargo feature `svg`).
//! - [`speech`]: spoken text for screen readers, built from the MathML structure.
//! - [`shaper`]: [`shaper::Shaper`], a [`host::MathFont`] on the fontations stack (harfrust and read-fonts).

pub mod host;
pub mod mathmlparser;
pub mod speech;
pub mod standalone;
#[cfg(feature = "svg")]
pub mod svg_renderer;
mod typesetting;

pub use crate::standalone::layout;
pub use crate::typesetting::{shaper, unicode_math};
