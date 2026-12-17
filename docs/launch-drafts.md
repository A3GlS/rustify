# Hold until public access is enabled

## X

I built Rustify, a Mac app for Rust Anything. Drop in a Git project, run a workload and pick one function to port. See where the Rust output differs before you switch. The demo shows the code and all 1,211 checks.

https://github.com/erkamyaman/rustify

## Reddit

### I built a Rust desktop app to check a port against the original function

I maintain Rust Anything. I wanted to see the inputs a Rust port actually gets tested on, so I built Rustify.

In this demo I run a small Python scoring function. Rust Anything records 1,000 calls and adds 211 generated cases. A local test adapter writes the Rust implementation. The video shows both functions and the replay log.

All 1,211 cases matched. That leaves one question I care about. What inputs did this workload miss?

The desktop app runs on Apple Silicon and uses a fresh clone. Only try trusted projects because the code runs with your permissions.

https://github.com/erkamyaman/rustify
