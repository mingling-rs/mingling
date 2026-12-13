# CHANGELOG

This document records all changelog entries for Mingling starting from 0.7.0, managed by the `cargo changelog` command built into this project. Entries before 0.7.0 are kept in `dev/CHANGELOG-OLD.md`.

# 0.7.0 (Unreleased)

## Bugfix

### 1. [`mingling`] [`osc94`] Only send OSC94 Clean state on drop when the guard is a support guard

When an `OSC94Guard` is dropped, `OSC94State::Clean` is now only sent if the guard is a support guard. Non-support guards no longer emit a Clean state on drop.

## Feature

### 1. [`mingling`] [`experimental`] Add an experimental feature gate

Added an `experimental` Cargo feature for unfinished APIs that are not ready to be part of the stable surface. The flag keeps experimental modules opt-in while allowing them to ship in the same crate.

### 2. [`mingling`] [`usage_lang`] Add usage_lang under the experimental gate

Enabling the experimental feature exposes `mingling::usage_lang`, an abstract language for describing command usage independently of how it is presented.

- `UsageLang` documents are parsed from `&str`, `String` and `FromStr` through `TryFrom`, producing sections, usage lines, flags, subcommands, annotations and structured argument, flag and group nodes.
- `Display` renders a compact plain-text help page with the description first, aligned flag and subcommand columns, and section headings.
- Invalid documents return an `InterpretError` carrying the one-based line number and a human-readable message.
