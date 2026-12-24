#!/usr/bin/env ruby
# frozen_string_literal: true

# Installed-gem smoke test: runs AFTER `gem install pkg/eikogram-*.gem`
# (never from the source tree). Verifies the native extension loads and
# the Drawing model constructs a minimal drawing.

require "eikogram"

color = Eikogram::Color.new(red: 0, green: 0, blue: 0)
rect = Eikogram::ShapeDraw.rect(x: 0.0, y: 0.0, width: 10.0, height: 10.0)
draw = Eikogram::Draw.new(
  body: Eikogram::DrawBody.shape(shape: rect),
  paint: Eikogram::PathPaint.new(fill: Eikogram::Fill.solid(color: color)),
)
drawing = Eikogram::Drawing.new(
  canvas: Eikogram::Canvas.new(width: 10.0, height: 10.0),
  items: [Eikogram::Item.draw(draw: draw)],
)

abort "FAIL: expected one item, got #{drawing.items.size}" unless drawing.items.size == 1
abort "FAIL: expected a draw item" unless drawing.items.first.kind == :draw
abort "FAIL: expected a rect shape" unless drawing.items.first.draw.body.shape.kind.kind == :rect
abort "FAIL: faithful report" unless Eikogram::LossReport.faithful.faithful?

puts "PASS: eikogram #{Eikogram::VERSION} native extension loaded " \
     "(#{drawing.items.size} item, #{drawing.canvas.width}x#{drawing.canvas.height})"
