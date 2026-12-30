# Contributing

Issues and pull requests are welcome.

- The lexer is in `src/lib.rs`. New keywords, types or constants go in `KEYWORDS`, `BUILTINS` and `CONSTANTS`.
- Add or extend a test for any change in the lexer and run `cargo test`.
- If a change follows a new FlatBuffers release, say which one in the pull request.
- A release bumps `version` and `change-notes` in `plugin.toml` and `version` in `Cargo.toml`.
- Never commit signing keys.
