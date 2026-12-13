# Changelog

All notable changes to this project are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [Semantic Versioning](https://semver.org/).
Development tags are pre-release tags `v0.1.0-dev.N`.

## Unreleased

### Added

- `srui`, moved without changes from the workspace of DIY 1978 Drums (srdrums, end of its plan 02): Oklch themes,
  light and dark, derived from one accent hue (`srui::egui::{color, theme}`); widget metrics and styles
  (`metrics`, `style`); horizontal slider and two-state switch for any nice-plug parameter (`slider`, `switch`),
  adapted from srsynth, with every value written inside a `begin_set_parameter` / `end_set_parameter` pair; gesture
  tests with egui driven by simulated input (`srui/tests/gestures.rs`); example `dump_colors`.
