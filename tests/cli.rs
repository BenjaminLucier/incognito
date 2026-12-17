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
