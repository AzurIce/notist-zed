# Notist for Zed

Language support for [Notist](https://github.com/AzurIce/Notist), powered by
[tree-sitter-notist](https://github.com/AzurIce/tree-sitter-notist).

- **Notist**: `.not` code modules, POD `struct` declarations and literals, `p"..."` path literals, functions, methods, expressions and Markdown `[...]` content literals.
- **Notist Markdown**: `.nmd` / `.notmd` (and opt-in `.md` / `.markdown`), with `#import`, element and document annotations, `#(expr)` interpolation, `#call` expressions, and recursive Markdown/Notist body injections.
- Syntax highlighting, bracket matching, outline, indentation and text objects.

The grammars include member/wildcard imports, `fn Type.method` / `self`, receiver
methods, `for` / `#for` content loops, `#(expr)` interpolation and function `where`
constraints. Type rules, constraint checking and resource resolution are handled by
Notist's language server.

Document annotations start a line with `@!`. Element annotations use `@`.
Both accept unit, tuple and named structs, explicit `Data` dictionaries and
dictionary shorthand. The marker, type path and field keys use Zed’s
`attribute`, `type` and `property` captures. The same rules apply in Markdown
content literals inside `.not` files.

```nmd
@!meta.Agent { human: true }
@!{ title: "Guide" }
@Data { id: "intro" }
# Introduction

@Wide@Tag("rust")@{ class: "hi" }**Example** and [docs](https://example.org).
```

Prose such as `contact @Alice` and `中文@Tag(1)` stays plain. Slashes in links,
code spans and prose leave the rest of the line intact. Notist code still
supports `//` comments and nested `/* ... */` comments.

Ordinary `.md` / `.markdown` files keep Zed's built-in Markdown association. Select
**Notist Markdown** manually (or associate `*.md` in Zed settings) to use Notist
extensions in those files.

The extension connects to the existing `notist lsp` stdio server. It does not
download or install Notist automatically. It is not yet listed in the Zed
extension registry.

## Install locally

1. Clone this repository.
2. In Zed, run **zed: install dev extension** from the command palette.
3. Select the cloned `notist-zed` directory.
4. Open a `.not`, `.nmd`, `.notmd` or `.md` file.

Zed fetches the pinned grammar repository and builds its three parsers with the
WASI SDK, which it downloads automatically. Network access is required on first
installation. The extension's Rust adapter is built for `wasm32-wasip2`; the Nix
development shell includes that target. Launch Zed from the shell when installing
the dev extension on NixOS.

### NixOS: WASI SDK cannot start

If installation fails with `libtinfo.so.6` or `libstdc++.so.6` missing in Zed's
log, fully quit Zed, then launch it from this project's development shell:

```sh
nix develop
zeditor .
```

The Linux shell sets `WASI_SDK_PATH` to a compiler wrapper that supplies the
downloaded SDK's runtime libraries immediately before running Clang. The SDK
defaults to `$XDG_DATA_HOME/zed/extensions/build/wasi-sdk` (or
`$HOME/.local/share/zed/extensions/build/wasi-sdk`); set `ZED_WASI_SDK_PATH` to
use a different SDK directory. An already-running Zed process will not inherit this change;
`direnv allow` alone does not update that process. Retry **Install Dev Extension**
after relaunching. No changes to system libraries or the SDK cache are needed.
The Nix package's launcher is `zeditor`; use `zed` if that is your installation's
CLI name.

**Notist Markdown Inline** is an injection helper; it has no file associations.
Code fences also support languages installed in Zed. Content literals `[...]`
inside `.not` modules inject **Notist Markdown** / **Notist Markdown Inline**.

## Language server

By default the adapter finds `notist` in the worktree's PATH and returns a
`zed::Command` for `notist lsp`. Zed owns the subprocess, working directory, stdio
connection and restart lifecycle; the adapter does not spawn a detached process.
The server is enabled for **Notist** and **Notist Markdown**, not the injected
inline helper.

The installed server advertises its capabilities during the LSP handshake.
Current Notist versions provide diagnostics, hover, go-to-definition, symbols,
completion and rename. Tree-sitter highlighting also works without the server.

For a local Notist checkout, configure `.zed/settings.json` in that checkout:

```json
{
  "lsp": {
    "notist": {
      "binary": {
        "path": "cargo",
        "arguments": [
          "run", "--quiet", "--jobs", "8",
          "--package", "notist-cli", "--bin", "notist", "--", "lsp"
        ]
      }
    }
  }
}
```

Zed starts the command at the worktree root, so Cargo finds that checkout's
`Cargo.toml`. For a different layout, add Cargo's `--manifest-path` argument.
Configured arguments replace the default `["lsp"]` completely; `binary.env` is
also forwarded. Cargo build output stays on stderr; stdout is reserved for LSP.
The first launch may take longer while compiling. Make Cargo and the checkout's
build dependencies available in the worktree environment.

After changing the binary settings, run **editor: restart language server**.
Reinstall the dev extension after changing its Rust adapter or manifest.
To smoke-test the configured command outside Zed, run
`python3 scripts/check-lsp.py /path/to/trusted/notist-checkout` in that checkout's
development environment. This executes its configured binary and checks the LSP
initialize/capabilities/shutdown handshake.

## Development

Enter the pinned Nix development shell with `nix develop`, or run `direnv allow`
to load it automatically. It provides Rust (Cargo, rustfmt and Clippy), Python 3,
Git, a C compiler, Tree-sitter CLI and Node.js. The inputs share the grammar
repository's pinned toolchain versions. Rust includes the `wasm32-wasip2` target
for the LSP adapter. Zed manages its C grammar WASI SDK separately.

All three grammars are pinned to one immutable commit in `extension.toml`.
Highlights, bracket and injection queries are generated from that revision;
Zed-specific indents, outline and text objects are maintained here.

```sh
nix develop
python3 scripts/sync-queries.py --check
cargo test --locked -j8 -- --test-threads=4
cargo build --locked -j8 --target wasm32-wasip2
cargo fmt --check
cargo test --locked --manifest-path tests/validation/Cargo.toml
cargo fmt --check --manifest-path tests/validation/Cargo.toml
```

To update the grammar, change all three `rev` entries in `extension.toml` and the
matching dependency revision in `tests/validation/Cargo.toml`, regenerate queries,
update the validation lockfile with `cargo test`, and reinstall the dev extension:

```sh
python3 scripts/sync-queries.py
```

Use `--grammar-dir ../tree-sitter-notist` to regenerate or check against a local
checkout at the pinned commit. The native validation tests compile every query and
smoke-test each grammar; they do not replace testing installation inside Zed.

To verify actual WASM compilation with Zed's SDK (or another WASI SDK):

```sh
nix develop
python3 scripts/check-wasm.py
```

On other platforms, pass the SDK's location explicitly or set `WASI_SDK_PATH`.
The script uses Zed's grammar compilation flags and builds all three parsers in a
temporary directory. `--grammar-dir ../tree-sitter-notist` avoids cloning again.
Use `--output-dir grammars` to retain the modules in Zed's ignored local grammar
cache. Zed can reuse these modules without invoking Clang until their parser or
scanner sources change.

Zed theme captures are mapped from the upstream Tree-sitter queries. Strike spans
use emphasis as a portable fallback; actual strikethrough styling is theme-dependent.
The parser's editor-tree boundaries and recovery limitations are documented in
the grammar repository.

## License

MIT. Derived Markdown queries retain the upstream MIT notice in
[`licenses/tree-sitter-markdown.txt`](licenses/tree-sitter-markdown.txt).
