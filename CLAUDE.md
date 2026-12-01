# CLAUDE.md

Rules for Claude Code working in this repository. They supplement the
organisation's shared agent rules, which a session loads by attaching the
private agent-rules repository named in the session's environment settings. If
that repository is not attached, say so before the first commit and stop until
the user confirms.

## Non-negotiable rules

These hold whether or not the shared rules are loaded.

- Never commit to `main`. Branch from a freshly fetched `origin/main`.
- Never merge, approve or close a pull request: open it, return the URL, and
  recommend closure.
- Stop and report before any commit, amend or push, and wait for "go",
  "commit and push" or "commit and pr".
- Commits are signed as the agent's GitHub account, never as
  `noreply@anthropic.com`. Check `git var GIT_AUTHOR_IDENT` before the first
  commit.
- Report a security finding privately, never in a public issue, PR, comment, doc
  or commit message. Say nothing public about it, not even that one exists.
- Never print a token or key.

## Overview

**nextsv** calculates the level of change and the next semantic version number
from the Conventional Commits since the last version tag. It ships a library and
a command-line tool in one crate, `nextsv`, to crates.io. A second workspace
crate, `test-utils` (`publish = false`), holds git fixtures for the tests.

## Architecture

```
crates/
├── nextsv/
│   ├── src/
│   │   ├── main.rs          # the CLI
│   │   ├── lib.rs           # the library
│   │   ├── error.rs
│   │   ├── workspace.rs     # the workspace Cargo.toml
│   │   ├── calculator/      # change level and next version (bump, hierarchy, force_bump,
│   │   │                    #   change_bump, route, conventional commit parsing)
│   │   └── version/         # semantic versions, pre-releases, version tags
│   ├── tests/
│   │   ├── cli_tests.rs     # trycmd snapshots of the CLI
│   │   ├── cmd/*.trycmd
│   │   ├── repo_tests.rs
│   │   └── sceanrios.rs
│   └── release.toml, release-hook.sh
└── test-utils/              # git fixtures for the tests
docs/sceanrios.md            # usage scenarios (the file name is as published)
```

- `deny.toml` (workspace root) is the single source of truth for advisory
  ignores and license policy. `.cargo/audit.toml` is derived from it by
  `jci-audit sync`: never edit it by hand.
- `pcu.toml` holds the `verify-signatures` policy. It is read from `main`, never
  from the branch under review. Only GitHub App bot addresses go in its allow
  list; people are trusted by being collaborators with write access.
- `PRLOG.md` is generated from the Conventional Commit titles: do not edit it.

## Development commands

```bash
cargo fmt --all -- --check                              # rustfmt.toml: max_width 100
cargo clippy --all --tests --all-features -- -D warnings
cargo test --workspace --all-features                   # nextest is fine locally
cargo test --doc
cargo audit -D warnings                                 # reads .cargo/audit.toml
cargo msrv verify                                       # workstation tool
```

Regenerate the CLI snapshots after an intentional CLI change:
`TRYCMD=overwrite cargo test --test cli_tests`, then read each diff.

## Repository-specific rules

- Edition 2021. `rust-version` is 1.87: keep it in step with `min_rust_version`
  in `.circleci/config.yml` and the `Rust 1.87+` README badge.
- Tag prefix: crate `nextsv-v<VERSION>`.
- There is no `rustfmt-nightly.toml`; the format check is the stable one.

## CI/CD

CircleCI, 3-file model (`.circleci/{config.yml,release.yml,update_prlog.yml}`)
on `jerus-org/circleci-toolkit` (version pinned in those files, bumped by
Renovate). Release calculates versions before an approval gate, then
`toolkit/release_crate` and `toolkit/release_prlog`; `release.toml` signs the
commit and tag and consolidates the commits. A pull request runs
`verify_commit_signatures`, which reads `pcu.toml` from `main`.
