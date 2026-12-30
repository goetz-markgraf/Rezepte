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

fn run_deployment(base_path: &str, pi_docker: &str) -> (Output, String, String) {
    let temp_dir = tempfile::tempdir().unwrap();
    let docker_log = temp_dir.path().join("docker.log");
    let ssh_log = temp_dir.path().join("ssh.log");
    let fake_docker = temp_dir.path().join("docker");
    let fake_sudo = temp_dir.path().join("sudo");
    let fake_ssh = temp_dir.path().join("ssh");

    write_executable(
        &fake_docker,
        r#"#!/bin/sh
{
    printf 'CALL'
    for argument in "$@"; do
        printf '\t%s' "$argument"
    done
    printf '\n'
} >> "$DOCKER_LOG"
case "${1:-}" in
    save) printf 'fake image\n' ;;
    load) cat >/dev/null ;;
esac
"#,
    );
    write_executable(
        &fake_sudo,
        r#"#!/bin/sh
{
    printf 'SUDO'
    for argument in "$@"; do
        printf '\t%s' "$argument"
    done
    printf '\n'
} >> "$DOCKER_LOG"
exec "$@"
"#,
    );
    write_executable(
        &fake_ssh,
        r#"#!/bin/bash
set -u
target="$1"
shift
command="$*"
printf 'SSH\t%s\t%s\n' "$target" "$command" >> "$SSH_LOG"
sh -c "$command"
"#,
    );

    let path = format!(
        "{}:{}",
        temp_dir.path().display(),
        std::env::var("PATH").unwrap()
    );
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("pi/deploy_to_pi.sh");
    let output = Command::new(script)
        .env("PATH", path)
        .env("DOCKER_LOG", &docker_log)
        .env("SSH_LOG", &ssh_log)
        .env("IMAGE_NAME", "rezepte:test")
        .env("PI_SSH_TARGET", "test@pi")
        .env("PI_USER", "test")
        .env("PI_DATA_DIR", temp_dir.path().join("data"))
        .env("CONTAINER_NAME", "rezepte-test")
        .env("PI_DOCKER", pi_docker)
        .env("APP_BASE_PATH", base_path)
        .output()
        .unwrap();
    let docker_calls = fs::read_to_string(docker_log).unwrap_or_default();
    let ssh_calls = fs::read_to_string(ssh_log).unwrap_or_default();
    (output, docker_calls, ssh_calls)
}

#[test]
fn deploy_to_pi_preserves_literal_base_path_arguments_over_ssh() {
    for base_path in [
        "",
        "/rezepte",
        "/rezepte&archiv",
        "/rezepte&archiv's",
        "/rezepte+(neu)",
        "/rezepte;archiv",
        "/rezepte$archiv",
    ] {
        // Given: Ein lokal vorhandener Image-Stand und ein von der App akzeptierter Basispfad
        // When: Das Deployment seine SSH-Kommandos wie die Remote-Shell ausfuehrt
        let (output, docker_calls, ssh_calls) = run_deployment(base_path, "docker");

        // Then: Der Containerstart erfolgreich ist und der Basispfad ein Argument bleibt
        assert!(
            output.status.success(),
            "Deployment für {base_path:?} fehlgeschlagen\nstdout: {}\nstderr: {}\nSSH:\n{ssh_calls}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        let run_calls: Vec<_> = docker_calls
            .lines()
            .filter(|line| line.starts_with("CALL\trun\t"))
            .collect();
        assert_eq!(run_calls.len(), 1, "Docker-Log:\n{docker_calls}");
        let expected = format!("APP_BASE_PATH={base_path}");
        assert!(
            run_calls[0]
                .split('\t')
                .any(|argument| argument == expected),
            "{expected:?} fehlt als eigenes Argument\nDocker:\n{docker_calls}\nSSH:\n{ssh_calls}"
        );
    }
}

#[test]
fn deploy_to_pi_supports_the_documented_docker_command_prefix() {
    // Given: Die dokumentierte Konfiguration PI_DOCKER='sudo docker'
    // When: Das Deployment mit diesem Befehlspräfix ausgeführt wird
    let (output, docker_calls, ssh_calls) = run_deployment("/rezepte", "sudo docker");

    // Then: sudo führt load und run mit Docker aus, statt als Teil eines Dateinamens zu scheitern
    assert!(
        output.status.success(),
        "Deployment mit sudo docker fehlgeschlagen\nstdout: {}\nstderr: {}\nSSH:\n{ssh_calls}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        docker_calls
            .lines()
            .any(|line| line.starts_with("SUDO\tdocker\tload")),
        "Docker-Log:\n{docker_calls}"
    );
    assert!(
        docker_calls
            .lines()
            .any(|line| line.starts_with("SUDO\tdocker\trun\t")),
        "Docker-Log:\n{docker_calls}"
    );
}
