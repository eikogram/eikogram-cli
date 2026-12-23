# Changelog

## 0.1.0

- Initial release: the `eikogram` umbrella gem and command.
- `eikogram validate FILE... [--profile NAME] [--level NAME] [--json]`
  detects SVG, PDF, CGM, EMF and PostScript/EPS from content and runs the
  matching family-gem validator.
- `eikogram formats`, `eikogram profiles`, `eikogram --version`.
- Exit codes: 0 conformant, 1 nonconformant, 2 error.
