//! Geometry vocabulary: matrices, path segments and path geometry.

use std::cell::RefCell;

use magnus::prelude::*;
use magnus::{function, method, Error, RArray, RModule, Ruby, Symbol, Value};

use ::eikogram::{
    CoordJoin as CoreCoordJoin, Matrix as CoreMatrix, PathGeometry as CorePathGeometry,
    Segment as CoreSegment,
};

use crate::util::{arg_error, array_arg, coerce_string, obj_arg, Kw};

// ---------------------------------------------------------------------------
// CoordJoin (a Symbol: :tuple or :sequence)
// ---------------------------------------------------------------------------

pub(crate) fn coord_join_name(join: CoreCoordJoin) -> &'static str {
    match join {
        CoreCoordJoin::Tuple => "tuple",
        CoreCoordJoin::Sequence => "sequence",
    }
}

pub(crate) fn parse_coord_join(
    ruby: &Ruby,
    value: Value,
    name: &str,
) -> Result<CoreCoordJoin, Error> {
    let text = coerce_string(ruby, value, name)?.to_ascii_lowercase();
    match text.as_str() {
        "tuple" => Ok(CoreCoordJoin::Tuple),
        "sequence" => Ok(CoreCoordJoin::Sequence),
        other => Err(arg_error(
            ruby,
            format!("unknown {name} {other:?} (expected :tuple or :sequence)"),
        )),
    }
}

// ---------------------------------------------------------------------------
// Matrix
// ---------------------------------------------------------------------------

/// A 2D affine matrix in output space.
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::Matrix", free_immediately, size)]
pub(crate) struct Matrix {
    pub(crate) inner: CoreMatrix,
}

impl Matrix {
    fn identity() -> Self {
        Self {
            inner: CoreMatrix::identity(),
        }
    }

    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["m11", "m12", "m21", "m22", "dx", "dy"])?;
        Ok(Self {
            inner: CoreMatrix {
                m11: kw.float("m11", 1.0)?,
                m12: kw.float("m12", 0.0)?,
                m21: kw.float("m21", 0.0)?,
                m22: kw.float("m22", 1.0)?,
                dx: kw.float("dx", 0.0)?,
                dy: kw.float("dy", 0.0)?,
            },
        })
    }

    fn m11(&self) -> f64 {
        self.inner.m11
    }

    fn m12(&self) -> f64 {
        self.inner.m12
    }

    fn m21(&self) -> f64 {
        self.inner.m21
    }

    fn m22(&self) -> f64 {
        self.inner.m22
    }

    fn dx(&self) -> f64 {
        self.inner.dx
    }

    fn dy(&self) -> f64 {
        self.inner.dy
    }
}

// ---------------------------------------------------------------------------
// Segment
// ---------------------------------------------------------------------------

/// One path segment in output space: a kind-tagged class.
///
/// `kind` is `:move_to`, `:line_to`, `:cubic_to`, `:arc_to` or `:close`; the
/// coordinate accessors carry a value only for the matching kind (nil
/// otherwise).
#[derive(Clone, Copy)]
#[magnus::wrap(class = "Eikogram::Segment", free_immediately, size)]
pub(crate) struct Segment {
    pub(crate) inner: CoreSegment,
}

impl Segment {
    fn move_to(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y"])?;
        Ok(Self {
            inner: CoreSegment::MoveTo {
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
            },
        })
    }

    fn line_to(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x", "y"])?;
        Ok(Self {
            inner: CoreSegment::LineTo {
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
            },
        })
    }

    fn cubic_to(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["x1", "y1", "x2", "y2", "x", "y"])?;
        Ok(Self {
            inner: CoreSegment::CubicTo {
                x1: kw.req_float("x1")?,
                y1: kw.req_float("y1")?,
                x2: kw.req_float("x2")?,
                y2: kw.req_float("y2")?,
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
            },
        })
    }

    fn arc_to(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(
            ruby,
            args,
            &["rx", "ry", "rotation", "large", "sweep", "x", "y"],
        )?;
        Ok(Self {
            inner: CoreSegment::ArcTo {
                rx: kw.req_float("rx")?,
                ry: kw.req_float("ry")?,
                rotation: kw.req_float("rotation")?,
                large: kw.req_bool("large")?,
                sweep: kw.req_bool("sweep")?,
                x: kw.req_float("x")?,
                y: kw.req_float("y")?,
            },
        })
    }

    fn close() -> Self {
        Self {
            inner: CoreSegment::Close,
        }
    }

    fn kind(ruby: &Ruby, rb_self: &Self) -> Symbol {
        let name = match rb_self.inner {
            CoreSegment::MoveTo { .. } => "move_to",
            CoreSegment::LineTo { .. } => "line_to",
            CoreSegment::CubicTo { .. } => "cubic_to",
            CoreSegment::ArcTo { .. } => "arc_to",
            CoreSegment::Close => "close",
        };
        ruby.to_symbol(name)
    }

    fn x(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::MoveTo { x, .. }
            | CoreSegment::LineTo { x, .. }
            | CoreSegment::CubicTo { x, .. }
            | CoreSegment::ArcTo { x, .. } => Some(x),
            CoreSegment::Close => None,
        }
    }

    fn y(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::MoveTo { y, .. }
            | CoreSegment::LineTo { y, .. }
            | CoreSegment::CubicTo { y, .. }
            | CoreSegment::ArcTo { y, .. } => Some(y),
            CoreSegment::Close => None,
        }
    }

    fn x1(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::CubicTo { x1, .. } => Some(x1),
            _ => None,
        }
    }

    fn y1(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::CubicTo { y1, .. } => Some(y1),
            _ => None,
        }
    }

    fn x2(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::CubicTo { x2, .. } => Some(x2),
            _ => None,
        }
    }

    fn y2(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::CubicTo { y2, .. } => Some(y2),
            _ => None,
        }
    }

    fn rx(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::ArcTo { rx, .. } => Some(rx),
            _ => None,
        }
    }

    fn ry(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::ArcTo { ry, .. } => Some(ry),
            _ => None,
        }
    }

    fn rotation(&self) -> Option<f64> {
        match self.inner {
            CoreSegment::ArcTo { rotation, .. } => Some(rotation),
            _ => None,
        }
    }

    fn large(&self) -> Option<bool> {
        match self.inner {
            CoreSegment::ArcTo { large, .. } => Some(large),
            _ => None,
        }
    }

    fn sweep(&self) -> Option<bool> {
        match self.inner {
            CoreSegment::ArcTo { sweep, .. } => Some(sweep),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// PathGeometry
// ---------------------------------------------------------------------------

/// Authored path geometry: an ordered segment list plus the pair-join style.
#[magnus::wrap(class = "Eikogram::PathGeometry", free_immediately, size)]
pub(crate) struct PathGeometry {
    inner: RefCell<CorePathGeometry>,
}

impl PathGeometry {
    pub(crate) fn wrap(inner: CorePathGeometry) -> Self {
        Self {
            inner: RefCell::new(inner),
        }
    }

    fn new(ruby: &Ruby, args: &[Value]) -> Result<Self, Error> {
        let kw = Kw::new(ruby, args, &["segments", "join"])?;
        let join = match kw.get("join") {
            Some(value) => parse_coord_join(ruby, value, "join")?,
            None => CoreCoordJoin::Tuple,
        };
        let mut segments = Vec::new();
        if let Some(value) = kw.get("segments") {
            let array = array_arg(ruby, value, "segments")?;
            segments.reserve(array.len());
            for index in 0..array.len() {
                let item: Value = array.entry(index as isize)?;
                segments.push(obj_arg::<Segment>(ruby, item, "segments", "Segment")?.inner);
            }
        }
        Ok(Self::wrap(CorePathGeometry { segments, join }))
    }

    fn segments(ruby: &Ruby, rb_self: &PathGeometry) -> Result<RArray, Error> {
        let inner = rb_self.inner.borrow();
        let array = ruby.ary_new_capa(inner.segments.len());
        for segment in &inner.segments {
            array.push(Segment { inner: *segment })?;
        }
        Ok(array)
    }

    fn join(ruby: &Ruby, rb_self: &PathGeometry) -> Symbol {
        let join = rb_self.inner.borrow().join;
        ruby.to_symbol(coord_join_name(join))
    }

    fn push(ruby: &Ruby, rb_self: &PathGeometry, value: Value) -> Result<(), Error> {
        let segment = obj_arg::<Segment>(ruby, value, "segment", "Segment")?.inner;
        rb_self.inner.borrow_mut().push(segment);
        Ok(())
    }

    fn size(rb_self: &PathGeometry) -> usize {
        rb_self.inner.borrow().segments.len()
    }
}

/// The core path geometry behind an `Eikogram::PathGeometry` value.
pub(crate) fn path_geometry_arg(
    ruby: &Ruby,
    value: Value,
    name: &str,
) -> Result<CorePathGeometry, Error> {
    let obj = obj_arg::<PathGeometry>(ruby, value, name, "PathGeometry")?;
    let geometry = obj.inner.borrow().clone();
    Ok(geometry)
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub(crate) fn define(ruby: &Ruby, module: RModule) -> Result<(), Error> {
    let matrix = module.define_class("Matrix", ruby.class_object())?;
    matrix.define_singleton_method("identity", function!(Matrix::identity, 0))?;
    matrix.define_singleton_method("new", function!(Matrix::new, -1))?;
    matrix.define_method("m11", method!(Matrix::m11, 0))?;
    matrix.define_method("m12", method!(Matrix::m12, 0))?;
    matrix.define_method("m21", method!(Matrix::m21, 0))?;
    matrix.define_method("m22", method!(Matrix::m22, 0))?;
    matrix.define_method("dx", method!(Matrix::dx, 0))?;
    matrix.define_method("dy", method!(Matrix::dy, 0))?;

    let segment = module.define_class("Segment", ruby.class_object())?;
    segment.define_singleton_method("move_to", function!(Segment::move_to, -1))?;
    segment.define_singleton_method("line_to", function!(Segment::line_to, -1))?;
    segment.define_singleton_method("cubic_to", function!(Segment::cubic_to, -1))?;
    segment.define_singleton_method("arc_to", function!(Segment::arc_to, -1))?;
    segment.define_singleton_method("close", function!(Segment::close, 0))?;
    segment.define_method("kind", method!(Segment::kind, 0))?;
    segment.define_method("x", method!(Segment::x, 0))?;
    segment.define_method("y", method!(Segment::y, 0))?;
    segment.define_method("x1", method!(Segment::x1, 0))?;
    segment.define_method("y1", method!(Segment::y1, 0))?;
    segment.define_method("x2", method!(Segment::x2, 0))?;
    segment.define_method("y2", method!(Segment::y2, 0))?;
    segment.define_method("rx", method!(Segment::rx, 0))?;
    segment.define_method("ry", method!(Segment::ry, 0))?;
    segment.define_method("rotation", method!(Segment::rotation, 0))?;
    segment.define_method("large", method!(Segment::large, 0))?;
    segment.define_method("sweep", method!(Segment::sweep, 0))?;

    let path_geometry = module.define_class("PathGeometry", ruby.class_object())?;
    path_geometry.define_singleton_method("new", function!(PathGeometry::new, -1))?;
    path_geometry.define_method("segments", method!(PathGeometry::segments, 0))?;
    path_geometry.define_method("join", method!(PathGeometry::join, 0))?;
    path_geometry.define_method("push", method!(PathGeometry::push, 1))?;
    path_geometry.define_method("<<", method!(PathGeometry::push, 1))?;
    path_geometry.define_method("size", method!(PathGeometry::size, 0))?;
    path_geometry.define_method("length", method!(PathGeometry::size, 0))?;

    Ok(())
}
