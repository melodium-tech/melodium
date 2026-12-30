use javascript_mel::*;
use json_mel::*;
use melodium_core::{executive::*, *};
use melodium_macro::{mel_data, mel_function, mel_treatment};
use process_mel::command::*;
use regex::{Captures, Regex, Replacer};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};
use std_mel::data::string_map::*;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum State {
    Pending,
    Success,
    Failure,
    Error,
}

impl std::fmt::Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            State::Pending => write!(f, "pending"),
            State::Success => write!(f, "success"),
            State::Failure => write!(f, "failure"),
            State::Error => write!(f, "error"),
        }
    }
}

/// Possible state of a GitHub CI step.
#[mel_data(
    traits (PartialEquality Serialize Deserialize Display ToString)
)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StepState(pub State);

impl ToString for StepState {
    fn to_string(&self) -> String {
        format!("{}", self.0)
    }
}

impl Display for StepState {
    fn display(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        write!(f, "{}", self.0)
    }
}

/// Return the `pending` step state.
#[mel_function]
pub fn pending() -> StepState {
    StepState(State::Pending)
}

/// Return the `success` step state.
#[mel_function]
pub fn success() -> StepState {
    StepState(State::Success)
}

/// Return the `failure` step state.
#[mel_function]
pub fn failure() -> StepState {
    StepState(State::Failure)
}

/// Return the `error` step state.
#[mel_function]
pub fn error() -> StepState {
    StepState(State::Error)
}

/// Evaluate GitHub Actions expression syntax inside a `StringMap`.
///
/// Each string value in `map` is scanned for `${{ … }}` placeholders.
/// When `assume` is `false` (the default) every placeholder is resolved via the JavaScript engine.
/// When `assume` is `true`, values that contain no placeholder are treated as plain JavaScript expressions
/// and evaluated directly.
///
/// `evaluated` receives the updated map once all values have been resolved.
///
/// ```mermaid
/// graph LR
///     T("githubMapEval()")
///     M["〈🟦〉"] -->|map| T
///     T -->|evaluated| O["〈🟦〉"]
///     style M fill:#ffffff,stroke:#ffffff
///     style O fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    model contexts JavaScriptEngine
    default assume false
    input map Block<StringMap>
    output evaluated Block<StringMap>
)]
pub async fn github_map_eval(assume: bool, local_context: Json) {
    let engine = JavaScriptEngineModel::into(contexts);

    if let Ok(map) = map.recv_one_as::<Arc<StringMap>>().await {
        let updated_map = map_eval(&map.map, &local_context.0, &engine, assume);

        let _ = evaluated
            .send_one_as(Arc::new(StringMap { map: updated_map }) as Arc<dyn Data>)
            .await;
    }
}

/// Evaluate GitHub Actions expression syntax inside a single string.
///
/// The `value` string is scanned for `${{ … }}` placeholders.
/// When `assume` is `false` (the default) every placeholder is resolved via the JavaScript engine.
/// When `assume` is `true`, a value without any placeholder is treated as a plain JavaScript expression
/// and evaluated directly.
///
/// `evaluated` receives the resolved string.
///
/// ```mermaid
/// graph LR
///     T("githubStringEval()")
///     I["〈🟨〉"] -->|value| T
///     T -->|evaluated| O["〈🟨〉"]
///     style I fill:#ffffff,stroke:#ffffff
///     style O fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    model contexts JavaScriptEngine
    default assume false
    input value Block<string>
    output evaluated Block<string>
)]
pub async fn github_string_eval(assume: bool, local_context: Json) {
    let engine = JavaScriptEngineModel::into(contexts);

    if let Ok(value) = value.recv_one_as::<String>().await {
        let var_replacer = VarReplacer {
            js_engine: &engine,
            local_context: &local_context.0,
        };

        let regex = github_regex();
        let result = if assume {
            if regex.is_match(&value) {
                regex.replace_all(&value, &var_replacer).to_string()
            } else {
                eval_js(&engine, &local_context.0, &value)
            }
        } else {
            regex.replace_all(&value, &var_replacer).to_string()
        };

        let _ = evaluated.send_one_as(result).await;
    }
}

/// Build a shell `Command` for a GitHub Actions `run` step.
///
/// Given the optional `shell` name and the script content in `run`, writes the script to a
/// temporary file and emits a `Command` value ready to be passed to an executor.
///
/// Supported `shell` values: `"bash"`, `"sh"`, `"pwsh"`, `"powershell"`, `"python"`, `"cmd"`.
/// When `shell` is `None`, the platform default is used: `bash` on Unix, `pwsh` on Windows,
/// or Windows PowerShell (`powershell`) when `pwsh` isn't in `PATH`, as on Windows Server.
/// Scripts run by Windows PowerShell start with a UTF-8 byte order mark, without which it
/// reads them in the ANSI code page of the system. PowerShell scripts exit with the exit code
/// they give, or else the one of the last program they ran, as on GitHub.
/// Nothing is emitted if the shell name is unrecognised or if the script file cannot be written.
///
/// ```mermaid
/// graph LR
///     T("githubCommand()")
///     S["〈🟦〉"] -->|shell| T
///     R["〈🟨〉"] -->|run| T
///     T -->|command| C["🟩 …"]
///     style S fill:#ffffff,stroke:#ffffff
///     style R fill:#ffffff,stroke:#ffffff
///     style C fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    input shell Block<Option<string>>
    input run Block<string>
    output command Stream<Command>
)]
pub async fn github_command() {
    if let (Ok(shell), Ok(run)) = (
        shell.recv_one_as::<Option<String>>().await,
        run.recv_one_as::<String>().await,
    ) {
        let mut file_path = std::env::temp_dir();

        let mut hasher = std::hash::DefaultHasher::new();
        run.hash(&mut hasher);
        let run_hash = format!("{:x}", core::hash::Hasher::finish(&hasher));

        // Windows PowerShell reads scripts without byte order mark in the ANSI code page.
        let mut byte_order_mark = false;

        let github_command = match shell.as_ref().map(|s| s.as_str()) {
            Some("bash") => {
                let file_name = format!("{run_hash}.sh");
                file_path.push(&file_name);

                Some(Command {
                    command: "bash".into(),
                    arguments: vec![
                        "--noprofile".into(),
                        "--norc".into(),
                        "-xeo".into(),
                        "pipefail".into(),
                        file_path.to_string_lossy().to_string(),
                    ],
                })
            }
            Some("pwsh") => {
                let file_name = format!("{run_hash}.ps1");
                file_path.push(&file_name);

                Some(powershell_command("pwsh", &file_path))
            }
            Some("python") => {
                let file_name = format!("{run_hash}.py");
                file_path.push(&file_name);

                Some(Command {
                    command: "python".into(),
                    arguments: vec![file_path.to_string_lossy().to_string()],
                })
            }
            Some("sh") => {
                let file_name = format!("{run_hash}.sh");
                file_path.push(&file_name);

                Some(Command {
                    command: "sh".into(),
                    arguments: vec!["-xe".into(), file_path.to_string_lossy().to_string()],
                })
            }
            Some("cmd") => {
                let file_name = format!("{run_hash}.cmd");
                file_path.push(&file_name);

                // Arguments are quoted with backslash escapes that `cmd` doesn't know, so the
                // script path is an argument of its own, quoted only if it holds spaces.
                Some(Command {
                    command: std::env::var("ComSpec").unwrap_or_else(|_| "cmd.exe".into()),
                    arguments: vec![
                        "/D".into(),
                        "/E:ON".into(),
                        "/V:OFF".into(),
                        "/C".into(),
                        "CALL".into(),
                        file_path.to_string_lossy().to_string(),
                    ],
                })
            }
            Some("powershell") => {
                let file_name = format!("{run_hash}.ps1");
                file_path.push(&file_name);
                byte_order_mark = true;

                Some(powershell_command("powershell", &file_path))
            }
            #[cfg(target_family = "unix")]
            None => {
                let file_name = format!("{run_hash}.sh");
                file_path.push(&file_name);

                Some(Command {
                    command: "bash".into(),
                    arguments: vec!["-xe".into(), file_path.to_string_lossy().to_string()],
                })
            }
            #[cfg(target_family = "windows")]
            None => {
                let file_name = format!("{run_hash}.ps1");
                file_path.push(&file_name);

                // Windows Server ships only Windows PowerShell, without `pwsh`.
                let pwsh = std::env::var_os("PATH")
                    .is_some_and(|paths| found_in_paths("pwsh.exe", &paths));
                byte_order_mark = !pwsh;

                Some(powershell_command(
                    if pwsh { "pwsh" } else { "powershell" },
                    &file_path,
                ))
            }
            _ => None,
        };

        if let Some(github_command) = github_command {
            let script = if byte_order_mark {
                format!("\u{feff}{run}")
            } else {
                run
            };
            if let Ok(_) = std::fs::write(&file_path, script.as_bytes()) {
                let _ = command
                    .send_one(Value::Data(Arc::new(github_command)))
                    .await;
            }
        }
    }
}

/// Command running the PowerShell `script` with `shell` (`pwsh` or `powershell`), as GitHub
/// Actions does.
///
/// With `-command`, PowerShell exits with 0 or 1 following the success of the last command, so
/// the exit code the script gives, or the one of the last program it ran, is given explicitly.
fn powershell_command(shell: &str, script: &std::path::Path) -> Command {
    Command {
        command: shell.into(),
        arguments: vec![
            "-command".into(),
            format!(
                ". '{script}'; if ((Test-Path -LiteralPath variable:\\LASTEXITCODE)) {{ exit $LASTEXITCODE }}",
                script = script.to_string_lossy()
            ),
        ],
    }
}

/// Whether a file named `program` is in one of the directories of `paths`, given as the
/// `PATH` environment variable is.
#[cfg_attr(not(target_family = "windows"), allow(dead_code))]
fn found_in_paths(program: &str, paths: &std::ffi::OsStr) -> bool {
    std::env::split_paths(paths)
        .any(|directory| !directory.as_os_str().is_empty() && directory.join(program).is_file())
}

/// Collect GitHub Actions environment variables for a workflow step.
///
/// Reads the `GITHUB_ENV` file accumulated so far for `workflow_id` and merges it with
/// the standard GitHub environment file paths (`GITHUB_ENV`, `GITHUB_OUTPUT`, `GITHUB_WORKSPACE`).
///
/// `variables` emits a `StringMap` containing all resolved environment variables.
///
/// ```mermaid
/// graph LR
///     T("githubGetEnv()")
///     W["〈🟦〉"] -->|workflow_id| T
///     S["〈🟨〉"] -->|step_id| T
///     T -->|variables| V["〈🟩〉"]
///     style W fill:#ffffff,stroke:#ffffff
///     style S fill:#ffffff,stroke:#ffffff
///     style V fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    input workflow_id Block<string>
    input step_id Block<string>
    output variables Block<StringMap>
)]
pub async fn github_get_env() {
    if let (Ok(workflow_id), Ok(step_id)) = (
        workflow_id.recv_one_as::<String>().await,
        step_id.recv_one_as::<String>().await,
    ) {
        let env_file = env_file(&workflow_id);

        let mut map = HashMap::new();
        map.insert("GITHUB_ENV".to_string(), env_file.clone());
        map.insert(
            "GITHUB_OUTPUT".to_string(),
            output_file(&workflow_id, &step_id),
        );
        map.insert("GITHUB_WORKSPACE".to_string(), workspace_dir(&workflow_id));

        if let Ok(env) = dotenvy::from_filename_iter(env_file) {
            for item in env {
                if let Ok((key, val)) = item {
                    map.insert(key, val);
                }
            }
        }

        let _ = variables
            .send_one(Value::Data(Arc::new(StringMap { map })))
            .await;
    }
}

/// Compute the final job result after all steps have run.
///
/// Waits for `trigger_release`, then evaluates `outputs` expressions via the JavaScript engine
/// and queries the job status from the engine context.
///
/// `result` emits a `Json` value containing the full job result object.
/// `success` is emitted when the job status is `"success"`, `failure` when it is `"failure"`.
/// `finished` is always emitted when the treatment ends.
///
/// ```mermaid
/// graph LR
///     T("githubJobResult()")
///     TR["〈🟦〉"] -->|trigger_release| T
///     T -->|result| R["〈🟨〉"]
///     T -->|success| S["〈🟩〉"]
///     T -->|failure| F["〈🟥〉"]
///     T -->|finished| FN["〈🟦〉"]
///     style TR fill:#ffffff,stroke:#ffffff
///     style R fill:#ffffff,stroke:#ffffff
///     style S fill:#ffffff,stroke:#ffffff
///     style F fill:#ffffff,stroke:#ffffff
///     style FN fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    model contexts JavaScriptEngine

    input trigger_release Block<void>
    output result Block<Json>
    output success Block<void>
    output failure Block<void>
    output finished Block<void>
)]
pub async fn github_job_result(name: string, outputs: StringMap, local_context: Json) {
    let engine = JavaScriptEngineModel::into(contexts);

    let _ = trigger_release.recv_one().await;

    let outputs = map_eval(&outputs.map, &local_context.0, &engine, false);

    if let Ok(Ok(job_result)) = engine
        .inner()
        .process(
            serde_json::Value::Object(
                outputs
                    .into_iter()
                    .map(|(name, val)| (name, val.into()))
                    .collect(),
            ),
            format!(
                r#"
    {{ "{name}":
        {{ 
        result: job.status,
        outputs: value
        }}
    }}
        
        "#
            ),
        )
        .await
    {
        match job_result[&name]["result"].as_str() {
            Some("success") => {
                let _ = success.send_one_as(()).await;
            }
            Some("failure") => {
                let _ = failure.send_one_as(()).await;
            }
            _ => {}
        }

        let _ = result
            .send_one(Value::Data(Arc::new(Json(job_result))))
            .await;
    }
    let _ = finished.send_one_as(()).await;
}

/// Record step outputs and advance the GitHub Actions step state machine.
///
/// Waits for either `spawn_completed` or `spawn_failed` to arrive, then reads the step's
/// output file, updates the JavaScript engine's `steps` context object, and emits the
/// appropriate signals.
///
/// `step_completed` is emitted when the step succeeded.
/// `step_failed` is emitted when the step failed.
/// `step_continue` is emitted when execution should proceed to the next step (either because
/// the step succeeded, or because `continue_on_error` is `true`).
///
/// ```mermaid
/// graph LR
///     T("githubSetOutputs()")
///     W["〈🟦〉"] -->|workflow_id| T
///     S["〈🟨〉"] -->|step_id| T
///     C["〈🟩〉"] -->|continue_on_error| T
///     SC["〈🟪〉"] -->|spawn_completed| T
///     SF["〈🟫〉"] -->|spawn_failed| T
///     T -->|step_completed| O1["〈🟦〉"]
///     T -->|step_failed| O2["〈🟥〉"]
///     T -->|step_continue| O3["〈🟩〉"]
///     style W fill:#ffffff,stroke:#ffffff
///     style S fill:#ffffff,stroke:#ffffff
///     style C fill:#ffffff,stroke:#ffffff
///     style SC fill:#ffffff,stroke:#ffffff
///     style SF fill:#ffffff,stroke:#ffffff
///     style O1 fill:#ffffff,stroke:#ffffff
///     style O2 fill:#ffffff,stroke:#ffffff
///     style O3 fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    model contexts JavaScriptEngine

    input workflow_id Block<string>
    input step_id Block<string>
    input continue_on_error Block<bool>
    input spawn_completed Block<void>
    input spawn_failed Block<void>

    output step_completed Block<void>
    output step_failed Block<void>
    output step_continue Block<void>
)]
pub async fn github_set_outputs() {
    let engine = JavaScriptEngineModel::into(contexts);

    if let (Ok(workflow_id), Ok(step_id)) = (
        workflow_id.recv_one_as::<String>().await,
        step_id.recv_one_as::<String>().await,
    ) {
        let continue_on_error = continue_on_error
            .recv_one_as::<bool>()
            .await
            .unwrap_or(false);

        let conclusion;
        let outcome;
        let outputs_contents;
        let continue_after;
        let completed;
        let failed;
        match futures::join!(spawn_completed.recv_one(), spawn_failed.recv_one()) {
            (Ok(_), Err(_)) => {
                conclusion = serde_json::Value::String("success".to_string());
                outcome = serde_json::Value::String("success".to_string());
                continue_after = true;
                completed = true;
                failed = false;

                let mut map = serde_json::Map::new();
                if let Ok(env) = dotenvy::from_filename_iter(output_file(&workflow_id, &step_id)) {
                    for item in env {
                        if let Ok((key, val)) = item {
                            map.insert(key, serde_json::Value::String(val));
                        }
                    }
                }
                outputs_contents = serde_json::Value::Object(map);
            }
            (Err(_), Ok(_)) => {
                completed = false;
                failed = true;
                outcome = serde_json::Value::String("failure".to_string());
                if continue_on_error {
                    conclusion = serde_json::Value::String("success".to_string());
                    continue_after = true;
                } else {
                    conclusion = serde_json::Value::String("failure".to_string());
                    continue_after = false;
                }
                outputs_contents = serde_json::Value::Object(serde_json::Map::new());
            }
            _ => {
                conclusion = serde_json::Value::String("skipped".to_string());
                outcome = serde_json::Value::String("skipped".to_string());
                continue_after = false;
                completed = false;
                failed = false;
                outputs_contents = serde_json::Value::Object(serde_json::Map::new());
            }
        }
        let mut full_object = serde_json::Map::new();
        full_object.insert(
            "identifier".to_string(),
            serde_json::Value::String(step_id.clone()),
        );
        full_object.insert("conclusion".to_string(), conclusion);
        full_object.insert("outcome".to_string(), outcome);
        full_object.insert("outputs".to_string(), outputs_contents);
        let _ = engine
            .inner()
            .process(
                serde_json::Value::Object(full_object),
                r#"
                let identifier = value.identifier;
                if (value.outcome == "failure") { job.status = "failure"; }
                delete value.identifier;
                if (typeof steps !== "object") { steps = {}; }
                if (typeof steps[identifier] !== "object") { steps[identifier] = {}; }
                steps[identifier] = { ...steps[identifier], ...value };
                
                "#
                .to_string(),
            )
            .await;

        if completed {
            let _ = step_completed.send_one_as(()).await;
        }
        if failed {
            let _ = step_failed.send_one_as(()).await;
        }
        if continue_after {
            let _ = step_continue.send_one_as(()).await;
        }
    }
}

/// Emit the path to the `GITHUB_ENV` file for a given workflow run.
///
/// `filename` receives the absolute path to the environment accumulation file used by
/// `github_get_env`.
///
/// ```mermaid
/// graph LR
///     T("githubGetEnvFiles()")
///     W["〈🟦〉"] -->|workflow_id| T
///     T -->|filename| F["〈🟨〉"]
///     style W fill:#ffffff,stroke:#ffffff
///     style F fill:#ffffff,stroke:#ffffff
/// ```
#[mel_treatment(
    input workflow_id Block<string>
    output filename Block<string>
)]
pub async fn github_get_env_files() {
    if let Ok(workflow_id) = workflow_id.recv_one_as::<String>().await {
        let _ = filename.send_one_as(env_file(&workflow_id)).await;
    }
}

fn env_file(id: &str) -> String {
    let mut file_path = std::env::temp_dir();
    file_path.push(format!("{id}.env"));
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(&file_path);
    file_path.to_string_lossy().to_string()
}

fn output_file(workflow_id: &str, step_id: &str) -> String {
    let mut file_path = std::env::temp_dir();
    file_path.push(format!("{workflow_id}-{step_id}.output"));
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .open(&file_path);
    file_path.to_string_lossy().to_string()
}

fn workspace_dir(workflow_id: &str) -> String {
    let mut file_path = std::env::temp_dir();
    file_path.push(format!("{workflow_id}-workspace"));
    let _ = std::fs::create_dir_all(&file_path);
    file_path.to_string_lossy().to_string()
}

static VAR_REGEX: OnceLock<Regex> = OnceLock::new();

fn github_regex() -> &'static Regex {
    VAR_REGEX.get_or_init(|| Regex::new(r#"\$\{\{([^}]*)\}\}"#).unwrap())
}

fn map_eval(
    map: &HashMap<String, String>,
    local_context: &serde_json::Value,
    js_engine: &JavaScriptEngineModel,
    assume: bool,
) -> HashMap<String, String> {
    let mut updated_map = HashMap::new();
    let var_replacer = VarReplacer {
        js_engine,
        local_context,
    };
    for (name, value) in map {
        let regex = github_regex();
        if assume {
            if regex.is_match(&value) {
                updated_map.insert(
                    name.clone(),
                    regex.replace_all(value, &var_replacer).to_string(),
                );
            } else {
                updated_map.insert(name.clone(), eval_js(&js_engine, &local_context, &value));
            }
        } else {
            updated_map.insert(
                name.clone(),
                regex.replace_all(value, &var_replacer).to_string(),
            );
        }
    }
    updated_map
}

#[cfg(feature = "real")]
fn eval_js(
    js_engine: &JavaScriptEngineModel,
    local_context: &serde_json::Value,
    eval: &str,
) -> String {
    // Transform the "inner value" part of evaluations
    static INNER_REGEX: OnceLock<Regex> = OnceLock::new();

    let inner_regex = INNER_REGEX.get_or_init(|| Regex::new(r#"\.([\w-]+)"#).unwrap());
    let eval = inner_regex.replace_all(eval, r#"["$1"]"#);

    let eval = format!(
        r#"
{{
    let new_env = {{...(typeof env === "undefined" ? {{}} : env), ...value?.env }};
    
    {{
        let env = new_env;

        {eval}
    }}
    
}}
    "#,
    );
    futures::executor::block_on(
        js_engine
            .inner()
            .process(local_context.clone(), eval.to_string()),
    )
    .map(|res| res.map(|val| val.as_str().map(|s| s.to_string())).ok())
    .ok()
    .flatten()
    .flatten()
    .unwrap_or_default()
}

#[cfg(feature = "mock")]
fn eval_js(
    _js_engine: &JavaScriptEngineModel,
    _local_context: &serde_json::Value,
    _eval: &str,
) -> String {
    String::new()
}

struct VarReplacer<'a> {
    pub js_engine: &'a JavaScriptEngineModel,
    pub local_context: &'a serde_json::Value,
}

impl<'a> Replacer for &VarReplacer<'a> {
    fn replace_append(&mut self, caps: &Captures<'_>, dst: &mut String) {
        let eval = eval_js(&self.js_engine, &self.local_context, &caps[1]);
        dst.push_str(eval.as_str());
    }
}

#[cfg(test)]
mod tests {
    use super::{found_in_paths, powershell_command};

    #[test]
    fn powershell_scripts_give_their_exit_code() {
        let command = powershell_command("powershell", std::path::Path::new("C:\\Temp\\a.ps1"));
        assert_eq!(command.command, "powershell");
        assert_eq!(
            command.arguments,
            vec![
                "-command".to_string(),
                r#". 'C:\Temp\a.ps1'; if ((Test-Path -LiteralPath variable:\LASTEXITCODE)) { exit $LASTEXITCODE }"#
                    .to_string()
            ]
        );
    }

    #[test]
    fn programs_are_found_in_paths() {
        let base = std::env::temp_dir().join(format!(
            "melodium_cicd_found_in_paths_{}",
            std::process::id()
        ));
        let without = base.join("without");
        let with = base.join("with");
        std::fs::create_dir_all(&without).unwrap();
        std::fs::create_dir_all(with.join("pwsh.exe.d")).unwrap();
        std::fs::write(with.join("pwsh.exe"), b"").unwrap();

        let paths = std::env::join_paths([&without, &with]).unwrap();
        assert!(found_in_paths("pwsh.exe", &paths));
        assert!(!found_in_paths("pwsh", &paths));
        // Directories are not programs.
        assert!(!found_in_paths("pwsh.exe.d", &paths));

        let paths = std::env::join_paths([&without]).unwrap();
        assert!(!found_in_paths("pwsh.exe", &paths));
        assert!(!found_in_paths("pwsh.exe", std::ffi::OsStr::new("")));

        std::fs::remove_dir_all(&base).unwrap();
    }
}
