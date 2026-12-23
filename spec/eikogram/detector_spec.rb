# frozen_string_literal: true

RSpec.describe Eikogram::Detector do
  describe ".detect" do
    it "detects PDF from its signature" do
      expect(described_class.detect("%PDF-2.0\n")).to eq(:pdf)
    end

    it "detects PostScript and DOS EPS from their signatures" do
      expect(described_class.detect("%!PS-Adobe-3.0\n")).to eq(:postscript)
      expect(described_class.detect("\xC5\xD0\xD3\xC6\x00\x00\x00\x00".b)).to eq(:postscript)
    end

    it "detects EMF from the record type and magic" do
      bytes = ("\x00" * 48).b
      bytes[0, 4] = [1].pack("V")
      bytes[0x28, 4] = [0x464D_4520].pack("V")
      expect(described_class.detect(bytes)).to eq(:emf)
    end

    it "detects SVG by root element and namespace" do
      xml = '<?xml version="1.0"?><svg xmlns="http://www.w3.org/2000/svg"/>'
      expect(described_class.detect(Fixtures::SVG_VALID)).to eq(:svg)
      expect(described_class.detect(xml)).to eq(:svg)
      prefixed = '<svg:svg xmlns:svg="http://www.w3.org/2000/svg"></svg:svg>'
      expect(described_class.detect(prefixed)).to eq(:svg)
    end

    it "does not call a foreign-namespace root SVG" do
      expect(described_class.detect('<svg xmlns="http://example.com/other"/>')).to be_nil
      expect(described_class.detect("not markup at all")).to be_nil
    end

    it "detects binary and clear-text CGM" do
      expect(described_class.detect(Fixtures.webcgm_bytes)).to eq(:cgm)
      expect(described_class.detect("BEGMF 'p'; ENDMF;")).to eq(:cgm)
      expect(described_class.detect("  \nBEGMF 'p';")).to eq(:cgm)
    end

    it "returns nil for unknown bytes" do
      expect(described_class.detect("")).to be_nil
      expect(described_class.detect("\x89PNG\r\n\x1A\n".b)).to be_nil
    end
  end
end
