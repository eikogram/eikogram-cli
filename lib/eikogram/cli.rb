# frozen_string_literal: true

module Eikogram
  # The `eikogram` command-line interface:
  #
  #   eikogram validate FILE... [--profile NAME] [--level NAME] [--json]
  #   eikogram formats [--json]
  #   eikogram profiles [--json]
  #   eikogram --version
  #   eikogram --help
  #
  # Exit codes: 0 every file conformant, 1 at least one file nonconformant,
  # 2 the command could not validate (usage error, unreadable file,
  # undetected format, unknown profile, or a validator failure).
  class CLI
    STATUS_OK = 0
    STATUS_NONCONFORMANT = 1
    STATUS_ERROR = 2
    VERSION_FLAGS = %w[--version -v -V version].freeze
    HELP_FLAGS = %w[--help -h help].freeze

    USAGE = <<~TEXT
      eikogram — validate vector graphics files (SVG, PDF, CGM, EMF, PostScript)

      USAGE:
        eikogram validate FILE... [--profile NAME] [--level NAME] [--json]
        eikogram formats [--json]
        eikogram profiles [--json]
        eikogram --version
        eikogram --help

      --profile selects a named conformance profile of the detected format;
      --level selects a level within a profile (PDF) or the PostScript
      language level (1, 2 or 3).

      EXIT CODES:
        0  every file validated conformant (warnings do not fail a file)
        1  at least one file is nonconformant
        2  the command could not validate: usage error, unreadable file,
           undetected format, unknown profile, or a validator failure
    TEXT

    def self.start(argv, out: $stdout, err: $stderr)
      new(out: out, err: err).run(argv)
    end

    def initialize(out: $stdout, err: $stderr)
      @out = out
      @err = err
    end

    def run(argv)
      args = argv.dup
      command = args.shift
      case command
      when nil
        @err.puts(USAGE)
        STATUS_ERROR
      when *VERSION_FLAGS
        @out.puts("eikogram #{Eikogram::VERSION}")
        STATUS_OK
      when *HELP_FLAGS
        @out.puts(USAGE)
        STATUS_OK
      when "validate"
        run_validate(args)
      when "formats"
        run_info(args, :formats)
      when "profiles"
        run_info(args, :profiles)
      else
        @err.puts("eikogram: unknown command `#{command}`\n\n#{USAGE}")
        STATUS_ERROR
      end
    end

    private

    def run_validate(args)
      options = { profile: nil, level: nil, json: false }
      files = []
      until args.empty?
        arg = args.shift
        case arg
        when "--json" then options[:json] = true
        when "--help", "-h"
          @out.puts(USAGE)
          return STATUS_OK
        when "--profile"
          value = args.shift
          return missing_value("--profile") if value.nil?

          options[:profile] = value
        when /\A--profile=(.*)\z/
          options[:profile] = Regexp.last_match(1)
        when "--level"
          value = args.shift
          return missing_value("--level") if value.nil?

          options[:level] = value
        when /\A--level=(.*)\z/
          options[:level] = Regexp.last_match(1)
        when /\A-/ then return usage_error("unknown option `#{arg}`")
        else files << arg
        end
      end
      return usage_error("no files given") if files.empty?

      results = files.map do |path|
        Validator.validate_file(path, profile: options[:profile],
                                      level: options[:level])
      end
      if options[:json]
        @out.puts(Report.validate_json(results))
      else
        @out.write(Report.render_text(results))
      end
      Eikogram.exit_code(results)
    end

    def run_info(args, kind)
      json = false
      args.each do |arg|
        case arg
        when "--json" then json = true
        when "--help", "-h"
          @out.puts(USAGE)
          return STATUS_OK
        else
          return usage_error("unknown option `#{arg}`")
        end
      end

      @out.write(info_output(kind, json))
      STATUS_OK
    end

    def info_output(kind, json)
      if kind == :formats
        rows = Validator.format_rows
        json ? "#{Report.formats_json(rows)}\n" : Report.formats_table(rows)
      else
        rows = Validator.profile_rows
        json ? "#{Report.profiles_json(rows)}\n" : Report.profiles_table(rows)
      end
    end

    def usage_error(message)
      @err.puts("eikogram: #{message}")
      STATUS_ERROR
    end

    def missing_value(option)
      usage_error("#{option} requires a value")
    end
  end
end
