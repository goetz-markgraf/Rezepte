use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn write_executable(path: &Path, content: &str) {
    fs::write(path, content).unwrap();
    let mut permissions = fs::metadata(path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).unwrap();
}

fn run_update(app_base_path: Option<&str>) -> (Output, String, String) {
    let temp_dir = tempfile::tempdir().unwrap();
    let script = temp_dir.path().join("update_pi.sh");
    let calls_file = temp_dir.path().join("calls");
    let base_path_file = temp_dir.path().join("base-path");

    let original_script = Path::new(env!("CARGO_MANIFEST_DIR")).join("pi/update_pi.sh");
    write_executable(&script, &fs::read_to_string(original_script).unwrap());
    write_executable(
        &temp_dir.path().join("build.sh"),
        r#"#!/bin/sh
printf 'build\n' >> "$CALL_LOG"
"#,
    );
    write_executable(
        &temp_dir.path().join("deploy_to_pi.sh"),
        r#"#!/bin/sh
printf 'deploy\n' >> "$CALL_LOG"
if [ "${APP_BASE_PATH+x}" = x ]; then
    printf 'set:%s' "$APP_BASE_PATH" > "$BASE_PATH_LOG"
else
    printf 'unset' > "$BASE_PATH_LOG"
fi
"#,
    );

    let mut command = Command::new(script);
    command
        .env("CALL_LOG", &calls_file)
        .env("BASE_PATH_LOG", &base_path_file)
        .env_remove("APP_BASE_PATH");
    if let Some(value) = app_base_path {
        command.env("APP_BASE_PATH", value);
    }

    let output = command.output().unwrap();
    let calls = fs::read_to_string(calls_file).unwrap();
    let base_path = fs::read_to_string(base_path_file).unwrap();
    (output, calls, base_path)
}

fn assert_successful_update(output: &Output, calls: &str) {
    assert!(
        output.status.success(),
        "Update fehlgeschlagen\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(calls, "build\ndeploy\n");
}

#[test]
fn update_pi_defaults_to_rezepte_when_base_path_is_unset() {
    // Given: APP_BASE_PATH ist nicht gesetzt
    // When: Das Update gebaut und deployed wird
    let (output, calls, base_path) = run_update(None);

    // Then: Das Deployment erhält den Standard /rezepte
    assert_successful_update(&output, &calls);
    assert_eq!(base_path, "set:/rezepte");
}

#[test]
fn update_pi_preserves_an_explicitly_empty_base_path() {
    // Given: APP_BASE_PATH ist ausdrücklich leer gesetzt
    // When: Das Update gebaut und deployed wird
    let (output, calls, base_path) = run_update(Some(""));

    // Then: Der Root-Betrieb bleibt erhalten
    assert_successful_update(&output, &calls);
    assert_eq!(base_path, "set:");
}

#[test]
fn update_pi_preserves_a_custom_base_path() {
    // Given: Ein individueller Basispfad ist gesetzt
    // When: Das Update gebaut und deployed wird
    let (output, calls, base_path) = run_update(Some("/apps/rezepte"));

    // Then: Der individuelle Wert wird unverändert übergeben
    assert_successful_update(&output, &calls);
    assert_eq!(base_path, "set:/apps/rezepte");
}
