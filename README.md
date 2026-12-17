# Rustify desktop

Private local prototype. Choose a trusted Git folder, enter a representative workload and port one function using Rust Anything. The local runner makes a fresh clone of the latest commit for each run. It excludes uncommitted files and does not install dependencies or initialize submodules.

## Try the demo

Open Rustify.app, select the rustify-demo folder, then enter `python3 main.py`. Choose **Prepare task** to generate a TASK.md without invoking a coding model. Review the command and approve it before running. For an automated port, select Claude Code or Codex with a configured account. A local adapter is a trusted executable on PATH. It receives instructions on stdin and edits src/port.rs in the generated crate. No API keys belong in the form.

The workload runs with your normal user privileges. A clone is not a sandbox. Use trusted workloads only. Agents may transmit code to the configured provider, run commands and incur fees. Keep the app open until completion. Inspect run.log, report.json and source in the result folder under ~/Library/Application Support/Rustify/ports on Mac. Each run uses disk space until you remove it.

A matching replay covers the recorded inputs. Check the gate and benchmark outcome separately. The original installation is never replaced. Review the changes in the clone before integrating them yourself.

## Development

Use a current Rust toolchain, Git, and a rust-anything binary supporting go --json on PATH. Run `cargo run --locked`. For the offline model substitute test, set RUST_ANYTHING_BIN to the absolute path of that CLI and run `cargo test --locked -- --include-ignored --nocapture`. The test needs Python 3 and Cargo dependencies. Use ./package-mac.sh with the same variable to create a local Mac preview. No signing, publishing or account setup is included.
