# CHANGELOGS

> NOTE: Early version history (<= 0.3.x) reconstructed retroactively from commit messages; some granular changes may be grouped.

## [0.12.1] - 2026-12-14

- Chores: Upgrade dependencies and migrate chrono to jiff.

## [0.12.0] - 2026-12-12

- Added: Recognize outlying territories in country lookups (e.g., Svalbard, Jan Mayen, Chagos Archipelago, Clipperton Island, Tristan da Cunha, and the U.S. Minor Outlying Islands), using their MDD codes.
- Changed: Use stable display names for codes shared by multiple region names (`IO` → Chagos Archipelago, `SH` → Saint Helena).
- Changed: Remove an unused country code regex.

## [0.11.1] - 2026-12-04

- Changed: Upgrade dependencies, including calamine 0.39, convert_case 0.12, imagesize 0.15, toml 1.2, and zip 9.
- Fixed: Skip zip entries whose names cannot be decoded instead of failing.
- Fixed: Diff tests use committed fixtures in `tests/data/diff`, so they pass on a clean checkout.

## [0.11.0] - 2026-12-04

- Added: Detect hybrid MIL images. Records gain `milSciName`, `hybridStatus` (`hybrid` for named crosses, `possible` when the description mentions a hybrid), and `hybridParentIds`.

## [0.10.3] - 2026-10-28

- Fixed: Synonym parsing accepts unknown (`?`) authority-parentheses values instead of failing the record.
- Fixed: Skip unparseable synonym CSV records with a warning instead of keeping empty default records.

## [0.10.2] - 2026-10-24

- Fixed: Dependency issues.

## [0.10.1] - 2026-09-06

- Changed: Update dependencies to fix security issues.

## [0.10.0] - 2026-08-06

- Added: Parse release diff CSV pairs with the `diff` subcommand.
- Added: Append bundled diffs during `unpack`.

## [0.9.0] - 2026-08-01

- Added: Add remarks and doi in the output MDD release data.
- Added: Export and append gzip-compressed diff JSON, with optional plain-text JSON output.

## [0.8.2] - 2026-07-29

- Fix: Capture other versions of synonym filenames.

## [0.8.1] - 2026-06-11

- Fix: MIL JSON file name in `prepare` subcommand.

## [0.8.0] - 2026-06-11

- New feature: MIL data preparation and merging with MDD records.
- Added: CLI subcommand `mil` to parse and merge MIL data with MDD records.
- Added: CLI subcommand `prepare` to unpack MDD zip files and prepare MIL data in one step.

## [0.7.0] - 2026-04-23

- Added: CLI subcommand `unpack` to extract and parse MDD zip files directly.
- Added: Support for parsing state-level distribution for the United States.
- Changed: Refactored codebase to modular structure (cli, parser, writer, mdd, helper).
- Changed: Updated dependencies and Rust edition to 2024.

## [0.6.2] - 2025-09-29

- Fix: Correctly locate `release.toml` in nested directories within zip archives.

## [0.6.1] - 2025-09-28

- Fix: Clean and fix incorrect code documentation.

## [0.6.0] - 2025-09-28

- Added: Parse release TOML file and integrate metadata into output.
- Added: Support locating `release.toml` inside zip archives.
- Added: Basic DOI field support in release metadata.
- Changed: Updated API around release metadata bundling.
- Fixed: Merge conflict resolutions and internal refactors to stabilize parsing.
- Docs: Expanded crate, module, and field-level documentation; added README usage guidance and examples.

## [0.5.0] - 2025-08-28

- Added: Include release metadata in export bundles.
- Fixed: Correct association of species and synonym-only parsing edge cases.

## [0.4.3] - 2025-07-31

- Fixed: Parsing failure for synonym-only data (missing species_id handling).

## [0.4.2] - 2025-06-14

- Fixed: Prefix path handling for output file naming.

## [0.4.1] - 2025-06-14

- Fixed: Default save path now current working directory when no path specified.

## [0.4.0] - 2025-06-14

- Added: Parse `MDD.zip` directly (zip extraction + CSV ingest).

## [0.3.1] - 2025-06-12

- Fixed: Country names stored as codes; include the newest MDD country names.

## [0.3.0] - 2025-06-11

- Added: Country statistics module with JSON export.

- Added: Synonym parsing improvements and test assets.
- Added: CLI improvements (display additional info, prefix support).
- Changed: Restructured data model for metadata inclusion.
- Fixed: Synonym parsing bug.

## [0.2.2] - 2025-04-08

- Added: Display additional info in the CLI.

## [0.2.1] - 2025-04-08

- Fixed: Synonym parsing.
- Fixed: Create the output directory before writing if it does not exist.

## [0.2.0] - 2025-03-13

- Added: Prefix flag for exported artifacts.
- Added: Metadata support (author/year/related fields) ingestion.
- Added: Ability to limit export size (debugging aid).
- Changed: Restructured data layout and output formatting.
- Fixed: CamelCase handling for column normalization.

## [0.1.0] - 2024-10-06 (not published to crates.io)

- Added: Initial parser for MDD species CSV (taxonomic + distribution fields).
- Added: Synonym parser and integration pipeline.
- Added: Database writer (SQLite) prototype with version + release date stamping.
- Added: JSON writer and CSV export utilities.
- Added: Basic CLI (`mdd`) with JSON export.
