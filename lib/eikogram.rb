# frozen_string_literal: true

require_relative "eikogram/version"
require_relative "eikogram/report"
require_relative "eikogram/detector"
require_relative "eikogram/validator"
require_relative "eikogram/cli"

module Eikogram
  # Base class for errors raised by the eikogram command.
  class Error < StandardError; end

  # Validate the file at `path`: detect its vector format from content and
  # run the matching family-gem validator. Returns a FileResult.
  def self.validate_file(path, profile: nil, level: nil)
    Validator.validate_file(path, profile: profile, level: level)
  end

  # Validate raw bytes (see {Validator.validate_bytes}).
  def self.validate_bytes(bytes, profile: nil, level: nil)
    Validator.validate_bytes(bytes, profile: profile, level: level)
  end
end
