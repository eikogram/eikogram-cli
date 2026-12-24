# frozen_string_literal: true

module Eikogram
  # Base class for errors raised by the eikogram command and the model.
  class Error < StandardError; end

  # Raised when a projection is loud: the carried loss report explains what
  # was lost.
  class LossError < Error
    attr_reader :report

    def initialize(message = nil, report: nil)
      @report = report
      super(message || (report ? report.to_s : "projection lost information"))
    end
  end
end
