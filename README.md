# eikogram

The `eikogram` gem is the Ruby package of the **Eikogram Drawing Model
(EKM)** — the format-neutral vector drawing super-model, natively bound from
the [`eikogram`](https://crates.io/crates/eikogram) Rust crate — and also
provides the `eikogram` command that validates vector graphics files.

Repository: <https://github.com/eikogram/eikogram-ruby>

## The Eikogram Drawing Model

A drawing is a canvas plus an ordered display list: transform groups,
definitions (clips, raster patterns, hatch patterns), clip state and drawn
runs (shapes, paths, text runs and embedded images), with resolved paint.
The model is format-free: SVG, PDF, CGM, EMF and PostScript/EPS are encodings
of it.

```ruby
require "eikogram"

color = Eikogram::Color.new(red: 0, green: 0, blue: 0)
rect  = Eikogram::ShapeDraw.rect(x: 0.0, y: 0.0, width: 10.0, height: 10.0)
draw  = Eikogram::Draw.new(
  body: Eikogram::DrawBody.shape(shape: rect),
  paint: Eikogram::PathPaint.new(fill: Eikogram::Fill.solid(color: color)),
)
drawing = Eikogram::Drawing.new(
  canvas: Eikogram::Canvas.new(width: 100.0, height: 50.0),
  items: [Eikogram::Item.draw(draw: draw)],
)

drawing.canvas.width             # => 100.0
drawing.items.first.kind         # => :draw
drawing.items.first.draw.body.shape.kind.kind # => :rect
```

The Ruby surface mirrors the `eikogram` crate's public vocabulary:

* **drawing** — `Drawing`, `Canvas`, `Preamble`, `Item`, `Draw`, `DrawBody`,
  `ShapeDraw`, `ShapeKind`, `PathDraw`, `PathProgram`, `ArcForm`,
  `ImageDraw`, `ImageArrangement`, `BareRect`, `Provenance`, `ClipDef`,
  `ClipShape`, `RasterPatternDef`, `HatchPatternDef`, `DevicePoint`,
  `DeviceRect`
* **geometry** — `Matrix`, `Segment` (kind-tagged: `:move_to`, `:line_to`,
  `:cubic_to`, `:arc_to`, `:close`), `PathGeometry`
* **paint** — `Color`, `FillStyle`, `Fill`, `Width`, `LineJoin`, `Dash`,
  `Stroke`, `PathPaint`, `Arrangement`, `DevicePen`, `DeviceBrush`,
  `DevicePaint`
* **text** — `TextDraw`, `TextNative`, `TextRun`
* **projection** — `LossReport` (`#faithful?`, `#entries`, `#to_s`),
  `LossEntry`, and `LossError < Eikogram::Error` carrying a `#report`
* **raster** — `Raster`, `RasterFormat` (embedded payload references)

Rust enums without data are Ruby Symbols: `CoordJoin` (`:tuple`,
`:sequence`), `HatchStyle` (`:horizontal`, `:vertical`,
`:forward_diagonal`, `:back_diagonal`, `:cross`, `:diagonal_cross`),
`LineCap` (`:round`, `:square`, `:butt`), `TextAnchor` (`:start`, `:middle`,
`:end`), `BaselineMode` (`:at_y`, `:raised`), `ArcKind` (`:arc`, `:chord`,
`:pie`) and `FigurePaint` (`:fill`, `:stroke`, `:stroke_fill`). Enums that
carry data are kind-tagged classes: the `#kind` accessor names the variant
and the variant's fields are accessors (`nil` for fields the current variant
does not carry).

Constructors take keyword arguments named after the Rust fields (for
example `Canvas.new(width:, height:, preamble:)`, `Fill.solid(color:)`,
`Stroke.solid(color:, width:, dash:, cap:, join:)`,
`Segment.cubic_to(x1:, y1:, x2:, y2:, x:, y:)`,
`PathGeometry.new(segments:, join:)`). Scalar constructors
(`Width.scaled(value)`, `Width.count(n)`, `Dash.new(values)`) and
`LossReport.loss(code, detail)` keep positional arguments. Unknown keywords
raise `ArgumentError`.

## The `eikogram` command

The command validates vector graphics files
(eikogram/eikogram-svg-ruby#177): it detects a file's format from its bytes —
SVG, PDF, CGM, EMF, PostScript/EPS — and runs that format's family-gem
validator.

```sh
eikogram validate FILE... [--profile NAME] [--level NAME] [--json]
eikogram formats [--json]
eikogram profiles [--json]
eikogram --version
eikogram --help
```

### `validate`

| Format | Validator | Profiles |
|---|---|---|
| SVG | `eikogram-svg-conform` (`Eikogram::SvgConform`) | `base` (default), `lucid_fix`, `metanorma-sample`, `no_external_css`, `svg_1_1_full_static`, `svg_1_2_rfc`, `svg_1_2_rfc_with_rdf`, `svg_2_secure_static` |
| PDF | `eikogram-pdf` (`Eikogram::Pdf::Conformance`; the default lens is the structural check) | `pdf_a` (levels `a1b`..`a4`), `pdf_ua`, `pdf_x` (levels `x1a`, `x3`, `x4`, `x6`), `pdf_vt` (levels `vt1`, `vt2`), `pades` (levels `b-b`, `b-t`, `b-lt`, `b-lta`), `ltv`, `pdf_2_af`, `tagged_pdf` |
| CGM | `eikogram-cgm` (`Eikogram::Cgm::WebCGM`) | `webcgm21` (default) |
| EMF | `eikogram-emf` (`Eikogram::Emf::Conformance`) | `strict` (default), `tolerant` |
| PostScript/EPS | `eikogram-postscript` (`Eikogram::Postscript.validate`) | no named profiles; `--level 1\|2\|3` selects the language level (default: the document's `%%LanguageLevel`) |

For PDF profiles with levels, `--level` selects one (e.g. `--profile pdf_a
--level a4`); without it the profile's default level runs.

### Exit codes

| Code | Meaning |
|---|---|
| 0 | every file validated conformant (warnings do not fail a file) |
| 1 | at least one file is nonconformant (the validator reported an error) |
| 2 | the command could not validate: usage error, unreadable file, undetected format, unknown profile, or a validator failure |

## Installation

```sh
gem install eikogram
```

The gem ships precompiled native extensions for the common platforms; on
other platforms installation compiles the bundled Rust extension (a Rust
toolchain is required).

## Validator Ruby API

```ruby
require "eikogram"

result = Eikogram.validate_file("drawing.svg", profile: "base")
result.status          # => :conformant, :nonconformant or :error
result.exit_code       # => 0, 1 or 2
result.diagnostics     # => [#<Eikogram::Diagnostic ...>, ...]
result.errors.size     # => 0
```

## Development

```sh
bundle install
bundle exec rake compile  # build the Rust extension (cargo)
bundle exec rake          # rspec + rubocop
bundle exec rspec
```

The native extension lives in `ext/eikogram_ruby` (a Cargo workspace member at
the repository root); the RBS signatures are in `sig/eikogram.rbs`.
