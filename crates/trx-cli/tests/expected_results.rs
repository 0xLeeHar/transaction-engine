//! Runs the CLI on each CSV in `test-files/` and compares stdout with `test-files/expected/`.

use std::path::Path;
use std::process::Command;

fn check(name: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test-files");
    let expected = std::fs::read_to_string(dir.join("expected").join(name)).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_trx-cli"))
        .arg(dir.join(name))
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
}

#[test]
fn simple() {
    check("simple.csv");
}

#[test]
fn disputes() {
    check("disputes.csv");
}

#[test]
fn chargebacks() {
    check("chargebacks.csv");
}

#[test]
fn formatting() {
    check("formatting.csv");
}

#[test]
fn invalid() {
    check("invalid.csv");
}

#[test]
fn large() {
    check("large.csv");
}
