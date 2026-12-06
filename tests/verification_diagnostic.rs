use serde_json::Value;
use std::process::Command;

#[test]
fn fixed_format_diagnostics_match_published_contract() {
    let binary = env!("CARGO_BIN_EXE_toolcapsule");
    let output = Command::new(binary)
        .arg("configuration-bundle-verification-diagnostic-schema")
        .output()
        .unwrap();
    assert!(output.status.success());
    let schema: Value = serde_json::from_slice(&output.stdout).unwrap();
    let retained: Value = serde_json::from_str(include_str!(
        "../schemas/configuration-bundle-verification-diagnostic.schema.json"
    ))
    .unwrap();
    assert_eq!(schema, retained);
    assert_eq!(schema["additionalProperties"], false);
    for command in [
        "configuration-bundle-verification-check",
        "configuration-bundle-verification-batch-check",
    ] {
        let output = Command::new(binary)
            .args([command, "missing-synthetic-private-input.json"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let diagnostic: Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(diagnostic.as_object().unwrap().len(), 3);
        assert_eq!(diagnostic["schema_version"], 1);
        for field in ["kind", "error"] {
            assert!(
                schema["properties"][field]["enum"]
                    .as_array()
                    .unwrap()
                    .contains(&diagnostic[field])
            );
        }
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-input"));
    }
}
