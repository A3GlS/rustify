//! Local desktop frontend for Rust Anything.
use iced::widget::{button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length::Fill as FILL, Task, Theme};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn main() -> iced::Result {
    iced::application(Form::default, Form::update, Form::view)
        .title("Rustify RA  /  Preview")
        .theme(|_: &Form| Theme::TokyoNight)
        .subscription(|_| {
            iced::event::listen_with(|event, _, _| match event {
                iced::Event::Window(iced::window::Event::FileDropped(path)) => {
                    Some(Message::Port(Action::Folder(Some(path))))
                }
                _ => None,
            })
        })
        .window_size((830., 800.))
        .run()
}

fn tool_path() -> std::ffi::OsString {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs: Vec<_> = std::env::split_paths(&path)
        .filter(|p| p.is_absolute())
        .collect();
    if let Some(bin) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_owned))
        && bin
            .join(format!("rust-anything{}", std::env::consts::EXE_SUFFIX))
            .is_file()
    {
        dirs.insert(0, bin);
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = dirs::home_dir() {
            dirs.extend([home.join(".cargo/bin"), home.join(".local/bin")]);
        }
        dirs.extend(
            [
                "/opt/homebrew/opt/rustup/bin",
                "/opt/homebrew/bin",
                "/usr/local/bin",
            ]
            .map(PathBuf::from),
        );
    }
    std::env::join_paths(dirs).unwrap_or(path)
}

fn which(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(&tool_path())
        .filter(|d| d.is_absolute())
        .map(|d| d.join(&file))
        .find(|p| p.is_file())
}

fn label(s: &str) -> iced::widget::Text<'_> {
    text(s)
        .size(17)
        .color(iced::Color::from_rgb8(245, 177, 108))
}

#[derive(Debug, Clone)]
enum Message {
    Port(Action),
}

impl Form {
    fn view(&self) -> Element<'_, Message> {
        let content = column![
            row![
                iced::widget::image(iced::widget::image::Handle::from_bytes(
                    include_bytes!("../assets/mark.png").as_slice()
                ))
                .width(70)
                .height(70),
                column![
                    text("Rustify RA").size(35),
                    text("Powered by Rust Anything")
                        .size(14)
                        .color(iced::Color::from_rgb8(138, 241, 205))
                ]
                .spacing(2)
                .width(FILL),
                text("PREVIEW   /   0.1")
                    .size(12)
                    .font(iced::Font::MONOSPACE)
            ]
            .align_y(Alignment::Center)
            .spacing(12),
            iced::widget::rule::horizontal(1),
            self.controls()
        ]
        .spacing(14)
        .max_width(790);
        scrollable(container(content).padding(32).center_x(FILL)).into()
    }
}
#[derive(Debug, Clone)]
enum Action {
    Browse,
    Folder(Option<PathBuf>),
    Workload(String),
    Progress(String),
    Function(String),
    Agent(&'static str),
    Adapter(String),
    Trust(bool),
    Run,
    Finished(String),
    Copy,
}

#[derive(Default, Clone)]
struct Form {
    source: Option<PathBuf>,
    workload: String,
    function: String,
    progress: String,
    updates: Option<iced::futures::channel::mpsc::UnboundedSender<String>>,
    agent: String,
    custom: bool,
    trusted: bool,
    busy: bool,
    result: String,
}

impl Form {
    fn update(&mut self, Message::Port(action): Message) -> Task<Message> {
        let form = self;
        match action {
            Action::Finished(report) => {
                form.busy = false;
                form.result = report;
            }
            Action::Progress(step) => form.progress = step,
            _ if form.busy => {}
            Action::Function(value) => {
                form.function = value;
                form.reset();
            }
            Action::Browse => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Choose a trusted Git project")
                            .pick_folder()
                            .await
                            .map(|p| p.path().to_owned())
                    },
                    |dir| Message::Port(Action::Folder(dir)),
                );
            }
            Action::Folder(Some(path)) => {
                let workload = suggest(&path).to_string();
                *form = Form {
                    workload,
                    source: Some(path),
                    ..Default::default()
                }
            }
            Action::Folder(None) => {}
            Action::Workload(value) => {
                form.workload = value;
                form.reset();
            }
            Action::Agent(agent) => {
                form.custom = agent == "custom";
                form.agent = if form.custom {
                    String::new()
                } else {
                    agent.to_string()
                };
                form.reset();
            }
            Action::Adapter(value) => {
                form.agent = value;
                form.reset();
            }
            Action::Trust(value) => form.trusted = value,
            Action::Copy => return iced::clipboard::write(form.result.clone()),
            Action::Run if form.trusted => {
                let mut request = form.clone();
                form.progress = "Copying the latest commit…".into();
                form.busy = true;
                form.reset();
                let Some(home) = dirs::data_local_dir() else {
                    form.busy = false;
                    form.result = "No local data folder available.".into();
                    return Task::none();
                };
                let dest = home.join("Rustify RA").join("ports");
                let (tx, rx) = iced::futures::channel::mpsc::unbounded();
                request.updates = Some(tx);
                let (finish, done) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let report = request
                        .start(&dest)
                        .unwrap_or_else(|e| format!("Stopped. {e}"));
                    let _ = finish.send(report);
                });
                use iced::futures::StreamExt;
                let final_report = iced::futures::stream::once(async move {
                    Action::Finished(
                        done.await
                            .unwrap_or_else(|_| "Runner stopped unexpectedly.".into()),
                    )
                });
                return Task::run(rx.map(Action::Progress).chain(final_report), Message::Port);
            }
            Action::Run => {}
        }
        Task::none()
    }
}

fn suggest(dir: &Path) -> &'static str {
    if dir.join("main.py").is_file() {
        "python3 main.py"
    } else if dir.join("main.js").is_file() {
        "node main.js"
    } else if dir.join("index.js").is_file() {
        "node index.js"
    } else if dir.join("go.mod").is_file() {
        "go test -run XXX -bench . ."
    } else {
        ""
    }
}

fn progress(folder: &Path) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = fs::File::open(folder.join("run.log")).ok()?;
    let pos = file.metadata().ok()?.len().saturating_sub(8192);
    file.seek(SeekFrom::Start(pos)).ok()?;
    let mut buf = Vec::new();
    file.take(8192).read_to_end(&mut buf).ok()?;
    let log = String::from_utf8_lossy(&buf);
    let line = log.lines().rev().find_map(|l| l.strip_prefix("go: "))?;
    Some(
        match line {
            l if l.starts_with("profiled") => "Building the bridge…",
            l if l.starts_with("bridged") => "Recording original behavior…",
            l if l.starts_with("recorded") => "Preparing the port…",
            l if l.starts_with("handing") => "Waiting for the coding agent…",
            l if l.starts_with("diff:") => "Checking replay and quality gates…",
            l if l.starts_with("gate passed") => "Benchmarking the port…",
            _ => "Running Rust Anything…",
        }
        .to_string(),
    )
}

impl Form {
    fn reset(&mut self) {
        self.trusted = false;
        self.result.clear();
    }

    fn controls(&self) -> Element<'_, Message> {
        let msg = Message::Port;
        let path = self
            .source
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Select a local Git repository".into());
        let mut panel = column![
            label("01   Source project"),
            row![
                button("Choose folder").on_press_maybe((!self.busy).then_some(msg(Action::Browse))).padding([9,16]),
                text(if self.source.is_none() {"or drop a Git folder here".into()}else{path}).size(14).width(FILL)
            ].align_y(Alignment::Center).spacing(15),
            text("Uses a fresh copy of the latest commit. Uncommitted files stay behind.").size(13),
            label("02   Workload"),
            row![
                text_input("python3 main.py", &self.workload)
                    .on_input_maybe((!self.busy).then_some(|s|Message::Port(Action::Workload(s)))).padding(11),
                text_input("Function (optional)", &self.function)
                    .on_input_maybe((!self.busy).then_some(|s|Message::Port(Action::Function(s)))).padding(11).width(205)
            ].spacing(9),
            text("Check the suggested command. For Go, point go test at the package with your benchmark.").size(13),
            label("03   Coding tool")
        ].spacing(13);
        if self.busy || !self.result.is_empty() {
            let report = if self.busy {
                &self.progress
            } else {
                &self.result
            };
            panel = column![
                container(
                    column![
                        label(if self.busy {
                            "In progress"
                        } else {
                            "Run report"
                        }),
                        text(report).size(15)
                    ]
                    .spacing(9)
                )
                .padding(18)
                .width(FILL)
                .style(container::rounded_box),
                panel
            ]
            .spacing(15);
        }
        let mut agents = row![].spacing(8);
        for (key, title) in [
            ("", "Prepare task"),
            ("claude", "Claude Code"),
            ("codex", "Codex"),
            ("opencode", "OpenCode"),
            ("custom", "Local adapter"),
        ] {
            let b = button(title).on_press_maybe((!self.busy).then_some(msg(Action::Agent(key))));
            agents = agents.push(
                if (self.custom && key == "custom") || (!self.custom && self.agent == key) {
                    b.style(button::primary)
                } else {
                    b.style(button::secondary)
                },
            );
        }
        panel = panel.push(agents);
        if self.custom {
            panel=panel.push(text_input("Executable name on PATH", &self.agent).padding(8).on_input_maybe((!self.busy).then_some(|s|Message::Port(Action::Adapter(s)))))
                .push(text("Use a trusted adapter that reads a prompt on stdin and edits src/port.rs. Configure credentials outside Rustify RA.").size(13));
        }
        panel=panel.push(text(if self.agent.is_empty() && !self.custom {
            "Writes TASK.md for your own tool. No coding agent is started."
        }else{
            "Uses your signed-in CLI for up to three turns. It can edit files, run tools, send code to its provider and incur charges."
        }).size(13))
        .push(text("This runs project code with your permissions. The copy is not a sandbox. Rust Anything may enable one verified function in that copy.").size(13))
        .push(checkbox(self.trusted).label("I trust this project and approve this workload and agent choice.").on_toggle_maybe((!self.busy).then_some(|v|Message::Port(Action::Trust(v)))))
        .push(button(if self.busy {"Working…"} else if self.agent.is_empty() && !self.custom {"Prepare Rust task"}else{"Port and verify"}).style(button::primary).padding([9,18])
        .on_press_maybe((self.trusted && self.source.is_some() && !self.workload.trim().is_empty() && !self.busy).then_some(msg(Action::Run))));
        if !self.result.is_empty() {
            panel = panel.push(
                button("Copy report")
                    .style(button::secondary)
                    .on_press(msg(Action::Copy)),
            );
        }
        panel.into()
    }

    fn start(&self, dest: &Path) -> Result<String, String> {
        let tool = which("rust-anything").ok_or(
            "Install Rust Anything with cargo install rust-anything, then restart Rustify RA.",
        )?;
        if self.custom
            && (self.agent.is_empty()
                || self.agent.starts_with(['-', '.'])
                || !self
                    .agent
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
                || matches!(self.agent.as_str(), "claude" | "codex"))
        {
            return Err(
                "Enter one adapter name on PATH without arguments, or select a built-in agent."
                    .into(),
            );
        }
        if !self.agent.is_empty() && which(&self.agent).is_none() {
            return Err(format!("Install {} and sign in first.", self.agent));
        }
        self.launch(dest, &tool)
    }

    fn launch(&self, dest: &Path, tool: &Path) -> Result<String, String> {
        if !self.trusted {
            return Err("Confirm the workload first.".into());
        }
        let source = self
            .source
            .as_ref()
            .ok_or("Choose a project.")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if !source.is_dir() || !source.join(".git").exists() {
            return Err("Choose the root of a local Git project with a commit.".into());
        }
        let args = shlex::split(&self.workload)
            .filter(|a| a.first().is_some_and(|s| !s.is_empty()))
            .ok_or("Check the command and its quotes.")?;
        fs::create_dir_all(dest).map_err(|e| e.to_string())?;
        let dir = tempfile::Builder::new()
            .prefix("port-")
            .tempdir_in(dest)
            .map_err(|e| e.to_string())?;
        let repo = dir.path().join("source");
        let output = Command::new("git")
            .args(["clone", "--no-local", "--depth=1", "--no-tags", "--"])
            .arg(source)
            .arg(&repo)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("Git clone failed. {e}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        if !repo.join(".git/HEAD").is_file()
            || !Command::new("git")
                .current_dir(&repo)
                .args(["rev-parse", "--verify", "HEAD"])
                .output()
                .is_ok_and(|o| o.status.success())
        {
            return Err("Commit your source before running.".into());
        }
        let log = fs::File::create(dir.path().join("run.log")).map_err(|e| e.to_string())?;
        let report = fs::File::create(dir.path().join("report.json")).map_err(|e| e.to_string())?;
        let mut cmd = Command::new(tool);
        cmd.env("PATH", tool_path())
            .current_dir(&repo)
            .args(["go", "--json"]);
        if !self.function.trim().is_empty() {
            cmd.args(["--function", self.function.trim()]);
        }
        if !self.agent.is_empty() {
            let agent = if !self.custom && self.agent == "opencode" {
                "opencode run"
            } else {
                &self.agent
            };
            cmd.args(["--agent", agent]);
        }
        let mut child = cmd
            .arg("--")
            .args(args)
            .stdin(Stdio::null())
            .stderr(log)
            .stdout(report)
            .spawn()
            .map_err(|e| format!("Could not start Rust Anything. {e}"))?;
        let folder = dir.keep();
        if let Some(tx) = &self.updates {
            let mut last = String::new();
            let _ = tx.unbounded_send("Profiling the workload…".into());
            while matches!(child.try_wait(), Ok(None)) {
                if let Some(stage) = progress(&folder)
                    && stage != last
                {
                    last = stage.clone();
                    let _ = tx.unbounded_send(stage);
                }
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
        let status = child
            .wait()
            .map_err(|e| format!("{e} in {}", folder.display()))?;
        let data = fs::File::open(folder.join("report.json"))
            .ok()
            .and_then(|f| serde_json::from_reader(f).ok())
            .unwrap_or_default();
        Ok(format!(
            "{}\nFiles and run.log in {}",
            summary(status.success(), &data),
            folder.display()
        ))
    }
}

fn summary(ok: bool, data: &serde_json::Value) -> String {
    let stage = data["stage"].as_str().unwrap_or("");
    let matched = data["matched"].as_u64();
    let cases = data["cases"].as_u64();
    let verified = ok && cases.is_some_and(|n| n > 0) && cases == matched;
    let title = match stage {
        "on" if verified => "Verified and enabled in the copy",
        "passed" if verified => "Verification passed",
        "waiting_for_port" if ok => "Task prepared. No port verified yet.",
        "slower" => "Slower than the original. Left off.",
        "thin" => "Too few recorded inputs.",
        "mismatch" => "Replay mismatch.",
        "gate_failed" => "Gate failed.",
        "setup" => "Setup needed.",
        _ => {
            return "No verified result. Check run.log and the installed Rust Anything version."
                .into();
        }
    };
    let mut lines = vec![title.to_string()];
    if let Some(name) = data["pick"]["function"].as_str() {
        lines.push(format!("Function: {name}"));
    }
    if let (Some(m), Some(c)) = (matched, cases) {
        lines.push(format!("{m}/{c} recorded calls matched."));
    }
    if let Some(errors) = data["failed_checks"].as_array() {
        lines.extend(
            errors
                .iter()
                .filter_map(|e| e.as_str())
                .take(4)
                .map(String::from),
        );
    }
    if let Some(facts) = data["recording"].as_object()
        && let Some(generated) = facts.get("generated").and_then(|v| v.as_u64())
    {
        lines.push(format!(
            "{generated} generated inputs · {} workload calls",
            facts.get("captured").and_then(|v| v.as_u64()).unwrap_or(0)
        ));
    }
    for key in ["task", "next"] {
        if let Some(s) = data[key].as_str() {
            lines.push(s.to_string());
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn suggestions_and_live_progress_are_read_only() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(suggest(root.path()), "");
        fs::write(root.path().join("main.js"), "").unwrap();
        assert_eq!(suggest(root.path()), "node main.js");
        fs::write(
            root.path().join("run.log"),
            "go: profiled something\ngo: gate passed\n",
        )
        .unwrap();
        assert_eq!(progress(root.path()).unwrap(), "Benchmarking the port…");
    }
    #[test]
    fn never_report_a_false_pass() {
        for data in [
            json!({}),
            json!({"stage":"on"}),
            json!({"stage":"passed","cases":0,"matched":0}),
            json!({"stage":"on","cases":9,"matched":8}),
        ] {
            assert!(summary(true, &data).starts_with("No verified"));
        }
        let valid = json!({"stage":"on","cases":22,"matched":22});
        assert!(summary(false, &valid).starts_with("No verified"));
        assert!(summary(true, &valid).contains("22/22"));
        assert!(summary(true, &json!({"stage":"waiting_for_port"})).starts_with("Task prepared"));
    }

    #[test]
    fn require_consent_and_a_complete_command() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join(".git")).unwrap();
        let mut form = Form {
            source: Some(root.path().into()),
            workload: "python3 'unfinished".into(),
            ..Default::default()
        };
        let run = |f: &Form| f.launch(root.path(), Path::new("unused")).unwrap_err();
        assert!(run(&form).contains("Confirm"));
        form.trusted = true;
        assert!(run(&form).contains("quotes"));
        form.reset();
        assert!(!form.trusted);
    }

    #[test]
    #[ignore = "requires Git, Python 3, Cargo and RUST_ANYTHING_BIN"]
    fn real_project() {
        let root = tempfile::tempdir().unwrap();
        let src = root.path().join("example with spaces");
        fs::create_dir(&src).unwrap();
        let git = |args: &[&str]| {
            assert!(
                Command::new("git")
                    .current_dir(&src)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            )
        };
        git(&["init", "-q"]);
        fs::write(src.join("calc.py"),"def score(s: str) -> int:\n    total = 0\n    for ch in s:\n        total += ord(ch) % 7\n    return total\n").unwrap();
        fs::write(
            src.join("main app.py"),
            "from calc import score\nfor i in range(20000):\n    score('hello world %d' % i)\n",
        )
        .unwrap();
        git(&["add", "."]);
        git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ]);
        fs::write(src.join("private.txt"), "untracked").unwrap();
        let mut form = Form {
            source: Some(src.clone()),
            trusted: true,
            workload: "python3 'main app.py'".into(),
            ..Default::default()
        };
        let tool = PathBuf::from(std::env::var_os("RUST_ANYTHING_BIN").unwrap());
        let run = |form: &Form| {
            let dest = root.path().join("ports");
            let result = form.launch(&dest, &tool).unwrap();
            println!("{result}");
            for f in fs::read_dir(dest).unwrap() {
                let p = f.unwrap().path();
                assert!(!p.join("source/private.txt").exists());
                if result.starts_with("No verified") {
                    println!("{}", fs::read_to_string(p.join("run.log")).unwrap());
                }
            }
            result
        };
        assert!(run(&form).starts_with("Task prepared"));
        let agent = root.path().join("agent.py");
        fs::write(&agent,r#"import pathlib, sys, subprocess
assert sys.stdin.read()
pathlib.Path("src/port.rs").write_text("pub fn score(s: String) -> Result<i64, String> { Ok(s.chars().map(|c| (c as i64) % 7).sum()) }\n")
subprocess.run(["cargo","fmt"],check=True)
"#).unwrap();
        form.agent = format!("python3 {}", agent.display());
        let outcome = run(&form);
        assert!(
            outcome.starts_with("Verified")
                || outcome.starts_with("Verification passed")
                || outcome.starts_with("Slower"),
            "{outcome}"
        );
        fs::write(&agent,r#"import sys,pathlib
sys.stdin.read()
pathlib.Path("src/port.rs").write_text("pub fn score(_s: String) -> Result<i64, String> { Ok(0) }\n")
"#).unwrap();
        assert!(run(&form).starts_with("Replay mismatch."));
        assert!(!src.join("rust").exists());
    }
}
