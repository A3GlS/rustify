# Rustify for Apple Silicon

From the author of Rust Anything.

Download the Mac zip and SHA256SUMS. Run `shasum -a 256 -c SHA256SUMS` in the download folder with the video too, or compare the zip hash directly. Unzip Rustify.app and move it into Applications.

This private preview bundles Rust Anything 6.1.0. It is ad hoc signed and has no Apple notarization. You need Git, a Rust toolchain with Cargo, rustfmt and Clippy, and the project runtime. Use only trusted code. Workloads and agents run with your permissions.

[Desktop guide](https://github.com/erkamyaman/rustify/blob/main/docs/rustify.md) · [Python example](https://github.com/erkamyaman/rustify/tree/main/demo)

The edited demo uses a local test adapter. The recorded speedup applies to that function and run only. Other tools are shown as options.
