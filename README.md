# XMP Toolkit bindings for Rust

[![CI](https://github.com/adobe/xmp-toolkit-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/adobe/xmp-toolkit-rs/actions/workflows/ci.yml) [![Latest Version](https://img.shields.io/crates/v/xmp_toolkit.svg)](https://crates.io/crates/xmp_toolkit) [![codecov](https://codecov.io/gh/adobe/xmp-toolkit-rs/branch/main/graph/badge.svg?token=z1yA0Y6HZK)](https://codecov.io/gh/adobe/xmp-toolkit-rs)

Adobe's **[Extensible Metadata Platform (XMP)](https://www.adobe.com/devnet/xmp.html)** is a labeling technology that allows you to embed data about a file, known as metadata, into the file itself. More information on how partners and standards are using XMP is available at the [XMP website](https://www.adobe.com/products/xmp.html).

## Key features

This XMP Toolkit crate implements a subset of the XMP metadata standard. This toolkit allows a desktop or mobile application to:

* Parse XMP metadata found in many file formats.
* Inspect and modify the XMP data model.
* Embed and update XMP metadata in many file formats.
* Do so for files on disk or for in-memory buffers and other Rust streams.

The [`XmpMeta` struct](https://docs.rs/xmp_toolkit/latest/xmp_toolkit/struct.XmpMeta.html) contains most of the API functions for these features and is the best place to get started in understanding this crate.

## Contributions and feedback

We welcome contributions to this project. For information on contributing, providing feedback, and about ongoing work, see [Contributing](./CONTRIBUTING.md).

## Requirements

The toolkit requires **Rust version 1.96.0** or newer. When a newer version of Rust becomes required, a new minor (1.x.0) version of this crate will be released.

## Crate features

This crate comes with the following features, which you can enable via your `Cargo.toml` file:

* `time` - When enabled, adds conversions between `XmpDateTime` and `time::OffsetDateTime`.
* `crt_static` - When enabled on Windows, uses the MSVC `/MT` build flag for XMP, expat, and zlib to request the static version of the C runtime instead of the dynamic version. This may help with avoiding conflicts with other libraries in the overall application. (This feature has no effect on any platform other than Windows.)
* `stl_static` - When enabled on Android, statically links the Android NDK C++ standard library (`libc++_static.a` and `libc++abi.a`) instead of dynamically linking `libc++_shared.so`. This avoids having to package `libc++_shared.so` when building a standalone binary or single native shared library. (This feature has no effect on any platform other than Android.)

None of these features are enabled by default.

### Supported platforms

The toolkit has been tested on the following operating systems:

* Windows (MSVC and GNU toolchains)
  * GNU support is tested with `x86_64-pc-windows-gnu` and MSYS2's **MSVCRT** MinGW-w64 toolchain (`mingw-w64-x86_64-gcc`, installed with `pacman -S --needed mingw-w64-x86_64-gcc` in an MSYS2 shell).
  * Use `C:\msys64\mingw64\bin`, not the UCRT toolchain in `ucrt64\bin` or an arbitrary preinstalled MinGW distribution. Mixing C runtimes can cause crashes.
  * Configure the C/C++ compiler, archiver, and Rust linker to use the same toolchain, and set `-C link-self-contained=no` so Rust uses that toolchain's runtime libraries. Keep its `bin` directory on `PATH` when running the resulting executable so its runtime DLLs can be found.

  ```powershell
  # PowerShell; adjust the path if MSYS2 is installed elsewhere.
  rustup target add x86_64-pc-windows-gnu
  $mingwBin = "C:\msys64\mingw64\bin"
  $env:PATH = "$mingwBin;$env:PATH"
  $env:CC_x86_64_pc_windows_gnu = "$mingwBin\gcc.exe"
  $env:CXX_x86_64_pc_windows_gnu = "$mingwBin\g++.exe"
  $env:AR_x86_64_pc_windows_gnu = "$mingwBin\ar.exe"
  $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$mingwBin\gcc.exe"
  $env:RUSTFLAGS = "$env:RUSTFLAGS -C link-self-contained=no"
  cargo build --target x86_64-pc-windows-gnu
  cargo test --target x86_64-pc-windows-gnu --all-targets --all-features
  ```

* MacOS (Intel and Apple silicon)

* Ubuntu Linux on x86 and ARM v8 (aarch64)

* iOS

* Android
  * Requires the Android NDK (configured via standard `CC_<target>`, `CXX_<target>`, `AR_<target>`, `RANLIB_<target>`, and `CARGO_TARGET_<TARGET>_LINKER` environment variables, or tools such as `cargo-ndk`).
  * Uses `c++_shared` (`libc++_shared.so`) by default. Enable the `stl_static` feature (or set `CXXSTDLIB=c++_static`) to link `libc++_static.a` and `libc++abi.a` statically.

  ```sh
  # Build with c++_shared (default) or static C++ STL:
  cargo build --target aarch64-linux-android
  cargo build --target aarch64-linux-android --features stl_static
  ```

## C++ XMP Toolkit

This crate incorporates the C++ [Adobe XMP Toolkit SDK](https://github.com/adobe/XMP-Toolkit-SDK/) at [commit `7093513`](https://github.com/adobe/XMP-Toolkit-SDK/commit/7093513bd3caaad29da01db0f275d88a39d6bcc2) (3 November 2025), including unreleased changes since the March 2025 release.

When a newer version of the C++ XMP Toolkit is incorporated, a new minor (1.x.0) version of this crate will be released.

## Upgrading from earlier versions

This API is considered to to be stable; in other words, no further breaking changes are anticipated. For instructions on how to upgrade from various 0.x versions to 1.x, see the [Upgrading guide](./UPGRADING.md).

Minor, non-breaking additions to the API surface may be added as the few remaining APIs in the C++ `XMP_Meta`, `XMP_Files`, and `TXMPUtils` interfaces are exposed. Such changes will trigger minor (1.x.0) version increments when they happen.

## License

The `xmp_toolkit` crate is distributed under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](./LICENSE-APACHE) and [LICENSE-MIT](./LICENSE-MIT).

Note that some components and dependent crates are licensed under different terms; please check the license terms for each crate and component for details.
