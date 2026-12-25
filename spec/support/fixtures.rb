# frozen_string_literal: true

# In-memory fixture builders for the eikogram specs: one small conforming
# SVG, a hand-built classic-xref PDF, a WebCGM 2.1 binary metafile, and
# PostScript source. The one binary fixture is spec/fixtures/minimal.emf.

module Fixtures
  SVG_VALID = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1">' \
              '<rect width="1" height="1"/></svg>'
  # The base profile requires a viewBox: this one omits it.
  SVG_MISSING_VIEWBOX = '<svg xmlns="http://www.w3.org/2000/svg">' \
                        '<rect width="1" height="1"/></svg>'
  SVG_MALFORMED = '<svg xmlns="http://www.w3.org/2000/svg"><g></svg>'
  WEBCGM_DESCRIPTION = "ProfileId:WebCGM ProfileEd:2.1 ColourClass:colour"

  module_function

  # A minimal WebCGM 2.1 binary metafile; `description` lets a spec drop the
  # ProfileId keyword to make the metafile nonconformant.
  def webcgm_bytes(description: WEBCGM_DESCRIPTION)
    (webcgm_prefix(description) + webcgm_body).join.b
  end

  def webcgm_prefix(description)
    [
      short(0, 1, string("webcgm")),
      short(1, 1, i16s([1])),
      short(1, 2, string(description)),
      # Class-1 descriptor identifiers follow ISO/IEC 8632-3: METAFILE ELEMENT
      # LIST is 11 and CHARACTER CODING ANNOUNCER is 15 (basic 8-bit = 1),
      # the numbering eikogram-cgm corrected in 0.1.2.
      short(1, 11, string("DRAWINGPLUS")),
      short(1, 15, i16s([1])),
      short(0, 3, string("P")),
      short(2, 1, i16s([1]) + fixed_point(1.0)),
      short(2, 6, i16s([0, 0, 100, 100])),
      short(0, 4, ""),
    ]
  end

  def webcgm_body
    [
      short(2, 2, i16s([1])),
      short(5, 4, "\xFF\x00\x00".b),
      short(4, 1, i16s([1, 1, 10, 10])),
      short(0, 5, ""),
      short(0, 2, ""),
    ]
  end

  # One CGM element in the short form, or the long form past 30 bytes.
  def short(class_id, identifier, params)
    params = params.b
    return long_element(class_id, identifier, params) if params.bytesize > 30

    header = (class_id << 12) | ((identifier & 0x7F) << 5) | params.bytesize
    out = [header].pack("n") + params
    out << "\x00" if params.bytesize.odd?
    out
  end

  def long_element(class_id, identifier, params)
    header = (class_id << 12) | ((identifier & 0x7F) << 5) | 31
    out = [header].pack("n")
    params.bytes.each_slice(0x7FFF) do |chunk|
      word = chunk.length & 0x7FFF
      out << [word].pack("n") << chunk.pack("C*")
      out << "\x00" if chunk.length.odd?
    end
    out
  end

  def string(value)
    [value.bytesize].pack("C") + value.b
  end

  def i16s(values)
    values.map { |value| [value].pack("s>") }.join
  end

  def fixed_point(value)
    [(value * 65_536).round].pack("l>")
  end

  # A minimal PDF 1.4 (Catalog -> Pages -> one Page) with a classic xref.
  def minimal_pdf
    objects = {
      1 => "<< /Type /Catalog /Pages 2 0 R >>",
      2 => "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
      3 => "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >>",
    }
    pdf = +"%PDF-1.4\n"
    offsets = {}
    objects.each do |oid, body|
      offsets[oid] = pdf.bytesize
      pdf << "#{oid} 0 obj\n#{body}\nendobj\n"
    end
    xref = pdf.bytesize
    pdf << "xref\n0 #{objects.size + 1}\n0000000000 65535 f \n"
    objects.each_key { |oid| pdf << format("%010d 00000 n \n", offsets[oid]) }
    pdf << "trailer\n<< /Size #{objects.size + 1} /Root 1 0 R >>\n" \
           "startxref\n#{xref}\n%%EOF\n"
  end

  def postscript_valid
    "%!PS-Adobe-3.0\n%%LanguageLevel: 3\n" \
      "newpath 0 0 moveto 1 1 lineto stroke showpage\n"
  end

  # `shfill` is a Level 3 operator, so a Level 2 header rejects it.
  def postscript_level_violation
    "%!PS-Adobe-3.0\n%%LanguageLevel: 2\n0 0 moveto shfill\nshowpage\n"
  end

  def emf_bytes
    File.binread(File.expand_path("../fixtures/minimal.emf", __dir__))
  end
end
