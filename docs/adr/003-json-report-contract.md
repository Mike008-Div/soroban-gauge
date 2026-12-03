# 003: The JSON report is the only contract between run and diff

- Status: Accepted
- Date: 2026-12-03

## Context

`diff` needs a baseline. It could re-run both versions itself, or read
reports that `run` saved earlier.

## Decision

`diff` only reads JSON reports. It never runs a contract. The report format is
versioned (`format_version`) and documented in docs/report-format.md.

## Consequences

- Baselines can come from anywhere: a committed file, a CI artifact, another
  machine. CI can measure the base and head in separate jobs.
- diff is pure data in, data out, and is tested without a host.
- The report is a public format: breaking it needs a version bump, so field
  changes need care (CONTRIBUTING.md, "The interfaces").
