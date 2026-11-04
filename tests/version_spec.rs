#[test]
fn test_rust_version_constant() {
    assert!(
        !joaju_unfurl::VERSION.is_empty(),
        "VERSION const cannot be empty"
    );
    assert!(
        joaju_unfurl::VERSION.starts_with("0.") || joaju_unfurl::VERSION.starts_with("1."),
        "VERSION should start with SemVer major digit"
    );
}

#[test]
fn test_ci_workflow_kombinat_notification_and_no_codeberg() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        ci_yaml.contains("http://127.0.0.1:4040/api/cascade/dispatch"),
        "CI workflow must notify Kombinat cascade daemon on release"
    );
    assert!(
        ci_yaml.contains("http://172.17.0.1:4040/api/cascade/dispatch"),
        "CI workflow must include docker bridge fallback for Kombinat"
    );
    assert!(
        !ci_yaml.contains("codeberg.org/api/v1/repos"),
        "CI workflow must not contain legacy Codeberg dispatch"
    );
}

#[test]
fn test_ci_workflow_no_jq_and_deduplicated_registry() {
    let ci_yaml = std::fs::read_to_string(".forgejo/workflows/ci.yml").expect("ci.yml must exist");
    assert!(
        !ci_yaml.contains("jq "),
        "CI workflow must not depend on jq"
    );
    assert!(
        ci_yaml.contains("python3 -c"),
        "CI workflow must extract version via native python"
    );
    assert!(
        !ci_yaml.contains("[registries.gambi]"),
        "CI workflow must not declare duplicate gambi registry"
    );
    assert!(
        !ci_yaml.contains("Sovereign"),
        "CI workflow must purge imperialist terminology"
    );
    assert!(
        ci_yaml.contains("cargo publish --registry lumen"),
        "CI workflow must publish to registry lumen"
    );
    assert!(
        ci_yaml.contains("Publish Canonical Crate"),
        "CI workflow step name must be Canonical"
    );
}
