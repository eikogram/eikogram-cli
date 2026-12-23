# frozen_string_literal: true

require "json"

module Eikogram
  # One validator (or parse) diagnostic.
  class Diagnostic
    attr_reader :code, :severity, :message, :offset, :line, :column

    def initialize(code:, severity:, message:, offset: nil, line: nil,
                   column: nil)
      @code = code.to_s
      @severity = severity.to_sym
      @message = message.to_s
      @offset = offset
      @line = line
      @column = column
      freeze
    end

    def error?
      severity == :error
    end

    def warning?
      severity == :warning
    end

    def location_text
      if offset
        " at byte #{offset}"
      elsif line
        column ? " at line #{line}, column #{column}" : " at line #{line}"
      else
        ""
      end
    end

    def to_h
      {
        "severity" => severity.to_s, "code" => code, "message" => message,
        "offset" => offset, "line" => line, "column" => column
      }
    end
  end

  # The result of validating one file.
  class FileResult
    STATUS_EXIT_CODES = { conformant: 0, nonconformant: 1, error: 2 }.freeze

    attr_reader :path, :format, :profile, :status, :diagnostics, :note

    def initialize(path:, format:, profile:, status:, diagnostics: [],
                   note: nil)
      @path = path.to_s
      @format = format&.to_sym
      @profile = profile
      @status = status.to_sym
      @diagnostics = diagnostics
      @note = note
      freeze
    end

    # A result for a file whose validation could not run.
    def self.error(path, note:, format: nil, profile: nil)
      new(path: path, format: format, profile: profile, status: :error,
          note: note)
    end

    def exit_code
      STATUS_EXIT_CODES.fetch(status)
    end

    def errors
      diagnostics.select(&:error?)
    end

    def warnings
      diagnostics.select { |diagnostic| diagnostic.severity == :warning }
    end

    def to_h
      {
        "path" => path, "format" => format&.to_s, "profile" => profile,
        "status" => status.to_s, "errors" => errors.size,
        "warnings" => warnings.size, "note" => note,
        "diagnostics" => diagnostics.map(&:to_h)
      }
    end
  end

  # The shared exit code for a batch of results: 2 if any validation could
  # not run, else 1 if any file is nonconformant, else 0.
  def self.exit_code(results)
    results.map(&:exit_code).max || 0
  end

  # Renders validation results, the formats table and the profiles table as
  # plain text or JSON.
  module Report
    module_function

    def render_text(results)
      results.map { |result| render_file_text(result) }.join
    end

    def render_file_text(result)
      out = +""
      format = result.format ? result.format.to_s : "unknown"
      profile = result.profile ? " [#{result.profile}]" : ""
      out << "#{result.path}: #{format}#{profile}: #{verdict(result)}\n"
      out << "  note: #{result.note}\n" if result.note
      result.diagnostics.each do |diagnostic|
        out << "  #{diagnostic.severity} [#{diagnostic.code}]" \
               "#{diagnostic.location_text}: #{diagnostic.message}\n"
      end
      out
    end

    def verdict(result)
      errors = result.errors.size
      warnings = result.warnings.size
      counts = "(#{errors} errors, #{warnings} warnings)"
      case result.status
      when :conformant then "conformant #{counts}"
      when :nonconformant then "nonconformant #{counts}"
      else "error"
      end
    end

    def validate_json(results)
      payload = {
        "tool" => "eikogram", "version" => Eikogram::VERSION,
        "files" => results.map(&:to_h),
        "exit_code" => Eikogram.exit_code(results)
      }
      JSON.pretty_generate(payload)
    end

    def formats_json(rows)
      info_json("formats", rows)
    end

    def profiles_json(rows)
      info_json("profiles", rows)
    end

    def info_json(key, rows)
      payload = {
        "tool" => "eikogram", "version" => Eikogram::VERSION, key => rows
      }
      JSON.pretty_generate(payload)
    end

    def formats_table(rows)
      table(rows, %w[format extensions validator profiles],
            %w[FORMAT EXTENSIONS VALIDATOR PROFILES])
    end

    def profiles_table(rows)
      table(rows, %w[format name description],
            %w[FORMAT PROFILE DESCRIPTION])
    end

    # Renders the light table: a header line and one line per row, columns
    # padded to the widest cell.
    def table(rows, keys, headers)
      cells = rows.map { |row| keys.map { |key| cell_text(row[key]) } }
      widths = column_widths(headers, cells)
      lines = [headers, *cells].map do |row|
        row.each_with_index.map do |cell, index|
          cell.ljust(widths[index])
        end.join.rstrip
      end
      "#{lines.join("\n")}\n"
    end

    def column_widths(headers, cells)
      headers.each_index.map do |index|
        column = cells.map { |row| row[index] }
        ([headers[index]] + column).map(&:length).max + 2
      end
    end

    def cell_text(value)
      case value
      when Array then value.empty? ? "-" : value.join(", ")
      when nil then "-"
      else value.to_s
      end
    end
  end
end
