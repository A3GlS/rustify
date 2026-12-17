<p align="center"><img src="assets/rustify.png" width="100" alt="Rustify"></p>
<h1 align="center">Rustify</h1>
<p align="center">The desktop app for <a href="https://github.com/erkamyaman/rust-anything"><b>Rust Anything</b></a> by <a href="https://github.com/erkamyaman">Erkam Yaman</a></p>

<p align="center"><b>Pick a repo. Bring your own AI. Let Rust Anything check the rewrite.</b></p>
<p align="center">
<a href="https://github.com/erkamyaman/rustify/releases/tag/v0.1.0"><img alt="Mac download" src="https://img.shields.io/badge/macOS-Apple_Silicon-b34a1a?labelColor=111111"></a>
<a href="https://github.com/erkamyaman/rust-anything"><img alt="Rust Anything 6.1.0" src="https://img.shields.io/badge/Rust_Anything-6.1.0-b34a1a?labelColor=111111"></a>
</p>

[Download for Mac](https://github.com/erkamyaman/rustify/releases/tag/v0.1.0) · [Desktop guide](https://rustanything.ai/docs/guides/rustify) · [Rust Anything](https://rustanything.ai)

[Install](#install) · [Try it](#try-it) · [Results](#results) · [Coding tools](#coding-tools) · [Privacy](#security-and-privacy) · [Sponsors](#rust-anything-sponsors)

**[Whole app migration](docs/rustify.md#whole-app-migration)** is available in source builds. Choose a CLI or HTTP server, select a coding tool and click **Migrate app and replay**. Rustify builds a standalone Rust candidate and compares it with recorded examples. The v0.1.0 download still uses the function workflow.

For a single function, pick a local Git project, enter the command you normally run, and choose who writes the Rust. Rustify clones the latest commit, profiles your workload and hands the selected function to your coding tool. Rust Anything builds the port, replays recorded inputs and checks the result before it can enable that function in the copy.

![Rustify preparing a Python port and showing the replay report](assets/walkthrough.gif)

[Watch the Mac demo](https://github.com/erkamyaman/rustify/blob/main/assets/Rustify-demo.mp4). The run uses a deterministic test adapter. Waiting time and report paths are shortened. [View the report at full size](assets/report.png).

## Install

**Apple Silicon Macs today.** Windows and Linux versions are planned.

[Six source languages](docs/rustify.md#source-languages) · Python, JavaScript, TypeScript, Go, Java and Ruby

[Download Rustify 0.1 for Apple Silicon](https://github.com/erkamyaman/rustify/releases/download/v0.1.0/Rustify-0.1.0-macOS-arm64.zip), unzip it and move Rustify.app to Applications.

The desktop bundles include Rust Anything 6.1.0. You need Git, a Rust toolchain with Cargo, Clippy and rustfmt, and your project's runtime. The Mac app is ad hoc signed and has no Apple notarization. If macOS blocks the download, build from source.

## Try it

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

## Coding tools

| Choice | What happens |
| --- | --- |
| Task only | Write TASK.md for you to review. |
| Claude Code, Codex or OpenCode | Launch your configured CLI to work in the copy. |
| DeepSeek | Prepare TASK.md for manual handoff. Nothing is sent to DeepSeek automatically. |
| Local adapter | Run a trusted executable on PATH that accepts the task over stdin and edits src/port.rs. |

For Gemini or Antigravity, use Task only and decide what to share.

## Results

<p align="center"><img src="assets/replay.gif" width="405" alt="Rust Anything recording calls, comparing outputs and checking the gate"></p>

A green diff means the recorded outputs matched. The gate and benchmark can still keep a port switched off.


| Workload | Replay | Outcome |
| --- | --- | --- |
| [Python](demo) | 1,000 recorded + 211 generated | All matched. A deliberately broken port failed. |
| [JavaScript](examples/javascript) | 1,000 recorded + 25 generated | Three cases failed until the adapter preserved NaN. All 1,025 then matched. |
| [Go](examples/go) | 154 generated, zero recorded | All matched, but the benchmark was slower. Rust Anything left it off. |

These are local Apple Silicon checks with deterministic adapters and Rust Anything 6.1.0. Python exercised the desktop runner. JavaScript and Go exercised the CLI directly. Results depend on the workload and inputs.

## Security and privacy

The launcher needs source code. The hot path workflow supports Python, JS/TS, Go, Java and Ruby. Each run creates a fresh copy without uncommitted files, installed dependencies or initialized submodules. Use a self-contained workload. Review the generated port before copying changes back.

The workload and agent run with your permissions. Only use trusted projects and tools. They can access files outside the copy, contact services and incur charges. A matching replay covers only the inputs tested. Reports, logs and copies remain under `~/Library/Application Support/Rustify RA/ports` on macOS. Remove old runs when no longer needed.

## Build and test

With Rust Anything 6.1.0 on PATH, run `cargo run --locked`. To package a Mac preview or run the Python integration test with a deterministic local adapter, set the path to the CLI.

```sh
export RUST_ANYTHING_BIN="$(command -v rust-anything)"
cargo test --locked -- --include-ignored --nocapture
./package-mac.sh
```

Tool icons from [LobeHub](https://github.com/lobehub/lobe-icons) under the [MIT license](assets/tools/LICENSE.txt). Product names and marks belong to their respective owners.


## Rust Anything sponsors

Rustify runs on [Rust Anything](https://github.com/erkamyaman/rust-anything). Thank you to the companies and individual sponsors who support that project.

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/company-dark.svg">
      <img src="docs/assets/sponsors/company-light.svg" width="800" alt="Company sponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.hydralabs.ai/pricing" rel="sponsored">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/hydralabs-dark.svg">
      <img src="docs/assets/sponsors/hydralabs-light.svg" width="800" alt="Company sponsor: HydraLabs">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://contextmode.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/partner-dark.svg">
      <img src="docs/assets/sponsors/partner-light.svg" width="800" alt="Partner: Context Mode">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.atakdomain.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/domain-dark.svg">
      <img src="docs/assets/sponsors/domain-light.svg" width="800" alt="Domain sponsor: Atak Domain">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/sponsors-dark.svg">
      <img src="docs/assets/sponsors/sponsors-light.svg" width="800" alt="Sponsors: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Become a sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Sponsoring as a company, or anything else? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>
