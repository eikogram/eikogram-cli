# frozen_string_literal: true

RSpec.describe Eikogram::Validator do
  describe "SVG" do
    it "runs eikogram-svg-conform with the base profile by default" do
      result = described_class.validate_bytes(Fixtures::SVG_VALID, path: "valid.svg")
      expect(result.format).to eq(:svg)
      expect(result.profile).to eq("base")
      expect(result.status).to eq(:conformant)
      expect(result.errors).to be_empty
    end

    it "reports a nonconformant SVG with the profile's requirement" do
      result = described_class.validate_bytes(Fixtures::SVG_MISSING_VIEWBOX, path: "viewbox.svg")
      expect(result.status).to eq(:nonconformant)
      expect(result.diagnostics.map(&:code)).to include("viewbox_required")
      expect(result.exit_code).to eq(1)
    end

    it "reports malformed XML as nonconformant before the profile runs" do
      result = described_class.validate_bytes(Fixtures::SVG_MALFORMED, path: "broken.svg")
      expect(result.status).to eq(:nonconformant)
      expect(result.diagnostics.first.code).to eq("svg.not_well_formed")
    end

    it "rejects an unknown profile as an error" do
      result = described_class.validate_bytes(Fixtures::SVG_VALID, profile: "nope")
      expect(result.status).to eq(:error)
      expect(result.note).to include("unknown profile `nope` for svg")
      expect(result.exit_code).to eq(2)
    end
  end

  describe "PDF" do
    it "runs the structural check by default" do
      result = described_class.validate_bytes(Fixtures.minimal_pdf, path: "minimal.pdf")
      expect(result.format).to eq(:pdf)
      expect(result.profile).to eq("structural")
      expect(result.status).to eq(:conformant)
    end

    it "runs a named conformance profile and reports violations" do
      result = described_class.validate_bytes(Fixtures.minimal_pdf, profile: "pdf_a")
      expect(result.status).to eq(:nonconformant)
      expect(result.diagnostics).not_to be_empty
      expect(result.diagnostics.any?(&:error?)).to be(true)
    end

    it "accepts a level for a level-bearing profile" do
      result = described_class.validate_bytes(Fixtures.minimal_pdf, profile: "pdf_a", level: "a4")
      expect(result.profile).to eq("pdf_a")
      expect(result.status).to eq(:nonconformant)
    end

    it "rejects an unknown profile" do
      result = described_class.validate_bytes(Fixtures.minimal_pdf, profile: "pdfx")
      expect(result.status).to eq(:error)
      expect(result.note).to include("unknown profile `pdfx` for pdf")
    end

    it "rejects a level on a profile without levels" do
      result = described_class.validate_bytes(Fixtures.minimal_pdf, profile: "pdf_ua", level: "a4")
      expect(result.status).to eq(:error)
      expect(result.note).to include("takes no level")
    end
  end

  describe "CGM" do
    it "runs WebCGM 2.1 validation by default" do
      result = described_class.validate_bytes(Fixtures.webcgm_bytes, path: "valid.cgm")
      expect(result.format).to eq(:cgm)
      expect(result.profile).to eq("webcgm21")
      expect(result.status).to eq(:conformant), result.diagnostics.map(&:to_h).inspect
    end

    it "reports a missing ProfileId as nonconformant" do
      bytes = Fixtures.webcgm_bytes(description: "ProfileEd:2.1 ColourClass:colour")
      result = described_class.validate_bytes(bytes, path: "no-profile-id.cgm")
      expect(result.status).to eq(:nonconformant)
      expect(result.diagnostics.map(&:code)).to include("missing_profile_id")
    end

    it "reports malformed clear-text CGM as nonconformant" do
      result = described_class.validate_bytes("BEGMF 'p';", path: "broken.cgm")
      expect(result.status).to eq(:nonconformant)
    end

    it "rejects an unknown CGM profile" do
      result = described_class.validate_bytes(Fixtures.webcgm_bytes, profile: "webcgm20")
      expect(result.status).to eq(:error)
      expect(result.note).to include("unknown profile `webcgm20` for cgm")
    end
  end

  describe "EMF" do
    it "runs the strict conformance profile by default" do
      result = described_class.validate_bytes(Fixtures.emf_bytes, path: "minimal.emf")
      expect(result.format).to eq(:emf)
      expect(result.profile).to eq("strict")
      expect(result.status).to eq(:nonconformant)
      expect(result.diagnostics).not_to be_empty
    end

    it "accepts the tolerant profile" do
      result = described_class.validate_bytes(Fixtures.emf_bytes, profile: "tolerant")
      expect(result.profile).to eq("tolerant")
      expect(result.status).to eq(:conformant)
    end

    it "rejects an unknown EMF profile" do
      result = described_class.validate_bytes(Fixtures.emf_bytes, profile: "loose")
      expect(result.status).to eq(:error)
      expect(result.note).to include("unknown profile `loose` for emf")
    end
  end

  describe "PostScript" do
    it "validates source with eikogram-postscript" do
      result = described_class.validate_bytes(Fixtures.postscript_valid, path: "valid.ps")
      expect(result.format).to eq(:postscript)
      expect(result.status).to eq(:conformant), [result.note, result.diagnostics.map(&:to_h)].inspect
    end

    it "reports a language-level violation as nonconformant" do
      result = described_class.validate_bytes(Fixtures.postscript_level_violation,
                                              path: "level.ps")
      expect(result.status).to eq(:nonconformant), [result.note, result.diagnostics.map(&:to_h)].inspect
      expect(result.diagnostics.any?(&:error?)).to be(true)
    end

    it "accepts a language level override" do
      result = described_class.validate_bytes(Fixtures.postscript_level_violation,
                                              level: "3")
      expect(result.profile).to eq("level3"), [result.note, result.diagnostics.map(&:to_h)].inspect
      expect(result.status).to eq(:conformant), [result.note, result.diagnostics.map(&:to_h)].inspect
    end

    it "rejects an unknown profile" do
      result = described_class.validate_bytes(Fixtures.postscript_valid, profile: "ps2")
      expect(result.status).to eq(:error)
      expect(result.note).to include("unknown profile `ps2` for postscript")
    end
  end

  describe "detection and I/O errors" do
    it "reports undetected bytes as an error" do
      result = described_class.validate_bytes("\x89PNG\r\n\x1A\n".b)
      expect(result.status).to eq(:error)
      expect(result.note).to include("format not detected")
    end

    it "reports an unreadable file as an error" do
      result = described_class.validate_file("/nonexistent/eikogram-cli-absent.file")
      expect(result.status).to eq(:error)
      expect(result.note).to include("cannot read file")
    end
  end

  describe "Eikogram.exit_code" do
    it "takes the worst status" do
      ok = Eikogram::FileResult.new(path: "a", format: :svg, profile: "base",
                                    status: :conformant)
      bad = Eikogram::FileResult.new(path: "b", format: :svg, profile: "base",
                                     status: :nonconformant)
      broken = Eikogram::FileResult.new(path: "c", format: nil, profile: nil,
                                        status: :error)
      expect(Eikogram.exit_code([ok])).to eq(0)
      expect(Eikogram.exit_code([ok, bad])).to eq(1)
      expect(Eikogram.exit_code([bad, broken])).to eq(2)
    end
  end
end
