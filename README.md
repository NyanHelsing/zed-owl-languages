# Zed OWL Languages Extension

This repository contains a local Zed extension that adds support for multiple OWL serializations in Zed.
The extension is a pure language extension backed by Tree-sitter grammars.

## Features

- OWL 2 Functional Syntax (`.ofn`, `.owl` when the file starts with `Prefix(` or `Ontology(`)
- OWL 2 Manchester Syntax (`.omn`, `.manchester`)
- OWL Turtle / RDF Turtle (`.ttl`)
- OWL/XML (`.owx`, `.owlxml`)
- Syntax highlighting, brackets, and indentation queries for the supported formats

## Development

Use the local Nix dev shell:

```bash
nix develop
```

Generate and validate the bundled Functional Syntax grammar:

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

The Functional Syntax formatter currently targets `OWL 2 Functional Syntax`.
The other supported OWL formats currently provide parsing and highlighting support only.

## Publishing

This repository is intended to be published from:

`https://github.com/NyanHelsing/zed-owl-languages`

Zed's current publishing flow is:

1. Push this repository to GitHub.
2. Keep the root `repository` field in `extension.toml` pointed at that GitHub URL.
3. Keep the bundled Functional Syntax grammar repository in `extension.toml` pointed at the same GitHub URL and pin `rev` to the commit being published.
4. Open a PR against `zed-industries/extensions` that adds this repo as a submodule and registers the version in their top-level `extensions.toml`.
