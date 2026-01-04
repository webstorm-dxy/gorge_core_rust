# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust library that uses [UniFFI](https://mozilla.github.io/uniffi-rs/) to generate cross-language FFI bindings, with C# as the primary target language. The library provides a type system framework (`GorgeType`) for representing complex types with generics support and hierarchical sub-types.

## Build Commands

```bash
# Build the library and generate UniFFI bindings
cargo build

# Run tests
cargo test

# Build with C# Arc-based shared ownership implementation
cargo build --features csharp-support

# Quick compile check without building artifacts
cargo check

# Run a specific test
cargo test test_gorge_type_constructor
```

## Architecture

### UDL-First Approach

The external API is defined in [src/gorge_core.udl](src/gorge_core.udl) using UniFFI Interface Definition Language. This is the **source of truth** for the cross-language interface. Rust implementations must match the signatures defined in the UDL file.

### Build Process

[build.rs](build.rs) automatically generates UniFFI scaffolding code from the UDL file on every build. The generated code creates the FFI layer that enables cross-language calls.

### Module Structure

- **[src/lib.rs](src/lib.rs)** - Library entry point, includes UniFFI scaffolding macro
- **[src/objective/](src/objective/)** - Core type system modules
  - **[basic_type.rs](src/objective/basic_type.rs)** - `BasicType` enum defining primitive type categories
  - **[gorge_type.rs](src/objective/gorge_type.rs)** - `GorgeType` struct implementing the type system

### Builder Pattern

`GorgeType` uses a builder pattern for constructing hierarchical types:

```rust
GorgeType::new(basic_type, class_name, namespace_name, is_generics)
    .add_sub_type(sub_type)
    .build()
```

### Conditional Compilation

The project supports two compilation modes via Cargo features:

- **`native`** (default) - Standard Rust implementation with mutable references
- **`csharp-support`** - Uses `Arc<T>` for shared ownership across FFI boundaries

When implementing new methods, use `#[cfg(feature = "native")]` and `#[cfg(feature = "csharp-support")]` attributes to provide appropriate implementations for each mode.

See [src/objective/gorge_type.rs:33-43](src/objective/gorge_type.rs#L33-L43) for an example of this pattern.

### Critical Files

- **[src/gorge_core.udl](src/gorge_core.udl)** - API contract; changes here regenerate FFI bindings
- **[src/objective/gorge_type.rs](src/objective/gorge_type.rs)** - Core type implementation with conditional compilation
- **[build.rs](build.rs)** - UniFFI scaffolding generation
- **[uniffi.toml](uniffi.toml)** - C# binding configuration (cdylib name)

## Development Notes

When adding new UniFFI-exposed types or methods:

1. Update the UDL file with the new interface definition
2. Implement the corresponding Rust code matching the UDL signatures
3. Provide both `native` and `csharp-support` implementations if the API involves mutability or ownership
4. Run `cargo build` to regenerate UniFFI bindings
5. Add tests following the pattern in [src/lib.rs:7-28](src/lib.rs#L7-L28)

The UDL and Rust implementations must remain synchronized. If compilation fails after changes, check that:
- Method signatures match between UDL and Rust
- Types exposed in UDL have corresponding Rust implementations with `#[uniffi::export]` or are automatically detected
- The build.rs scaffolding generation runs successfully
