<p align="center"><img src="assets/rustify.png" width="100" alt="Rustify"></p>
<h1 align="center">Rustify</h1>
<p align="center">From the author of Rust Anything, <a href="https://github.com/erkamyaman">Erkam Yaman</a></p>

[Private downloads](https://github.com/erkamyaman/rustify/releases/tag/v0.1.0-preview.2) · [Desktop guide](docs/rustify.md) · [Rust Anything](https://rustanything.ai)

Port one hot function to Rust and check it against the original. A desktop preview powered by [Rust Anything](https://github.com/erkamyaman/rust-anything).

Pick a local Git project, enter the command you normally run, and choose who writes the Rust. Rustify clones the latest commit, profiles your workload and hands the selected function to your coding tool. Rust Anything builds the port, replays recorded inputs and checks the result before it can enable that function in the copy.

![Rustify preparing a Python port and showing the replay report](assets/walkthrough.gif)

[Watch the Mac demo](https://github.com/erkamyaman/rustify/releases/download/v0.1.0-preview.2/Rustify-demo.mp4). The run uses a deterministic test adapter. Waiting time and report paths are shortened. [View the report at full size](assets/report.png).

## What happened in three small tests

| Workload | Replay | Outcome |
| --- | --- | --- |
| [Python](demo) | 1,000 recorded + 211 generated | All matched. A deliberately broken port failed. |
| [JavaScript](examples/javascript) | 1,000 recorded + 25 generated | Three cases failed until the adapter preserved NaN. All 1,025 then matched. |
| [Go](examples/go) | 154 generated, zero recorded | All matched, but the benchmark was slower. Rust Anything left it off. |

These are local Apple Silicon checks with deterministic adapters and Rust Anything 6.1.0. Python exercised the desktop runner. JavaScript and Go exercised the CLI directly. Results depend on the workload and inputs.

## Try the desktop preview

The desktop bundles include Rust Anything 6.1.0. You need Git, a Rust toolchain with Cargo, Clippy and rustfmt, and your project's runtime. The Mac preview is ad hoc signed and has no Apple notarization. If macOS blocks the download, build from source.

1. Make a Git repo from the included example, or choose a trusted project of your own.

   ```sh
   cp -R demo rustify-example
   cd rustify-example
   git init
   git add main.py calc.py
   git commit -m "Add score workload"
   ```

2. Open **Rustify** and choose the project folder. For the example enter `python3 main.py`.
3. Choose **Task only** to inspect TASK.md without starting a model. To run a port, choose a signed-in Claude Code, Codex CLI or OpenCode, or a local adapter that reads a prompt on stdin and edits src/port.rs. Keep credentials out of the command field.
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
