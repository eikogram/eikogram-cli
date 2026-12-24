# frozen_string_literal: true

require "eikogram"
require_relative "support/fixtures"
require_relative "support/ractor"

RSpec.configure do |config|
  config.disable_monkey_patching!
  config.expect_with :rspec do |expectations|
    expectations.syntax = :expect
  end
end
