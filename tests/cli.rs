//! The `incognito` command, run as a user would.

use std::io::Write;
use std::process::{Command, Stdio};

fn incognito() -> Command {
    Command::new(env!("CARGO_BIN_EXE_incognito"))
}

fn run_with_stdin(input: &str) -> std::process::Output {
    let mut child = incognito()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    child
        .stdin
        .take()
        .expect("stdin is piped")
        .write_all(input.as_bytes())
        .expect("writing stdin");
    child.wait_with_output().expect("the binary finishes")
}

#[test]
fn redacts_standard_input() {
    let output = run_with_stdin("Mail jane@example.com about 4111 1111 1111 1111.\n");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Mail <EMAIL_ADDRESS> about <CREDIT_CARD>.\n"
    );
    assert_eq!(output.stderr, Vec::<u8>::new());
}

#[test]
fn passes_clean_text_through_unchanged() {
    let text = "naïve text — nothing to redact\n";
    let output = run_with_stdin(text);
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), text);
}

#[test]
fn redacts_a_file_argument() {
    let path = std::env::temp_dir().join(format!("incognito-cli-{}.txt", std::process::id()));
    std::fs::write(&path, "Write to jane@example.com").unwrap();
    let output = incognito().arg(&path).output().expect("the binary runs");
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Write to <EMAIL_ADDRESS>"
    );
}

#[test]
fn reports_a_missing_file() {
    let output = incognito()
        .arg("definitely-not-a-real-file")
        .output()
        .expect("the binary runs");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("error:"), "{stderr}");
}

#[test]
fn prints_its_version() {
    let output = incognito()
        .arg("--version")
        .output()
        .expect("the binary runs");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")), "{stdout}");
}

#[cfg(feature = "embedding")]
#[test]
fn lists_embedding_models_without_weights() {
    let dir = std::env::temp_dir().join(format!("incognito-cli-models-{}", std::process::id()));
    let output = incognito()
        .args(["models", "list"])
        .env("INCOGNITO_MODEL_DIR", &dir)
        .output()
        .expect("the binary runs");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("gravitee-bert-small"), "{stdout}");
    assert!(stdout.contains("Apache-2.0"), "{stdout}");
    assert!(!stdout.contains("openmed"), "{stdout}");
}

#[cfg(feature = "embedding")]
#[test]
fn missing_embedding_weights_explain_how_to_download() {
    let dir = std::env::temp_dir().join(format!(
        "incognito-cli-models-missing-{}",
        std::process::id()
    ));
    let output = incognito()
        .args(["--model", "gravitee-bert-small"])
        .env("INCOGNITO_MODEL_DIR", &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the binary starts");
    let result = output.wait_with_output().expect("the binary finishes");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!result.status.success());
    let stderr = String::from_utf8(result.stderr).unwrap();
    assert!(
        stderr.contains("incognito models download gravitee-bert-small"),
        "{stderr}"
    );
}

#[cfg(feature = "embedding")]
#[test]
fn model_check_reports_missing_weights() {
    let dir = std::env::temp_dir().join(format!("incognito-cli-check-{}", std::process::id()));
    let output = incognito()
        .args(["models", "check", "gravitee-bert-small"])
        .env("INCOGNITO_MODEL_DIR", &dir)
        .output()
        .expect("the binary runs");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("error:"), "{stderr}");
}

#[cfg(feature = "embedding")]
#[test]
fn rejects_unknown_embedding_model() {
    let output = incognito()
        .args(["--model", "not-a-model"])
        .output()
        .expect("the binary runs");
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("unknown model"), "{stderr}");
}

fn temp_path(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "incognito-cli-{name}-{}-{}.toml",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ))
}

#[test]
fn config_file_can_disable_a_detector() {
    let path = temp_path("disabled");
    std::fs::write(&path, "[detectors.email_address]\nenabled = false\n").unwrap();
    let output = incognito()
        .args(["--config", path.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(b"Mail jane@example.com\n")?;
            child.wait_with_output()
        })
        .unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Mail jane@example.com\n"
    );
}

#[test]
fn environment_can_override_a_detector_and_mode() {
    let output = incognito()
        .env("INCOGNITO_DETECTORS__EMAIL_ADDRESS__ENABLED", "false")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child
                .stdin
                .take()
                .expect("stdin")
                .write_all(b"Mail jane@example.com\n")?;
            child.wait_with_output()
        })
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "Mail jane@example.com\n"
    );

    let shown = incognito()
        .args(["config", "show", "--mode", "high_precision"])
        .output()
        .expect("binary runs");
    assert!(shown.status.success());
    let stdout = String::from_utf8(shown.stdout).unwrap();
    assert!(stdout.contains("mode = \"high_precision\""), "{stdout}");
}

#[test]
fn config_init_and_path_work() {
    let path = temp_path("init");
    let init = incognito()
        .args(["--config", path.to_str().unwrap(), "config", "init"])
        .output()
        .expect("binary runs");
    assert!(init.status.success());
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("# mode = \"balanced\""), "{text}");
    let path_output = incognito()
        .args(["--config", path.to_str().unwrap(), "config", "path"])
        .output()
        .expect("binary runs");
    let _ = std::fs::remove_file(&path);
    assert!(path_output.status.success());
    assert_eq!(
        String::from_utf8(path_output.stdout).unwrap().trim(),
        path.to_str().unwrap()
    );
}
