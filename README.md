# Zed OWL 2 Functional Syntax Extension

This repository contains a local Zed extension that adds support for OWL 2 Functional Syntax (`.owl`, `.ofn`).
The extension uses Zed's Rust extension entrypoint and a bundled Tree-sitter grammar.

## Features

- Language registration for `.owl` and `.ofn` files
- Rust extension entrypoint for Zed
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

Build the Rust extension crate:

```bash
nix develop -c cargo check
```

## Installing In Zed

In Zed, install this repository as a dev extension from:

`/home/localadmin/zed-owl-2-functional-syntax-extension`

The grammar entry in `extension.toml` points back to this repository through a local `file://` URL, so it is intended for local development first.

Zed dev extensions also require a Rust toolchain that Zed can use to build the WebAssembly artifact.
