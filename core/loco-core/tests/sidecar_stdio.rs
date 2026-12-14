use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const SIDECAR_RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);
const SIDECAR_EXIT_TIMEOUT: Duration = Duration::from_secs(10);
const SIDECAR_CLEANUP_TIMEOUT: Duration = Duration::from_secs(5);

struct ManagedSidecar {
    child: Child,
    stderr_reader: Option<JoinHandle<Vec<u8>>>,
}

trait ManagedChildProcess {
    fn try_wait_status(&mut self) -> io::Result<Option<ExitStatus>>;
    fn kill_process(&mut self) -> io::Result<()>;
}

impl ManagedChildProcess for Child {
    fn try_wait_status(&mut self) -> io::Result<Option<ExitStatus>> {
        self.try_wait()
    }

    fn kill_process(&mut self) -> io::Result<()> {
        self.kill()
    }
}

fn kill_and_reap_bounded<P: ManagedChildProcess>(
    child: &mut P,
    label: &str,
) -> Result<ExitStatus, String> {
    let initial_status_error = match child.try_wait_status() {
        Ok(Some(status)) => return Ok(status),
        Ok(None) => None,
        Err(error) => Some(error.to_string()),
    };

    if let Err(kill_error) = child.kill_process() {
        // The process may have exited between status inspection and kill.
        return match child.try_wait_status() {
            Ok(Some(status)) => Err(format!(
                "failed sending kill to {label}: {kill_error}; process exited during cleanup with {status:?}; initial status error: {}",
                initial_status_error.as_deref().unwrap_or("none")
            )),
            Ok(None) => Err(format!(
                "failed sending kill to {label}: {kill_error}; process is still running; initial status error: {}", initial_status_error.as_deref().unwrap_or("none")
            )),
            Err(status_error) => Err(format!(
                "failed sending kill to {label}: {kill_error}; status recheck also failed: {status_error}; initial status error: {}", initial_status_error.as_deref().unwrap_or("none")
            )),
        };
    }

    let reap_result = poll_until_reaped(
        || child.try_wait_status(),
        Instant::now() + SIDECAR_CLEANUP_TIMEOUT,
        label,
    );

    match initial_status_error {
        Some(status_error) => Err(format!(
            "initial status inspection failed for {label}: {status_error}; kill was attempted; bounded reap result: {reap_result:?}"
        )),
        None => reap_result,
    }
}

fn poll_until_reaped<F>(
    mut try_wait: F,
    deadline: Instant,
    label: &str,
) -> Result<ExitStatus, String>
where
    F: FnMut() -> io::Result<Option<ExitStatus>>,
{
    let mut last_status_error: Option<String> = None;
    loop {
        match try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {},
            Err(error) => last_status_error = Some(error.to_string()),
        }

        if Instant::now() >= deadline {
            return Err(match last_status_error {
                Some(error) => format!(
                    "{label} was not reaped before the cleanup deadline; last status inspection error: {error}"
                ),
                None => format!("{label} was not reaped before the cleanup deadline"),
            });
        }

        thread::sleep(Duration::from_millis(10));
    }
}

impl Drop for ManagedSidecar {
    fn drop(&mut self) {
        match self.child.try_wait() {
            Ok(Some(_)) => {}
            Ok(None) => {
                if let Err(error) = kill_and_reap_bounded(&mut self.child, "managed sidecar during drop") {
                    eprintln!("best-effort sidecar cleanup failed: {error}");
                }
            }
            Err(error) => {
                eprintln!("could not inspect managed sidecar during drop: {error}");
                if let Err(cleanup_error) = kill_and_reap_bounded(&mut self.child, "managed sidecar during drop") {
                    eprintln!("best-effort sidecar cleanup failed: {cleanup_error}");
                }
            }
        }
    }
}

fn spawn_managed_sidecar() -> (ManagedSidecar, Receiver<String>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn v2.1 sidecar");

    let stdout = child.stdout.take().expect("sidecar stdout is piped");
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if sender.send(line).is_err() {
                        break;
                    }
                }
            }
        }
    });

    let mut stderr = child.stderr.take().expect("sidecar stderr is piped");
    let stderr_reader = thread::spawn(move || {
        let mut output = Vec::new();
        let _ = stderr.read_to_end(&mut output);
        output
    });

    (
        ManagedSidecar {
            child,
            stderr_reader: Some(stderr_reader),
        },
        receiver,
    )
}

fn read_sidecar_line(receiver: &Receiver<String>, line: &mut String) {
    *line = receiver
        .recv_timeout(SIDECAR_RESPONSE_TIMEOUT)
        .expect("sidecar response timed out or stdout closed");
}

fn wait_for_sidecar_exit(sidecar: &mut ManagedSidecar, label: &str) {
    let deadline = Instant::now() + SIDECAR_EXIT_TIMEOUT;
    let status = loop {
        match sidecar.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(10));
            }
            Ok(None) => {
                let cleanup = kill_and_reap_bounded(&mut sidecar.child, label);
                panic!(
                    "{label} did not exit within {SIDECAR_EXIT_TIMEOUT:?}; bounded kill/reap result: {cleanup:?}"
                );
            }
            Err(error) => panic!("failed waiting for {label}: {error}"),
        }
    };

    let stderr = sidecar
        .stderr_reader
        .take()
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    assert!(
        status.success(),
        "{label} exited unsuccessfully; stderr: {}",
        String::from_utf8_lossy(&stderr)
    );
}

#[test]
fn bounded_reap_reports_timeout_when_child_never_exits() {
    let result = poll_until_reaped(
        || Ok(None),
        Instant::now(),
        "synthetic sidecar",
    );

    let error = result.expect_err("a child that never exits must hit the deadline");
    assert!(
        error.contains("synthetic sidecar was not reaped before the cleanup deadline"),
        "unexpected cleanup error: {error}"
    );
}

#[test]
fn bounded_reap_retries_status_errors_until_deadline() {
    let mut attempts = 0usize;
    let result = poll_until_reaped(
        || {
            attempts += 1;
            Err(io::Error::new(io::ErrorKind::Other, "synthetic transient status failure"))
        },
        Instant::now() + Duration::from_millis(35),
        "synthetic sidecar",
    );

    let error = result.expect_err("persistent status errors must not be mistaken for a reap");
    assert!(attempts > 1, "status inspection must be retried within the bounded window");
    assert!(error.contains("synthetic transient status failure"));
    assert!(error.contains("cleanup deadline"));
}

#[test]
fn bounded_kill_attempts_termination_when_initial_status_check_fails() {
    struct StatusFailureChild {
        kill_attempted: bool,
    }

    impl ManagedChildProcess for StatusFailureChild {
        fn try_wait_status(&mut self) -> io::Result<Option<ExitStatus>> {
            Err(io::Error::new(io::ErrorKind::Other, "synthetic status inspection failure"))
        }

        fn kill_process(&mut self) -> io::Result<()> {
            self.kill_attempted = true;
            Err(io::Error::new(io::ErrorKind::Other, "synthetic kill failure"))
        }
    }

    let mut child = StatusFailureChild { kill_attempted: false };
    let error = kill_and_reap_bounded(&mut child, "synthetic sidecar")
        .expect_err("status and kill failures must be reported");
    assert!(child.kill_attempted, "kill must be attempted after status inspection fails");
    assert!(error.contains("synthetic status inspection failure"));
    assert!(error.contains("synthetic kill failure"));
}

#[test]
fn bounded_kill_and_reap_terminates_a_live_sidecar() {
    let (mut sidecar, stdout) = spawn_managed_sidecar();

    let status = kill_and_reap_bounded(&mut sidecar.child, "test sidecar")
        .expect("live sidecar must be killed and reaped within the cleanup deadline");
    assert!(!status.success(), "forced termination should not be a clean shutdown");

    drop(stdout);
    if let Some(reader) = sidecar.stderr_reader.take() {
        let _ = reader.join();
    }
}

fn run_with_input(input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn sidecar");
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn hello(id: &str) -> Value {
    json!({
        "protocolVersion":"1.0",
        "messageType":"hello",
        "requestId":id,
        "client":{"name":"loco-vscode-extension","version":"0.1.0"}
    })
}

fn proposal() -> Value {
    json!({
        "contractVersion":"1.0",
        "proposalId":"p-1",
        "taskId":"t-1",
        "createdAt":"2026-11-24T00:00:00Z",
        "action":{"type":"read_file","path":"README.md","maxBytes":1024}
    })
}

fn line(value: &Value, out: &mut Vec<u8>) {
    out.extend(serde_json::to_vec(value).unwrap());
    out.push(b'\n');
}

#[test]
fn handshake_evaluate_and_shutdown_are_correlated() {
    let mut input = Vec::new();
    line(&hello("boot-1"), &mut input);
    line(&json!({
        "protocolVersion":"1.0","messageType":"evaluate","requestId":"eval-1","proposal":proposal()
    }), &mut input);
    line(&json!({"protocolVersion":"1.0","messageType":"shutdown","requestId":"stop-1"}), &mut input);
    let output = run_with_input(&input);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 3);
    assert_eq!(messages[0]["messageType"], "hello");
    assert_eq!(messages[0]["requestId"], "boot-1");
    let capabilities = messages[0]["server"]["capabilities"].as_array().unwrap();
    assert!(capabilities.iter().any(|value| value == "proposal_evaluation"));
    #[cfg(target_os = "macos")]
    {
        assert!(capabilities.iter().any(|value| value == "macos_fcntl_getpath_nofirmlink"));
        assert!(capabilities.iter().any(|value| value == "macos_attr_cmnex_nofirmlinkpath"));
    }
    #[cfg(not(target_os = "macos"))]
    {
        assert!(!capabilities.iter().any(|value| value == "macos_fcntl_getpath_nofirmlink"));
        assert!(!capabilities.iter().any(|value| value == "macos_attr_cmnex_nofirmlinkpath"));
    }
    assert_eq!(messages[1]["messageType"], "decision");
    assert_eq!(messages[1]["requestId"], "eval-1");
    assert_eq!(messages[1]["decision"]["proposalId"], "p-1");
    assert_eq!(messages[2]["messageType"], "shutdown");
    assert_eq!(messages[2]["requestId"], "stop-1");
}

#[test]
fn evaluation_before_handshake_fails_closed() {
    let mut input = Vec::new();
    line(&json!({
        "protocolVersion":"1.0","messageType":"evaluate","requestId":"eval-1","proposal":proposal()
    }), &mut input);
    let output = run_with_input(&input);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn unknown_proposal_fields_are_rejected() {
    let mut p = proposal();
    p["untrusted"] = json!(true);
    let mut input = Vec::new();
    line(&hello("boot-1"), &mut input);
    line(&json!({"protocolVersion":"1.0","messageType":"evaluate","requestId":"eval-1","proposal":p}), &mut input);
    let output = run_with_input(&input);
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 1, "only the handshake may be emitted");
}

#[test]
fn duplicate_request_ids_fail_closed() {
    let mut input = Vec::new();
    line(&hello("same-id"), &mut input);
    line(&json!({"protocolVersion":"1.0","messageType":"shutdown","requestId":"same-id"}), &mut input);
    let output = run_with_input(&input);
    assert!(!output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap().lines().count(), 1);
}

#[test]
fn oversized_frame_is_rejected_before_json_parsing() {
    const LIMIT: usize = 12 * 1024 * 1024;
    let input = vec![b'x'; LIMIT + 1];
    let output = run_with_input(&input);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}


fn hello_v2(id: &str) -> Value {
    json!({
        "protocolVersion":"2.0",
        "messageType":"hello",
        "requestId":id,
        "client":{"name":"loco-vscode-extension","version":"0.1.0"}
    })
}

#[test]
fn protocol_v2_register_capture_revoke_and_shutdown_are_correlated() {
    // Keep the fixture under the checked-out workspace: platform adapters
    // intentionally reject roots reached through system-temp symlink aliases.
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::create_dir(root.path().join("src")).unwrap();
    std::fs::write(root.path().join("src/main.rs"), b"v2-native-capture").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());

    writeln!(stdin, "{}", hello_v2("v2-boot")).unwrap();
    let mut line = String::new();
    stdout.read_line(&mut line).unwrap();
    let hello: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(hello["messageType"], "hello");
    line.clear();

    let register = json!({
        "protocolVersion":"2.0", "messageType":"registerWorkspace",
        "requestId":"v2-register", "selectedRoot":root.path().to_string_lossy().to_string(),
        "displayName":"test workspace"
    });
    writeln!(stdin, "{}", register).unwrap();
    stdout.read_line(&mut line).unwrap();
    let registered: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(registered["messageType"], "workspaceRegistered", "registration response: {registered}");
    let handle = registered["workspaceHandle"].as_str().unwrap().to_string();
    assert_eq!(handle.len(), 64);
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.0", "messageType":"captureWorkspaceFile",
        "requestId":"v2-capture", "workspaceHandle":handle,
        "relativePath":"src/main.rs", "maxBytes":1024
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let captured: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(captured["messageType"], "workspaceFileCaptured");
    assert_eq!(captured["captured"], true);
    assert_eq!(captured["byteLength"], 17);
    assert!(captured.get("bytes").is_none());
    assert!(captured.get("snapshotDigest").is_none());
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.0", "messageType":"revokeWorkspace",
        "requestId":"v2-revoke", "workspaceHandle":handle
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let revoked: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(revoked["messageType"], "workspaceRevoked");
    assert_eq!(revoked["revoked"], true);
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.0", "messageType":"captureWorkspaceFile",
        "requestId":"v2-capture-after-revoke", "workspaceHandle":handle,
        "relativePath":"src/main.rs", "maxBytes":1024
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let denied: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(denied["messageType"], "error");
    assert_eq!(denied["error"]["code"], "CAPTURE_DENIED");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.0", "messageType":"shutdown", "requestId":"v2-stop"
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let stopped: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(stopped["messageType"], "shutdown");
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn protocol_v2_rejects_cross_version_messages_and_pre_handshake_operations() {
    let mut input = Vec::new();
    line(&json!({
        "protocolVersion":"2.0",
        "messageType":"registerWorkspace",
        "requestId":"before-hello",
        "selectedRoot":"/tmp",
    }), &mut input);
    let output = run_with_input(&input);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn protocol_v2_handshake_advertises_only_implemented_read_only_capabilities() {
    let mut input = Vec::new();
    line(&hello_v2("v2-boot"), &mut input);
    line(&json!({"protocolVersion":"2.0","messageType":"shutdown","requestId":"v2-stop"}), &mut input);
    let output = run_with_input(&input);
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages[0]["protocolVersion"], "2.0");
    assert_eq!(messages[0]["messageType"], "hello");
    let capabilities = messages[0]["server"]["capabilities"].as_array().unwrap();
    assert!(capabilities.iter().any(|value| value == "workspace_registration"));
    assert!(capabilities.iter().any(|value| value == "workspace_capture"));
    assert!(capabilities.iter().any(|value| value == "workspace_revocation"));
    assert_eq!(messages[1]["messageType"], "shutdown");
}


fn hello_v21(id: &str) -> Value {
    json!({
        "protocolVersion":"2.1",
        "messageType":"hello",
        "requestId":id,
        "supportedProtocolVersions":["2.0","2.1"],
        "client":{"name":"loco-vscode-extension","version":"0.1.0"}
    })
}

#[test]
fn protocol_v21_issues_consumes_and_rejects_replay_of_registration_bound_challenge() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::create_dir(root.path().join("src")).unwrap();
    std::fs::write(root.path().join("src/main.rs"), b"approval-binding-v21").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2.1 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();

    writeln!(stdin, "{}", hello_v21("v21-hello")).unwrap();
    stdout.read_line(&mut line).unwrap();
    let hello: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(hello["protocolVersion"], "2.1");
    assert_eq!(hello["negotiatedProtocolVersion"], "2.1");
    assert!(hello["server"]["capabilities"].as_array().unwrap().iter().any(|v| v == "approval_binding_challenge"));
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":"v21-register",
        "selectedRoot":root.path().to_string_lossy().to_string()
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let registered: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(registered["messageType"], "workspaceRegistered");
    let handle = registered["workspaceHandle"].as_str().unwrap().to_string();
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"captureWorkspaceFile","requestId":"v21-capture",
        "workspaceHandle":handle,"relativePath":"src/main.rs","maxBytes":1024
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let captured: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(captured["messageType"], "workspaceFileCaptured");
    assert_eq!(captured["captured"], true);
    assert!(captured.get("snapshotDigest").is_none());
    line.clear();

    let action = json!({"type":"read_file","path":"src/main.rs","maxBytes":1024});
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"v21-issue",
        "workspaceHandle":handle,"action":action,"ttlSeconds":60
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let issued: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(issued["messageType"], "bindingChallengeIssued");
    assert_eq!(issued["actionDigest"].as_str().unwrap().len(), 64);
    assert_eq!(issued["snapshotDigest"].as_str().unwrap().len(), 64);
    let challenge_id = issued["challengeId"].as_str().unwrap().to_string();
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"v21-consume",
        "workspaceHandle":handle,"challengeId":challenge_id,"action":action
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let consumed: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(consumed["messageType"], "bindingVerified");
    assert_eq!(consumed["bindingVerified"], true);
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"v21-replay",
        "workspaceHandle":handle,"challengeId":challenge_id,"action":action
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let replay: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(replay["messageType"], "error");
    assert_eq!(replay["protocolVersion"], "2.1");
    assert_eq!(replay["error"]["code"], "BINDING_CHALLENGE_EXPIRED_OR_CONSUMED");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"shutdown","requestId":"v21-stop"
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "shutdown");
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn protocol_v21_revocation_invalidates_challenges_and_commands_are_rejected() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::write(root.path().join("README.md"), b"revoke-me").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2.1 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();

    writeln!(stdin, "{}", hello_v21("revoke-hello")).unwrap();
    stdout.read_line(&mut line).unwrap();
    line.clear();
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":"revoke-register",
        "selectedRoot":root.path().to_string_lossy().to_string()
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let handle = serde_json::from_str::<Value>(&line).unwrap()["workspaceHandle"].as_str().unwrap().to_string();
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"revoke-issue",
        "workspaceHandle":handle,"action":{"type":"read_file","path":"README.md","maxBytes":1024},"ttlSeconds":60
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let challenge = serde_json::from_str::<Value>(&line).unwrap()["challengeId"].as_str().unwrap().to_string();
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"revokeWorkspace","requestId":"revoke-workspace",
        "workspaceHandle":handle
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "workspaceRevoked");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"revoke-consume",
        "workspaceHandle":handle,"challengeId":challenge,
        "action":{"type":"read_file","path":"README.md","maxBytes":1024}
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let denied = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(denied["messageType"], "error");
    assert_eq!(denied["protocolVersion"], "2.1");
    assert_eq!(denied["error"]["code"], "BINDING_CHALLENGE_EXPIRED_OR_CONSUMED");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"reject-command",
        "workspaceHandle":handle,"action":{"type":"run_command","executable":"echo","args":["unsafe"]},"ttlSeconds":60
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let unsupported = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(unsupported["messageType"], "error");
    assert_eq!(unsupported["protocolVersion"], "2.1");
    assert_eq!(unsupported["error"]["code"], "UNSUPPORTED_ACTION");
    line.clear();

    writeln!(stdin, "{}", json!({"protocolVersion":"2.1","messageType":"shutdown","requestId":"revoke-stop"})).unwrap();
    stdout.read_line(&mut line).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn protocol_v21_re_registration_does_not_rebind_old_challenge_to_new_workspace_handle() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::write(root.path().join("README.md"), b"same-root-new-registration").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2.1 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();

    writeln!(stdin, "{}", hello_v21("replace-hello")).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "hello");
    line.clear();

    let register = |id: &str| json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":id,
        "selectedRoot":root.path().to_string_lossy().to_string()
    });
    writeln!(stdin, "{}", register("replace-register-old")).unwrap();
    stdout.read_line(&mut line).unwrap();
    let old_handle = serde_json::from_str::<Value>(&line).unwrap()["workspaceHandle"].as_str().unwrap().to_string();
    line.clear();

    let action = json!({"type":"read_file","path":"README.md","maxBytes":1024});
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"replace-issue-old",
        "workspaceHandle":old_handle,"action":action,"ttlSeconds":60
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let old_challenge = serde_json::from_str::<Value>(&line).unwrap()["challengeId"].as_str().unwrap().to_string();
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"revokeWorkspace","requestId":"replace-revoke-old",
        "workspaceHandle":old_handle
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "workspaceRevoked");
    line.clear();

    writeln!(stdin, "{}", register("replace-register-new")).unwrap();
    stdout.read_line(&mut line).unwrap();
    let new_handle = serde_json::from_str::<Value>(&line).unwrap()["workspaceHandle"].as_str().unwrap().to_string();
    assert_ne!(old_handle, new_handle);
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"replace-consume-old-on-new",
        "workspaceHandle":new_handle,"challengeId":old_challenge,"action":action
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let denied = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(denied["messageType"], "error");
    assert_eq!(denied["error"]["code"], "BINDING_CHALLENGE_EXPIRED_OR_CONSUMED");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"captureWorkspaceFile","requestId":"replace-capture-old",
        "workspaceHandle":old_handle,"relativePath":"README.md","maxBytes":1024
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let old_handle_capture = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(old_handle_capture["messageType"], "error");
    assert_eq!(old_handle_capture["protocolVersion"], "2.1");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"captureWorkspaceFile","requestId":"replace-capture-new",
        "workspaceHandle":new_handle,"relativePath":"README.md","maxBytes":1024
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "workspaceFileCaptured");
    line.clear();

    writeln!(stdin, "{}", json!({"protocolVersion":"2.1","messageType":"shutdown","requestId":"replace-stop"})).unwrap();
    stdout.read_line(&mut line).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn protocol_v21_stale_capture_rejects_without_consuming_challenge() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let target = root.path().join("README.md");
    std::fs::write(&target, b"original-captured-content").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2.1 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();

    writeln!(stdin, "{}", hello_v21("stale-hello")).unwrap();
    stdout.read_line(&mut line).unwrap();
    line.clear();
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":"stale-register",
        "selectedRoot":root.path().to_string_lossy().to_string()
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let handle = serde_json::from_str::<Value>(&line).unwrap()["workspaceHandle"].as_str().unwrap().to_string();
    line.clear();

    let action = json!({"type":"read_file","path":"README.md","maxBytes":1024});
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"stale-issue",
        "workspaceHandle":handle,"action":action,"ttlSeconds":60
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let challenge = serde_json::from_str::<Value>(&line).unwrap()["challengeId"].as_str().unwrap().to_string();
    line.clear();

    std::fs::write(&target, b"changed-after-challenge").unwrap();
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"stale-consume",
        "workspaceHandle":handle,"challengeId":challenge,"action":action
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let stale = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(stale["messageType"], "error");
    assert_eq!(stale["protocolVersion"], "2.1");
    assert_eq!(stale["error"]["code"], "BINDING_MISMATCH");
    line.clear();

    // Restore the exact captured bytes. A failed stale check must not burn the
    // one-time challenge; the matching fresh capture can still consume it.
    std::fs::write(&target, b"original-captured-content").unwrap();
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"stale-retry",
        "workspaceHandle":handle,"challengeId":challenge,"action":action
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let retry = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(retry["messageType"], "bindingVerified");
    assert_eq!(retry["bindingVerified"], true);
    line.clear();

    writeln!(stdin, "{}", json!({"protocolVersion":"2.1","messageType":"shutdown","requestId":"stale-stop"})).unwrap();
    stdout.read_line(&mut line).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn protocol_v21_rejects_unknown_ipc_fields_and_exits_without_processing_request() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2.1 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();

    writeln!(stdin, "{}", hello_v21("malformed-hello")).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "hello");
    line.clear();

    // deny_unknown_fields on the wire DTO must reject caller-supplied snapshot
    // metadata rather than accepting an alternate source of binding authority.
    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"malformed-issue",
        "workspaceHandle":"a".repeat(64),
        "action":{"type":"read_file","path":"README.md","maxBytes":1024},
        "ttlSeconds":60,"snapshotDigest":"caller-controlled"
    })).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success(), "malformed IPC unexpectedly succeeded");
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid issueBindingChallenge message"));
}


#[test]
fn protocol_v21_unknown_message_type_is_session_fatal() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-unknown-hello"), &mut input);
    line(&json!({
        "protocolVersion":"2.1","messageType":"unsupportedOperation","requestId":"fatal-unknown"
    }), &mut input);

    let output = run_with_input(&input);
    assert!(!output.status.success(), "unknown message type must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "only the successful handshake may be emitted");
    assert_eq!(messages[0]["messageType"], "hello");
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown protocol v2.1 message type"));
}

#[test]
fn protocol_v21_malformed_json_is_session_fatal_without_correlated_response() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-json-hello"), &mut input);
    input.extend_from_slice(b"{not-json}\n");

    let output = run_with_input(&input);
    assert!(!output.status.success(), "malformed JSON must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "malformed input must not receive a protocol response");
    assert_eq!(messages[0]["requestId"], "fatal-json-hello");
    assert!(String::from_utf8_lossy(&output.stderr).contains("frame is not valid JSON"));
}

#[test]
fn protocol_v21_duplicate_request_id_is_session_fatal() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-duplicate-id"), &mut input);
    line(&json!({
        "protocolVersion":"2.1","messageType":"shutdown","requestId":"fatal-duplicate-id"
    }), &mut input);

    let output = run_with_input(&input);
    assert!(!output.status.success(), "duplicate request IDs must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "duplicate request must not receive a response");
    assert_eq!(messages[0]["messageType"], "hello");
}

#[test]
fn protocol_v21_shutdown_is_terminal_and_ignores_later_frames() {
    let mut input = Vec::new();
    line(&hello_v21("terminal-hello"), &mut input);
    line(&json!({
        "protocolVersion":"2.1","messageType":"shutdown","requestId":"terminal-shutdown"
    }), &mut input);
    line(&json!({
        "protocolVersion":"2.1","messageType":"evaluate","requestId":"after-shutdown",
        "proposal":{"contractVersion":"1.0","proposalId":"p-after-shutdown"}
    }), &mut input);

    let output = run_with_input(&input);
    assert!(output.status.success(), "graceful shutdown should succeed: {}", String::from_utf8_lossy(&output.stderr));
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 2, "no request may be processed after terminal shutdown");
    assert_eq!(messages[0]["messageType"], "hello");
    assert_eq!(messages[1]["messageType"], "shutdown");
    assert_eq!(messages[1]["requestId"], "terminal-shutdown");
}


#[test]
fn protocol_v21_rejects_duplicate_and_escaped_equivalent_keys_in_hello() {
    for frame in [
        br#"{"protocolVersion":"2.1","messageType":"hello","requestId":"hello-a","requestId":"hello-b","client":{"name":"loco-vscode-extension","version":"0.1.0"}}"#.as_slice(),
        br#"{"protocolVersion":"2.1","messageType":"hello","requestId":"hello-a","request\u0049d":"hello-b","client":{"name":"loco-vscode-extension","version":"0.1.0"}}"#.as_slice(),
        br#"{"protocolVersion":"2.1","messageType":"hello","requestId":"hello-a","client":{"name":"loco-vscode-extension","name":"attacker","version":"0.1.0"}}"#.as_slice(),
    ] {
        let output = run_with_input(&[frame, b"\n"].concat());
        assert!(!output.status.success(), "duplicate hello keys must terminate the process");
        assert!(output.stdout.is_empty(), "invalid hello must not receive a handshake response");
        assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate keys"));
    }
}

#[test]
fn protocol_v21_rejects_duplicate_followup_envelope_keys_before_dispatch() {
    let mut input = Vec::new();
    line(&hello_v21("raw-parser-hello"), &mut input);
    input.extend_from_slice(
        br#"{"protocolVersion":"2.1","messageType":"shutdown","requestId":"stop-a","requestId":"stop-b"}"#,
    );
    input.push(b'\n');

    let output = run_with_input(&input);
    assert!(!output.status.success(), "duplicate follow-up envelope must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "only the valid handshake may be emitted");
    assert_eq!(messages[0]["messageType"], "hello");
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate keys"));
}

#[test]
fn protocol_v21_rejects_duplicate_nested_action_keys_before_dto_construction() {
    let mut input = Vec::new();
    line(&hello_v21("raw-nested-hello"), &mut input);
    input.extend_from_slice(
        br#"{"protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"nested-duplicate","workspaceHandle":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","action":{"type":"read_file","path":"README.md","path":"other.md","maxBytes":1024},"ttlSeconds":60}"#,
    );
    input.push(b'\n');

    let output = run_with_input(&input);
    assert!(!output.status.success(), "duplicate nested action key must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "duplicate nested action must not produce an operational response");
    assert_eq!(messages[0]["messageType"], "hello");
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate keys"));
}

#[test]
fn protocol_v21_rejects_key_dense_frame_before_dto_deserialization() {
    let mut hello = String::from(
        r#"{"protocolVersion":"2.1","messageType":"hello","requestId":"member-budget-hello","client":{"name":"loco-vscode-extension","version":"0.1.0","#
    );
    for index in 0..4097 {
        if index > 0 { hello.push(','); }
        hello.push_str(&format!("\"extra{index}\":0"));
    }
    hello.push_str("}}\n");

    let output = run_with_input(hello.as_bytes());
    assert!(!output.status.success(), "over-budget object must terminate before DTO validation");
    assert!(output.stdout.is_empty(), "over-budget hello must not receive a handshake response");
    assert!(String::from_utf8_lossy(&output.stderr).contains("JSON object member limit exceeded"));
}


#[test]
fn protocol_v21_eof_runs_registration_challenge_cleanup() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::write(root.path().join("README.md"), b"eof-cleanup").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_loco-authority"))
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().expect("spawn v2.1 sidecar");
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();

    writeln!(stdin, "{}", hello_v21("eof-hello")).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "hello");
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":"eof-register",
        "selectedRoot":root.path().to_string_lossy().to_string()
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    let registered = serde_json::from_str::<Value>(&line).unwrap();
    let handle = registered["workspaceHandle"].as_str().unwrap().to_string();
    line.clear();

    writeln!(stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"eof-issue",
        "workspaceHandle":handle,
        "action":{"type":"read_file","path":"README.md","maxBytes":1024},
        "ttlSeconds":60
    })).unwrap();
    stdout.read_line(&mut line).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "bindingChallengeIssued");

    // Closing stdin exercises the EOF cleanup path without a shutdown message.
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}


#[test]
fn protocol_v21_rejects_previous_process_handle_after_restart_and_allows_fresh_registration_capture() {
    let root = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    std::fs::write(root.path().join("README.md"), b"restart-fresh").unwrap();

    // Every response and process exit is bounded. ManagedSidecar kills and
    // reaps a child if any assertion or I/O operation unwinds unexpectedly.
    let (mut first, first_stdout) = spawn_managed_sidecar();
    let mut first_stdin = first.child.stdin.take().unwrap();
    let mut line = String::new();

    writeln!(first_stdin, "{}", hello_v21("restart-a-hello")).unwrap();
    read_sidecar_line(&first_stdout, &mut line);
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "hello");
    line.clear();

    writeln!(first_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":"restart-a-register",
        "selectedRoot":root.path().to_string_lossy().to_string()
    })).unwrap();
    read_sidecar_line(&first_stdout, &mut line);
    let first_registration = serde_json::from_str::<Value>(&line).unwrap();
    let old_handle = first_registration["workspaceHandle"].as_str().unwrap().to_string();
    line.clear();

    writeln!(first_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"restart-a-issue",
        "workspaceHandle":old_handle,
        "action":{"type":"read_file","path":"README.md","maxBytes":1024},
        "ttlSeconds":60
    })).unwrap();
    read_sidecar_line(&first_stdout, &mut line);
    let first_challenge = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(first_challenge["messageType"], "bindingChallengeIssued");
    let old_challenge_id = first_challenge["challengeId"]
        .as_str()
        .expect("process A must return a challenge identifier")
        .to_owned();
    assert_eq!(old_challenge_id.len(), 64);

    drop(first_stdin);
    wait_for_sidecar_exit(&mut first, "first sidecar");

    // Process B has a new, empty WorkspaceRegistry. A handle from process A
    // must remain invalid even after process B registers the same root anew.
    let (mut second, second_stdout) = spawn_managed_sidecar();
    let mut second_stdin = second.child.stdin.take().unwrap();

    writeln!(second_stdin, "{}", hello_v21("restart-b-hello")).unwrap();
    line.clear();
    read_sidecar_line(&second_stdout, &mut line);
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap()["messageType"], "hello");
    line.clear();

    writeln!(second_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"registerWorkspace","requestId":"restart-b-register",
        "selectedRoot":root.path().to_string_lossy().to_string()
    })).unwrap();
    read_sidecar_line(&second_stdout, &mut line);
    let second_registration = serde_json::from_str::<Value>(&line).unwrap();
    let new_handle = second_registration["workspaceHandle"].as_str().unwrap().to_string();
    assert_ne!(old_handle, new_handle, "a new process must mint a new workspace handle");
    line.clear();

    // A fresh registration in process B must not make a challenge issued by
    // process A usable. The current process owns a fresh approval store and
    // rejects the old challenge even when the caller supplies B's valid handle.
    writeln!(second_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"consumeBindingChallenge","requestId":"restart-b-old-challenge",
        "workspaceHandle":new_handle,
        "challengeId":old_challenge_id,
        "action":{"type":"read_file","path":"README.md","maxBytes":1024}
    })).unwrap();
    read_sidecar_line(&second_stdout, &mut line);
    let stale_challenge = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(stale_challenge["messageType"], "error");
    assert_eq!(
        stale_challenge["error"]["code"],
        "BINDING_CHALLENGE_EXPIRED_OR_CONSUMED"
    );
    line.clear();

    writeln!(second_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"issueBindingChallenge","requestId":"restart-b-old-handle",
        "workspaceHandle":old_handle,
        "action":{"type":"read_file","path":"README.md","maxBytes":1024},
        "ttlSeconds":60
    })).unwrap();
    read_sidecar_line(&second_stdout, &mut line);
    let stale_response = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(stale_response["messageType"], "error");
    assert_eq!(stale_response["error"]["code"], "WORKSPACE_NOT_FOUND");
    line.clear();

    writeln!(second_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"captureWorkspaceFile","requestId":"restart-b-fresh-capture",
        "workspaceHandle":new_handle,"relativePath":"README.md","maxBytes":1024
    })).unwrap();
    read_sidecar_line(&second_stdout, &mut line);
    let capture = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(capture["messageType"], "workspaceFileCaptured");
    assert_eq!(capture["captured"], true);
    assert_eq!(capture["byteLength"], 13);
    line.clear();

    writeln!(second_stdin, "{}", json!({
        "protocolVersion":"2.1","messageType":"shutdown","requestId":"restart-b-shutdown"
    })).unwrap();
    read_sidecar_line(&second_stdout, &mut line);
    let shutdown = serde_json::from_str::<Value>(&line).unwrap();
    assert_eq!(shutdown["messageType"], "shutdown");
    assert_eq!(shutdown["accepted"], true);

    drop(second_stdin);
    wait_for_sidecar_exit(&mut second, "replacement sidecar");
}

#[test]
fn protocol_v21_invalid_utf8_is_session_fatal_without_correlated_response() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-utf8-hello"), &mut input);
    input.extend_from_slice(&[0xff, b'\n']);

    let output = run_with_input(&input);
    assert!(!output.status.success(), "invalid UTF-8 must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "invalid UTF-8 must not receive a correlated response");
    assert_eq!(messages[0]["requestId"], "fatal-utf8-hello");
    assert!(String::from_utf8_lossy(&output.stderr).contains("frame is not UTF-8"));
}


#[test]
fn protocol_v21_blank_frame_is_session_fatal_without_correlated_response() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-blank-hello"), &mut input);
    input.push(b'\n');

    let output = run_with_input(&input);
    assert!(!output.status.success(), "blank frames must terminate the session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "blank frame must not receive a protocol response");
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid stdio frame: blank frame"));
}


#[test]
fn protocol_v21_missing_frame_delimiter_is_session_fatal() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-delimiter-hello"), &mut input);
    input.extend_from_slice(
        br#"{"protocolVersion":"2.1","messageType":"shutdown","requestId":"missing-delimiter"}"#,
    );

    let output = run_with_input(&input);
    assert!(!output.status.success(), "a frame without its newline delimiter must fail");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "unterminated frame must not receive a protocol response");
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid stdio frame: invalid frame length"));
}


#[test]
fn protocol_v21_missing_request_id_is_session_fatal_before_handshake() {
    let input = br#"{"protocolVersion":"2.1","messageType":"hello","supportedProtocolVersions":["2.0","2.1"],"client":{"name":"loco-vscode-extension","version":"0.1.0"}}"#.to_vec();
    let mut input = input;
    input.push(b'\n');

    let output = run_with_input(&input);
    assert!(!output.status.success(), "a missing request ID must terminate the session");
    assert!(output.stdout.is_empty(), "an invalid hello must not receive a handshake response");
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid protocol v2.1 hello"));
}

#[test]
fn protocol_v21_invalid_request_id_is_session_fatal_before_handshake() {
    let mut input = Vec::new();
    line(&hello_v21("bad request id"), &mut input);

    let output = run_with_input(&input);
    assert!(!output.status.success(), "an invalid request ID must terminate the session");
    assert!(output.stdout.is_empty(), "an invalid hello must not receive a handshake response");
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsupported protocol v2.1 handshake"));
}

#[test]
fn protocol_v21_duplicate_hello_is_session_fatal() {
    let mut input = Vec::new();
    line(&hello_v21("fatal-first-hello"), &mut input);
    line(&hello_v21("fatal-second-hello"), &mut input);

    let output = run_with_input(&input);
    assert!(!output.status.success(), "a second hello must terminate the established session");
    let messages: Vec<Value> = String::from_utf8(output.stdout).unwrap().lines()
        .map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(messages.len(), 1, "duplicate hello must not receive a response");
    assert_eq!(messages[0]["requestId"], "fatal-first-hello");
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate or unexpected handshake"));
}
