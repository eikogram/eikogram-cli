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

/// Declares the extension Ractor-safe.
///
/// The crate keeps no `static`, `OnceLock`, `Mutex` or thread-local state:
/// every method is a pure function over its arguments or over the model data
/// owned by the wrapped object. The `RefCell`s inside `PathGeometry` and
/// `LossReport` are per-object interior mutability for their mutating Ruby
/// methods, and an instance is reachable from one Ractor only (typed data is
/// never shareable, so it is never passed between Ractors). Marking the
/// extension safe therefore exposes no shared mutable state.
///
/// CRuby gates extension methods behind this flag by default; magnus 0.9 does
/// not expose `RB_EXT_RACTOR_SAFE`, so the rb-sys binding is called directly.
/// It has to run before the first `define_method`-family call of the init.
/// The symbol is in every Ruby this gem supports (it ships since 3.0).
fn declare_ractor_safe() {
    unsafe { rb_sys::rb_ext_ractor_safe(true) };
}

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    declare_ractor_safe();

    let module = ruby.define_module("Eikogram")?;
    geometry::define(ruby, module)?;
    paint::define(ruby, module)?;
    text::define(ruby, module)?;
    drawing::define(ruby, module)?;
    projection::define(ruby, module)?;
    Ok(())
}
