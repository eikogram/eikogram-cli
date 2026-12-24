# frozen_string_literal: true

require_relative "lib/eikogram/version"

Gem::Specification.new do |spec|
  spec.name = "eikogram"
  spec.version = Eikogram::VERSION
  spec.authors = ["Ribose Inc."]
  spec.email = ["open.source@ribose.com"]

  spec.summary = "The eikogram command: validate vector graphics files"
  spec.description = <<~HEREDOC
    The eikogram umbrella gem for the vector family. It provides the
    `eikogram` command, which detects a file's vector format from its bytes
    (SVG, PDF, CGM, EMF, PostScript/EPS) and runs that format's family-gem
    validator: eikogram-svg-conform, eikogram-pdf, eikogram-cgm,
    eikogram-emf and eikogram-postscript. Named profiles are selected with
    --profile, and the verdict is reported in plain text or JSON.
  HEREDOC

  spec.homepage = "https://github.com/eikogram/eikogram-cli-ruby"
  spec.license = "BSD-3-Clause"
  spec.required_ruby_version = ">= 3.3.0"

  spec.metadata["homepage_uri"] = spec.homepage
  spec.metadata["source_code_uri"] = "https://github.com/eikogram/eikogram-cli-ruby/tree/main"
  spec.metadata["changelog_uri"] = "https://github.com/eikogram/eikogram-cli-ruby/blob/main/CHANGELOG.md"
  spec.metadata["bug_tracker_uri"] = "https://github.com/eikogram/eikogram-cli-ruby/issues"
  spec.metadata["rubygems_mfa_required"] = "true"

  spec.files = Dir.chdir(__dir__) do
    `git ls-files -z`.split("\x0").reject do |file|
      file == __FILE__ || file.start_with?("spec/", "test/", "bin/", ".github/")
    end
  end
  spec.bindir = "exe"
  spec.executables = ["eikogram"]
  spec.require_paths = ["lib"]

  spec.add_dependency "eikogram-cgm", "~> 0.1"
  spec.add_dependency "eikogram-emf", "~> 0.2"
  spec.add_dependency "eikogram-pdf", "~> 0.8"
  spec.add_dependency "eikogram-postscript", "~> 0.2"
  spec.add_dependency "eikogram-svg", "~> 0.14"
  spec.add_dependency "eikogram-svg-conform", "~> 0.2"
  spec.add_dependency "lens_core", "~> 0.1"
  spec.add_dependency "rexml", "~> 3.3"
end
