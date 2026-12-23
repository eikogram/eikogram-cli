# eikogram

The `eikogram` command validates vector graphics files from Ruby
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

## `validate`

| Format | Validator | Profiles |
|---|---|---|
| SVG | `eikogram-svg-conform` (`Eikogram::SvgConform`) | `base` (default), `lucid_fix`, `metanorma-sample`, `no_external_css`, `svg_1_1_full_static`, `svg_1_2_rfc`, `svg_1_2_rfc_with_rdf`, `svg_2_secure_static` |
| PDF | `eikogram-pdf` (`Eikogram::Pdf::Conformance`; the default lens is the structural check) | `pdf_a` (levels `a1b`..`a4`), `pdf_ua`, `pdf_x` (levels `x1a`, `x3`, `x4`, `x6`), `pdf_vt` (levels `vt1`, `vt2`), `pades` (levels `b-b`, `b-t`, `b-lt`, `b-lta`), `ltv`, `pdf_2_af`, `tagged_pdf` |
| CGM | `eikogram-cgm` (`Eikogram::Cgm::WebCGM`) | `webcgm21` (default) |
| EMF | `eikogram-emf` (`Eikogram::Emf::Conformance`) | `strict` (default), `tolerant` |
| PostScript/EPS | `eikogram-postscript` (`Eikogram::Postscript.validate`) | no named profiles; `--level 1\|2\|3` selects the language level (default: the document's `%%LanguageLevel`) |

For PDF profiles with levels, `--level` selects one (e.g. `--profile pdf_a
--level a4`); without it the profile's default level runs.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | every file validated conformant (warnings do not fail a file) |
| 1 | at least one file is nonconformant (the validator reported an error) |
| 2 | the command could not validate: usage error, unreadable file, undetected format, unknown profile, or a validator failure |

## Installation

```sh
gem install eikogram
```

## Ruby API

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
bundle exec rake          # rspec + rubocop
bundle exec rspec
```
