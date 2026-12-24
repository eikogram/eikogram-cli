//! Ruby bindings for the Eikogram Drawing Model (the `eikogram` crate): the
//! format-neutral vector drawing super-model.
//!
//! The Ruby surface is the `Eikogram` module: the model classes (`Drawing`,
//! `Canvas`, `Item`, `Draw`, `ShapeDraw`, `PathGeometry`, `Segment`, the
//! paint vocabulary, the text run vocabulary and the projection loss
//! report). Fieldless Rust enums are exposed as Symbols (`:rect`, `:tuple`,
//! `:round`, ...); enums that carry values are kind-tagged classes.

mod drawing;
mod geometry;
mod paint;
mod projection;
mod text;
mod util;

use magnus::{Error, Ruby};

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Eikogram")?;
    geometry::define(ruby, module)?;
    paint::define(ruby, module)?;
    text::define(ruby, module)?;
    drawing::define(ruby, module)?;
    projection::define(ruby, module)?;
    Ok(())
}
