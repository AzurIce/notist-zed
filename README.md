# Notist for Zed

Language support for [Notist](https://github.com/AzurIce/Notist), powered by
[tree-sitter-notist](https://github.com/AzurIce/tree-sitter-notist).

- **Notist**: native `.not` markup, calls, annotations and imports.
- **Notist Code**: `.notc` modules, functions, compile-time parameters and expressions.
- **Notist Markdown**: `.nmd` / `.notmd`, with recursive Notist/Markdown body injections.
- Syntax highlighting, bracket matching, outline, indentation and Code text objects.

Ordinary `.md` / `.markdown` files keep Zed's built-in Markdown association. Select
**Notist Markdown** manually to use Notist extensions in those files.

This is a grammar-only extension: no LSP, completion, diagnostics, formatter or
module loading is included. It is not yet listed in the Zed extension registry.

## Install locally

1. Clone this repository.
2. In Zed, run **zed: install dev extension** from the command palette.
3. Select the cloned `notist-zed` directory.
4. Open a `.not`, `.notc`, `.nmd` or `.notmd` file.

Zed fetches the pinned grammar repository and builds its four parsers with the
WASI SDK, which it downloads automatically. Network access is required on first
installation. No custom Rust extension runtime is needed.

**Notist Markdown Inline** is an injection helper; it has no file associations.
Code fences also support languages installed in Zed. The native `.notc` content
literals use native Notist syntax, not Markdown.

## Development

Enter the pinned Nix development shell with `nix develop`, or run `direnv allow`
to load it automatically. It provides Rust (Cargo, rustfmt and Clippy), Python 3,
Git, a C compiler, Tree-sitter CLI and Node.js. The inputs share the grammar
repository's pinned toolchain versions. Zed still manages its WASI SDK separately
when installing the extension; no Rust WASM runtime is built by this project.

All four grammars are pinned to one immutable commit in `extension.toml`.
Highlights, bracket and injection queries are generated from that revision;
Zed-specific indents, outline and text objects are maintained here.

```sh
nix develop
python3 scripts/sync-queries.py --check
cargo test --locked --manifest-path tests/validation/Cargo.toml
cargo fmt --check --manifest-path tests/validation/Cargo.toml
```

To update the grammar, change all four `rev` entries in `extension.toml` and the
matching dependency revision in `tests/validation/Cargo.toml`, regenerate queries,
update the validation lockfile with `cargo test`, and reinstall the dev extension:

```sh
python3 scripts/sync-queries.py
```

Use `--grammar-dir ../tree-sitter-notist` to regenerate or check against a local
checkout at the pinned commit. The native validation tests compile every query and
smoke-test each grammar; they do not replace testing installation inside Zed.

Zed theme captures are mapped from the upstream Tree-sitter queries. Strike spans
use emphasis as a portable fallback; actual strikethrough styling is theme-dependent.
The parser's editor-tree boundaries and recovery limitations are documented in
the grammar repository.

## License

MIT. Derived Markdown queries retain the upstream MIT notice in
[`licenses/tree-sitter-markdown.txt`](licenses/tree-sitter-markdown.txt).
