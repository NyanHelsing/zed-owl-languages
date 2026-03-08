# Zed OWL 2 Functional Syntax Extension

This repository contains a local Zed extension that adds support for OWL 2 Functional Syntax (`.owl`, `.ofn`).
The extension is a pure language extension backed by a bundled Tree-sitter grammar.

## Features

- Language registration for `.owl` and `.ofn` files
- Tree-sitter grammar for OWL 2 Functional Syntax forms
- Syntax highlighting for OWL keywords, IRIs, literals, variables, and comments
- Bracket matching for functional syntax parentheses

## Development

Use the local Nix dev shell:

```bash
nix develop
```

Generate and validate the grammar:

```bash
nix develop -c npx tree-sitter-cli generate
nix develop -c npx tree-sitter-cli parse sample.owl
```

## Formatter

This repository also contains a standalone Rust formatter binary in `formatter/`.
It is intentionally kept out of the extension root so Zed does not try to build the extension itself as a Rust/WASM dev extension.

Build it with:

```bash
nix develop -c cargo build --manifest-path formatter/Cargo.toml --release
```

Then point Zed at the built binary using an external formatter:

```json
{
  "languages": {
    "OWL 2 Functional Syntax": {
      "formatter": {
        "external": {
          "command": "/home/localadmin/zed-owl-2-functional-syntax-extension/formatter/target/release/owl-functional-format",
          "arguments": []
        }
      }
    }
  }
}
```

## Installing In Zed

For local development in Zed, install this repository as a dev extension from:

`/home/localadmin/zed-owl-2-functional-syntax-extension`

## Publishing

To publish this extension, the repository must be pushed to a public GitHub repository and [extension.toml](/home/localadmin/zed-owl-2-functional-syntax-extension/extension.toml) must use that HTTPS repository URL instead of a local `file://` URL.

Zed's current publishing flow is:

1. Push this repository to GitHub.
2. Set the root `repository` field in `extension.toml` to that GitHub URL.
3. Set the grammar repository in `extension.toml` to the same GitHub URL and pin `rev` to the commit being published.
4. Open a PR against `zed-industries/extensions` that adds this repo as a submodule and registers the version in their top-level `extensions.toml`.
