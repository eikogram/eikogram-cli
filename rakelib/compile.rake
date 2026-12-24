# frozen_string_literal: true

require "rb_sys/extensiontask"

gemspec = if defined?(GEMSPEC)
            GEMSPEC
          else
            path = File.expand_path("../eikogram.gemspec", __dir__)
            Gem::Specification.load(path)
          end

RbSys::ExtensionTask.new("eikogram_ruby", gemspec) do |ext|
  ext.lib_dir = "lib/eikogram"
end
