# Recur security

## Reporting a suspected problem

Check the [repository security page](https://github.com/UserLevelUp/recur/security)
for a private reporting option. If it is unavailable, open a
[contact request](https://github.com/UserLevelUp/recur/issues/new) asking the
maintainers for a private channel. Keep the public request free of technical
details, personal data, logs and attachments.

Privately include the Recur version, executable, operating system, install
source, observed behavior and a minimal example with synthetic data. For an
antivirus alert, include the filename, SHA-256, scanner name, detection label
and date. Do not upload private binaries or projects to public scanners.

## Scope and safe use

Identify the exact [release](https://github.com/UserLevelUp/recur/releases)
in a report. No backport or response-time guarantee is implied. A change in
a development branch does not change an already distributed package.

* Use a non-administrator account for normal project work. Inspect project
  configuration and referenced files before running companion commands that
  write state or start processes. Use an isolated copy for untrusted projects.
* Treat Reveal packets, configuration previews and Watch records as project
  data. Review them before sharing. They may contain local paths or file content.
* Keep the operating system's security protections enabled. For an unexpected
  detection, pause use of the affected file and compare its hash with the
  official release before investigating.

## Maintainer checks

From the repository root run `cargo test --locked` and
`cargo audit --deny warnings` with [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit)
installed. On Linux x86_64, `bash scripts/audit_dependencies.sh` downloads
and verifies the pinned scanner in a temporary directory. It checks the
locked dependency graph against the current advisory database. Review
findings and update the affected packages before releasing.

Record dependency findings, source review, test results and scans of the
exact packaged binaries separately. A passing dependency check covers known
advisories for the locked versions only. Investigate scanner alerts against
the specific release hashes and document unresolved findings.
