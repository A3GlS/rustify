# Rustify RA

Port one hot function to Rust and check it against the original. A desktop preview powered by [Rust Anything](https://github.com/erkamyaman/rust-anything).

Pick a local Git project, enter the command you normally run, and choose who writes the Rust. Rustify RA clones the latest commit, profiles your workload and hands the selected function to your coding tool. Rust Anything builds the port, replays recorded inputs and checks the result before it can enable that function in the copy.

## Try the Apple Silicon preview

The macOS app includes Rust Anything 6.1.0. You need Git, a Rust toolchain with Cargo, Clippy and rustfmt, and your project's runtime. The preview is ad hoc signed and has no Apple notarization. If macOS blocks the download, build from source.

1. Make a Git repo from the included example, or choose a trusted project of your own.

   ```sh
   cp -R demo rustify-example
   cd rustify-example
   git init
   git add main.py calc.py
   git commit -m "Add score workload"
   ```

2. Open **Rustify RA** and choose the project folder. For the example enter `python3 main.py`.
3. Choose **Prepare task** to inspect TASK.md without starting a model. To run a port, choose a signed-in Claude Code or Codex CLI, or a local adapter that reads a prompt on stdin and edits src/port.rs. Keep credentials out of the command field.
4. Review and approve the workload and tool choice. Keep the app open until the report appears. Check the replay count, gate and benchmark before integrating changes.

## Boundaries

The launcher needs source code. The hot path workflow supports Python, JS/TS, Go, Java and Ruby. Each run creates a fresh copy without uncommitted files, installed dependencies or initialized submodules. Use a self-contained workload. Review the generated port before copying changes back.

The workload and agent run with your permissions. Only use trusted projects and tools. They can access files outside the copy, contact services and incur charges. A matching replay covers only the inputs tested. Reports, logs and copies remain under `~/Library/Application Support/Rustify RA/ports` on macOS. Remove old runs when no longer needed.

## Build and test

With Rust Anything 6.1.0 on PATH, run `cargo run --locked`. To package a Mac preview or run the Python integration test with a deterministic local adapter, set the path to the CLI.

```sh
export RUST_ANYTHING_BIN="$(command -v rust-anything)"
cargo test --locked -- --include-ignored --nocapture
./package-mac.sh
```
