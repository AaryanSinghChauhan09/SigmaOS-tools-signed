//! SigmaOS tools-signed component.
//!
//! Rust implementation of `AaryanSinghChauhan09/signed`: sign PDFs and fill them with
//! text and dates (upstream: QML/Qt PDF viewer/editor).
//!
//! This port implements the signing domain model: placed items (text,
//! date, signature) on PDF pages, appearance-stream generation (PDF
//! content operators), and the incremental-update plan a signer applies.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod appearance;
pub mod error;
pub mod field;
pub mod pdf;
pub mod update;

pub use appearance::{AppearanceStream, TextStyle};
pub use error::SignedError;
pub use field::{format_date, FieldKind, FieldValue, PlacedField, Rect};
pub use pdf::{PdfDocument, PdfPage};
pub use update::{plan_update, serialize_update, IncrementalUpdate, UpdatePlan};
