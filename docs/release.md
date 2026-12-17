## Rustify 0.2.0 for Apple Silicon

Rustify can now port a whole CLI or HTTP server to Rust. Choose a Git project, enter the command that starts the app and select a coding tool. Click **Migrate app and replay**.

- Rustify records examples and checks that the original can reproduce them. Add a committed JSONL file to cover more inputs or routes.
- Your tool writes a standalone Rust project in a separate checkout. Rustify builds it and compares the binary against the recorded cases, with up to two repair attempts.
- Open the run folder to review the port and reports. A match covers only the recorded cases. You decide when to switch. GUI migration is outside this release.

**Function** mode remains available. **Task only** prepares a plan without calling a model. The whole-app demo uses a local adapter and edited timing.

### Install on macOS

Download **Rustify-0.2.0-macOS-arm64.zip** and **SHA256SUMS** below. In the download folder run `grep 'macOS-arm64.zip$' SHA256SUMS | shasum -a 256 -c -`. Unzip and move Rustify.app into Applications.

This build bundles Rust Anything 6.1.0. It is ad hoc signed and has no Apple notarization. Install Git, Rust with Cargo, rustfmt and Clippy, and your project runtime. Use trusted projects and disposable data. Workloads, generated code and agents run with your permissions. Your coding tool may send data to its provider and incur charges.

[Desktop guide](https://rustanything.ai/docs/guides/rustify) · [Source and examples](https://github.com/erkamyaman/rustify/tree/v0.2.0)
