use serde_json::{Value, json};
use std::process::Command;
use toolcapsule::bundle_verification::{MAX_RESPONSE_BYTES, check_diagnostic};

fn check(path: &std::path::Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_toolcapsule"))
        .arg("configuration-bundle-verification-diagnostic-check")
        .arg(path)
        .output()
        .unwrap()
}

#[test]
fn every_schema_record_roundtrips_through_cli_without_echoing_claims() {
    let schema: Value = serde_json::from_str(include_str!(
        "../schemas/configuration-bundle-verification-diagnostic.schema.json"
    ))
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private-diagnostic.json");
    for kind in schema["properties"]["kind"]["enum"].as_array().unwrap() {
        for error in schema["properties"]["error"]["enum"].as_array().unwrap() {
            let mut raw =
                serde_json::to_vec(&json!({"schema_version":1,"kind":kind,"error":error})).unwrap();
            raw.resize(MAX_RESPONSE_BYTES, b' ');
            std::fs::write(&path, &raw).unwrap();
            let result = check(&path);
            assert!(result.status.success());
            assert!(result.stderr.is_empty());
            assert_eq!(
                serde_json::from_slice::<Value>(&result.stdout).unwrap(),
                json!({
                    "schema_version":1,"valid":true,"interpretation":"verification_diagnostic_validity_only"
                })
            );
            assert_eq!(std::fs::read(&path).unwrap(), raw);
        }
    }
}

#[test]
fn rejects_malformed_private_records_and_unsafe_paths() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private-diagnostic.json");
    let valid = r#"{"schema_version":1,"kind":"configuration_bundle_verification_response","error":"io_error"}"#;
    let invalid = vec![
        b"{}".to_vec(),
        b"[]".to_vec(),
        vec![0xff],
        vec![b' '; MAX_RESPONSE_BYTES + 1],
        valid
            .replace("\"schema_version\":1", "\"schema_version\":true")
            .into_bytes(),
        valid
            .replace("\"schema_version\":1", "\"schema_version\":2")
            .into_bytes(),
        valid.replace("io_error", "private-value").into_bytes(),
        valid
            .replace("configuration_bundle_verification_response", "private-kind")
            .into_bytes(),
        valid.replace("{", "{\"private-field\":1,").into_bytes(),
        valid
            .replace("{", "{\"err\\u006fr\":\"io_error\",")
            .into_bytes(),
        format!("{valid} {{}}").into_bytes(),
        br#"[1,"configuration_bundle_verification_response","io_error"]"#.to_vec(),
    ];
    for raw in invalid {
        assert!(check_diagnostic(&raw).is_err());
        std::fs::write(&path, &raw).unwrap();
        let result = check(&path);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        let diagnostic: Value = serde_json::from_slice(&result.stderr).unwrap();
        assert_eq!(
            diagnostic["kind"],
            "configuration_bundle_verification_diagnostic"
        );
        assert!(!String::from_utf8_lossy(&result.stderr).contains("private"));
        assert_eq!(std::fs::read(&path).unwrap(), raw);
    }
    for bad in [dir.path().to_path_buf(), dir.path().join("private-missing")] {
        let result = check(&bad);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&result.stderr).contains("private"));
    }
}

#[cfg(unix)]
#[test]
fn final_symlink_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    std::fs::write(&target, b"{}").unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let result = check(&link);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stderr).unwrap()["error"],
        "io_error"
    );
}

#[test]
fn actual_emitted_failure_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let failed = Command::new(env!("CARGO_BIN_EXE_toolcapsule"))
        .arg("configuration-bundle-verification-check")
        .arg(dir.path().join("missing"))
        .output()
        .unwrap();
    assert_eq!(failed.status.code(), Some(2));
    let path = dir.path().join("saved.json");
    std::fs::write(&path, failed.stderr).unwrap();
    assert!(check(&path).status.success());
}
