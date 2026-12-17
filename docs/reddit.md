# Rustify launch drafts

Private preview. Attach Rustify-demo.mp4. Add the repository link only after public access is enabled. Choose one community first and check its current submission rules.

## r/ClaudeAI

**Pick a repo. Bring your own AI. Rustify one function at a time.**

I built Rust Anything, and I wanted a button that would let me try a Rust rewrite without touching my working tree.

So I built Rustify. Drop in a Git folder, give it a command you already run, then pick Claude Code or another coding tool. You can also stop after it writes TASK.md and read what it wants to change.

In the video I use a local test adapter to keep the run reproducible. Rustify records 1,000 calls to a small Python function, adds 211 generated cases and checks the Rust outputs against all 1,211.

What would you want to see before letting an agent swap in the Rust version?

## r/rust

**I built a Rust desktop app that left my Go function alone**

I maintain Rust Anything. My favorite result from testing its new desktop app was a port it kept switched off.

The Rust implementation matched all 154 generated inputs. Then we timed it with the cost of calling into Rust included. It was slower. We also hadn’t captured a single real workload call for that Go example.

The video shows a separate Python run where the function did get faster. You can see both implementations and the replay log. I used a deterministic adapter for the demo.

Rustify is written in Rust with Iced. The first build runs on Apple Silicon. How do you decide where a language boundary is worth the cost?

## r/LocalLLaMA

**I wanted my local coding tool to port one function to Rust and show its work**

I built Rustify, a Mac app that gives a local adapter a task over stdin and expects it to write src/port.rs. Rust Anything handles the profiling and replay.

The adapter in this video is a small deterministic script. I wanted to be able to test the verifier repeatedly without a model call. The same interface lets you wire in your own inference setup.

Would you prefer a local endpoint or a command you can customize?

## Link for public launch

https://github.com/erkamyaman/rustify
