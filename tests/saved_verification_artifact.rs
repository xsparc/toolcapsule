use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::tempdir;
use toolcapsule::package::digest;

const RESPONSE: &[u8] = br#"{"schema_version":1,"verified":true,"interpretation":"summary_consistency_not_source_identity_or_authority","kind":"configuration_bundle","source_checked":true,"identity_checked":false}"#;
const KIND: &str = "configuration_bundle_verification_artifact";

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_toolcapsule"))
        .args(args)
        .output()
        .unwrap()
}

fn check(path: &Path, kind: &str, expected: &str) -> Output {
    run(&[
        "configuration-bundle-verification-artifact-check",
        path.to_str().unwrap(),
        "--kind",
        kind,
        "--expected-sha256",
        expected,
    ])
}

fn assert_failure(output: Output, code: &str) {
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stderr).unwrap(),
        json!({"schema_version": 1, "kind": KIND, "error": code}),
    );
}

#[test]
fn exact_saved_response_and_actual_batch_output_round_trip() {
    let dir = tempdir().unwrap();
    let response = dir.path().join("saved-response.json");
    fs::write(&response, RESPONSE).unwrap();
    let produced = run(&[
        "configuration-bundle-verification-batch",
        response.to_str().unwrap(),
    ]);
    assert!(produced.status.success());
    let receipt = dir.path().join("saved-receipt.json");
    fs::write(&receipt, &produced.stdout).unwrap();
    for (path, raw, argument, kind) in [
        (&response, RESPONSE, "response", "response"),
        (
            &receipt,
            produced.stdout.as_slice(),
            "batch-receipt",
            "batch_receipt",
        ),
    ] {
        let out = check(path, argument, &digest(raw));
        assert!(out.status.success());
        assert!(out.stderr.is_empty());
        assert_eq!(
            serde_json::from_slice::<Value>(&out.stdout).unwrap(),
            json!({
                "schema_version": 1, "kind": KIND, "record_kind": kind,
                "format_valid": true, "exact_bytes_matched": true,
                "interpretation": "saved_record_bytes_not_underlying_evidence"
            })
        );
        assert_eq!(fs::read(path).unwrap(), raw);
    }

    let schema = run(&["configuration-bundle-verification-artifact-schema"]);
    assert!(schema.status.success());
    let schema = serde_json::from_slice::<Value>(&schema.stdout).unwrap();
    assert_eq!(schema["oneOf"][0]["properties"]["kind"]["const"], KIND);
    assert_eq!(
        schema["oneOf"][1]["properties"]["error"]["enum"],
        json!([
            "invalid_format",
            "input_too_large",
            "io_error",
            "artifact_digest_mismatch"
        ])
    );
}

#[test]
fn substitution_wrong_shape_and_private_errors_are_distinct() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("private-operator-record.json");
    let mut altered = RESPONSE.to_vec();
    altered.push(b'\n');
    fs::write(&path, &altered).unwrap();
    assert_failure(
        check(&path, "response", &digest(RESPONSE)),
        "artifact_digest_mismatch",
    );
    assert_failure(
        check(&path, "batch-receipt", &digest(&altered)),
        "invalid_format",
    );
    let oversized = vec![b' '; 4097];
    fs::write(&path, &oversized).unwrap();
    assert_failure(
        check(&path, "response", &digest(&oversized)),
        "input_too_large",
    );
    assert_failure(check(dir.path(), "response", &digest(RESPONSE)), "io_error");
    assert_failure(
        check(
            &dir.path().join("private-missing"),
            "response",
            &"A".repeat(64),
        ),
        "invalid_format",
    );
    assert_eq!(fs::read(path).unwrap(), oversized);
}

#[cfg(unix)]
#[test]
fn final_symlink_is_not_admitted() {
    let dir = tempdir().unwrap();
    let response = dir.path().join("saved-response.json");
    fs::write(&response, RESPONSE).unwrap();
    let link = dir.path().join("link.json");
    std::os::unix::fs::symlink(&response, &link).unwrap();
    assert_failure(check(&link, "response", &digest(RESPONSE)), "io_error");
    assert_eq!(fs::read(response).unwrap(), RESPONSE);
}
