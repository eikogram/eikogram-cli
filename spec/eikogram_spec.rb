# frozen_string_literal: true

RSpec.describe Eikogram do
  describe Eikogram::Matrix do
    it "defaults to the identity matrix" do
      matrix = described_class.new

      expect([matrix.m11, matrix.m12, matrix.m21, matrix.m22]).to eq([1.0, 0.0, 0.0, 1.0])
      expect([matrix.dx, matrix.dy]).to eq([0.0, 0.0])
      expect(described_class.identity.m22).to eq(1.0)
    end

    it "takes the affine components as keywords" do
      matrix = described_class.new(m11: 2.0, m12: 3.0, m21: 4.0, m22: 5.0, dx: 6.0, dy: 7.0)

      expect([matrix.m11, matrix.m12, matrix.m21, matrix.m22, matrix.dx, matrix.dy])
        .to eq([2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
    end
  end

  describe Eikogram::Segment do
    it "builds a move_to segment" do
      segment = described_class.move_to(x: 1.5, y: 2.5)

      expect(segment.kind).to eq(:move_to)
      expect([segment.x, segment.y]).to eq([1.5, 2.5])
      expect(segment.x1).to be_nil
    end

    it "builds a line_to segment" do
      segment = described_class.line_to(x: 3.0, y: 4.0)

      expect([segment.kind, segment.x, segment.y]).to eq([:line_to, 3.0, 4.0])
    end

    it "builds a cubic_to segment with both control points" do
      segment = described_class.cubic_to(x1: 1.0, y1: 2.0, x2: 3.0, y2: 4.0, x: 5.0, y: 6.0)

      expect(segment.kind).to eq(:cubic_to)
      expect([segment.x1, segment.y1, segment.x2, segment.y2]).to eq([1.0, 2.0, 3.0, 4.0])
      expect([segment.x, segment.y]).to eq([5.0, 6.0])
      expect(segment.rx).to be_nil
    end

    it "builds an arc_to segment with its flags" do
      segment = described_class.arc_to(
        rx: 1.0, ry: 2.0, rotation: 90.0, large: true, sweep: false, x: 3.0, y: 4.0,
      )

      expect(segment.kind).to eq(:arc_to)
      expect([segment.rx, segment.ry, segment.rotation]).to eq([1.0, 2.0, 90.0])
      expect([segment.large, segment.sweep]).to eq([true, false])
      expect([segment.x, segment.y]).to eq([3.0, 4.0])
    end

    it "builds a close segment with no coordinates" do
      segment = described_class.close

      expect(segment.kind).to eq(:close)
      expect([segment.x, segment.y]).to eq([nil, nil])
    end

    it "rejects unknown keywords" do
      expect { described_class.move_to(x: 0, y: 0, z: 1) }
        .to raise_error(ArgumentError, /unknown keyword `z`/)
    end

    it "rejects a missing required keyword" do
      expect { described_class.move_to(x: 0) }
        .to raise_error(ArgumentError, /missing required keyword `y`/)
    end
  end

  describe Eikogram::PathGeometry do
    it "defaults to tuple join with no segments" do
      geometry = described_class.new

      expect(geometry.segments).to eq([])
      expect(geometry.join).to eq(:tuple)
      expect(geometry.size).to eq(0)
    end

    it "takes segments and a join style" do
      segment = Eikogram::Segment.close
      geometry = described_class.new(segments: [segment], join: :sequence)

      expect(geometry.segments.map(&:kind)).to eq([:close])
      expect(geometry.join).to eq(:sequence)
      expect(geometry.length).to eq(1)
    end

    it "pushes segments one at a time" do
      geometry = described_class.new
      geometry.push(Eikogram::Segment.close)
      geometry << Eikogram::Segment.move_to(x: 0, y: 0)

      expect(geometry.segments.map(&:kind)).to eq(%i[close move_to])
      expect(geometry.size).to eq(2)
    end

    it "rejects an unknown join style" do
      expect { described_class.new(join: :comma) }
        .to raise_error(ArgumentError, /unknown join/)
    end
  end

  describe Eikogram::Color do
    it "carries channels and computes its array form" do
      color = described_class.new(red: 1, green: 2, blue: 3)

      expect([color.red, color.green, color.blue]).to eq([1, 2, 3])
      expect(color.to_a).to eq([1, 2, 3])
    end

    it "provides black and white constants" do
      expect(described_class.black.to_a).to eq([0, 0, 0])
      expect(described_class.white.to_a).to eq([255, 255, 255])
    end

    it "rejects channels outside 0..255" do
      expect { described_class.new(red: 256, green: 0, blue: 0) }
        .to raise_error(ArgumentError, /red/)
    end
  end

  describe Eikogram::FillStyle do
    it "builds each fill style variant" do
      color = Eikogram::Color.black

      expect(described_class.none.kind).to eq(:none)
      expect(described_class.solid(color: color).color.to_a).to eq([0, 0, 0])
      expect(described_class.pattern_ref(id: "p").id).to eq("p")
      expect(described_class.hatch_ref(id: "h").kind).to eq(:hatch_ref)
    end
  end

  describe Eikogram::Fill do
    it "builds fills from constructors" do
      fill = described_class.solid(color: Eikogram::Color.white)

      expect(fill.kind).to eq(:solid)
      expect(fill.color.to_a).to eq([255, 255, 255])
      expect(described_class.none.kind).to eq(:none)
      expect(described_class.pattern_ref(id: "p").id).to eq("p")
      expect(described_class.hatch_ref(id: "h").style.kind).to eq(:hatch_ref)
    end

    it "wraps an explicit FillStyle" do
      style = Eikogram::FillStyle.pattern_ref(id: "tile")
      fill = described_class.new(style: style)

      expect(fill.style.kind).to eq(:pattern_ref)
      expect(fill.id).to eq("tile")
      expect(fill.color).to be_nil
    end
  end

  describe Eikogram::Width do
    it "carries the literal forms without a value" do
      expect(described_class.one_pixel.kind).to eq(:one_pixel)
      expect(described_class.one_legacy.value).to be_nil
      expect(described_class.zero.kind).to eq(:zero)
    end

    it "carries a scaled value" do
      width = described_class.scaled(2.5)

      expect(width.kind).to eq(:scaled)
      expect(width.value).to eq(2.5)
    end

    it "carries a count value" do
      width = described_class.count(3)

      expect(width.kind).to eq(:count)
      expect(width.value).to eq(3)
    end
  end

  describe Eikogram::LineJoin do
    it "builds round and bevel joins" do
      expect(described_class.round.kind).to eq(:round)
      expect(described_class.bevel.limit).to be_nil
    end

    it "carries the miter limit" do
      join = described_class.miter(limit: 4.0)

      expect(join.kind).to eq(:miter)
      expect(join.limit).to eq(4.0)
    end
  end

  describe Eikogram::Dash do
    it "carries a list of output-unit lengths" do
      dash = described_class.new([1.0, 2])

      expect(dash.values).to eq([1.0, 2.0])
      expect(dash.to_a).to eq([1.0, 2.0])
    end
  end

  describe Eikogram::Stroke do
    it "builds a solid stroke with its line-style extras" do
      stroke = described_class.solid(
        color: Eikogram::Color.black, width: 2.5, dash: [1.0, 2.0], cap: :round,
        join: :miter, miter_limit: 4.0
      )

      expect(stroke.kind).to eq(:solid)
      expect(stroke.color.to_a).to eq([0, 0, 0])
      expect(stroke.width.kind).to eq(:scaled)
      expect(stroke.width.value).to eq(2.5)
      expect(stroke.cap).to eq(:round)
      expect(stroke.join.kind).to eq(:miter)
    end

    it "carries a dash pattern and its miter limit accessor" do
      stroke = described_class.solid(color: Eikogram::Color.black, width: :one_pixel,
                                     dash: Eikogram::Dash.new([3.0]), join: Eikogram::LineJoin.miter(limit: 6.0))

      expect(stroke.dash.values).to eq([3.0])
      expect(stroke.miter_limit).to eq(6.0)
      expect(stroke.width.kind).to eq(:one_pixel)
    end

    it "builds the unpainted stroke variants" do
      from_fill = described_class.from_fill(color: Eikogram::Color.white)

      expect(from_fill.kind).to eq(:from_fill)
      expect(from_fill.color.to_a).to eq([255, 255, 255])
      expect(described_class.none_with_zero_width.kind).to eq(:none_with_zero_width)
    end

    it "rejects a miter symbol without a limit" do
      expect { described_class.solid(color: Eikogram::Color.black, width: 1, join: :miter) }
        .to raise_error(ArgumentError, /miter_limit/)
    end

    it "rejects a miter limit without a miter join" do
      expect { described_class.solid(color: Eikogram::Color.black, width: 1, miter_limit: 4.0) }
        .to raise_error(ArgumentError, /miter_limit requires join/)
    end

    it "reports no width on the unpainted variants" do
      stroke = described_class.none_with_zero_width

      expect(stroke.width).to be_nil
      expect(stroke.cap).to be_nil
      expect(stroke.join).to be_nil
    end
  end

  describe Eikogram::PathPaint do
    it "defaults to unpainted with no clip" do
      paint = described_class.new

      expect(paint.fill).to be_nil
      expect(paint.stroke).to be_nil
      expect(paint.clip).to be_nil
      expect(paint.stroke_from_fill).to be(false)
    end

    it "carries fill, stroke, clip and the stroke-from-fill flag" do
      stroke = Eikogram::Stroke.solid(color: Eikogram::Color.black, width: 1)
      paint = described_class.new(fill: Eikogram::Fill.solid(color: Eikogram::Color.white),
                                  stroke: stroke, clip: 7, stroke_from_fill: true)

      expect(paint.fill.kind).to eq(:solid)
      expect(paint.stroke.kind).to eq(:solid)
      expect(paint.clip).to eq(7)
      expect(paint.stroke_from_fill).to be(true)
    end

    it "accepts the none symbol as a fill" do
      expect(described_class.new(fill: :none).fill.kind).to eq(:none)
    end
  end

  describe Eikogram::Arrangement do
    it "names every authoring family" do
      kinds = [
        described_class.region_stroke_first, described_class.region_fill_first,
        described_class.deferred_path, described_class.form_closed,
        described_class.attr_map, described_class.solid_rect_fill,
        described_class.bare_shape
      ].map(&:kind)

      expect(kinds).to eq(%i[region_stroke_first region_fill_first deferred_path
                             form_closed attr_map solid_rect_fill bare_shape])
    end

    it "carries the contour-open leading-space flag" do
      expect(described_class.contour_open.leading_fill_space).to be(false)
      expect(described_class.contour_open(leading_fill_space: true).leading_fill_space).to be(true)
      expect(described_class.deferred_path.leading_fill_space).to be_nil
    end
  end

  describe Eikogram::DevicePoint do
    it "carries integer coordinates" do
      point = described_class.new(x: 10, y: -20)

      expect([point.x, point.y]).to eq([10, -20])
    end
  end

  describe Eikogram::DeviceRect do
    it "carries the four bounds" do
      rect = described_class.new(left: 1, top: 2, right: 3, bottom: 4)

      expect([rect.left, rect.top, rect.right, rect.bottom]).to eq([1, 2, 3, 4])
    end
  end

  describe Eikogram::DevicePen do
    it "carries style, device width and colour" do
      pen = described_class.new(style: 3, width: Eikogram::DevicePoint.new(x: 1, y: 2),
                                color: Eikogram::Color.black)

      expect([pen.style, pen.width.x, pen.width.y]).to eq([3, 1, 2])
      expect(pen.color.to_a).to eq([0, 0, 0])
    end
  end

  describe Eikogram::DeviceBrush do
    it "builds solid and pattern brushes" do
      solid = described_class.solid(style: 1, color: Eikogram::Color.white)
      pattern = described_class.pattern(id: "tile")

      expect(solid.kind).to eq(:solid)
      expect(solid.style).to eq(1)
      expect(solid.color.to_a).to eq([255, 255, 255])
      expect(pattern.kind).to eq(:pattern)
      expect(pattern.id).to eq("tile")
    end
  end

  describe Eikogram::DevicePaint do
    it "defaults to no pen, brush or miter limit" do
      paint = described_class.new

      expect(paint.pen).to be_nil
      expect(paint.brush).to be_nil
      expect(paint.miter_limit).to be_nil
    end

    it "carries a pen, brush and miter limit" do
      pen = Eikogram::DevicePen.new(style: 0, width: Eikogram::DevicePoint.new(x: 1, y: 1),
                                    color: Eikogram::Color.black)
      paint = described_class.new(pen: pen, brush: Eikogram::DeviceBrush.pattern(id: "p"),
                                  miter_limit: 4.0)

      expect(paint.pen.style).to eq(0)
      expect(paint.brush.kind).to eq(:pattern)
      expect(paint.miter_limit).to eq(4.0)
    end
  end

  describe Eikogram::TextNative do
    it "carries native font facts" do
      native = described_class.new(escapement: 900, height: 12.5, y: 3.0)

      expect([native.escapement, native.height, native.y]).to eq([900, 12.5, 3.0])
      expect(described_class.new(escapement: 0).height).to be_nil
    end
  end

  describe Eikogram::TextRun do
    it "carries bounds, reference, font bytes and alignment" do
      run = described_class.new(
        bounds: Eikogram::DeviceRect.new(left: 0, top: 0, right: 10, bottom: 10),
        reference: Eikogram::DevicePoint.new(x: 1, y: 2), font: "\x00\x01".b, align: 4
      )

      expect(run.bounds.right).to eq(10)
      expect([run.reference.x, run.reference.y]).to eq([1, 2])
      expect(run.font.bytes).to eq([0, 1])
      expect(run.align).to eq(4)
    end
  end

  describe Eikogram::TextDraw do
    let(:base) do
      { x: 1.0, y: 2.0, font_height: 12.0, color: Eikogram::Color.black, content: "hi" }
    end

    it "defaults the optional text facts" do
      text = described_class.new(**base)

      expect([text.anchor, text.baseline]).to eq(%i[start at_y])
      expect([text.italic, text.underline, text.strikeout]).to eq([false, false, false])
      expect([text.face, text.rotation, text.weight]).to eq([nil, nil, 0])
      expect([text.native, text.device_run]).to eq([nil, nil])
      expect(text.font_continuation).to be(false)
    end

    it "carries every resolved text field" do
      native = Eikogram::TextNative.new(escapement: 900)
      run = Eikogram::TextRun.new(
        bounds: Eikogram::DeviceRect.new(left: 0, top: 0, right: 1, bottom: 1),
        reference: Eikogram::DevicePoint.new(x: 0, y: 0), font: "f", align: 1
      )
      text = described_class.new(**base, face: "Arial", rotation: 90, italic: true, underline: true,
                                         strikeout: true, weight: 700, anchor: :end, baseline: :raised,
                                         native: native, font_continuation: true, device_run: run)

      expect([text.face, text.rotation, text.weight]).to eq(["Arial", 90, 700])
      expect([text.italic, text.underline, text.strikeout]).to eq([true, true, true])
      expect([text.anchor, text.baseline]).to eq(%i[end raised])
      expect(text.native.escapement).to eq(900)
      expect(text.device_run.align).to eq(1)
      expect(text.font_continuation).to be(true)
    end

    it "rejects an unknown anchor" do
      expect { described_class.new(**base, anchor: :center) }
        .to raise_error(ArgumentError, /unknown anchor/)
    end
  end

  describe Eikogram::Preamble do
    it "defaults to no translation" do
      preamble = described_class.new

      expect([preamble.tx, preamble.ty]).to eq([0.0, 0.0])
      expect(described_class.new(tx: 1.5, ty: -2.5).ty).to eq(-2.5)
    end
  end

  describe Eikogram::Canvas do
    it "defaults the preamble, flags and scale" do
      canvas = described_class.new(width: 100, height: 50)

      expect([canvas.width, canvas.height, canvas.scale]).to eq([100.0, 50.0, 1])
      expect([canvas.degenerate_y_repair, canvas.alias_namespace]).to eq([false, false])
      expect([canvas.preamble.tx, canvas.preamble.ty]).to eq([0.0, 0.0])
    end

    it "carries the explicit canvas facts" do
      canvas = described_class.new(width: 10, height: 20, preamble: Eikogram::Preamble.new(tx: 2, ty: 3),
                                   degenerate_y_repair: true, alias_namespace: true, scale: 4)

      expect([canvas.degenerate_y_repair, canvas.alias_namespace, canvas.scale]).to eq([true, true, 4])
      expect(canvas.preamble.tx).to eq(2.0)
    end
  end

  describe Eikogram::ClipShape do
    it "carries bounds or path geometry" do
      geometry = Eikogram::PathGeometry.new(segments: [Eikogram::Segment.close])
      bounds = described_class.bounds(geometry: geometry)
      path = described_class.path(geometry: geometry)

      expect(bounds.kind).to eq(:bounds)
      expect(path.kind).to eq(:path)
      expect(bounds.geometry.segments.map(&:kind)).to eq([:close])
    end
  end

  describe Eikogram::ClipDef do
    it "carries an id plus its clip shape" do
      shape = Eikogram::ClipShape.path(geometry: Eikogram::PathGeometry.new)
      clip = described_class.new(id: 5, shape: shape)

      expect(clip.id).to eq(5)
      expect(clip.shape.kind).to eq(:path)
      expect(clip.kind).to eq(:path)
      expect(clip.geometry.join).to eq(:tuple)
    end
  end

  describe Eikogram::RasterFormat do
    it "names png and the jpeg padding quirk" do
      expect(described_class.png.kind).to eq(:png)
      expect(described_class.png.zero_padded).to be_nil
      expect(described_class.jpeg.zero_padded).to be(false)
      expect(described_class.jpeg(zero_padded: true).zero_padded).to be(true)
    end
  end

  describe Eikogram::Raster do
    it "stores a payload and its format" do
      raster = described_class.new(format: :png, payload: "PNG".b)

      expect(raster.format.kind).to eq(:png)
      expect(raster.payload).to eq("PNG".b)
    end

    it "accepts a RasterFormat and reports jpeg padding" do
      raster = described_class.new(format: Eikogram::RasterFormat.jpeg(zero_padded: true),
                                   payload: [0, 255])

      expect(raster.format.zero_padded).to be(true)
      expect(raster.payload.bytes).to eq([0, 255])
    end

    it "rejects an unknown format" do
      expect { described_class.new(format: :gif, payload: "x") }
        .to raise_error(ArgumentError, /unknown format/)
    end
  end

  describe Eikogram::RasterPatternDef do
    it "carries the pattern id, raster and pixel extent" do
      raster = Eikogram::Raster.new(format: :png, payload: "x")
      pattern = described_class.new(id: 2, raster: raster, width: 4, height: 8)

      expect([pattern.id, pattern.width, pattern.height]).to eq([2, 4, 8])
      expect(pattern.raster.payload).to eq("x")
    end
  end

  describe Eikogram::HatchPatternDef do
    it "carries the hatch style and colours" do
      pattern = described_class.new(id: "h1", style: :forward_diagonal,
                                    foreground: Eikogram::Color.black,
                                    background: Eikogram::Color.white)

      expect(pattern.id).to eq("h1")
      expect(pattern.style).to eq(:forward_diagonal)
      expect(pattern.foreground.to_a).to eq([0, 0, 0])
      expect(pattern.background.to_a).to eq([255, 255, 255])
    end

    it "leaves the background unpainted by default" do
      pattern = described_class.new(id: "h1", style: :cross, foreground: Eikogram::Color.black)

      expect(pattern.background).to be_nil
    end

    it "rejects an unknown style" do
      expect do
        described_class.new(id: "h1", style: :zigzag, foreground: Eikogram::Color.black)
      end.to raise_error(ArgumentError, /unknown style/)
    end
  end

  describe Eikogram::ShapeKind do
    it "carries rect geometry" do
      shape = described_class.rect(x: 1.0, y: 2.0, width: 3.0, height: 4.0)

      expect(shape.kind).to eq(:rect)
      expect([shape.x, shape.y, shape.width, shape.height]).to eq([1.0, 2.0, 3.0, 4.0])
      expect([shape.rx, shape.cx]).to eq([nil, nil])
    end

    it "carries rounded-rect geometry" do
      shape = described_class.rounded_rect(x: 1.0, y: 2.0, width: 3.0, height: 4.0,
                                           rx: 0.5, ry: 0.25)

      expect(shape.kind).to eq(:rounded_rect)
      expect([shape.rx, shape.ry]).to eq([0.5, 0.25])
      expect(shape.cx).to be_nil
    end

    it "carries ellipse geometry" do
      shape = described_class.ellipse(cx: 5.0, cy: 6.0, rx: 1.0, ry: 2.0)

      expect(shape.kind).to eq(:ellipse)
      expect([shape.cx, shape.cy, shape.rx, shape.ry]).to eq([5.0, 6.0, 1.0, 2.0])
      expect(shape.width).to be_nil
    end
  end

  describe Eikogram::ShapeDraw do
    it "wraps a shape kind" do
      shape = Eikogram::ShapeKind.ellipse(cx: 0, cy: 0, rx: 1, ry: 1)
      draw = described_class.new(kind: shape)

      expect(draw.kind.kind).to eq(:ellipse)
      expect(draw.kind.rx).to eq(1.0)
    end

    it "offers convenience constructors" do
      expect(described_class.rect(x: 0, y: 0, width: 1, height: 1).kind.kind).to eq(:rect)
      expect(described_class.ellipse(cx: 0, cy: 0, rx: 1, ry: 1).kind.kind).to eq(:ellipse)
    end
  end

  describe Eikogram::ArcForm do
    it "carries the resolved arc facts" do
      arc = described_class.new(
        kind: :pie, clockwise: true,
        prefix: Eikogram::DevicePoint.new(x: 0, y: 0),
        finish: Eikogram::DevicePoint.new(x: 1, y: 1),
        arc_box: Eikogram::DeviceRect.new(left: 0, top: 0, right: 10, bottom: 10),
        start: Eikogram::DevicePoint.new(x: 10, y: 5),
        end: Eikogram::DevicePoint.new(x: 5, y: 10)
      )

      expect([arc.kind, arc.clockwise]).to eq([:pie, true])
      expect([arc.prefix.x, arc.finish.y]).to eq([0, 1])
      expect(arc.arc_box.right).to eq(10)
      expect([arc.start.x, arc.end.y]).to eq([10, 10])
    end
  end

  describe Eikogram::PathProgram do
    it "builds the fieldless programs" do
      kinds = [
        described_class.polygon, described_class.polyline,
        described_class.curves_per_contour, described_class.line_from_current,
        described_class.curve_from_current, described_class.segments
      ].map(&:kind)

      expect(kinds).to eq(%i[polygon polyline curves_per_contour line_from_current
                             curve_from_current segments])
    end

    it "carries a multi-contour closed flag" do
      expect(described_class.multi_contour.kind).to eq(:multi_contour)
      expect(described_class.multi_contour.closed).to be(false)
      expect(described_class.multi_contour(closed: true).closed).to be(true)
    end

    it "carries a figure program's paint and flags" do
      figure = described_class.figure(paint: :stroke_fill, pending: true, closed_regions: true)

      expect(figure.kind).to eq(:figure)
      expect(figure.paint).to eq(:stroke_fill)
      expect([figure.pending, figure.closed_regions]).to eq([true, true])
    end

    it "carries a blit extent" do
      blit = described_class.blit(extent: Eikogram::DevicePoint.new(x: 3, y: 4))

      expect(blit.kind).to eq(:blit)
      expect([blit.extent.x, blit.extent.y]).to eq([3, 4])
    end

    it "carries an optional poly-bezier prefix" do
      with_prefix = described_class.poly_bezier(prefix: Eikogram::DevicePoint.new(x: 1, y: 2))
      without = described_class.poly_bezier

      expect([with_prefix.kind, with_prefix.prefix.x]).to eq([:poly_bezier, 1])
      expect(without.prefix).to be_nil
    end

    it "carries a circular arc form" do
      arc = Eikogram::ArcForm.new(
        kind: :arc, clockwise: false,
        prefix: Eikogram::DevicePoint.new(x: 0, y: 0),
        finish: Eikogram::DevicePoint.new(x: 0, y: 0),
        arc_box: Eikogram::DeviceRect.new(left: 0, top: 0, right: 1, bottom: 1),
        start: Eikogram::DevicePoint.new(x: 1, y: 0),
        end: Eikogram::DevicePoint.new(x: 0, y: 1)
      )
      program = described_class.circular(arc_form: arc)

      expect(program.kind).to eq(:circular)
      expect(program.arc_form.kind).to eq(:arc)
    end
  end

  describe Eikogram::ImageArrangement do
    it "carries the calibrated placement" do
      arrangement = described_class.calibrated(width: 10.0, height: 20.0, x: 1.0, y: 2.0)

      expect(arrangement.kind).to eq(:calibrated)
      expect([arrangement.x, arrangement.y, arrangement.width, arrangement.height])
        .to eq([1.0, 2.0, 10.0, 20.0])
      expect(arrangement.bounds).to be_nil
    end

    it "carries the placed placement" do
      arrangement = described_class.placed(x: 1.0, y: 2.0, width: 3.0, height: 4.0)

      expect(arrangement.kind).to eq(:placed)
      expect(arrangement.width).to eq(3.0)
    end

    it "carries the body-bounds placement" do
      arrangement = described_class.body_bounds(x: 1, y: 2.5, width: 3, height: 4)

      expect(arrangement.kind).to eq(:body_bounds)
      expect([arrangement.x, arrangement.y, arrangement.width, arrangement.height])
        .to eq([1.0, 2.5, 3.0, 4.0])
    end

    it "carries the device-resolved placement" do
      arrangement = described_class.device(
        bounds: Eikogram::DeviceRect.new(left: 0, top: 0, right: 2, bottom: 3),
        destination: Eikogram::DevicePoint.new(x: 1, y: 1),
        extent: Eikogram::DevicePoint.new(x: 4, y: 5),
      )

      expect(arrangement.kind).to eq(:device)
      expect(arrangement.bounds.bottom).to eq(3)
      expect([arrangement.destination.x, arrangement.extent.y]).to eq([1, 5])
      expect(arrangement.x).to be_nil
    end
  end

  describe Eikogram::ImageDraw do
    it "carries a raster and its arrangement" do
      raster = Eikogram::Raster.new(format: :png, payload: "x")
      arrangement = Eikogram::ImageArrangement.placed(x: 0, y: 0, width: 1, height: 1)
      image = described_class.new(raster: raster, arrangement: arrangement)

      expect(image.kind).to eq(:placed)
      expect(image.raster.payload).to eq("x")
      expect(image.arrangement.kind).to eq(:placed)
    end
  end

  describe Eikogram::BareRect do
    it "carries textual attribute values" do
      rect = described_class.new(x: "1", y: "2", width: "3", height: "4", fill: "#fff")

      expect([rect.x, rect.y, rect.width, rect.height, rect.fill])
        .to eq(["1", "2", "3", "4", "#fff"])
    end
  end

  describe Eikogram::Provenance do
    it "builds rect-text, stroke-colour and jpeg provenance" do
      rect = Eikogram::BareRect.new(x: "0", y: "0", width: "1", height: "1", fill: "#000")
      text = described_class.rect_text(rect: rect)
      stroke = described_class.stroke_color(color: Eikogram::Color.black)

      expect(text.kind).to eq(:rect_text)
      expect(text.rect.fill).to eq("#000")
      expect(text.color).to be_nil
      expect(stroke.kind).to eq(:stroke_color)
      expect([stroke.color.to_a, described_class.jpeg.kind]).to eq([[0, 0, 0], :jpeg])
    end
  end

  describe Eikogram::PathDraw do
    it "carries geometry and an optional program" do
      geometry = Eikogram::PathGeometry.new(segments: [Eikogram::Segment.close])
      draw = described_class.new(geometry: geometry, program: Eikogram::PathProgram.polygon)

      expect(draw.geometry.segments.map(&:kind)).to eq([:close])
      expect(draw.program.kind).to eq(:polygon)
      expect(described_class.new(geometry: geometry).program).to be_nil
    end
  end

  describe Eikogram::DrawBody do
    it "carries a shape draw and names its kind" do
      body = described_class.shape(shape: Eikogram::ShapeDraw.rect(x: 0, y: 0, width: 1, height: 1))

      expect(body.kind).to eq(:shape)
      expect(body.shape.kind.kind).to eq(:rect)
      expect(body.path).to be_nil
    end

    it "carries a path draw" do
      draw = Eikogram::PathDraw.new(geometry: Eikogram::PathGeometry.new)
      body = described_class.path(path: draw)

      expect([body.kind, body.path.geometry.join]).to eq(%i[path tuple])
    end

    it "carries a text draw" do
      text = Eikogram::TextDraw.new(x: 0, y: 0, font_height: 1, color: Eikogram::Color.black,
                                    content: "x")
      body = described_class.text(text: text)

      expect([body.kind, body.text.content]).to eq([:text, "x"])
    end

    it "carries an image draw" do
      image = Eikogram::ImageDraw.new(
        raster: Eikogram::Raster.new(format: :png, payload: "x"),
        arrangement: Eikogram::ImageArrangement.placed(x: 0, y: 0, width: 1, height: 1),
      )
      body = described_class.image(image: image)

      expect([body.kind, body.image.kind]).to eq(%i[image placed])
    end

    it "carries a bare provenance rect" do
      rect = Eikogram::BareRect.new(x: "0", y: "0", width: "1", height: "1", fill: "#000")
      body = described_class.bare_rect(bare_rect: rect)

      expect([body.kind, body.bare_rect.width]).to eq([:bare_rect, "1"])
    end
  end

  describe Eikogram::Draw do
    let(:body) do
      Eikogram::DrawBody.shape(shape: Eikogram::ShapeDraw.rect(x: 0, y: 0, width: 10, height: 5))
    end

    it "defaults the paint, arrangement and optional facts" do
      draw = described_class.new(body: body)

      expect(draw.body.kind).to eq(:shape)
      expect(draw.paint.fill).to be_nil
      expect(draw.arrangement.kind).to eq(:region_fill_first)
      expect([draw.origin, draw.scale, draw.clip_bracket]).to eq([nil, nil, nil])
      expect([draw.clip_join, draw.world_transform, draw.provenance, draw.device_paint])
        .to eq([false, nil, nil, nil])
    end

    it "carries the resolved run facts" do
      draw = described_class.new(
        body: body,
        paint: Eikogram::PathPaint.new(fill: Eikogram::Fill.solid(color: Eikogram::Color.black)),
        arrangement: :region_stroke_first,
        origin: Eikogram::DevicePoint.new(x: 1, y: 2), scale: 3,
        clip_bracket: Eikogram::DeviceRect.new(left: 0, top: 0, right: 4, bottom: 4),
        clip_join: true, world_transform: Eikogram::Matrix.new(dx: 5),
        provenance: Eikogram::Provenance.jpeg, device_paint: Eikogram::DevicePaint.new(miter_limit: 2.0)
      )

      expect(draw.paint.fill.kind).to eq(:solid)
      expect(draw.arrangement.kind).to eq(:region_stroke_first)
      expect([draw.origin.x, draw.scale]).to eq([1, 3])
      expect(draw.clip_bracket.right).to eq(4)
      expect([draw.clip_join, draw.world_transform.dx]).to eq([true, 5.0])
      expect([draw.provenance.kind, draw.device_paint.miter_limit]).to eq([:jpeg, 2.0])
    end

    it "rejects a missing body" do
      expect { described_class.new }
        .to raise_error(ArgumentError, /missing required keyword `body`/)
    end
  end

  describe Eikogram::Item do
    let(:canvas) { Eikogram::Canvas.new(width: 10, height: 10) }
    let(:draw) do
      Eikogram::Draw.new(
        body: Eikogram::DrawBody.shape(shape: Eikogram::ShapeDraw.rect(x: 0, y: 0, width: 1, height: 1)),
      )
    end

    it "builds the fieldless items" do
      kinds = [
        described_class.group_close, described_class.state_push, described_class.state_pop,
        described_class.clip_reset, described_class.clip_from_path
      ].map(&:kind)

      expect(kinds).to eq(%i[group_close state_push state_pop clip_reset clip_from_path])
    end

    it "carries a group transform" do
      item = described_class.group_open(transform: Eikogram::Matrix.new(dx: 2))

      expect(item.kind).to eq(:group_open)
      expect(item.transform.dx).to eq(2.0)
    end

    it "carries a clip definition" do
      clip = Eikogram::ClipDef.new(id: 1,
                                   shape: Eikogram::ClipShape.path(geometry: Eikogram::PathGeometry.new))
      item = described_class.define_clip(clip: clip)

      expect([item.kind, item.clip.id]).to eq([:define_clip, 1])
    end

    it "carries a raster pattern definition" do
      raster = Eikogram::Raster.new(format: :png, payload: "x")
      pattern = Eikogram::RasterPatternDef.new(id: 1, raster: raster, width: 2, height: 2)
      item = described_class.define_raster_pattern(pattern: pattern)

      expect([item.kind, item.raster_pattern.width]).to eq([:define_raster_pattern, 2])
    end

    it "carries a hatch pattern definition" do
      pattern = Eikogram::HatchPatternDef.new(id: "h", style: :cross,
                                              foreground: Eikogram::Color.black)
      item = described_class.define_hatch_pattern(pattern: pattern)

      expect([item.kind, item.hatch_pattern.id]).to eq([:define_hatch_pattern, "h"])
    end

    it "carries a clip rectangle" do
      rect = Eikogram::DeviceRect.new(left: 0, top: 0, right: 5, bottom: 5)
      item = described_class.clip_rectangle(rect: rect)

      expect([item.kind, item.rect.right]).to eq([:clip_rectangle, 5])
    end

    it "carries a drawn run" do
      item = described_class.draw(draw: draw)

      expect([item.kind, item.draw.body.kind]).to eq(%i[draw shape])
      expect(item.clip).to be_nil
    end
  end

  describe Eikogram::Drawing do
    it "defaults to an empty display list" do
      canvas = Eikogram::Canvas.new(width: 100, height: 50)
      drawing = described_class.new(canvas: canvas)

      expect(drawing.canvas.width).to eq(100.0)
      expect(drawing.items).to eq([])
    end

    it "carries an ordered display list" do
      canvas = Eikogram::Canvas.new(width: 100, height: 50)
      items = [Eikogram::Item.state_push, Eikogram::Item.state_pop]
      drawing = described_class.new(canvas: canvas, items: items)

      expect(drawing.items.map(&:kind)).to eq(%i[state_push state_pop])
    end

    it "rejects a missing canvas" do
      expect { described_class.new }
        .to raise_error(ArgumentError, /missing required keyword `canvas`/)
    end
  end

  describe Eikogram::LossEntry do
    it "carries a code and a detail" do
      entry = described_class.new(code: "clip", detail: "clip approximated")

      expect(entry.code).to eq("clip")
      expect(entry.detail).to eq("clip approximated")
    end
  end

  describe Eikogram::LossReport do
    it "is faithful when it has no entries" do
      report = described_class.faithful

      expect(report.faithful?).to be(true)
      expect(report.entries).to eq([])
      expect(report.to_s).to eq("faithful projection")
    end

    it "records a loss and formats it" do
      report = described_class.loss("unsupported-element", "filter dropped")

      expect(report.faithful?).to be(false)
      expect(report.entries.map(&:code)).to eq(["unsupported-element"])
      expect(report.to_s).to eq("unsupported-element: filter dropped")
    end

    it "pushes and merges losses" do
      report = described_class.loss("clip", "clip approximated")
      report.push("font", "font substituted")
      other = described_class.faithful
      other.push("image", "image dropped")
      report.merge(other)

      expect(report.entries.map(&:code)).to eq(%w[clip font image])
      expect(report.entries.size).to eq(3)
    end

    it "builds from LossEntry objects" do
      report = described_class.new(
        entries: [Eikogram::LossEntry.new(code: "c", detail: "d")],
      )

      expect(report.entries.first.detail).to eq("d")
      expect(report.faithful?).to be(false)
    end
  end

  describe Eikogram::LossError do
    it "carries the loss report and formats its message" do
      report = Eikogram::LossReport.loss("clip", "clip approximated")
      error = described_class.new(report: report)

      expect(error).to be_a(Eikogram::Error)
      expect(error.report).to eq(report)
      expect(error.message).to eq("clip: clip approximated")
    end

    it "can be raised with a report" do
      report = Eikogram::LossReport.loss("font", "font substituted")

      expect { raise described_class.new(report: report) }
        .to raise_error(described_class) { |error| expect(error.report).to eq(report) }
    end
  end
end
