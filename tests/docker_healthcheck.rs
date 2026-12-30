use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn healthcheck_url(app_base_path: &str) -> String {
    let temp_dir = tempfile::tempdir().unwrap();
    let fake_curl = temp_dir.path().join("curl");
    let arguments_file = temp_dir.path().join("curl-arguments");
    fs::write(
        &fake_curl,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$CURL_ARGS_FILE\"\n",
    )
    .unwrap();
    let mut permissions = fs::metadata(&fake_curl).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&fake_curl, permissions).unwrap();

    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/healthcheck.sh");
    let path = format!(
        "{}:{}",
        temp_dir.path().display(),
        std::env::var("PATH").unwrap()
    );
    let output = Command::new(script)
        .env("APP_BASE_PATH", app_base_path)
        .env("PATH", path)
        .env("CURL_ARGS_FILE", &arguments_file)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Healthcheck für {app_base_path:?} fehlgeschlagen: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    fs::read_to_string(arguments_file)
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .to_string()
}

#[test]
fn docker_healthcheck_uses_the_same_normalized_base_path_as_the_app() {
    let cases = [
        ("", "http://127.0.0.1:8080/health"),
        ("/", "http://127.0.0.1:8080/health"),
        ("rezepte", "http://127.0.0.1:8080/rezepte/health"),
        ("/rezepte/", "http://127.0.0.1:8080/rezepte/health"),
        (
            " /apps/rezepte/ ",
            "http://127.0.0.1:8080/apps/rezepte/health",
        ),
        (" / ", "http://127.0.0.1:8080/health"),
    ];

    for (configured_path, expected_url) in cases {
        // Given: Ein von der Anwendung akzeptierter konfigurierter Basispfad

        // When: Der Docker-Healthcheck ausgeführt wird
        let actual_url = healthcheck_url(configured_path);

        // Then: Er ruft dieselbe normalisierte Health-URL wie die Anwendung auf
        assert_eq!(
            actual_url, expected_url,
            "APP_BASE_PATH={configured_path:?}"
        );
    }
}
