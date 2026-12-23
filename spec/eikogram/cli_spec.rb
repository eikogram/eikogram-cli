# frozen_string_literal: true

require "stringio"
require "tmpdir"

RSpec.describe Eikogram::CLI do
  def run(*argv)
    out = StringIO.new
    err = StringIO.new
    status = described_class.start(argv, out: out, err: err)
    [status, out.string, err.string]
  end

  def with_file(name, bytes)
    Dir.mktmpdir("eikogram-cli") do |dir|
      path = File.join(dir, name)
      File.binwrite(path, bytes)
      yield path
    end
  end

  describe "--version and help" do
    it "prints the tool name and version" do
      status, out = run("--version")
      expect(status).to eq(0)
      expect(out).to eq("eikogram #{Eikogram::VERSION}\n")
    end

    it "prints usage and exit codes for --help" do
      status, out = run("--help")
      expect(status).to eq(0)
      expect(out).to include("eikogram validate FILE...")
      expect(out).to include("EXIT CODES:")
    end

    it "answers a bare invocation with usage and exit 2" do
      status, _out, err = run
      expect(status).to eq(2)
      expect(err).to include("USAGE:")
    end

    it "answers an unknown command with exit 2" do
      status, _out, err = run("frobnicate")
      expect(status).to eq(2)
      expect(err).to include("unknown command `frobnicate`")
    end
  end

  describe "validate" do
    it "accepts a conforming SVG with the default profile" do
      with_file("valid.svg", Fixtures::SVG_VALID) do |path|
        status, out = run("validate", path)
        expect(status).to eq(0)
        expect(out).to include("svg [base]: conformant")
      end
    end

    it "exits 1 for a nonconformant SVG and prints the diagnostic" do
      with_file("viewbox.svg", Fixtures::SVG_MISSING_VIEWBOX) do |path|
        status, out = run("validate", path)
        expect(status).to eq(1)
        expect(out).to include("nonconformant")
        expect(out).to include("viewbox_required")
      end
    end

    it "runs the PDF conformance profile named by --profile" do
      with_file("minimal.pdf", Fixtures.minimal_pdf) do |path|
        status, out = run("validate", "--profile", "pdf_a", path)
        expect(status).to eq(1)
        expect(out).to include("pdf [pdf_a]: nonconformant")
      end
    end

    it "renders --json with files, status and exit_code" do
      with_file("valid.svg", Fixtures::SVG_VALID) do |path|
        status, out = run("validate", "--json", path)
        expect(status).to eq(0)
        payload = JSON.parse(out)
        expect(payload["tool"]).to eq("eikogram")
        expect(payload["exit_code"]).to eq(0)
        expect(payload["files"].first["format"]).to eq("svg")
        expect(payload["files"].first["status"]).to eq("conformant")
      end
    end

    it "exits 2 for an unknown profile" do
      with_file("valid.svg", Fixtures::SVG_VALID) do |path|
        status, out = run("validate", "--profile", "nope", path)
        expect(status).to eq(2)
        expect(out).to include("unknown profile `nope` for svg")
      end
    end

    it "exits 2 for an undetected format and for a missing file" do
      with_file("blob.bin", "\x89PNG\r\n\x1A\n".b) do |path|
        status, out = run("validate", path)
        expect(status).to eq(2)
        expect(out).to include("format not detected")
      end
      status, out = run("validate", "/nonexistent/eikogram-cli-absent.file")
      expect(status).to eq(2)
      expect(out).to include("cannot read file")
    end

    it "exits 2 on usage errors" do
      expect(run("validate").first).to eq(2)
      expect(run("validate", "--bogus").first).to eq(2)
      expect(run("validate", "--profile").first).to eq(2)
    end

    it "uses the worst exit code across files" do
      with_file("valid.cgm", Fixtures.webcgm_bytes) do |path|
        bad = Fixtures.webcgm_bytes(description: "ProfileEd:2.1 ColourClass:colour")
        Dir.mktmpdir("eikogram-cli") do |dir|
          bad_path = File.join(dir, "bad.cgm")
          File.binwrite(bad_path, bad)
          status, out = run("validate", path, bad_path)
          expect(status).to eq(1)
          expect(out).to include("conformant")
          expect(out).to include("nonconformant")
        end
      end
    end
  end

  describe "formats" do
    it "lists every format with its validator and profiles" do
      status, out = run("formats")
      expect(status).to eq(0)
      %w[svg pdf cgm emf postscript eikogram-svg-conform eikogram-pdf webcgm21].each do |needle|
        expect(out).to include(needle)
      end
    end

    it "renders formats --json" do
      status, out = run("formats", "--json")
      expect(status).to eq(0)
      payload = JSON.parse(out)
      expect(payload["formats"].map { |row| row["format"] })
        .to eq(%w[svg pdf cgm emf postscript])
      pdf = payload["formats"].find { |row| row["format"] == "pdf" }
      expect(pdf["extensions"]).to eq(["pdf"])
      expect(pdf["profiles"]).to include("pdf_a")
    end
  end

  describe "profiles" do
    it "lists the profiles per format" do
      status, out = run("profiles")
      expect(status).to eq(0)
      %w[base pdf_a pdf_ua pdf_x pades webcgm21 strict tolerant].each do |name|
        expect(out).to include(name)
      end
    end

    it "renders profiles --json with levels" do
      status, out = run("profiles", "--json")
      expect(status).to eq(0)
      payload = JSON.parse(out)
      pdf_a = payload["profiles"].find { |row| row["name"] == "pdf_a" }
      expect(pdf_a["format"]).to eq("pdf")
      expect(pdf_a["levels"]).to include("a4")
    end
  end
end
