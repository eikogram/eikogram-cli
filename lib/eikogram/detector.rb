# frozen_string_literal: true

module Eikogram
  # Detects a vector format from the leading bytes of a file: PDF, PostScript
  # (including the DOS EPS binary wrapper), EMF, SVG, or CGM (binary or
  # clear text).
  module Detector
    PDF_SIGNATURE = "%PDF-".b.freeze
    POSTSCRIPT_SIGNATURE = "%!PS".b.freeze
    DOS_EPS_SIGNATURE = "\xC5\xD0\xD3\xC6".b.freeze
    SVG_NAMESPACE = "http://www.w3.org/2000/svg".b.freeze
    UTF8_BOM = "\xEF\xBB\xBF".b.freeze
    SVG_PROLOG_BYTES = 8192
    SVG_NAME_BOUNDARIES = [" ", "\t", "\r", "\n", ">", "/"].freeze
    EMF_SIGNATURE = 1
    EMF_MAGIC_OFFSET = 0x28
    EMF_MAGIC = 0x464D_4520

    module_function

    # The format symbol for these bytes, or nil when no supported vector
    # format matched.
    def detect(bytes)
      content = bytes.to_s.b
      return :pdf if content.start_with?(PDF_SIGNATURE)
      return :postscript if content.start_with?(POSTSCRIPT_SIGNATURE,
                                                DOS_EPS_SIGNATURE)
      return :emf if emf?(content)
      return :svg if svg?(content)
      return :cgm if cgm?(content)

      nil
    end

    def emf?(bytes)
      return false if bytes.bytesize < EMF_MAGIC_OFFSET + 4

      bytes.byteslice(0, 4).unpack1("V") == EMF_SIGNATURE &&
        bytes.byteslice(EMF_MAGIC_OFFSET, 4).unpack1("V") == EMF_MAGIC
    end

    # Whether the bounded prolog holds an `<svg` root element (or a prefixed
    # `svg:svg` root) whose start tag declares the SVG namespace.
    def svg?(bytes)
      prefix = svg_prefix(bytes)
      return false unless prefix

      offset = 0
      while (position = prefix.index("<svg", offset))
        return true if svg_root_at?(prefix, position)

        offset = position + 4
      end
      false
    end

    # The prolog from its first non-whitespace byte, after any UTF-8 BOM.
    def svg_prefix(bytes)
      prefix = bytes.byteslice(0, SVG_PROLOG_BYTES) || "".b
      prefix = prefix.byteslice(3..) if prefix.start_with?(UTF8_BOM)
      start = prefix.index(/[^ \t\r\n]/n)
      return nil unless start && prefix.byteslice(start, 1) == "<"

      prefix.byteslice(start..)
    end

    def svg_root_at?(prefix, position)
      name_end = svg_name_end(prefix, position)
      boundary = prefix.byteslice(name_end, 1)
      return false unless boundary && SVG_NAME_BOUNDARIES.include?(boundary)

      close = prefix.index(">", name_end)
      return false unless close

      prefix.byteslice(position, close - position).include?(SVG_NAMESPACE)
    end

    def svg_name_end(prefix, position)
      prefix.byteslice(position + 4, 4) == ":svg" ? position + 8 : position + 4
    end

    # Whether the bytes begin with the clear-text CGM `BEGMF` element.
    def cgm_cleartext?(bytes)
      content = bytes.to_s.b
      start = content.index(/[^ \t\r\n]/n)
      !start.nil? && content.byteslice(start, 5) == "BEGMF".b
    end

    # Whether the leading word is the binary `BEGIN METAFILE` element
    # (class 0, identifier 1).
    def cgm_binary?(bytes)
      content = bytes.to_s.b
      return false if content.bytesize < 2

      word = content.byteslice(0, 2).unpack1("n")
      (word >> 12).zero? && ((word >> 5) & 0x7F) == 1
    end

    def cgm?(bytes)
      cgm_cleartext?(bytes) || cgm_binary?(bytes)
    end
  end
end
