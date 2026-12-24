//! Painting vocabulary: colours, fills, strokes, hatch styles and device
//! paint.

use magnus::prelude::*;
use magnus::typed_data::Obj;
use magnus::{function, method, Error, Integer, IntoValue, RArray, RModule, Ruby, Symbol, Value};

use ::eikogram::{
    Arrangement as CoreArrangement, Color as CoreColor, Dash as CoreDash,
    DeviceBrush as CoreDeviceBrush, DevicePaint as CoreDevicePaint, DevicePen as CoreDevicePen,
    Fill as CoreFill, FillStyle as CoreFillStyle, HatchStyle as CoreHatchStyle,
    LineCap as CoreLineCap, LineJoin as CoreLineJoin, PathPaint as CorePathPaint,
    Stroke as CoreStroke, Width as CoreWidth,
};

use crate::drawing::DevicePoint;
use crate::util::{
    arg_error, array_arg, coerce_string, float_arg, integer_arg, obj_arg, type_error, Kw,
};

// ---------------------------------------------------------------------------
// Colour
// ---------------------------------------------------------------------------

/// An opaque sRGB colour carried channel-wise.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::Color", free_immediately, size)]
pub(crate) struct Color {
    pub(crate) inner: CoreColor,
}

impl Color {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["red", "green", "blue"])?;
        let red = crate::util::u8_arg(ruby, kw.required("red")?, "red")?;
        let green = crate::util::u8_arg(ruby, kw.required("green")?, "green")?;
        let blue = crate::util::u8_arg(ruby, kw.required("blue")?, "blue")?;
        Ok(Self {
            inner: CoreColor::new(red, green, blue),
        })
    }

    fn black() -> Self {
        Self {
            inner: CoreColor::black(),
        }
    }

    fn white() -> Self {
        Self {
            inner: CoreColor::white(),
        }
    }

    fn red(&self) -> u8 {
        self.inner.red
    }

    fn green(&self) -> u8 {
        self.inner.green
    }

    fn blue(&self) -> u8 {
        self.inner.blue
    }

    fn to_a(ruby: &Ruby, rb_self: &Color) -> Result<RArray, Error> {
        let array = ruby.ary_new_capa(3);
        array.push(rb_self.inner.red)?;
        array.push(rb_self.inner.green)?;
        array.push(rb_self.inner.blue)?;
        Ok(array)
    }
}

pub(crate) fn color_arg(ruby: &Ruby, value: Value, name: &str) -> Result<CoreColor, Error> {
    Ok(obj_arg::<Color>(ruby, value, name, "Color")?.inner)
}

// ---------------------------------------------------------------------------
// HatchStyle / LineCap (Symbols)
// ---------------------------------------------------------------------------

pub(crate) fn hatch_style_name(style: CoreHatchStyle) -> &'static str {
    match style {
        CoreHatchStyle::Horizontal => "horizontal",
        CoreHatchStyle::Vertical => "vertical",
        CoreHatchStyle::ForwardDiagonal => "forward_diagonal",
        CoreHatchStyle::BackDiagonal => "back_diagonal",
        CoreHatchStyle::Cross => "cross",
        CoreHatchStyle::DiagonalCross => "diagonal_cross",
    }
}

pub(crate) fn parse_hatch_style(
    ruby: &Ruby,
    value: Value,
    name: &str,
) -> Result<CoreHatchStyle, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "horizontal" => Ok(CoreHatchStyle::Horizontal),
        "vertical" => Ok(CoreHatchStyle::Vertical),
        "forward_diagonal" => Ok(CoreHatchStyle::ForwardDiagonal),
        "back_diagonal" => Ok(CoreHatchStyle::BackDiagonal),
        "cross" => Ok(CoreHatchStyle::Cross),
        "diagonal_cross" => Ok(CoreHatchStyle::DiagonalCross),
        other => Err(arg_error(
            ruby,
            format!(
                "unknown {name} {other:?} (expected :horizontal, :vertical, \
                 :forward_diagonal, :back_diagonal, :cross or :diagonal_cross)"
            ),
        )),
    }
}

fn line_cap_name(cap: CoreLineCap) -> &'static str {
    match cap {
        CoreLineCap::Round => "round",
        CoreLineCap::Square => "square",
        CoreLineCap::Butt => "butt",
    }
}

fn parse_line_cap(ruby: &Ruby, value: Value, name: &str) -> Result<CoreLineCap, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "round" => Ok(CoreLineCap::Round),
        "square" => Ok(CoreLineCap::Square),
        "butt" => Ok(CoreLineCap::Butt),
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :round, :square or :butt)"),
        )),
    }
}

// ---------------------------------------------------------------------------
// FillStyle / Fill
// ---------------------------------------------------------------------------

/// A fill style: none, a solid colour, or a reference to a defined pattern.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::FillStyle", free_immediately, size)]
pub(crate) struct FillStyle {
    pub(crate) inner: CoreFillStyle,
}

impl FillStyle {
    fn none() -> Self {
        Self {
            inner: CoreFillStyle::None,
        }
    }

    fn solid(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["color"])?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        Ok(Self {
            inner: CoreFillStyle::Solid { color },
        })
    }

    fn pattern_ref(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id"])?;
        let id = kw.req_string("id")?;
        Ok(Self {
            inner: CoreFillStyle::PatternRef { id },
        })
    }

    fn hatch_ref(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id"])?;
        let id = kw.req_string("id")?;
        Ok(Self {
            inner: CoreFillStyle::HatchRef { id },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreFillStyle::None => "none",
            CoreFillStyle::Solid { .. } => "solid",
            CoreFillStyle::PatternRef { .. } => "pattern_ref",
            CoreFillStyle::HatchRef { .. } => "hatch_ref",
        };
        ruby.to_symbol(name)
    }

    fn color(&self) -> Option<Color> {
        match &self.inner {
            CoreFillStyle::Solid { color } => Some(Color { inner: *color }),
            _ => None,
        }
    }

    fn id(&self) -> Option<String> {
        match &self.inner {
            CoreFillStyle::PatternRef { id } | CoreFillStyle::HatchRef { id } => Some(id.clone()),
            _ => None,
        }
    }
}

/// A fill: no paint, a solid colour, or a reference to a defined pattern.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Fill", free_immediately, size)]
pub(crate) struct Fill {
    pub(crate) inner: CoreFill,
}

impl Fill {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["style"])?;
        let style = kw
            .req_object::<FillStyle>("style", "FillStyle")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreFill { style },
        })
    }

    fn none() -> Self {
        Self {
            inner: CoreFill::none(),
        }
    }

    fn solid(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["color"])?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        Ok(Self {
            inner: CoreFill::solid(color),
        })
    }

    fn pattern_ref(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id"])?;
        let id = kw.req_string("id")?;
        Ok(Self {
            inner: CoreFill {
                style: CoreFillStyle::PatternRef { id },
            },
        })
    }

    fn hatch_ref(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id"])?;
        let id = kw.req_string("id")?;
        Ok(Self {
            inner: CoreFill {
                style: CoreFillStyle::HatchRef { id },
            },
        })
    }

    fn style(&self) -> FillStyle {
        FillStyle {
            inner: self.inner.style.clone(),
        }
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner.style {
            CoreFillStyle::None => "none",
            CoreFillStyle::Solid { .. } => "solid",
            CoreFillStyle::PatternRef { .. } => "pattern_ref",
            CoreFillStyle::HatchRef { .. } => "hatch_ref",
        };
        ruby.to_symbol(name)
    }

    fn color(&self) -> Option<Color> {
        match &self.inner.style {
            CoreFillStyle::Solid { color } => Some(Color { inner: *color }),
            _ => None,
        }
    }

    fn id(&self) -> Option<String> {
        match &self.inner.style {
            CoreFillStyle::PatternRef { id } | CoreFillStyle::HatchRef { id } => Some(id.clone()),
            _ => None,
        }
    }
}

pub(crate) fn fill_arg(ruby: &Ruby, value: Value, name: &str) -> Result<CoreFill, Error> {
    if let Ok(obj) = Obj::<Fill>::try_convert(value) {
        return Ok(obj.inner.clone());
    }
    if let Some(symbol) = Symbol::from_value(value) {
        let text = symbol.name()?.into_owned().to_ascii_lowercase();
        if text == "none" {
            return Ok(CoreFill::none());
        }
    }
    Err(type_error(
        ruby,
        format!("{name} must be an Eikogram::Fill"),
    ))
}

// ---------------------------------------------------------------------------
// Width
// ---------------------------------------------------------------------------

/// A resolved stroke width.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::Width", free_immediately, size)]
pub(crate) struct Width {
    pub(crate) inner: CoreWidth,
}

impl Width {
    fn one_pixel() -> Self {
        Self {
            inner: CoreWidth::OnePixel,
        }
    }

    fn one_legacy() -> Self {
        Self {
            inner: CoreWidth::OneLegacy,
        }
    }

    fn scaled(ruby: &Ruby, value: Value) -> Result<Self, Error> {
        Ok(Self {
            inner: CoreWidth::Scaled(float_arg(ruby, value, "value")?),
        })
    }

    fn count(ruby: &Ruby, value: Value) -> Result<Self, Error> {
        Ok(Self {
            inner: CoreWidth::Count(integer_arg(ruby, value, "value")?),
        })
    }

    fn zero() -> Self {
        Self {
            inner: CoreWidth::Zero,
        }
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match rb_self.inner {
            CoreWidth::OnePixel => "one_pixel",
            CoreWidth::OneLegacy => "one_legacy",
            CoreWidth::Scaled(_) => "scaled",
            CoreWidth::Count(_) => "count",
            CoreWidth::Zero => "zero",
        };
        ruby.to_symbol(name)
    }

    /// The width value: a Float for `:scaled`, an Integer for `:count`, nil
    /// for the literal forms.
    fn value(ruby: &Ruby, rb_self: &Self) -> Value {
        match rb_self.inner {
            CoreWidth::Scaled(number) => number.into_value_with(ruby),
            CoreWidth::Count(number) => number.into_value_with(ruby),
            _ => ruby.qnil().as_value(),
        }
    }
}

fn coerce_width(ruby: &Ruby, value: Value, name: &str) -> Result<CoreWidth, Error> {
    if let Ok(obj) = Obj::<Width>::try_convert(value) {
        return Ok(obj.inner);
    }
    if let Some(symbol) = Symbol::from_value(value) {
        let text = symbol.name()?.into_owned().to_ascii_lowercase();
        return match text.as_str() {
            "one_pixel" => Ok(CoreWidth::OnePixel),
            "one_legacy" => Ok(CoreWidth::OneLegacy),
            "zero" => Ok(CoreWidth::Zero),
            other => Err(arg_error(
                ruby,
                format!(
                    "unknown {name} {other:?} (expected an Eikogram::Width, a Numeric \
                     or :one_pixel, :one_legacy or :zero)"
                ),
            )),
        };
    }
    if let Some(integer) = Integer::from_value(value) {
        return Ok(CoreWidth::Count(integer.to_i64()?));
    }
    if f64::try_convert(value).is_ok() {
        return Ok(CoreWidth::Scaled(float_arg(ruby, value, name)?));
    }
    Err(type_error(
        ruby,
        format!("{name} must be an Eikogram::Width, a Numeric or a Symbol"),
    ))
}

// ---------------------------------------------------------------------------
// LineJoin
// ---------------------------------------------------------------------------

/// A line join: round, bevel, or miter with its limit.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::LineJoin", free_immediately, size)]
pub(crate) struct LineJoin {
    pub(crate) inner: CoreLineJoin,
}

impl LineJoin {
    fn round() -> Self {
        Self {
            inner: CoreLineJoin::Round,
        }
    }

    fn bevel() -> Self {
        Self {
            inner: CoreLineJoin::Bevel,
        }
    }

    fn miter(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["limit"])?;
        Ok(Self {
            inner: CoreLineJoin::Miter {
                limit: kw.req_float("limit")?,
            },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreLineJoin::Round => "round",
            CoreLineJoin::Bevel => "bevel",
            CoreLineJoin::Miter { .. } => "miter",
        };
        ruby.to_symbol(name)
    }

    fn limit(&self) -> Option<f64> {
        match &self.inner {
            CoreLineJoin::Miter { limit } => Some(*limit),
            _ => None,
        }
    }
}

fn line_join_arg(
    ruby: &Ruby,
    value: Value,
    name: &str,
    miter_limit: Option<f64>,
) -> Result<CoreLineJoin, Error> {
    if let Ok(obj) = Obj::<LineJoin>::try_convert(value) {
        return Ok(obj.inner.clone());
    }
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "round" => Ok(CoreLineJoin::Round),
        "bevel" => Ok(CoreLineJoin::Bevel),
        "miter" => match miter_limit {
            Some(limit) => Ok(CoreLineJoin::Miter { limit }),
            None => Err(arg_error(
                ruby,
                "join: :miter requires miter_limit (or pass a LineJoin.miter)",
            )),
        },
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :round, :bevel or :miter)"),
        )),
    }
}

// ---------------------------------------------------------------------------
// Dash
// ---------------------------------------------------------------------------

/// A resolved dash pattern in output units.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Dash", free_immediately, size)]
pub(crate) struct Dash {
    pub(crate) inner: CoreDash,
}

impl Dash {
    fn new(ruby: &Ruby, value: Value) -> Result<Self, Error> {
        let array = array_arg(ruby, value, "values")?;
        let mut values = Vec::with_capacity(array.len());
        for index in 0..array.len() {
            let item: Value = array.entry(index as isize)?;
            values.push(float_arg(ruby, item, "values")?);
        }
        Ok(Self {
            inner: CoreDash(values),
        })
    }

    fn values(ruby: &Ruby, rb_self: &Dash) -> RArray {
        ruby.ary_from_iter(rb_self.inner.0.iter().copied())
    }

    fn to_a(ruby: &Ruby, rb_self: &Dash) -> RArray {
        Self::values(ruby, rb_self)
    }
}

fn dash_arg(ruby: &Ruby, value: Value, name: &str) -> Result<CoreDash, Error> {
    if let Ok(obj) = Obj::<Dash>::try_convert(value) {
        return Ok(obj.inner.clone());
    }
    if let Some(array) = RArray::from_value(value) {
        let mut values = Vec::with_capacity(array.len());
        for index in 0..array.len() {
            let item: Value = array.entry(index as isize)?;
            values.push(float_arg(ruby, item, name)?);
        }
        return Ok(CoreDash(values));
    }
    Err(type_error(
        ruby,
        format!("{name} must be an Eikogram::Dash or an Array of Numerics"),
    ))
}

// ---------------------------------------------------------------------------
// Stroke
// ---------------------------------------------------------------------------

/// A stroke, resolved by the producing transformer.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Stroke", free_immediately, size)]
pub(crate) struct Stroke {
    pub(crate) inner: CoreStroke,
}

impl Stroke {
    fn solid(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(
            ruby,
            args,
            &["color", "width", "dash", "cap", "join", "miter_limit"],
        )?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        let width = coerce_width(ruby, kw.required("width")?, "width")?;
        let dash = match kw.get("dash") {
            None => None,
            Some(value) => Some(dash_arg(ruby, value, "dash")?),
        };
        let cap = match kw.get("cap") {
            None => None,
            Some(value) => Some(parse_line_cap(ruby, value, "cap")?),
        };
        let miter_limit = kw.opt_float("miter_limit")?;
        let join = match kw.get("join") {
            Some(value) => Some(line_join_arg(ruby, value, "join", miter_limit)?),
            None if miter_limit.is_some() => {
                return Err(arg_error(
                    ruby,
                    "miter_limit requires join: :miter (or a LineJoin.miter)",
                ));
            }
            None => None,
        };
        Ok(Self {
            inner: CoreStroke::Solid {
                color,
                width,
                dash,
                cap,
                join,
            },
        })
    }

    fn none_with_zero_width() -> Self {
        Self {
            inner: CoreStroke::NoneWithZeroWidth,
        }
    }

    fn from_fill(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["color"])?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        Ok(Self {
            inner: CoreStroke::FromFill { color },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreStroke::Solid { .. } => "solid",
            CoreStroke::NoneWithZeroWidth => "none_with_zero_width",
            CoreStroke::FromFill { .. } => "from_fill",
        };
        ruby.to_symbol(name)
    }

    fn color(&self) -> Option<Color> {
        match &self.inner {
            CoreStroke::Solid { color, .. } | CoreStroke::FromFill { color } => {
                Some(Color { inner: *color })
            }
            CoreStroke::NoneWithZeroWidth => None,
        }
    }

    fn width(&self) -> Option<Width> {
        match &self.inner {
            CoreStroke::Solid { width, .. } => Some(Width { inner: *width }),
            _ => None,
        }
    }

    fn dash(&self) -> Option<Dash> {
        match &self.inner {
            CoreStroke::Solid { dash, .. } => dash.as_ref().map(|dash| Dash {
                inner: dash.clone(),
            }),
            _ => None,
        }
    }

    fn cap(ruby: &Ruby, rb_self: &Self) -> Option<Symbol> {
        match &rb_self.inner {
            CoreStroke::Solid { cap, .. } => cap.map(|cap| ruby.to_symbol(line_cap_name(cap))),
            _ => None,
        }
    }

    fn join(&self) -> Option<LineJoin> {
        match &self.inner {
            CoreStroke::Solid { join, .. } => join.as_ref().map(|join| LineJoin {
                inner: join.clone(),
            }),
            _ => None,
        }
    }

    fn miter_limit(&self) -> Option<f64> {
        match &self.inner {
            CoreStroke::Solid {
                join: Some(CoreLineJoin::Miter { limit }),
                ..
            } => Some(*limit),
            _ => None,
        }
    }
}

fn stroke_arg(ruby: &Ruby, value: Value, name: &str) -> Result<CoreStroke, Error> {
    Ok(obj_arg::<Stroke>(ruby, value, name, "Stroke")?
        .inner
        .clone())
}

// ---------------------------------------------------------------------------
// PathPaint
// ---------------------------------------------------------------------------

/// The paint attached to a drawn shape: fill, stroke and an optional clip
/// reference.
#[derive(Clone, Default)]
#[magnus::wrap(class = "Eikogram::PathPaint", free_immediately, size)]
pub(crate) struct PathPaint {
    pub(crate) inner: CorePathPaint,
}

impl PathPaint {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["fill", "stroke", "clip", "stroke_from_fill"])?;
        let mut paint = CorePathPaint::default();
        if let Some(value) = kw.get("fill") {
            paint.fill = Some(fill_arg(ruby, value, "fill")?);
        }
        if let Some(value) = kw.get("stroke") {
            paint.stroke = Some(stroke_arg(ruby, value, "stroke")?);
        }
        if let Some(value) = kw.get("clip") {
            paint.clip = Some(crate::util::u32_arg(ruby, value, "clip")?);
        }
        paint.stroke_from_fill = kw.bool("stroke_from_fill", false)?;
        Ok(Self { inner: paint })
    }

    fn fill(&self) -> Option<Fill> {
        self.inner.fill.clone().map(|inner| Fill { inner })
    }

    fn stroke(&self) -> Option<Stroke> {
        self.inner.stroke.clone().map(|inner| Stroke { inner })
    }

    fn clip(&self) -> Option<u32> {
        self.inner.clip
    }

    fn stroke_from_fill(&self) -> bool {
        self.inner.stroke_from_fill
    }
}

// ---------------------------------------------------------------------------
// Arrangement
// ---------------------------------------------------------------------------

pub(crate) fn arrangement_name(arrangement: &CoreArrangement) -> &'static str {
    match arrangement {
        CoreArrangement::RegionStrokeFirst => "region_stroke_first",
        CoreArrangement::RegionFillFirst => "region_fill_first",
        CoreArrangement::ContourOpen { .. } => "contour_open",
        CoreArrangement::DeferredPath => "deferred_path",
        CoreArrangement::FormClosed => "form_closed",
        CoreArrangement::AttrMap => "attr_map",
        CoreArrangement::SolidRectFill => "solid_rect_fill",
        CoreArrangement::BareShape => "bare_shape",
    }
}

/// How a drawn shape's paint attaches to its geometry.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::Arrangement", free_immediately, size)]
pub(crate) struct Arrangement {
    pub(crate) inner: CoreArrangement,
}

impl Arrangement {
    fn region_stroke_first() -> Self {
        Self {
            inner: CoreArrangement::RegionStrokeFirst,
        }
    }

    fn region_fill_first() -> Self {
        Self {
            inner: CoreArrangement::RegionFillFirst,
        }
    }

    fn contour_open(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["leading_fill_space"])?;
        Ok(Self {
            inner: CoreArrangement::ContourOpen {
                leading_fill_space: kw.bool("leading_fill_space", false)?,
            },
        })
    }

    fn deferred_path() -> Self {
        Self {
            inner: CoreArrangement::DeferredPath,
        }
    }

    fn form_closed() -> Self {
        Self {
            inner: CoreArrangement::FormClosed,
        }
    }

    fn attr_map() -> Self {
        Self {
            inner: CoreArrangement::AttrMap,
        }
    }

    fn solid_rect_fill() -> Self {
        Self {
            inner: CoreArrangement::SolidRectFill,
        }
    }

    fn bare_shape() -> Self {
        Self {
            inner: CoreArrangement::BareShape,
        }
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(arrangement_name(&rb_self.inner))
    }

    fn leading_fill_space(&self) -> Option<bool> {
        match &self.inner {
            CoreArrangement::ContourOpen { leading_fill_space } => Some(*leading_fill_space),
            _ => None,
        }
    }
}

pub(crate) fn arrangement_arg(
    ruby: &Ruby,
    value: Value,
    name: &str,
) -> Result<CoreArrangement, Error> {
    if let Ok(obj) = Obj::<Arrangement>::try_convert(value) {
        return Ok(obj.inner);
    }
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "region_stroke_first" => Ok(CoreArrangement::RegionStrokeFirst),
        "region_fill_first" => Ok(CoreArrangement::RegionFillFirst),
        "contour_open" => Ok(CoreArrangement::ContourOpen {
            leading_fill_space: false,
        }),
        "deferred_path" => Ok(CoreArrangement::DeferredPath),
        "form_closed" => Ok(CoreArrangement::FormClosed),
        "attr_map" => Ok(CoreArrangement::AttrMap),
        "solid_rect_fill" => Ok(CoreArrangement::SolidRectFill),
        "bare_shape" => Ok(CoreArrangement::BareShape),
        other => Err(arg_error(
            ruby,
            format!(
                "unknown {name} {other:?} (expected an Eikogram::Arrangement or one of \
                 :region_stroke_first, :region_fill_first, :contour_open, \
                 :deferred_path, :form_closed, :attr_map, :solid_rect_fill, :bare_shape)"
            ),
        )),
    }
}

// ---------------------------------------------------------------------------
// Device paint
// ---------------------------------------------------------------------------

/// The resolved device pen: style bits, width and colour.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::DevicePen", free_immediately, size)]
pub(crate) struct DevicePen {
    pub(crate) inner: CoreDevicePen,
}

impl DevicePen {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["style", "width", "color"])?;
        let style = kw.req_u32("style")?;
        let width = crate::drawing::device_point_arg(ruby, kw.required("width")?, "width")?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        Ok(Self {
            inner: CoreDevicePen {
                style,
                width,
                color,
            },
        })
    }

    fn style(&self) -> u32 {
        self.inner.style
    }

    fn width(&self) -> DevicePoint {
        DevicePoint {
            inner: self.inner.width,
        }
    }

    fn color(&self) -> Color {
        Color {
            inner: self.inner.color,
        }
    }
}

/// The resolved device brush: a solid colour or a raster pattern reference.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::DeviceBrush", free_immediately, size)]
pub(crate) struct DeviceBrush {
    pub(crate) inner: CoreDeviceBrush,
}

impl DeviceBrush {
    fn solid(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["style", "color"])?;
        let style = kw.req_u32("style")?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        Ok(Self {
            inner: CoreDeviceBrush::Solid { style, color },
        })
    }

    fn pattern(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id"])?;
        let id = kw.req_string("id")?;
        Ok(Self {
            inner: CoreDeviceBrush::Pattern { id },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreDeviceBrush::Solid { .. } => "solid",
            CoreDeviceBrush::Pattern { .. } => "pattern",
        };
        ruby.to_symbol(name)
    }

    fn style(&self) -> Option<u32> {
        match &self.inner {
            CoreDeviceBrush::Solid { style, .. } => Some(*style),
            _ => None,
        }
    }

    fn color(&self) -> Option<Color> {
        match &self.inner {
            CoreDeviceBrush::Solid { color, .. } => Some(Color { inner: *color }),
            _ => None,
        }
    }

    fn id(&self) -> Option<String> {
        match &self.inner {
            CoreDeviceBrush::Pattern { id } => Some(id.clone()),
            _ => None,
        }
    }
}

/// The resolved device paint a drawn run selects.
#[derive(Clone, Default)]
#[magnus::wrap(class = "Eikogram::DevicePaint", free_immediately, size)]
pub(crate) struct DevicePaint {
    pub(crate) inner: CoreDevicePaint,
}

impl DevicePaint {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["pen", "brush", "miter_limit"])?;
        let mut paint = CoreDevicePaint::default();
        if let Some(pen) = kw.opt_object::<DevicePen>("pen", "DevicePen")? {
            paint.pen = Some(pen.inner);
        }
        if let Some(brush) = kw.opt_object::<DeviceBrush>("brush", "DeviceBrush")? {
            paint.brush = Some(brush.inner.clone());
        }
        if let Some(value) = kw.get("miter_limit") {
            let limit = f32::try_convert(value)
                .map_err(|_| type_error(ruby, "miter_limit must be a Numeric"))?;
            paint.miter_limit = Some(limit);
        }
        Ok(Self { inner: paint })
    }

    fn pen(&self) -> Option<DevicePen> {
        self.inner.pen.map(|inner| DevicePen { inner })
    }

    fn brush(&self) -> Option<DeviceBrush> {
        self.inner.brush.clone().map(|inner| DeviceBrush { inner })
    }

    fn miter_limit(&self) -> Option<f64> {
        self.inner.miter_limit.map(f64::from)
    }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub(crate) fn define(ruby: &Ruby, module: RModule) -> Result<(), Error> {
    let color = module.define_class("Color", ruby.class_object())?;
    color.define_singleton_method("new", function!(Color::new, -1))?;
    color.define_singleton_method("black", function!(Color::black, 0))?;
    color.define_singleton_method("white", function!(Color::white, 0))?;
    color.define_method("red", method!(Color::red, 0))?;
    color.define_method("green", method!(Color::green, 0))?;
    color.define_method("blue", method!(Color::blue, 0))?;
    color.define_method("to_a", method!(Color::to_a, 0))?;

    let fill_style = module.define_class("FillStyle", ruby.class_object())?;
    fill_style.define_singleton_method("none", function!(FillStyle::none, 0))?;
    fill_style.define_singleton_method("solid", function!(FillStyle::solid, -1))?;
    fill_style.define_singleton_method("pattern_ref", function!(FillStyle::pattern_ref, -1))?;
    fill_style.define_singleton_method("hatch_ref", function!(FillStyle::hatch_ref, -1))?;
    fill_style.define_method("kind", method!(FillStyle::kind, 0))?;
    fill_style.define_method("color", method!(FillStyle::color, 0))?;
    fill_style.define_method("id", method!(FillStyle::id, 0))?;

    let fill = module.define_class("Fill", ruby.class_object())?;
    fill.define_singleton_method("new", function!(Fill::new, -1))?;
    fill.define_singleton_method("none", function!(Fill::none, 0))?;
    fill.define_singleton_method("solid", function!(Fill::solid, -1))?;
    fill.define_singleton_method("pattern_ref", function!(Fill::pattern_ref, -1))?;
    fill.define_singleton_method("hatch_ref", function!(Fill::hatch_ref, -1))?;
    fill.define_method("style", method!(Fill::style, 0))?;
    fill.define_method("kind", method!(Fill::kind, 0))?;
    fill.define_method("color", method!(Fill::color, 0))?;
    fill.define_method("id", method!(Fill::id, 0))?;

    let width = module.define_class("Width", ruby.class_object())?;
    width.define_singleton_method("one_pixel", function!(Width::one_pixel, 0))?;
    width.define_singleton_method("one_legacy", function!(Width::one_legacy, 0))?;
    width.define_singleton_method("scaled", function!(Width::scaled, 1))?;
    width.define_singleton_method("count", function!(Width::count, 1))?;
    width.define_singleton_method("zero", function!(Width::zero, 0))?;
    width.define_method("kind", method!(Width::kind, 0))?;
    width.define_method("value", method!(Width::value, 0))?;

    let line_join = module.define_class("LineJoin", ruby.class_object())?;
    line_join.define_singleton_method("round", function!(LineJoin::round, 0))?;
    line_join.define_singleton_method("bevel", function!(LineJoin::bevel, 0))?;
    line_join.define_singleton_method("miter", function!(LineJoin::miter, -1))?;
    line_join.define_method("kind", method!(LineJoin::kind, 0))?;
    line_join.define_method("limit", method!(LineJoin::limit, 0))?;

    let dash = module.define_class("Dash", ruby.class_object())?;
    dash.define_singleton_method("new", function!(Dash::new, 1))?;
    dash.define_method("values", method!(Dash::values, 0))?;
    dash.define_method("to_a", method!(Dash::to_a, 0))?;

    let stroke = module.define_class("Stroke", ruby.class_object())?;
    stroke.define_singleton_method("solid", function!(Stroke::solid, -1))?;
    stroke.define_singleton_method(
        "none_with_zero_width",
        function!(Stroke::none_with_zero_width, 0),
    )?;
    stroke.define_singleton_method("from_fill", function!(Stroke::from_fill, -1))?;
    stroke.define_method("kind", method!(Stroke::kind, 0))?;
    stroke.define_method("color", method!(Stroke::color, 0))?;
    stroke.define_method("width", method!(Stroke::width, 0))?;
    stroke.define_method("dash", method!(Stroke::dash, 0))?;
    stroke.define_method("cap", method!(Stroke::cap, 0))?;
    stroke.define_method("join", method!(Stroke::join, 0))?;
    stroke.define_method("miter_limit", method!(Stroke::miter_limit, 0))?;

    let path_paint = module.define_class("PathPaint", ruby.class_object())?;
    path_paint.define_singleton_method("new", function!(PathPaint::new, -1))?;
    path_paint.define_method("fill", method!(PathPaint::fill, 0))?;
    path_paint.define_method("stroke", method!(PathPaint::stroke, 0))?;
    path_paint.define_method("clip", method!(PathPaint::clip, 0))?;
    path_paint.define_method("stroke_from_fill", method!(PathPaint::stroke_from_fill, 0))?;

    let arrangement = module.define_class("Arrangement", ruby.class_object())?;
    arrangement.define_singleton_method(
        "region_stroke_first",
        function!(Arrangement::region_stroke_first, 0),
    )?;
    arrangement.define_singleton_method(
        "region_fill_first",
        function!(Arrangement::region_fill_first, 0),
    )?;
    arrangement
        .define_singleton_method("contour_open", function!(Arrangement::contour_open, -1))?;
    arrangement
        .define_singleton_method("deferred_path", function!(Arrangement::deferred_path, 0))?;
    arrangement.define_singleton_method("form_closed", function!(Arrangement::form_closed, 0))?;
    arrangement.define_singleton_method("attr_map", function!(Arrangement::attr_map, 0))?;
    arrangement.define_singleton_method(
        "solid_rect_fill",
        function!(Arrangement::solid_rect_fill, 0),
    )?;
    arrangement.define_singleton_method("bare_shape", function!(Arrangement::bare_shape, 0))?;
    arrangement.define_method("kind", method!(Arrangement::kind, 0))?;
    arrangement.define_method(
        "leading_fill_space",
        method!(Arrangement::leading_fill_space, 0),
    )?;

    let device_pen = module.define_class("DevicePen", ruby.class_object())?;
    device_pen.define_singleton_method("new", function!(DevicePen::new, -1))?;
    device_pen.define_method("style", method!(DevicePen::style, 0))?;
    device_pen.define_method("width", method!(DevicePen::width, 0))?;
    device_pen.define_method("color", method!(DevicePen::color, 0))?;

    let device_brush = module.define_class("DeviceBrush", ruby.class_object())?;
    device_brush.define_singleton_method("solid", function!(DeviceBrush::solid, -1))?;
    device_brush.define_singleton_method("pattern", function!(DeviceBrush::pattern, -1))?;
    device_brush.define_method("kind", method!(DeviceBrush::kind, 0))?;
    device_brush.define_method("style", method!(DeviceBrush::style, 0))?;
    device_brush.define_method("color", method!(DeviceBrush::color, 0))?;
    device_brush.define_method("id", method!(DeviceBrush::id, 0))?;

    let device_paint = module.define_class("DevicePaint", ruby.class_object())?;
    device_paint.define_singleton_method("new", function!(DevicePaint::new, -1))?;
    device_paint.define_method("pen", method!(DevicePaint::pen, 0))?;
    device_paint.define_method("brush", method!(DevicePaint::brush, 0))?;
    device_paint.define_method("miter_limit", method!(DevicePaint::miter_limit, 0))?;

    Ok(())
}
