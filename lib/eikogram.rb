# frozen_string_literal: true

require_relative "eikogram/version"
require_relative "eikogram/errors"
require_relative "eikogram/report"
require_relative "eikogram/detector"
require_relative "eikogram/validator"
require_relative "eikogram/cli"

# The native extension defines the Eikogram Drawing Model classes: Drawing,
# Canvas, Item, Draw, and the geometry, paint and text vocabularies.
# Platform gems carry one precompiled extension per Ruby ABI under
# lib/eikogram/<major>.<minor>/; a source checkout has it at
# lib/eikogram/eikogram_ruby.
ruby_abi = RUBY_VERSION.split(".").take(2).join(".")
begin
  require "eikogram/#{ruby_abi}/eikogram_ruby"
rescue LoadError
  require "eikogram/eikogram_ruby"
end

module Eikogram
  # Validate the file at `path`: detect its vector format from content and
  # run the matching family-gem validator. Returns a FileResult.
  def self.validate_file(path, profile: nil, level: nil)
    Validator.validate_file(path, profile: profile, level: level)
  end

  # Validate raw bytes (see {Validator.validate_bytes}).
  def self.validate_bytes(bytes, profile: nil, level: nil)
    Validator.validate_bytes(bytes, profile: profile, level: level)
  end

  # Loads the family validator gems of `formats` (every format by default) so
  # that a worker Ractor can validate: a `require` runs in the main Ractor
  # only, so the loading has to happen before the workers are spawned. Returns
  # the formats it loaded.
  def self.load_validators(formats = Validator::FORMATS)
    Validator.load_formats(formats)
  end
end
