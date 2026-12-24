//! The drawing model: canvas, display-list items and drawn runs.

use magnus::prelude::*;
use magnus::typed_data::Obj;
use magnus::{function, method, Error, RArray, RModule, RString, Ruby, Symbol, Value};

use ::eikogram::{
    ArcForm as CoreArcForm, ArcKind as CoreArcKind, BareRect as CoreBareRect, Canvas as CoreCanvas,
    ClipDef as CoreClipDef, ClipShape as CoreClipShape, DevicePoint as CoreDevicePoint,
    DeviceRect as CoreDeviceRect, Draw as CoreDraw, DrawBody as CoreDrawBody,
    Drawing as CoreDrawing, FigurePaint as CoreFigurePaint, HatchPatternDef as CoreHatchPatternDef,
    ImageArrangement as CoreImageArrangement, ImageDraw as CoreImageDraw, Item as CoreItem,
    Matrix as CoreMatrix, PathDraw as CorePathDraw, PathPaint as CorePathPaint,
    PathProgram as CorePathProgram, Preamble as CorePreamble, Provenance as CoreProvenance,
    Raster as CoreRaster, RasterFormat as CoreRasterFormat,
    RasterPatternDef as CoreRasterPatternDef, ShapeDraw as CoreShapeDraw,
    ShapeKind as CoreShapeKind,
};

use crate::geometry::{path_geometry_arg, Matrix, PathGeometry};
use crate::paint::{
    arrangement_arg, color_arg, hatch_style_name, parse_hatch_style, Arrangement, Color,
    DevicePaint, PathPaint,
};
use crate::text::TextDraw;
use crate::util::{arg_error, array_arg, bytes_arg, coerce_string, obj_arg, Kw};

// ---------------------------------------------------------------------------
// Point / rect helpers (shared with the other modules)
// ---------------------------------------------------------------------------

pub(crate) fn device_point_arg(
    ruby: &Ruby,
    value: Value,
    name: &str,
) -> Result<CoreDevicePoint, Error> {
    Ok(obj_arg::<DevicePoint>(ruby, value, name, "DevicePoint")?.inner)
}

pub(crate) fn device_rect_arg(
    ruby: &Ruby,
    value: Value,
    name: &str,
) -> Result<CoreDeviceRect, Error> {
    Ok(obj_arg::<DeviceRect>(ruby, value, name, "DeviceRect")?.inner)
}

fn matrix_arg(ruby: &Ruby, value: Value, name: &str) -> Result<CoreMatrix, Error> {
    Ok(obj_arg::<Matrix>(ruby, value, name, "Matrix")?.inner)
}

// ---------------------------------------------------------------------------
// Preamble / Canvas
// ---------------------------------------------------------------------------

/// The preamble anchor: a translate applied to all content.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::Preamble", free_immediately, size)]
pub(crate) struct Preamble {
    pub(crate) inner: CorePreamble,
}

impl Preamble {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["tx", "ty"])?;
        Ok(Self {
            inner: CorePreamble {
                tx: kw.float("tx", 0.0)?,
                ty: kw.float("ty", 0.0)?,
            },
        })
    }

    fn tx(&self) -> f64 {
        self.inner.tx
    }

    fn ty(&self) -> f64 {
        self.inner.ty
    }
}

/// The drawing canvas: output dimensions and the preamble anchor.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Canvas", free_immediately, size)]
pub(crate) struct Canvas {
    pub(crate) inner: CoreCanvas,
}

impl Canvas {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(
            ruby,
            args,
            &[
                "width",
                "height",
                "preamble",
                "degenerate_y_repair",
                "alias_namespace",
                "scale",
            ],
        )?;
        let width = kw.req_float("width")?;
        let height = kw.req_float("height")?;
        let preamble = kw
            .opt_object::<Preamble>("preamble", "Preamble")?
            .map(|obj| obj.inner)
            .unwrap_or(CorePreamble { tx: 0.0, ty: 0.0 });
        Ok(Self {
            inner: CoreCanvas {
                width,
                height,
                preamble,
                degenerate_y_repair: kw.bool("degenerate_y_repair", false)?,
                alias_namespace: kw.bool("alias_namespace", false)?,
                scale: kw.opt_u64("scale")?.unwrap_or(1),
            },
        })
    }

    fn width(&self) -> f64 {
        self.inner.width
    }

    fn height(&self) -> f64 {
        self.inner.height
    }

    fn preamble(&self) -> Preamble {
        Preamble {
            inner: self.inner.preamble,
        }
    }

    fn degenerate_y_repair(&self) -> bool {
        self.inner.degenerate_y_repair
    }

    fn alias_namespace(&self) -> bool {
        self.inner.alias_namespace
    }

    fn scale(&self) -> u64 {
        self.inner.scale
    }
}

// ---------------------------------------------------------------------------
// DevicePoint / DeviceRect
// ---------------------------------------------------------------------------

/// A device-space point (resolved record coordinates).
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::DevicePoint", free_immediately, size)]
pub(crate) struct DevicePoint {
    pub(crate) inner: CoreDevicePoint,
}

impl DevicePoint {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y"])?;
        Ok(Self {
            inner: CoreDevicePoint {
                x: kw.req_i64("x")?,
                y: kw.req_i64("y")?,
            },
        })
    }

    fn x(&self) -> i64 {
        self.inner.x
    }

    fn y(&self) -> i64 {
        self.inner.y
    }
}

/// A device-space rectangle (resolved record coordinates).
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::DeviceRect", free_immediately, size)]
pub(crate) struct DeviceRect {
    pub(crate) inner: CoreDeviceRect,
}

impl DeviceRect {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["left", "top", "right", "bottom"])?;
        Ok(Self {
            inner: CoreDeviceRect {
                left: kw.req_i64("left")?,
                top: kw.req_i64("top")?,
                right: kw.req_i64("right")?,
                bottom: kw.req_i64("bottom")?,
            },
        })
    }

    fn left(&self) -> i64 {
        self.inner.left
    }

    fn top(&self) -> i64 {
        self.inner.top
    }

    fn right(&self) -> i64 {
        self.inner.right
    }

    fn bottom(&self) -> i64 {
        self.inner.bottom
    }
}

// ---------------------------------------------------------------------------
// ClipShape / ClipDef
// ---------------------------------------------------------------------------

/// The clip shape: bounds or carried path geometry.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::ClipShape", free_immediately, size)]
pub(crate) struct ClipShape {
    pub(crate) inner: CoreClipShape,
}

impl ClipShape {
    fn bounds(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["geometry"])?;
        let geometry = path_geometry_arg(ruby, kw.required("geometry")?, "geometry")?;
        Ok(Self {
            inner: CoreClipShape::Bounds(geometry),
        })
    }

    fn path(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["geometry"])?;
        let geometry = path_geometry_arg(ruby, kw.required("geometry")?, "geometry")?;
        Ok(Self {
            inner: CoreClipShape::Path(geometry),
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreClipShape::Bounds(_) => "bounds",
            CoreClipShape::Path(_) => "path",
        };
        ruby.to_symbol(name)
    }

    fn geometry(&self) -> PathGeometry {
        let geometry = match &self.inner {
            CoreClipShape::Bounds(geometry) | CoreClipShape::Path(geometry) => geometry.clone(),
        };
        PathGeometry::wrap(geometry)
    }
}

/// A clip definition: an id plus the clip shape.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::ClipDef", free_immediately, size)]
pub(crate) struct ClipDef {
    pub(crate) inner: CoreClipDef,
}

impl ClipDef {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id", "shape"])?;
        let id = kw.req_u32("id")?;
        let shape = kw
            .req_object::<ClipShape>("shape", "ClipShape")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreClipDef { id, shape },
        })
    }

    fn id(&self) -> u32 {
        self.inner.id
    }

    fn shape(&self) -> ClipShape {
        ClipShape {
            inner: self.inner.shape.clone(),
        }
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner.shape {
            CoreClipShape::Bounds(_) => "bounds",
            CoreClipShape::Path(_) => "path",
        };
        ruby.to_symbol(name)
    }

    fn geometry(&self) -> PathGeometry {
        self.shape().geometry()
    }
}

// ---------------------------------------------------------------------------
// RasterFormat / Raster
// ---------------------------------------------------------------------------

/// The payload format of a raster reference.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::RasterFormat", free_immediately, size)]
pub(crate) struct RasterFormat {
    pub(crate) inner: CoreRasterFormat,
}

impl RasterFormat {
    fn png() -> Self {
        Self {
            inner: CoreRasterFormat::Png,
        }
    }

    fn jpeg(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["zero_padded"])?;
        Ok(Self {
            inner: CoreRasterFormat::Jpeg {
                zero_padded: kw.bool("zero_padded", false)?,
            },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreRasterFormat::Png => "png",
            CoreRasterFormat::Jpeg { .. } => "jpeg",
        };
        ruby.to_symbol(name)
    }

    fn zero_padded(&self) -> Option<bool> {
        match &self.inner {
            CoreRasterFormat::Jpeg { zero_padded } => Some(*zero_padded),
            CoreRasterFormat::Png => None,
        }
    }
}

/// An embedded raster payload: opaque bytes plus their format.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Raster", free_immediately, size)]
pub(crate) struct Raster {
    pub(crate) inner: CoreRaster,
}

impl Raster {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["format", "payload", "zero_padded"])?;
        let format_value = kw.required("format")?;
        let format = if let Ok(obj) = Obj::<RasterFormat>::try_convert(format_value) {
            obj.inner.clone()
        } else {
            let text = coerce_string(ruby, format_value, "format")?.to_ascii_lowercase();
            match text.as_str() {
                "png" => CoreRasterFormat::Png,
                "jpeg" => CoreRasterFormat::Jpeg {
                    zero_padded: kw.bool("zero_padded", false)?,
                },
                other => {
                    return Err(arg_error(
                        ruby,
                        format!("unknown format {other:?} (expected :png or :jpeg)"),
                    ));
                }
            }
        };
        let payload = bytes_arg(ruby, kw.required("payload")?, "payload")?;
        Ok(Self {
            inner: CoreRaster { format, payload },
        })
    }

    fn format(&self) -> RasterFormat {
        RasterFormat {
            inner: self.inner.format.clone(),
        }
    }

    /// The payload bytes (ASCII-8BIT).
    fn payload(ruby: &Ruby, rb_self: &Raster) -> RString {
        ruby.str_from_slice(&rb_self.inner.payload)
    }
}

/// A raster pattern definition: an embedded image plus the pattern wrapper.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::RasterPatternDef", free_immediately, size)]
pub(crate) struct RasterPatternDef {
    pub(crate) inner: CoreRasterPatternDef,
}

impl RasterPatternDef {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id", "raster", "width", "height"])?;
        let id = kw.req_u32("id")?;
        let raster = kw.req_object::<Raster>("raster", "Raster")?.inner.clone();
        let width = kw.req_i64("width")?;
        let height = kw.req_i64("height")?;
        Ok(Self {
            inner: CoreRasterPatternDef {
                id,
                raster,
                width,
                height,
            },
        })
    }

    fn id(&self) -> u32 {
        self.inner.id
    }

    fn raster(&self) -> Raster {
        Raster {
            inner: self.inner.raster.clone(),
        }
    }

    fn width(&self) -> i64 {
        self.inner.width
    }

    fn height(&self) -> i64 {
        self.inner.height
    }
}

/// A hatch pattern definition: the tile geometry drawn in the hatch colour.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::HatchPatternDef", free_immediately, size)]
pub(crate) struct HatchPatternDef {
    pub(crate) inner: CoreHatchPatternDef,
}

impl HatchPatternDef {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["id", "style", "foreground", "background"])?;
        let id = kw.req_string("id")?;
        let style = parse_hatch_style(ruby, kw.required("style")?, "style")?;
        let foreground = color_arg(ruby, kw.required("foreground")?, "foreground")?;
        let background = match kw.get("background") {
            None => None,
            Some(value) => Some(color_arg(ruby, value, "background")?),
        };
        Ok(Self {
            inner: CoreHatchPatternDef {
                id,
                style,
                foreground,
                background,
            },
        })
    }

    fn id(&self) -> String {
        self.inner.id.clone()
    }

    fn style(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(hatch_style_name(rb_self.inner.style))
    }

    fn foreground(&self) -> Color {
        Color {
            inner: self.inner.foreground,
        }
    }

    fn background(&self) -> Option<Color> {
        self.inner.background.map(|color| Color { inner: color })
    }
}

// ---------------------------------------------------------------------------
// ShapeKind / ShapeDraw
// ---------------------------------------------------------------------------

/// Rect-family geometry in output space.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::ShapeKind", free_immediately, size)]
pub(crate) struct ShapeKind {
    pub(crate) inner: CoreShapeKind,
}

impl ShapeKind {
    fn rect(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y", "width", "height"])?;
        Ok(Self {
            inner: CoreShapeKind::Rect {
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
                width: kw.req_float("width")?,
                height: kw.req_float("height")?,
            },
        })
    }

    fn rounded_rect(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y", "width", "height", "rx", "ry"])?;
        Ok(Self {
            inner: CoreShapeKind::RoundedRect {
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
                width: kw.req_float("width")?,
                height: kw.req_float("height")?,
                rx: kw.req_float("rx")?,
                ry: kw.req_float("ry")?,
            },
        })
    }

    fn ellipse(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["cx", "cy", "rx", "ry"])?;
        Ok(Self {
            inner: CoreShapeKind::Ellipse {
                cx: kw.req_float("cx")?,
                cy: kw.req_float("cy")?,
                rx: kw.req_float("rx")?,
                ry: kw.req_float("ry")?,
            },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match rb_self.inner {
            CoreShapeKind::Rect { .. } => "rect",
            CoreShapeKind::RoundedRect { .. } => "rounded_rect",
            CoreShapeKind::Ellipse { .. } => "ellipse",
        };
        ruby.to_symbol(name)
    }

    fn x(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::Rect { x, .. } | CoreShapeKind::RoundedRect { x, .. } => Some(x),
            CoreShapeKind::Ellipse { .. } => None,
        }
    }

    fn y(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::Rect { y, .. } | CoreShapeKind::RoundedRect { y, .. } => Some(y),
            CoreShapeKind::Ellipse { .. } => None,
        }
    }

    fn width(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::Rect { width, .. } | CoreShapeKind::RoundedRect { width, .. } => {
                Some(width)
            }
            CoreShapeKind::Ellipse { .. } => None,
        }
    }

    fn height(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::Rect { height, .. } | CoreShapeKind::RoundedRect { height, .. } => {
                Some(height)
            }
            CoreShapeKind::Ellipse { .. } => None,
        }
    }

    fn rx(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::RoundedRect { rx, .. } | CoreShapeKind::Ellipse { rx, .. } => Some(rx),
            CoreShapeKind::Rect { .. } => None,
        }
    }

    fn ry(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::RoundedRect { ry, .. } | CoreShapeKind::Ellipse { ry, .. } => Some(ry),
            CoreShapeKind::Rect { .. } => None,
        }
    }

    fn cx(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::Ellipse { cx, .. } => Some(cx),
            _ => None,
        }
    }

    fn cy(&self) -> Option<f64> {
        match self.inner {
            CoreShapeKind::Ellipse { cy, .. } => Some(cy),
            _ => None,
        }
    }
}

/// The geometry of a drawn shape.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::ShapeDraw", free_immediately, size)]
pub(crate) struct ShapeDraw {
    pub(crate) inner: CoreShapeDraw,
}

impl ShapeDraw {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["kind"])?;
        let kind = kw.req_object::<ShapeKind>("kind", "ShapeKind")?.inner;
        Ok(Self {
            inner: CoreShapeDraw { kind },
        })
    }

    fn rect(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        Ok(Self {
            inner: CoreShapeDraw {
                kind: ShapeKind::rect(ruby, args)?.inner,
            },
        })
    }

    fn rounded_rect(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        Ok(Self {
            inner: CoreShapeDraw {
                kind: ShapeKind::rounded_rect(ruby, args)?.inner,
            },
        })
    }

    fn ellipse(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        Ok(Self {
            inner: CoreShapeDraw {
                kind: ShapeKind::ellipse(ruby, args)?.inner,
            },
        })
    }

    fn kind(&self) -> ShapeKind {
        ShapeKind {
            inner: self.inner.kind,
        }
    }
}

// ---------------------------------------------------------------------------
// ArcKind / ArcForm
// ---------------------------------------------------------------------------

fn parse_arc_kind(ruby: &Ruby, value: Value, name: &str) -> Result<CoreArcKind, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "arc" => Ok(CoreArcKind::Arc),
        "chord" => Ok(CoreArcKind::Chord),
        "pie" => Ok(CoreArcKind::Pie),
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :arc, :chord or :pie)"),
        )),
    }
}

fn arc_kind_name(kind: CoreArcKind) -> &'static str {
    match kind {
        CoreArcKind::Arc => "arc",
        CoreArcKind::Chord => "chord",
        CoreArcKind::Pie => "pie",
    }
}

/// A native circular arc form, resolved in device units.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::ArcForm", free_immediately, size)]
pub(crate) struct ArcForm {
    pub(crate) inner: CoreArcForm,
}

impl ArcForm {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(
            ruby,
            args,
            &[
                "kind",
                "clockwise",
                "prefix",
                "finish",
                "arc_box",
                "start",
                "end",
            ],
        )?;
        let kind = parse_arc_kind(ruby, kw.required("kind")?, "kind")?;
        let clockwise = kw.req_bool("clockwise")?;
        let prefix = device_point_arg(ruby, kw.required("prefix")?, "prefix")?;
        let finish = device_point_arg(ruby, kw.required("finish")?, "finish")?;
        let arc_box = device_rect_arg(ruby, kw.required("arc_box")?, "arc_box")?;
        let start = device_point_arg(ruby, kw.required("start")?, "start")?;
        let end = device_point_arg(ruby, kw.required("end")?, "end")?;
        Ok(Self {
            inner: CoreArcForm {
                kind,
                clockwise,
                prefix,
                finish,
                arc_box,
                start,
                end,
            },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        ruby.to_symbol(arc_kind_name(rb_self.inner.kind))
    }

    fn clockwise(&self) -> bool {
        self.inner.clockwise
    }

    fn prefix(&self) -> DevicePoint {
        DevicePoint {
            inner: self.inner.prefix,
        }
    }

    fn finish(&self) -> DevicePoint {
        DevicePoint {
            inner: self.inner.finish,
        }
    }

    fn arc_box(&self) -> DeviceRect {
        DeviceRect {
            inner: self.inner.arc_box,
        }
    }

    fn start(&self) -> DevicePoint {
        DevicePoint {
            inner: self.inner.start,
        }
    }

    fn end(&self) -> DevicePoint {
        DevicePoint {
            inner: self.inner.end,
        }
    }
}

// ---------------------------------------------------------------------------
// PathProgram
// ---------------------------------------------------------------------------

fn parse_figure_paint(ruby: &Ruby, value: Value, name: &str) -> Result<CoreFigurePaint, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "fill" => Ok(CoreFigurePaint::Fill),
        "stroke" => Ok(CoreFigurePaint::Stroke),
        "stroke_fill" => Ok(CoreFigurePaint::StrokeFill),
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :fill, :stroke or :stroke_fill)"),
        )),
    }
}

fn figure_paint_name(paint: CoreFigurePaint) -> &'static str {
    match paint {
        CoreFigurePaint::Fill => "fill",
        CoreFigurePaint::Stroke => "stroke",
        CoreFigurePaint::StrokeFill => "stroke_fill",
    }
}

/// The drawing program a resolved path run expresses.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::PathProgram", free_immediately, size)]
pub(crate) struct PathProgram {
    pub(crate) inner: CorePathProgram,
}

impl PathProgram {
    fn polygon() -> Self {
        Self {
            inner: CorePathProgram::Polygon,
        }
    }

    fn polyline() -> Self {
        Self {
            inner: CorePathProgram::Polyline,
        }
    }

    fn curves_per_contour() -> Self {
        Self {
            inner: CorePathProgram::CurvesPerContour,
        }
    }

    fn line_from_current() -> Self {
        Self {
            inner: CorePathProgram::LineFromCurrent,
        }
    }

    fn curve_from_current() -> Self {
        Self {
            inner: CorePathProgram::CurveFromCurrent,
        }
    }

    fn multi_contour(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["closed"])?;
        Ok(Self {
            inner: CorePathProgram::MultiContour {
                closed: kw.bool("closed", false)?,
            },
        })
    }

    fn figure(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["paint", "pending", "closed_regions"])?;
        let paint = parse_figure_paint(ruby, kw.required("paint")?, "paint")?;
        Ok(Self {
            inner: CorePathProgram::Figure {
                paint,
                pending: kw.bool("pending", false)?,
                closed_regions: kw.bool("closed_regions", false)?,
            },
        })
    }

    fn segments() -> Self {
        Self {
            inner: CorePathProgram::Segments,
        }
    }

    fn blit(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["extent"])?;
        let extent = device_point_arg(ruby, kw.required("extent")?, "extent")?;
        Ok(Self {
            inner: CorePathProgram::Blit { extent },
        })
    }

    fn poly_bezier(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["prefix"])?;
        let prefix = kw
            .opt_object::<DevicePoint>("prefix", "DevicePoint")?
            .map(|obj| obj.inner);
        Ok(Self {
            inner: CorePathProgram::PolyBezier { prefix },
        })
    }

    fn circular(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["arc_form"])?;
        let arc_form = kw.req_object::<ArcForm>("arc_form", "ArcForm")?.inner;
        Ok(Self {
            inner: CorePathProgram::Circular(arc_form),
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CorePathProgram::Polygon => "polygon",
            CorePathProgram::Polyline => "polyline",
            CorePathProgram::CurvesPerContour => "curves_per_contour",
            CorePathProgram::LineFromCurrent => "line_from_current",
            CorePathProgram::CurveFromCurrent => "curve_from_current",
            CorePathProgram::MultiContour { .. } => "multi_contour",
            CorePathProgram::Figure { .. } => "figure",
            CorePathProgram::Segments => "segments",
            CorePathProgram::Blit { .. } => "blit",
            CorePathProgram::PolyBezier { .. } => "poly_bezier",
            CorePathProgram::Circular(_) => "circular",
        };
        ruby.to_symbol(name)
    }

    fn closed(&self) -> Option<bool> {
        match self.inner {
            CorePathProgram::MultiContour { closed } => Some(closed),
            _ => None,
        }
    }

    fn paint(ruby: &Ruby, rb_self: &Self) -> Option<Symbol> {
        match rb_self.inner {
            CorePathProgram::Figure { paint, .. } => Some(ruby.to_symbol(figure_paint_name(paint))),
            _ => None,
        }
    }

    fn pending(&self) -> Option<bool> {
        match self.inner {
            CorePathProgram::Figure { pending, .. } => Some(pending),
            _ => None,
        }
    }

    fn closed_regions(&self) -> Option<bool> {
        match self.inner {
            CorePathProgram::Figure { closed_regions, .. } => Some(closed_regions),
            _ => None,
        }
    }

    fn extent(&self) -> Option<DevicePoint> {
        match self.inner {
            CorePathProgram::Blit { extent } => Some(DevicePoint { inner: extent }),
            _ => None,
        }
    }

    fn prefix(&self) -> Option<DevicePoint> {
        match self.inner {
            CorePathProgram::PolyBezier { prefix } => {
                prefix.map(|point| DevicePoint { inner: point })
            }
            _ => None,
        }
    }

    fn arc_form(&self) -> Option<ArcForm> {
        match self.inner {
            CorePathProgram::Circular(arc_form) => Some(ArcForm { inner: arc_form }),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// ImageArrangement / ImageDraw
// ---------------------------------------------------------------------------

/// Placement of an embedded image, per authoring family.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::ImageArrangement", free_immediately, size)]
pub(crate) struct ImageArrangement {
    pub(crate) inner: CoreImageArrangement,
}

impl ImageArrangement {
    fn calibrated(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["width", "height", "x", "y"])?;
        Ok(Self {
            inner: CoreImageArrangement::Calibrated {
                width: kw.req_float("width")?,
                height: kw.req_float("height")?,
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
            },
        })
    }

    fn placed(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y", "width", "height"])?;
        Ok(Self {
            inner: CoreImageArrangement::Placed {
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
                width: kw.req_float("width")?,
                height: kw.req_float("height")?,
            },
        })
    }

    fn body_bounds(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y", "width", "height"])?;
        Ok(Self {
            inner: CoreImageArrangement::BodyBounds {
                x: kw.req_i64("x")?,
                y: kw.req_float("y")?,
                width: kw.req_i64("width")?,
                height: kw.req_i64("height")?,
            },
        })
    }

    fn device(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["bounds", "destination", "extent"])?;
        Ok(Self {
            inner: CoreImageArrangement::Device {
                bounds: device_rect_arg(ruby, kw.required("bounds")?, "bounds")?,
                destination: device_point_arg(ruby, kw.required("destination")?, "destination")?,
                extent: device_point_arg(ruby, kw.required("extent")?, "extent")?,
            },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreImageArrangement::Calibrated { .. } => "calibrated",
            CoreImageArrangement::Placed { .. } => "placed",
            CoreImageArrangement::BodyBounds { .. } => "body_bounds",
            CoreImageArrangement::Device { .. } => "device",
        };
        ruby.to_symbol(name)
    }

    fn x(&self) -> Option<f64> {
        match &self.inner {
            CoreImageArrangement::Calibrated { x, .. } | CoreImageArrangement::Placed { x, .. } => {
                Some(*x)
            }
            CoreImageArrangement::BodyBounds { x, .. } => Some(*x as f64),
            CoreImageArrangement::Device { .. } => None,
        }
    }

    fn y(&self) -> Option<f64> {
        match &self.inner {
            CoreImageArrangement::Calibrated { y, .. } | CoreImageArrangement::Placed { y, .. } => {
                Some(*y)
            }
            CoreImageArrangement::BodyBounds { y, .. } => Some(*y),
            CoreImageArrangement::Device { .. } => None,
        }
    }

    fn width(&self) -> Option<f64> {
        match &self.inner {
            CoreImageArrangement::Calibrated { width, .. }
            | CoreImageArrangement::Placed { width, .. } => Some(*width),
            CoreImageArrangement::BodyBounds { width, .. } => Some(*width as f64),
            CoreImageArrangement::Device { .. } => None,
        }
    }

    fn height(&self) -> Option<f64> {
        match &self.inner {
            CoreImageArrangement::Calibrated { height, .. }
            | CoreImageArrangement::Placed { height, .. } => Some(*height),
            CoreImageArrangement::BodyBounds { height, .. } => Some(*height as f64),
            CoreImageArrangement::Device { .. } => None,
        }
    }

    fn bounds(&self) -> Option<DeviceRect> {
        match &self.inner {
            CoreImageArrangement::Device { bounds, .. } => Some(DeviceRect { inner: *bounds }),
            _ => None,
        }
    }

    fn destination(&self) -> Option<DevicePoint> {
        match &self.inner {
            CoreImageArrangement::Device { destination, .. } => Some(DevicePoint {
                inner: *destination,
            }),
            _ => None,
        }
    }

    fn extent(&self) -> Option<DevicePoint> {
        match &self.inner {
            CoreImageArrangement::Device { extent, .. } => Some(DevicePoint { inner: *extent }),
            _ => None,
        }
    }
}

/// A placed embedded image: the raster payload plus its resolved placement.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::ImageDraw", free_immediately, size)]
pub(crate) struct ImageDraw {
    pub(crate) inner: CoreImageDraw,
}

impl ImageDraw {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["raster", "arrangement"])?;
        let raster = kw.req_object::<Raster>("raster", "Raster")?.inner.clone();
        let arrangement = kw
            .req_object::<ImageArrangement>("arrangement", "ImageArrangement")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreImageDraw {
                raster,
                arrangement,
            },
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner.arrangement {
            CoreImageArrangement::Calibrated { .. } => "calibrated",
            CoreImageArrangement::Placed { .. } => "placed",
            CoreImageArrangement::BodyBounds { .. } => "body_bounds",
            CoreImageArrangement::Device { .. } => "device",
        };
        ruby.to_symbol(name)
    }

    fn raster(&self) -> Raster {
        Raster {
            inner: self.inner.raster.clone(),
        }
    }

    fn arrangement(&self) -> ImageArrangement {
        ImageArrangement {
            inner: self.inner.arrangement.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// BareRect / Provenance
// ---------------------------------------------------------------------------

/// The provenance rectangle: attribute values in carried textual form.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::BareRect", free_immediately, size)]
pub(crate) struct BareRect {
    pub(crate) inner: CoreBareRect,
}

impl BareRect {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y", "width", "height", "fill"])?;
        Ok(Self {
            inner: CoreBareRect {
                x: kw.req_string("x")?,
                y: kw.req_string("y")?,
                width: kw.req_string("width")?,
                height: kw.req_string("height")?,
                fill: kw.req_string("fill")?,
            },
        })
    }

    fn x(&self) -> String {
        self.inner.x.clone()
    }

    fn y(&self) -> String {
        self.inner.y.clone()
    }

    fn width(&self) -> String {
        self.inner.width.clone()
    }

    fn height(&self) -> String {
        self.inner.height.clone()
    }

    fn fill(&self) -> String {
        self.inner.fill.clone()
    }
}

/// A drawn run's carried provenance payload.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Provenance", free_immediately, size)]
pub(crate) struct Provenance {
    pub(crate) inner: CoreProvenance,
}

impl Provenance {
    fn rect_text(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["rect"])?;
        let rect = kw.req_object::<BareRect>("rect", "BareRect")?.inner.clone();
        Ok(Self {
            inner: CoreProvenance::RectText(rect),
        })
    }

    fn stroke_color(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["color"])?;
        let color = color_arg(ruby, kw.required("color")?, "color")?;
        Ok(Self {
            inner: CoreProvenance::StrokeColor(color),
        })
    }

    fn jpeg() -> Self {
        Self {
            inner: CoreProvenance::Jpeg,
        }
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreProvenance::RectText(_) => "rect_text",
            CoreProvenance::StrokeColor(_) => "stroke_color",
            CoreProvenance::Jpeg => "jpeg",
        };
        ruby.to_symbol(name)
    }

    fn rect(&self) -> Option<BareRect> {
        match &self.inner {
            CoreProvenance::RectText(rect) => Some(BareRect {
                inner: rect.clone(),
            }),
            _ => None,
        }
    }

    fn color(&self) -> Option<Color> {
        match &self.inner {
            CoreProvenance::StrokeColor(color) => Some(Color { inner: *color }),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// DrawBody / PathDraw / Draw
// ---------------------------------------------------------------------------

/// The drawn geometry of a run.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::DrawBody", free_immediately, size)]
pub(crate) struct DrawBody {
    pub(crate) inner: CoreDrawBody,
}

impl DrawBody {
    fn shape(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["shape"])?;
        let shape = kw
            .req_object::<ShapeDraw>("shape", "ShapeDraw")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreDrawBody::Shape(shape),
        })
    }

    fn path(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["path"])?;
        let path = kw.req_object::<PathDraw>("path", "PathDraw")?.inner.clone();
        Ok(Self {
            inner: CoreDrawBody::Path(path),
        })
    }

    fn text(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["text"])?;
        let text = kw.req_object::<TextDraw>("text", "TextDraw")?.inner.clone();
        Ok(Self {
            inner: CoreDrawBody::Text(text),
        })
    }

    fn image(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["image"])?;
        let image = kw
            .req_object::<ImageDraw>("image", "ImageDraw")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreDrawBody::Image(image),
        })
    }

    fn bare_rect(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["bare_rect"])?;
        let rect = kw
            .req_object::<BareRect>("bare_rect", "BareRect")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreDrawBody::BareRect(rect),
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreDrawBody::Shape(_) => "shape",
            CoreDrawBody::Path(_) => "path",
            CoreDrawBody::Text(_) => "text",
            CoreDrawBody::Image(_) => "image",
            CoreDrawBody::BareRect(_) => "bare_rect",
        };
        ruby.to_symbol(name)
    }

    fn shape_value(&self) -> Option<ShapeDraw> {
        match &self.inner {
            CoreDrawBody::Shape(shape) => Some(ShapeDraw {
                inner: shape.clone(),
            }),
            _ => None,
        }
    }

    fn path_value(&self) -> Option<PathDraw> {
        match &self.inner {
            CoreDrawBody::Path(path) => Some(PathDraw {
                inner: path.clone(),
            }),
            _ => None,
        }
    }

    fn text_value(&self) -> Option<TextDraw> {
        match &self.inner {
            CoreDrawBody::Text(text) => Some(TextDraw {
                inner: text.clone(),
            }),
            _ => None,
        }
    }

    fn image_value(&self) -> Option<ImageDraw> {
        match &self.inner {
            CoreDrawBody::Image(image) => Some(ImageDraw {
                inner: image.clone(),
            }),
            _ => None,
        }
    }

    fn bare_rect_value(&self) -> Option<BareRect> {
        match &self.inner {
            CoreDrawBody::BareRect(rect) => Some(BareRect {
                inner: rect.clone(),
            }),
            _ => None,
        }
    }
}

/// Path geometry plus its drawing program when one is resolved.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::PathDraw", free_immediately, size)]
pub(crate) struct PathDraw {
    pub(crate) inner: CorePathDraw,
}

impl PathDraw {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["geometry", "program"])?;
        let geometry = path_geometry_arg(ruby, kw.required("geometry")?, "geometry")?;
        let program = kw
            .opt_object::<PathProgram>("program", "PathProgram")?
            .map(|obj| obj.inner);
        Ok(Self {
            inner: CorePathDraw { geometry, program },
        })
    }

    fn geometry(&self) -> PathGeometry {
        PathGeometry::wrap(self.inner.geometry.clone())
    }

    fn program(&self) -> Option<PathProgram> {
        self.inner.program.map(|inner| PathProgram { inner })
    }
}

/// A drawn run: geometry, paint and the authoring arrangement.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Draw", free_immediately, size)]
pub(crate) struct Draw {
    pub(crate) inner: CoreDraw,
}

impl Draw {
    #[allow(clippy::too_many_lines)]
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(
            ruby,
            args,
            &[
                "paint",
                "arrangement",
                "body",
                "origin",
                "scale",
                "clip_bracket",
                "clip_join",
                "world_transform",
                "provenance",
                "device_paint",
            ],
        )?;
        let paint = match kw.get("paint") {
            Some(value) => obj_arg::<PathPaint>(ruby, value, "paint", "PathPaint")?
                .inner
                .clone(),
            None => CorePathPaint::default(),
        };
        let arrangement = match kw.get("arrangement") {
            Some(value) => arrangement_arg(ruby, value, "arrangement")?,
            None => ::eikogram::Arrangement::RegionFillFirst,
        };
        let body = kw.req_object::<DrawBody>("body", "DrawBody")?.inner.clone();
        let origin = kw
            .opt_object::<DevicePoint>("origin", "DevicePoint")?
            .map(|obj| obj.inner);
        let scale = kw.opt_u64("scale")?;
        let clip_bracket = kw
            .opt_object::<DeviceRect>("clip_bracket", "DeviceRect")?
            .map(|obj| obj.inner);
        let clip_join = kw.bool("clip_join", false)?;
        let world_transform = match kw.get("world_transform") {
            Some(value) => Some(matrix_arg(ruby, value, "world_transform")?),
            None => None,
        };
        let provenance = kw
            .opt_object::<Provenance>("provenance", "Provenance")?
            .map(|obj| obj.inner.clone());
        let device_paint = kw
            .opt_object::<DevicePaint>("device_paint", "DevicePaint")?
            .map(|obj| obj.inner.clone());
        Ok(Self {
            inner: CoreDraw {
                paint,
                arrangement,
                body,
                origin,
                scale,
                clip_bracket,
                clip_join,
                world_transform,
                provenance,
                device_paint,
            },
        })
    }

    fn paint(&self) -> PathPaint {
        PathPaint {
            inner: self.inner.paint.clone(),
        }
    }

    fn arrangement(&self) -> Arrangement {
        Arrangement {
            inner: self.inner.arrangement,
        }
    }

    fn body(&self) -> DrawBody {
        DrawBody {
            inner: self.inner.body.clone(),
        }
    }

    fn origin(&self) -> Option<DevicePoint> {
        self.inner.origin.map(|inner| DevicePoint { inner })
    }

    fn scale(&self) -> Option<u64> {
        self.inner.scale
    }

    fn clip_bracket(&self) -> Option<DeviceRect> {
        self.inner.clip_bracket.map(|inner| DeviceRect { inner })
    }

    fn clip_join(&self) -> bool {
        self.inner.clip_join
    }

    fn world_transform(&self) -> Option<Matrix> {
        self.inner.world_transform.map(|inner| Matrix { inner })
    }

    fn provenance(&self) -> Option<Provenance> {
        self.inner
            .provenance
            .clone()
            .map(|inner| Provenance { inner })
    }

    fn device_paint(&self) -> Option<DevicePaint> {
        self.inner
            .device_paint
            .clone()
            .map(|inner| DevicePaint { inner })
    }
}

// ---------------------------------------------------------------------------
// Item
// ---------------------------------------------------------------------------

/// One display-list item.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Item", free_immediately, size)]
pub(crate) struct Item {
    pub(crate) inner: CoreItem,
}

impl Item {
    fn group_open(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["transform"])?;
        let transform = matrix_arg(ruby, kw.required("transform")?, "transform")?;
        Ok(Self {
            inner: CoreItem::GroupOpen { transform },
        })
    }

    fn group_close() -> Self {
        Self {
            inner: CoreItem::GroupClose,
        }
    }

    fn state_push() -> Self {
        Self {
            inner: CoreItem::StatePush,
        }
    }

    fn state_pop() -> Self {
        Self {
            inner: CoreItem::StatePop,
        }
    }

    fn define_clip(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["clip"])?;
        let clip = kw.req_object::<ClipDef>("clip", "ClipDef")?.inner.clone();
        Ok(Self {
            inner: CoreItem::DefineClip(clip),
        })
    }

    fn define_raster_pattern(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["pattern"])?;
        let pattern = kw
            .req_object::<RasterPatternDef>("pattern", "RasterPatternDef")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreItem::DefineRasterPattern(pattern),
        })
    }

    fn define_hatch_pattern(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["pattern"])?;
        let pattern = kw
            .req_object::<HatchPatternDef>("pattern", "HatchPatternDef")?
            .inner
            .clone();
        Ok(Self {
            inner: CoreItem::DefineHatchPattern(pattern),
        })
    }

    fn clip_rectangle(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["rect"])?;
        let rect = device_rect_arg(ruby, kw.required("rect")?, "rect")?;
        Ok(Self {
            inner: CoreItem::ClipRectangle(rect),
        })
    }

    fn clip_reset() -> Self {
        Self {
            inner: CoreItem::ClipReset,
        }
    }

    fn clip_from_path() -> Self {
        Self {
            inner: CoreItem::ClipFromPath,
        }
    }

    fn draw(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["draw"])?;
        let draw = kw.req_object::<Draw>("draw", "Draw")?.inner.clone();
        Ok(Self {
            inner: CoreItem::Draw(draw),
        })
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match &rb_self.inner {
            CoreItem::GroupOpen { .. } => "group_open",
            CoreItem::GroupClose => "group_close",
            CoreItem::StatePush => "state_push",
            CoreItem::StatePop => "state_pop",
            CoreItem::DefineClip(_) => "define_clip",
            CoreItem::DefineRasterPattern(_) => "define_raster_pattern",
            CoreItem::DefineHatchPattern(_) => "define_hatch_pattern",
            CoreItem::ClipRectangle(_) => "clip_rectangle",
            CoreItem::ClipReset => "clip_reset",
            CoreItem::ClipFromPath => "clip_from_path",
            CoreItem::Draw(_) => "draw",
        };
        ruby.to_symbol(name)
    }

    fn transform(&self) -> Option<Matrix> {
        match &self.inner {
            CoreItem::GroupOpen { transform } => Some(Matrix { inner: *transform }),
            _ => None,
        }
    }

    fn clip(&self) -> Option<ClipDef> {
        match &self.inner {
            CoreItem::DefineClip(clip) => Some(ClipDef {
                inner: clip.clone(),
            }),
            _ => None,
        }
    }

    fn raster_pattern(&self) -> Option<RasterPatternDef> {
        match &self.inner {
            CoreItem::DefineRasterPattern(pattern) => Some(RasterPatternDef {
                inner: pattern.clone(),
            }),
            _ => None,
        }
    }

    fn hatch_pattern(&self) -> Option<HatchPatternDef> {
        match &self.inner {
            CoreItem::DefineHatchPattern(pattern) => Some(HatchPatternDef {
                inner: pattern.clone(),
            }),
            _ => None,
        }
    }

    fn rect(&self) -> Option<DeviceRect> {
        match &self.inner {
            CoreItem::ClipRectangle(rect) => Some(DeviceRect { inner: *rect }),
            _ => None,
        }
    }

    fn draw_value(&self) -> Option<Draw> {
        match &self.inner {
            CoreItem::Draw(draw) => Some(Draw {
                inner: draw.clone(),
            }),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// The drawing: canvas plus ordered display list.
#[derive(Clone)]
#[magnus::wrap(class = "Eikogram::Drawing", free_immediately, size)]
pub(crate) struct Drawing {
    pub(crate) inner: CoreDrawing,
}

impl Drawing {
    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["canvas", "items"])?;
        let canvas = kw.req_object::<Canvas>("canvas", "Canvas")?.inner.clone();
        let mut items = Vec::new();
        if let Some(value) = kw.get("items") {
            let array = array_arg(ruby, value, "items")?;
            items.reserve(array.len());
            for index in 0..array.len() {
                let item: Value = array.entry(index as isize)?;
                let item = obj_arg::<Item>(ruby, item, "items", "Item")?;
                items.push(item.inner.clone());
            }
        }
        Ok(Self {
            inner: CoreDrawing { canvas, items },
        })
    }

    fn canvas(&self) -> Canvas {
        Canvas {
            inner: self.inner.canvas.clone(),
        }
    }

    fn items(ruby: &Ruby, rb_self: &Drawing) -> Result<RArray, Error> {
        let array = ruby.ary_new_capa(rb_self.inner.items.len());
        for item in &rb_self.inner.items {
            array.push(Item {
                inner: item.clone(),
            })?;
        }
        Ok(array)
    }
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub(crate) fn define(ruby: &Ruby, module: RModule) -> Result<(), Error> {
    let preamble = module.define_class("Preamble", ruby.class_object())?;
    preamble.define_singleton_method("new", function!(Preamble::new, -1))?;
    preamble.define_method("tx", method!(Preamble::tx, 0))?;
    preamble.define_method("ty", method!(Preamble::ty, 0))?;

    let canvas = module.define_class("Canvas", ruby.class_object())?;
    canvas.define_singleton_method("new", function!(Canvas::new, -1))?;
    canvas.define_method("width", method!(Canvas::width, 0))?;
    canvas.define_method("height", method!(Canvas::height, 0))?;
    canvas.define_method("preamble", method!(Canvas::preamble, 0))?;
    canvas.define_method(
        "degenerate_y_repair",
        method!(Canvas::degenerate_y_repair, 0),
    )?;
    canvas.define_method("alias_namespace", method!(Canvas::alias_namespace, 0))?;
    canvas.define_method("scale", method!(Canvas::scale, 0))?;

    let device_point = module.define_class("DevicePoint", ruby.class_object())?;
    device_point.define_singleton_method("new", function!(DevicePoint::new, -1))?;
    device_point.define_method("x", method!(DevicePoint::x, 0))?;
    device_point.define_method("y", method!(DevicePoint::y, 0))?;

    let device_rect = module.define_class("DeviceRect", ruby.class_object())?;
    device_rect.define_singleton_method("new", function!(DeviceRect::new, -1))?;
    device_rect.define_method("left", method!(DeviceRect::left, 0))?;
    device_rect.define_method("top", method!(DeviceRect::top, 0))?;
    device_rect.define_method("right", method!(DeviceRect::right, 0))?;
    device_rect.define_method("bottom", method!(DeviceRect::bottom, 0))?;

    let clip_shape = module.define_class("ClipShape", ruby.class_object())?;
    clip_shape.define_singleton_method("bounds", function!(ClipShape::bounds, -1))?;
    clip_shape.define_singleton_method("path", function!(ClipShape::path, -1))?;
    clip_shape.define_method("kind", method!(ClipShape::kind, 0))?;
    clip_shape.define_method("geometry", method!(ClipShape::geometry, 0))?;

    let clip_def = module.define_class("ClipDef", ruby.class_object())?;
    clip_def.define_singleton_method("new", function!(ClipDef::new, -1))?;
    clip_def.define_method("id", method!(ClipDef::id, 0))?;
    clip_def.define_method("shape", method!(ClipDef::shape, 0))?;
    clip_def.define_method("kind", method!(ClipDef::kind, 0))?;
    clip_def.define_method("geometry", method!(ClipDef::geometry, 0))?;

    let raster_format = module.define_class("RasterFormat", ruby.class_object())?;
    raster_format.define_singleton_method("png", function!(RasterFormat::png, 0))?;
    raster_format.define_singleton_method("jpeg", function!(RasterFormat::jpeg, -1))?;
    raster_format.define_method("kind", method!(RasterFormat::kind, 0))?;
    raster_format.define_method("zero_padded", method!(RasterFormat::zero_padded, 0))?;

    let raster = module.define_class("Raster", ruby.class_object())?;
    raster.define_singleton_method("new", function!(Raster::new, -1))?;
    raster.define_method("format", method!(Raster::format, 0))?;
    raster.define_method("payload", method!(Raster::payload, 0))?;

    let raster_pattern_def = module.define_class("RasterPatternDef", ruby.class_object())?;
    raster_pattern_def.define_singleton_method("new", function!(RasterPatternDef::new, -1))?;
    raster_pattern_def.define_method("id", method!(RasterPatternDef::id, 0))?;
    raster_pattern_def.define_method("raster", method!(RasterPatternDef::raster, 0))?;
    raster_pattern_def.define_method("width", method!(RasterPatternDef::width, 0))?;
    raster_pattern_def.define_method("height", method!(RasterPatternDef::height, 0))?;

    let hatch_pattern_def = module.define_class("HatchPatternDef", ruby.class_object())?;
    hatch_pattern_def.define_singleton_method("new", function!(HatchPatternDef::new, -1))?;
    hatch_pattern_def.define_method("id", method!(HatchPatternDef::id, 0))?;
    hatch_pattern_def.define_method("style", method!(HatchPatternDef::style, 0))?;
    hatch_pattern_def.define_method("foreground", method!(HatchPatternDef::foreground, 0))?;
    hatch_pattern_def.define_method("background", method!(HatchPatternDef::background, 0))?;

    let shape_kind = module.define_class("ShapeKind", ruby.class_object())?;
    shape_kind.define_singleton_method("rect", function!(ShapeKind::rect, -1))?;
    shape_kind.define_singleton_method("rounded_rect", function!(ShapeKind::rounded_rect, -1))?;
    shape_kind.define_singleton_method("ellipse", function!(ShapeKind::ellipse, -1))?;
    shape_kind.define_method("kind", method!(ShapeKind::kind, 0))?;
    shape_kind.define_method("x", method!(ShapeKind::x, 0))?;
    shape_kind.define_method("y", method!(ShapeKind::y, 0))?;
    shape_kind.define_method("width", method!(ShapeKind::width, 0))?;
    shape_kind.define_method("height", method!(ShapeKind::height, 0))?;
    shape_kind.define_method("rx", method!(ShapeKind::rx, 0))?;
    shape_kind.define_method("ry", method!(ShapeKind::ry, 0))?;
    shape_kind.define_method("cx", method!(ShapeKind::cx, 0))?;
    shape_kind.define_method("cy", method!(ShapeKind::cy, 0))?;

    let shape_draw = module.define_class("ShapeDraw", ruby.class_object())?;
    shape_draw.define_singleton_method("new", function!(ShapeDraw::new, -1))?;
    shape_draw.define_singleton_method("rect", function!(ShapeDraw::rect, -1))?;
    shape_draw.define_singleton_method("rounded_rect", function!(ShapeDraw::rounded_rect, -1))?;
    shape_draw.define_singleton_method("ellipse", function!(ShapeDraw::ellipse, -1))?;
    shape_draw.define_method("kind", method!(ShapeDraw::kind, 0))?;

    let arc_form = module.define_class("ArcForm", ruby.class_object())?;
    arc_form.define_singleton_method("new", function!(ArcForm::new, -1))?;
    arc_form.define_method("kind", method!(ArcForm::kind, 0))?;
    arc_form.define_method("clockwise", method!(ArcForm::clockwise, 0))?;
    arc_form.define_method("prefix", method!(ArcForm::prefix, 0))?;
    arc_form.define_method("finish", method!(ArcForm::finish, 0))?;
    arc_form.define_method("arc_box", method!(ArcForm::arc_box, 0))?;
    arc_form.define_method("start", method!(ArcForm::start, 0))?;
    arc_form.define_method("end", method!(ArcForm::end, 0))?;

    let path_program = module.define_class("PathProgram", ruby.class_object())?;
    path_program.define_singleton_method("polygon", function!(PathProgram::polygon, 0))?;
    path_program.define_singleton_method("polyline", function!(PathProgram::polyline, 0))?;
    path_program.define_singleton_method(
        "curves_per_contour",
        function!(PathProgram::curves_per_contour, 0),
    )?;
    path_program.define_singleton_method(
        "line_from_current",
        function!(PathProgram::line_from_current, 0),
    )?;
    path_program.define_singleton_method(
        "curve_from_current",
        function!(PathProgram::curve_from_current, 0),
    )?;
    path_program
        .define_singleton_method("multi_contour", function!(PathProgram::multi_contour, -1))?;
    path_program.define_singleton_method("figure", function!(PathProgram::figure, -1))?;
    path_program.define_singleton_method("segments", function!(PathProgram::segments, 0))?;
    path_program.define_singleton_method("blit", function!(PathProgram::blit, -1))?;
    path_program.define_singleton_method("poly_bezier", function!(PathProgram::poly_bezier, -1))?;
    path_program.define_singleton_method("circular", function!(PathProgram::circular, -1))?;
    path_program.define_method("kind", method!(PathProgram::kind, 0))?;
    path_program.define_method("closed", method!(PathProgram::closed, 0))?;
    path_program.define_method("paint", method!(PathProgram::paint, 0))?;
    path_program.define_method("pending", method!(PathProgram::pending, 0))?;
    path_program.define_method("closed_regions", method!(PathProgram::closed_regions, 0))?;
    path_program.define_method("extent", method!(PathProgram::extent, 0))?;
    path_program.define_method("prefix", method!(PathProgram::prefix, 0))?;
    path_program.define_method("arc_form", method!(PathProgram::arc_form, 0))?;

    let image_arrangement = module.define_class("ImageArrangement", ruby.class_object())?;
    image_arrangement
        .define_singleton_method("calibrated", function!(ImageArrangement::calibrated, -1))?;
    image_arrangement.define_singleton_method("placed", function!(ImageArrangement::placed, -1))?;
    image_arrangement
        .define_singleton_method("body_bounds", function!(ImageArrangement::body_bounds, -1))?;
    image_arrangement.define_singleton_method("device", function!(ImageArrangement::device, -1))?;
    image_arrangement.define_method("kind", method!(ImageArrangement::kind, 0))?;
    image_arrangement.define_method("x", method!(ImageArrangement::x, 0))?;
    image_arrangement.define_method("y", method!(ImageArrangement::y, 0))?;
    image_arrangement.define_method("width", method!(ImageArrangement::width, 0))?;
    image_arrangement.define_method("height", method!(ImageArrangement::height, 0))?;
    image_arrangement.define_method("bounds", method!(ImageArrangement::bounds, 0))?;
    image_arrangement.define_method("destination", method!(ImageArrangement::destination, 0))?;
    image_arrangement.define_method("extent", method!(ImageArrangement::extent, 0))?;

    let image_draw = module.define_class("ImageDraw", ruby.class_object())?;
    image_draw.define_singleton_method("new", function!(ImageDraw::new, -1))?;
    image_draw.define_method("kind", method!(ImageDraw::kind, 0))?;
    image_draw.define_method("raster", method!(ImageDraw::raster, 0))?;
    image_draw.define_method("arrangement", method!(ImageDraw::arrangement, 0))?;

    let bare_rect = module.define_class("BareRect", ruby.class_object())?;
    bare_rect.define_singleton_method("new", function!(BareRect::new, -1))?;
    bare_rect.define_method("x", method!(BareRect::x, 0))?;
    bare_rect.define_method("y", method!(BareRect::y, 0))?;
    bare_rect.define_method("width", method!(BareRect::width, 0))?;
    bare_rect.define_method("height", method!(BareRect::height, 0))?;
    bare_rect.define_method("fill", method!(BareRect::fill, 0))?;

    let provenance = module.define_class("Provenance", ruby.class_object())?;
    provenance.define_singleton_method("rect_text", function!(Provenance::rect_text, -1))?;
    provenance.define_singleton_method("stroke_color", function!(Provenance::stroke_color, -1))?;
    provenance.define_singleton_method("jpeg", function!(Provenance::jpeg, 0))?;
    provenance.define_method("kind", method!(Provenance::kind, 0))?;
    provenance.define_method("rect", method!(Provenance::rect, 0))?;
    provenance.define_method("color", method!(Provenance::color, 0))?;

    let draw_body = module.define_class("DrawBody", ruby.class_object())?;
    draw_body.define_singleton_method("shape", function!(DrawBody::shape, -1))?;
    draw_body.define_singleton_method("path", function!(DrawBody::path, -1))?;
    draw_body.define_singleton_method("text", function!(DrawBody::text, -1))?;
    draw_body.define_singleton_method("image", function!(DrawBody::image, -1))?;
    draw_body.define_singleton_method("bare_rect", function!(DrawBody::bare_rect, -1))?;
    draw_body.define_method("kind", method!(DrawBody::kind, 0))?;
    draw_body.define_method("shape", method!(DrawBody::shape_value, 0))?;
    draw_body.define_method("path", method!(DrawBody::path_value, 0))?;
    draw_body.define_method("text", method!(DrawBody::text_value, 0))?;
    draw_body.define_method("image", method!(DrawBody::image_value, 0))?;
    draw_body.define_method("bare_rect", method!(DrawBody::bare_rect_value, 0))?;

    let path_draw = module.define_class("PathDraw", ruby.class_object())?;
    path_draw.define_singleton_method("new", function!(PathDraw::new, -1))?;
    path_draw.define_method("geometry", method!(PathDraw::geometry, 0))?;
    path_draw.define_method("program", method!(PathDraw::program, 0))?;

    let draw = module.define_class("Draw", ruby.class_object())?;
    draw.define_singleton_method("new", function!(Draw::new, -1))?;
    draw.define_method("paint", method!(Draw::paint, 0))?;
    draw.define_method("arrangement", method!(Draw::arrangement, 0))?;
    draw.define_method("body", method!(Draw::body, 0))?;
    draw.define_method("origin", method!(Draw::origin, 0))?;
    draw.define_method("scale", method!(Draw::scale, 0))?;
    draw.define_method("clip_bracket", method!(Draw::clip_bracket, 0))?;
    draw.define_method("clip_join", method!(Draw::clip_join, 0))?;
    draw.define_method("world_transform", method!(Draw::world_transform, 0))?;
    draw.define_method("provenance", method!(Draw::provenance, 0))?;
    draw.define_method("device_paint", method!(Draw::device_paint, 0))?;

    let item = module.define_class("Item", ruby.class_object())?;
    item.define_singleton_method("group_open", function!(Item::group_open, -1))?;
    item.define_singleton_method("group_close", function!(Item::group_close, 0))?;
    item.define_singleton_method("state_push", function!(Item::state_push, 0))?;
    item.define_singleton_method("state_pop", function!(Item::state_pop, 0))?;
    item.define_singleton_method("define_clip", function!(Item::define_clip, -1))?;
    item.define_singleton_method(
        "define_raster_pattern",
        function!(Item::define_raster_pattern, -1),
    )?;
    item.define_singleton_method(
        "define_hatch_pattern",
        function!(Item::define_hatch_pattern, -1),
    )?;
    item.define_singleton_method("clip_rectangle", function!(Item::clip_rectangle, -1))?;
    item.define_singleton_method("clip_reset", function!(Item::clip_reset, 0))?;
    item.define_singleton_method("clip_from_path", function!(Item::clip_from_path, 0))?;
    item.define_singleton_method("draw", function!(Item::draw, -1))?;
    item.define_method("kind", method!(Item::kind, 0))?;
    item.define_method("transform", method!(Item::transform, 0))?;
    item.define_method("clip", method!(Item::clip, 0))?;
    item.define_method("raster_pattern", method!(Item::raster_pattern, 0))?;
    item.define_method("hatch_pattern", method!(Item::hatch_pattern, 0))?;
    item.define_method("rect", method!(Item::rect, 0))?;
    item.define_method("draw", method!(Item::draw_value, 0))?;

    let drawing = module.define_class("Drawing", ruby.class_object())?;
    drawing.define_singleton_method("new", function!(Drawing::new, -1))?;
    drawing.define_method("canvas", method!(Drawing::canvas, 0))?;
    drawing.define_method("items", method!(Drawing::items, 0))?;

    Ok(())
}
