# frozen_string_literal: true

require "spec_helper"

# The context architecture: GLOBAL READ-ONLY content is built once, deep-frozen
# and shared with every Ractor; CONTEXT state is per Ractor and never shared.
RSpec.describe Eikogram do
  # A `Ractor.new` block cannot reference the enclosing example, so the classes
  # are spelled out inside the blocks instead of going through `described_class`.
  # rubocop:disable RSpec/DescribedClass
  describe "GLOBAL READ-ONLY (one shareable object for every Ractor)" do
    it "shares the validator tables" do
      tables = %i[FORMATS EXTENSIONS VALIDATOR_GEMS SVG_BUCKETS SVG_SEVERITIES
                  PDF_PROFILES SVG_PROFILES CGM_PROFILES EMF_PROFILES PROFILES]

      expect(tables).to all(satisfy { |name| Ractor.shareable?(Eikogram::Validator.const_get(name)) })
    end

    it "shares the detector signatures" do
      signatures = Eikogram::Detector.constants(false)

      expect(signatures).to all(satisfy { |name| Ractor.shareable?(Eikogram::Detector.const_get(name)) })
    end

    it "shares the CLI usage text" do
      constants = Eikogram::CLI.constants(false)

      expect(constants).to all(satisfy { |name| Ractor.shareable?(Eikogram::CLI.const_get(name)) })
    end

    it "reads the EMF profiles from a worker Ractor" do
      names = ractor_result(Ractor.new do
        Eikogram::Validator::PROFILES.fetch(:emf).map { |spec| spec[:name] }
      end)

      expect(names).to eq(%w[strict tolerant])
    end

    it "renders the format rows from a worker Ractor" do
      formats = ractor_result(Ractor.new do
        Eikogram::Validator.format_rows.map { |row| row["format"] }
      end)

      expect(formats).to eq(%w[svg pdf cgm emf postscript])
    end
  end

  describe "the model in a worker Ractor" do
    it "builds and reads a drawing" do
      drawing = ractor_result(Ractor.new do
        canvas = Eikogram::Canvas.new(width: 100, height: 50)
        built = Eikogram::Drawing.new(canvas: canvas, items: [Eikogram::Item.state_push])
        [built.canvas.width, built.canvas.height, built.items.map(&:kind)]
      end)

      expect(drawing).to eq([100.0, 50.0, %i[state_push]])
    end

    it "builds and reads path geometry" do
      geometry = ractor_result(Ractor.new do
        segments = [Eikogram::Segment.move_to(x: 1.5, y: 2.5), Eikogram::Segment.close]
        built = Eikogram::PathGeometry.new(segments: segments, join: :sequence)
        [built.join, built.segments.map(&:kind)]
      end)

      expect(geometry).to eq([:sequence, %i[move_to close]])
    end

    it "builds the paint vocabulary" do
      paint = ractor_result(Ractor.new do
        fill = Eikogram::Fill.solid(color: Eikogram::Color.white)
        [fill.kind, fill.color.to_a]
      end)

      expect(paint).to eq([:solid, [255, 255, 255]])
    end

    it "reads a projection loss report" do
      report = ractor_result(Ractor.new do
        built = Eikogram::LossReport.loss("clip", "clip approximated")
        [built.faithful?, built.entries.map(&:code)]
      end)

      expect(report).to eq([false, ["clip"]])
    end

    it "raises the model argument errors" do
      error = ractor_result(Ractor.new do
        Eikogram::Segment.move_to(x: 0)
        nil
      rescue ArgumentError => e
        e.class.name
      end)

      expect(error).to eq("ArgumentError")
    end
  end

  describe "the validator in a worker Ractor" do
    # A `require` is a main-Ractor operation (RubyGems guards it with a
    # process-wide activation monitor that is not shareable), so the family
    # validator gems are loaded before any worker is spawned.
    before { Eikogram.load_validators }

    it "detects the format of bytes" do
      format = ractor_result(Ractor.new(Fixtures::SVG_VALID) { |bytes| Eikogram::Detector.detect(bytes) })

      expect(format).to eq(:svg)
    end

    it "reports bytes whose format it does not detect" do
      result = ractor_result(Ractor.new("not a vector format") do |bytes|
        outcome = Eikogram.validate_bytes(bytes)
        [outcome.status, outcome.note]
      end)

      expect(result).to eq([:error, "format not detected (expected SVG, PDF, CGM, EMF or PostScript/EPS bytes)"])
    end

    it "reaches the family validator of the detected format" do
      # Before the gem-loading step became main-Ractor-only, this died in the
      # worker on `require` itself. What a family validator then does with its
      # own module-level state is that gem's own Ractor issue (the bundled
      # eikogram-svg-conform still keeps a class-level profile cache).
      result = ractor_result(Ractor.new(Fixtures::SVG_VALID) { |bytes| Eikogram.validate_bytes(bytes) })

      expect(result.format).to eq(:svg)
      expect(result.note.to_s).not_to include("RUBYGEMS_ACTIVATION_MONITOR")
    end

    it "rejects an unknown profile in a worker Ractor" do
      result = ractor_result(Ractor.new(Fixtures::SVG_VALID) do |bytes|
        outcome = Eikogram.validate_bytes(bytes, profile: "nope")
        [outcome.status, outcome.note]
      end)
      profiles = "base, lucid_fix, metanorma-sample, no_external_css, " \
                 "svg_1_1_full_static, svg_1_2_rfc, svg_1_2_rfc_with_rdf, svg_2_secure_static"

      expect(result).to eq([:error, "unknown profile `nope` for svg: known profiles: #{profiles}"])
    end
  end
end
# rubocop:enable RSpec/DescribedClass
