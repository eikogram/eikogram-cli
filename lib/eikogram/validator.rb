# frozen_string_literal: true

require "rexml/document"

module Eikogram
  # Validates one file (or its bytes) by detecting the format from content
  # and dispatching to that format's family-gem validator:
  # eikogram-svg-conform for SVG, eikogram-pdf for PDF, eikogram-cgm for CGM,
  # eikogram-emf for EMF, and eikogram-postscript for PostScript/EPS.
  module Validator
    # The tables below are GLOBAL READ-ONLY: built once when this file loads,
    # deep-frozen and shareable, so every Ractor reads the same objects. A
    # plain `.freeze` is not enough — an unfrozen Hash inside a frozen Array is
    # unshareable, and a worker Ractor reading such a constant raises
    # Ractor::IsolationError — so they go through `Ractor.make_shareable`.
    # Nothing may write to them afterwards.
    FORMATS = Ractor.make_shareable(%i[svg pdf cgm emf postscript])

    EXTENSIONS = Ractor.make_shareable(
      {
        svg: %w[svg], pdf: %w[pdf], cgm: %w[cgm], emf: %w[emf], postscript: %w[ps eps]
      },
    )

    VALIDATOR_GEMS = Ractor.make_shareable(
      {
        svg: "eikogram-svg-conform", pdf: "eikogram-pdf", cgm: "eikogram-cgm",
        emf: "eikogram-emf", postscript: "eikogram-postscript"
      },
    )

    SVG_BUCKETS = Ractor.make_shareable(%i[errors warnings validity_errors infos])
    SVG_SEVERITIES = Ractor.make_shareable(
      { error: :error, validity_error: :error, warning: :warning, info: :info },
    )
    SVG_ISSUE_SEVERITY_FALLBACK = :error

    # The named profiles per format, with descriptions and the levels where
    # a profile takes a `--level` selector.
    PDF_PROFILES = Ractor.make_shareable(
      [
        { name: "pdf_a", validator: :PdfA, levels: %w[a1b a1a a2b a2a a3b a3a a4],
          description: "PDF/A (ISO 19005) archival conformance; levels a1b..a4, default a2b" },
        { name: "pdf_ua", validator: :PdfUA, description: "PDF/UA (ISO 14289) accessibility conformance" },
        { name: "pdf_x", validator: :PdfX, levels: %w[x1a x3 x4 x6],
          description: "PDF/X (ISO 15930) print exchange conformance; levels x1a, x3, x4, x6, default x4" },
        { name: "pdf_vt", validator: :PdfVT, levels: %w[vt1 vt2],
          description: "PDF/VT (ISO 16612-2) variable data printing conformance; levels vt1, vt2, default vt1" },
        { name: "pades", validator: :Pades, levels: %w[b-b b-t b-lt b-lta],
          level_map: { "b-b" => :"B-B", "b-t" => :"B-T", "b-lt" => :"B-LT", "b-lta" => :"B-LTA" }.freeze,
          description: "PAdES (ETSI EN 319 142) signature conformance; levels b-b, b-t, b-lt, b-lta, default b-b" },
        { name: "ltv", validator: :Ltv, description: "Long-term validation (ETSI EN 319 102-1)" },
        { name: "pdf_2_af", validator: :Pdf2AF, description: "PDF 2.0 Associated Files conformance" },
        { name: "tagged_pdf", validator: :TaggedPdf, description: "Tagged PDF accessibility conformance" },
      ],
    )

    SVG_PROFILES = Ractor.make_shareable(
      [
        { name: "base", description: "Base SVG validation profile with common requirements" },
        { name: "lucid_fix", description: "Lucid SVG fix profile: removes invalid use element references and namespace attributes" },
        { name: "metanorma-sample", description: "Metanorma SVG profile with embedded resources" },
        { name: "no_external_css", description: "Security-focused profile that disallows external CSS references" },
        { name: "svg_1_1_full_static", description: "SVG 1.1 Full (Second Edition) document grammar under static processing" },
        { name: "svg_1_2_rfc", description: "SVG 1.2 RFC profile (RFC 7996): black and white diagrams for technical documents" },
        { name: "svg_1_2_rfc_with_rdf", description: "SVG 1.2 RFC profile with RDF metadata support" },
        { name: "svg_2_secure_static", description: "Opt-in SVG 2 secure-static processing mode" },
      ],
    )

    CGM_PROFILES = Ractor.make_shareable(
      [
        { name: "webcgm21", description: "WebCGM 2.1 profile of ISO/IEC 8632" },
      ],
    )

    EMF_PROFILES = Ractor.make_shareable(
      [
        { name: "strict", description: "Every EMF conformance rule at its declared severity" },
        { name: "tolerant", description: "Rules with a tolerant reason are downgraded to warnings" },
      ],
    )

    PROFILES = Ractor.make_shareable(
      {
        svg: SVG_PROFILES, pdf: PDF_PROFILES, cgm: CGM_PROFILES, emf: EMF_PROFILES, postscript: []
      },
    )

    module_function

    # Loads the family validator gems of `formats` (every format by default)
    # so that a worker Ractor can validate: `require` is a main-Ractor
    # operation (see .load_validator), so the loading has to happen before the
    # workers are spawned. Returns the formats it loaded.
    def load_formats(formats = FORMATS)
      formats.each { |format| require VALIDATOR_GEMS.fetch(format) }
      formats
    end

    # Requires the family validator gem of `format`, from the main Ractor
    # only. RubyGems guards `require` with a process-wide activation monitor
    # that is not shareable, so on Ruby < 3.4 a worker Ractor raises
    # Ractor::IsolationError instead of loading anything. A worker validates
    # with the gems the main Ractor loaded already (.load_formats); a gem it
    # never loaded surfaces as the NameError of the missing constant, which
    # .validate_bytes reports as a status :error result.
    def load_validator(format)
      return unless Ractor.current.equal?(Ractor.main)

      require VALIDATOR_GEMS.fetch(format)
    end

    # Validate the file at `path`. Returns a FileResult; never raises for
    # unreadable files or validator failures (those become status :error).
    def validate_file(path, profile: nil, level: nil)
      bytes = File.binread(path)
      validate_bytes(bytes, path: path, profile: profile, level: level)
    rescue SystemCallError, IOError => e
      FileResult.error(path, profile: profile, note: "cannot read file: #{e.message}")
    end

    # Validate raw bytes, detecting the format from content.
    def validate_bytes(bytes, path: "<bytes>", profile: nil, level: nil)
      format = Detector.detect(bytes)
      unless format
        return FileResult.error(
          path, profile: profile,
                note: "format not detected (expected SVG, PDF, CGM, EMF or PostScript/EPS bytes)"
        )
      end

      dispatch(format, path, bytes.to_s, profile, level)
    rescue Error => e
      FileResult.error(path, format: format, profile: profile, note: e.message)
    rescue StandardError => e
      FileResult.error(path, format: format, profile: profile,
                             note: "validation failed: #{e.class}: #{e.message}")
    end

    def dispatch(format, path, bytes, profile, level)
      case format
      when :svg then validate_svg(path, bytes, profile, level)
      when :pdf then validate_pdf(path, bytes, profile, level)
      when :cgm then validate_cgm(path, bytes, profile, level)
      when :emf then validate_emf(path, bytes, profile, level)
      when :postscript then validate_postscript(path, bytes, profile, level)
      end
    end

    def validate_svg(path, bytes, profile, level)
      name = profile || "base"
      check_profile(:svg, name)
      raise Error, "profile #{name} takes no level" if level

      malformed = svg_malformed(bytes)
      if malformed
        return nonconformant(path, :svg, name,
                             [Diagnostic.new(code: "svg.not_well_formed", severity: :error, message: malformed)])
      end

      load_validator(:svg)
      result = Eikogram::SvgConform::Validator.new.validate(bytes, profile: name)
      result_from(path, :svg, name, svg_diagnostics(result))
    end

    def validate_pdf(path, bytes, profile, level)
      load_validator(:pdf)

      document = pdf_document(path, bytes, profile)
      return document if document.is_a?(FileResult)

      return pdf_structural(path, document, level) if profile.nil?

      spec = PDF_PROFILES.find { |candidate| candidate[:name] == profile }
      raise Error, unknown_profile_message(:pdf, profile) unless spec

      diagnostics = pdf_profile_diagnostics(document, spec, level)
      result_from(path, :pdf, profile, diagnostics)
    end

    def pdf_document(path, bytes, profile)
      Eikogram::Pdf.parse(bytes)
    rescue Eikogram::Pdf::Error => e
      nonconformant(path, :pdf, profile || "structural",
                    [Diagnostic.new(code: "pdf.parse", severity: :error,
                                    message: e.message)])
    end

    def validate_cgm(path, bytes, profile, level)
      name = profile || "webcgm21"
      check_profile(:cgm, name)
      raise Error, "profile #{name} takes no level" if level

      load_validator(:cgm)
      document = parse_cgm(path, bytes, name)
      return document if document.is_a?(FileResult)

      diagnostics = cgm_parse_diagnostics(document) + cgm_webcgm_diagnostics(document)
      result_from(path, :cgm, name, diagnostics)
    end

    def validate_emf(path, bytes, profile, level)
      name = profile || "strict"
      check_profile(:emf, name)
      raise Error, "profile #{name} takes no level" if level

      load_validator(:emf)
      report = Eikogram::Emf::Conformance.check(bytes, profile: name.to_sym)
      diagnostics = report.diagnostics.map do |diagnostic|
        Diagnostic.new(code: diagnostic.requirement_id, severity: diagnostic.severity,
                       message: diagnostic.message, offset: diagnostic.offset)
      end
      result_from(path, :emf, name, diagnostics)
    end

    def validate_postscript(path, bytes, profile, level)
      raise Error, unknown_profile_message(:postscript, profile) if profile
      unless level.nil? || %w[1 2 3].include?(level.to_s)
        raise Error, "unknown PostScript language level `#{level}` (expected 1, 2 or 3)"
      end

      load_validator(:postscript)
      report = Eikogram::Postscript.validate(bytes, level: level&.to_i, engine: :auto)
      diagnostics = report.diagnostics.map do |diagnostic|
        context = diagnostic.context.is_a?(Hash) ? diagnostic.context : {}
        Diagnostic.new(code: diagnostic.requirement_id, severity: diagnostic.severity,
                       message: diagnostic.message,
                       line: context["line"] || context[:line],
                       column: context["column"] || context[:column])
      end
      result_from(path, :postscript, level ? "level#{level}" : nil, diagnostics)
    end

    # ---- profiles tables ------------------------------------------------

    def profile_rows
      PROFILES.flat_map do |format, specs|
        specs.map do |spec|
          row = { "format" => format.to_s, "name" => spec[:name], "description" => spec[:description] }
          row["levels"] = spec[:levels] if spec[:levels]
          row
        end
      end
    end

    def format_rows
      FORMATS.map do |format|
        { "format" => format.to_s, "extensions" => EXTENSIONS.fetch(format),
          "validator" => VALIDATOR_GEMS.fetch(format),
          "profiles" => PROFILES.fetch(format).map { |spec| spec[:name] } }
      end
    end

    # ---- helpers --------------------------------------------------------

    def check_profile(format, name)
      return if PROFILES.fetch(format).any? { |spec| spec[:name] == name }

      raise Error, unknown_profile_message(format, name)
    end

    def unknown_profile_message(format, name)
      names = PROFILES.fetch(format).map { |spec| spec[:name] }
      known = names.empty? ? "this format defines no profiles" : "known profiles: #{names.join(', ')}"
      "unknown profile `#{name}` for #{format}: #{known}"
    end

    def result_from(path, format, profile, diagnostics)
      status = diagnostics.any?(&:error?) ? :nonconformant : :conformant
      FileResult.new(path: path, format: format, profile: profile, status: status, diagnostics: diagnostics)
    end

    def nonconformant(path, format, profile, diagnostics)
      FileResult.new(path: path, format: format, profile: profile, status: :nonconformant,
                     diagnostics: diagnostics)
    end

    def svg_malformed(bytes)
      text = bytes.dup.force_encoding(Encoding::UTF_8)
      REXML::Document.new(text)
      nil
    rescue REXML::ParseException, EncodingError, ArgumentError => e
      "the document is not well-formed XML: #{e.message.lines.first.to_s.strip}"
    end

    def svg_diagnostics(result)
      SVG_BUCKETS.flat_map { |bucket| Array(result.public_send(bucket)) }.map do |issue|
        severity = SVG_SEVERITIES.fetch((issue.severity || issue.type || SVG_ISSUE_SEVERITY_FALLBACK).to_sym,
                                        SVG_ISSUE_SEVERITY_FALLBACK)
        Diagnostic.new(code: issue.requirement_id, severity: severity, message: issue.message,
                       line: issue.line, column: issue.column)
      end
    end

    def pdf_structural(path, document, level)
      raise Error, "--level requires a PDF conformance profile" if level

      diagnostics =
        begin
          Eikogram::Pdf::Validator.validate(document).map do |message|
            Diagnostic.new(code: "pdf.structure", severity: :error, message: message)
          end
        rescue Eikogram::Pdf::Error => e
          [Diagnostic.new(code: "pdf.structure", severity: :error, message: e.message)]
        end
      FileResult.new(path: path, format: :pdf, profile: "structural",
                     status: diagnostics.empty? ? :conformant : :nonconformant, diagnostics: diagnostics)
    end

    def pdf_profile_diagnostics(document, spec, level)
      selected = pdf_level(spec, level)
      validator = Eikogram::Pdf::Conformance.const_get(spec[:validator])
      result = selected ? validator.validate(document, level: selected) : validator.validate(document)
      result.violations.map do |violation|
        Diagnostic.new(code: violation.rule_id, severity: violation.severity, message: violation.message)
      end
    end

    def pdf_level(spec, level)
      return nil if level.nil?

      allowed = spec[:levels]
      raise Error, "profile #{spec[:name]} takes no level" if allowed.nil?

      key = level.to_s.downcase
      unless allowed.include?(key)
        raise Error, "unknown level `#{level}` for profile #{spec[:name]} (expected one of: #{allowed.join(', ')})"
      end

      spec[:level_map] ? spec[:level_map].fetch(key) : key.to_sym
    end

    def parse_cgm(path, bytes, profile)
      if Detector.cgm_cleartext?(bytes)
        begin
          Eikogram::Cgm.parse_cleartext(bytes)
        rescue Eikogram::Cgm::ClearTextError => e
          nonconformant(path, :cgm, profile,
                        [Diagnostic.new(code: "cgm.#{e.code}", severity: :error,
                                        message: e.message, offset: e.offset)])
        end
      else
        Eikogram::Cgm.parse(bytes)
      end
    end

    def cgm_parse_diagnostics(document)
      document.errors.map do |error|
        Diagnostic.new(code: "cgm.#{error.class.name.split('::').last}", severity: :error,
                       message: error.message, offset: error.offset)
      end
    end

    def cgm_webcgm_diagnostics(document)
      load_validator(:cgm)
      report = Eikogram::Cgm::WebCGM.validate(document)
      report.diagnostics.map do |diagnostic|
        Diagnostic.new(code: diagnostic.code, severity: diagnostic.severity,
                       message: diagnostic.message, offset: diagnostic.offset)
      end
    end
  end
end
