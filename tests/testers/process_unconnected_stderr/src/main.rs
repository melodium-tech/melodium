use std::path::Path;
use std::process::{exit, Command};

const FILENAME: &str = "result.txt";
const EXPECTED_CONTENT: &str = "done";

fn main() {
    // The `.mel` file and its output live in the `tests` directory, as for the other tests.
    let tests_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let result_path = tests_dir.join(FILENAME);

    let mut melodium = Command::new("melodium")
        .arg("run")
        .arg("process_unconnected_stderr.mel")
        .current_dir(&tests_dir)
        .spawn()
        .expect("failed to launch Mélodium executable");

    match melodium.wait() {
        Ok(status) if status.success() => {}
        Ok(status) => {
            eprintln!("Melodium exited with {:?}", status.code());
            exit(status.code().unwrap_or(1));
        }
        Err(err) => {
            eprintln!("Execution error: {err}");
            exit(1);
        }
    }

    match std::fs::read_to_string(&result_path) {
        Ok(content) if content.trim() == EXPECTED_CONTENT => {}
        Ok(content) => {
            eprintln!("Command did not reach its end: {FILENAME} contains {content:?}");
            exit(1);
        }
        Err(err) => {
            eprintln!("Command did not reach its end: cannot read {FILENAME}: {err}");
            exit(1);
        }
    }

    let _ = std::fs::remove_file(&result_path);
}
