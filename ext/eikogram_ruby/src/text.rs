//! Text runs: placement, font identity, anchors and content.

use magnus::prelude::*;
use magnus::{function, method, Error, RModule, RString, Ruby, Symbol, Value};

use ::eikogram::{
    BaselineMode as CoreBaselineMode, TextAnchor as CoreTextAnchor, TextDraw as CoreTextDraw,
    TextNative as CoreTextNative, TextRun as CoreTextRun,
};

use crate::drawing::{device_point_arg, device_rect_arg, DevicePoint, DeviceRect};
use crate::paint::{color_arg, Color};
use crate::util::{arg_error, bytes_arg, coerce_string, Kw};

// ---------------------------------------------------------------------------
// TextAnchor / BaselineMode (Symbols)
// ---------------------------------------------------------------------------

fn text_anchor_name(anchor: CoreTextAnchor) -> &'static str {
    match anchor {
        CoreTextAnchor::Start => "start",
        CoreTextAnchor::Middle => "middle",
        CoreTextAnchor::End => "end",
    }
}

fn parse_text_anchor(ruby: &Ruby, value: Value, name: &str) -> Result<CoreTextAnchor, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "start" => Ok(CoreTextAnchor::Start),
        "middle" => Ok(CoreTextAnchor::Middle),
        "end" => Ok(CoreTextAnchor::End),
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :start, :middle or :end)"),
        )),
    }
}

fn baseline_mode_name(mode: CoreBaselineMode) -> &'static str {
    match mode {
        CoreBaselineMode::AtY => "at_y",
        CoreBaselineMode::Raised => "raised",
    }
}

fn parse_baseline_mode(ruby: &Ruby, value: Value, name: &str) -> Result<CoreBaselineMode, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "at_y" => Ok(CoreBaselineMode::AtY),
        "raised" => Ok(CoreBaselineMode::Raised),
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :at_y or :raised)"),
        )),
    }
}

// ---------------------------------------------------------------------------
// TextNative
// ---------------------------------------------------------------------------

/// The recovered native font facts of a canonical rotated text run.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::TextNative", free_immediately, size)]
pub(crate) struct TextNative {
    pub(crate) inner: CoreTextNative,
}

impl TextNative {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["escapement", "height", "y"])?;
        Ok(Self {
            inner: CoreTextNative {
                escapement: kw.req_i32("escapement")?,
                height: kw.opt_float("height")?,
                y: kw.opt_float("y")?,
            },
        })
    }

    fn escapement(&self) -> i32 {
        self.inner.escapement
    }

    fn height(&self) -> Option<f64> {
        self.inner.height
    }

    fn y(&self) -> Option<f64> {
        self.inner.y
    }
}

// ---------------------------------------------------------------------------
// TextRun
// ---------------------------------------------------------------------------

/// A text run's resolved device facts.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::TextRun", free_immediately, size)]
pub(crate) struct TextRun {
    pub(crate) inner: CoreTextRun,
}

impl TextRun {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["bounds", "reference", "font", "align"])?;
        let bounds = device_rect_arg(ruby, kw.required("bounds")?, "bounds")?;
        let reference = device_point_arg(ruby, kw.required("reference")?, "reference")?;
        let font = bytes_arg(ruby, kw.required("font")?, "font")?;
        let align = kw.req_u32("align")?;
        Ok(Self {
            inner: CoreTextRun {
                bounds,
                reference,
                font,
                align,
            },
        })
    }

    fn bounds(&self) -> DeviceRect {
        DeviceRect {
            inner: self.inner.bounds,
        }
    }

    fn reference(&self) -> DevicePoint {
        DevicePoint {
            inner: self.inner.reference,
        }
    }

    /// The selected font identity bytes (ASCII-8BIT).
    fn font(ruby: &Ruby, rb_self: &TextRun) -> RString {
        ruby.str_from_slice(&rb_self.inner.font)
    }

    fn align(&self) -> u32 {
        self.inner.align
    }
}

// ---------------------------------------------------------------------------
// TextDraw
// ---------------------------------------------------------------------------

/// A text run in output space: placement, font identity, anchor and content.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::TextDraw", free_immediately, size)]
pub(crate) struct TextDraw {
    pub(crate) inner: CoreTextDraw,
}

impl TextDraw {
    #[allow(clippy::too_many_lines)]
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(
            ruby,
            args,
            &[
                "x",
                "y",
                "font_height",
                "face",
                "color",
                "rotation",
                "italic",
                "underline",
                "strikeout",
                "weight",
                "anchor",
                "baseline",
                "content",
                "native",
                "font_continuation",
                "device_run",
            ],
        )?;
        let x = kw.req_float("x")?;
        let y = kw.req_float("y")?;
        let font_height = kw.req_float("font_height")?;
        let face = kw.opt_string("face")?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        let rotation = kw.opt_i32("rotation")?;
        let italic = kw.bool("italic", false)?;
        let underline = kw.bool("underline", false)?;
        let strikeout = kw.bool("strikeout", false)?;
        let weight = kw.opt_integer("weight")?.unwrap_or(0);
        let anchor = match kw.get("anchor") {
            Some(value) => parse_text_anchor(ruby, value, "anchor")?,
            None => CoreTextAnchor::Start,
        };
        let baseline = match kw.get("baseline") {
            Some(value) => parse_baseline_mode(ruby, value, "baseline")?,
            None => CoreBaselineMode::AtY,
        };
        let content = coerce_string(ruby, kw.required("content")?, "content")?;
        let native = kw
            .opt_object::<TextNative>("native", "TextNative")?
            .map(|obj| obj.inner);
        let font_continuation = kw.bool("font_continuation", false)?;
        let device_run = kw
            .opt_object::<TextRun>("device_run", "TextRun")?
            .map(|obj| obj.inner.clone());
        Ok(Self {
            inner: CoreTextDraw {
                x,
                y,
                font_height,
                face,
                color,
                rotation,
                italic,
                underline,
                strikeout,
                weight,
                anchor,
                baseline,
                content,
                native,
                font_continuation,
                device_run,
            },
        })
    }

    fn x(&self) -> f64 {
        self.inner.x
    }

    fn y(&self) -> f64 {
        self.inner.y
    }

    fn font_height(&self) -> f64 {
        self.inner.font_height
    }

    fn face(&self) -> Option<String> {
        self.inner.face.clone()
    }

    fn color(&self) -> Color {
        Color {
            inner: self.inner.color,
        }
    }

    fn rotation(&self) -> Option<i32> {
        self.inner.rotation
    }

    fn italic(&self) -> bool {
        self.inner.italic
    }

    fn underline(&self) -> bool {
        self.inner.underline
    }

    fn strikeout(&self) -> bool {
        self.inner.strikeout
    }

    fn weight(&self) -> i64 {
        self.inner.weight
    }

    fn anchor(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(text_anchor_name(rb_self.inner.anchor))
    }

    fn baseline(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(baseline_mode_name(rb_self.inner.baseline))
    }

    fn content(&self) -> String {
        self.inner.content.clone()
    }

    fn native(&self) -> Option<TextNative> {
        self.inner.native.map(|inner| TextNative { inner })
    }

    fn font_continuation(&self) -> bool {
        self.inner.font_continuation
    }

    fn device_run(&self) -> Option<TextRun> {
        self.inner.device_run.clone().map(|inner| TextRun { inner })
    }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub(crate) fn define(ruby: &Ruby, module: RModule) -> Result<(), Error> {
    let text_native = module.define_class("TextNative", ruby.class_object())?;
    text_native.define_singleton_method("new", function!(TextNative::new, -1))?;
    text_native.define_method("escapement", method!(TextNative::escapement, 0))?;
    text_native.define_method("height", method!(TextNative::height, 0))?;
    text_native.define_method("y", method!(TextNative::y, 0))?;

    let text_run = module.define_class("TextRun", ruby.class_object())?;
    text_run.define_singleton_method("new", function!(TextRun::new, -1))?;
    text_run.define_method("bounds", method!(TextRun::bounds, 0))?;
    text_run.define_method("reference", method!(TextRun::reference, 0))?;
    text_run.define_method("font", method!(TextRun::font, 0))?;
    text_run.define_method("align", method!(TextRun::align, 0))?;

    let text_draw = module.define_class("TextDraw", ruby.class_object())?;
    text_draw.define_singleton_method("new", function!(TextDraw::new, -1))?;
    text_draw.define_method("x", method!(TextDraw::x, 0))?;
    text_draw.define_method("y", method!(TextDraw::y, 0))?;
    text_draw.define_method("font_height", method!(TextDraw::font_height, 0))?;
    text_draw.define_method("face", method!(TextDraw::face, 0))?;
    text_draw.define_method("color", method!(TextDraw::color, 0))?;
    text_draw.define_method("rotation", method!(TextDraw::rotation, 0))?;
    text_draw.define_method("italic", method!(TextDraw::italic, 0))?;
    text_draw.define_method("underline", method!(TextDraw::underline, 0))?;
    text_draw.define_method("strikeout", method!(TextDraw::strikeout, 0))?;
    text_draw.define_method("weight", method!(TextDraw::weight, 0))?;
    text_draw.define_method("anchor", method!(TextDraw::anchor, 0))?;
    text_draw.define_method("baseline", method!(TextDraw::baseline, 0))?;
    text_draw.define_method("content", method!(TextDraw::content, 0))?;
    text_draw.define_method("native", method!(TextDraw::native, 0))?;
    text_draw.define_method("font_continuation", method!(TextDraw::font_continuation, 0))?;
    text_draw.define_method("device_run", method!(TextDraw::device_run, 0))?;

    Ok(())
}
