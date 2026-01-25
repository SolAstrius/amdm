# Contributing to amdm

## Development Setup

```bash
git clone https://github.com/SolAstrius/amdm.git
cd amdm
cargo build --all-features
```

## Code Style

All code must pass CI checks before merge:

```bash
cargo fmt --all
cargo clippy --all-features -- -D warnings
cargo clippy --no-default-features -- -D warnings
cargo test --all-features
```

## Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>: <description>

[optional body]
```

Types:
- `feat` — new feature
- `fix` — bug fix
- `docs` — documentation only
- `refactor` — code change that neither fixes a bug nor adds a feature
- `test` — adding or updating tests
- `chore` — maintenance (deps, CI, etc.)

Examples:
```
feat: add meter analysis for iambic patterns
fix: handle empty lyrics sections gracefully
docs: add examples for stress marking API
```

## Pull Requests

1. Fork and create a feature branch from `master`
2. Make your changes with clear, atomic commits
3. Ensure all CI checks pass
4. Open a PR with a clear description of the change

## Feature Flags

The `stress` feature (enabled by default) includes ML-based stress marking. When modifying stress-related code:
- Gate new stress code with `#[cfg(feature = "stress")]`
- Test both `--all-features` and `--no-default-features`

## Testing

- Add tests for new functionality
- Run the full test suite before submitting: `cargo test --all-features`
- For stress marking changes, test with actual Russian text

## Questions?

Open an issue for discussion before starting major changes.
