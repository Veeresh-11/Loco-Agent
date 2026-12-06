//! Protocol v2 stdio handlers. Read-only workspace registration and capture
//! are exposed only through Rust-owned native adapters and process-local handles.

use loco_core::{
    authority_protocol_v2::{
        CaptureWorkspaceFileRequestV2, HelloRequestV2, RegisterWorkspaceRequestV2,
        RevokeWorkspaceRequestV2, AUTHORITY_PROTOCOL_V2,
    },
    authority_protocol_v2_session::{AuthorityProtocolV2Session, ProtocolV2SessionError},
    evaluate, ActionProposal, PolicyConfig,
};
use loco_core::{snapshot_payload::SnapshotCaptureRequest, workspace_registry::WorkspaceRegistry};
use serde::{
    de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor},
    Deserialize,
};
use serde_json::{json, Value};
use std::{
    cell::Cell,
    collections::HashSet,
    fmt,
    rc::Rc,
    io::{self, BufRead, Read, Write},
    path::Path,
};

const MAX_FRAME_BYTES: usize = 12 * 1024 * 1024;

const MAX_JSON_NESTING: usize = 128;
// Bound transient duplicate-key tracking independently of the 12 MiB frame cap.
const MAX_JSON_OBJECT_MEMBERS: usize = 4_096;
const MAX_JSON_TOTAL_MEMBERS: usize = 16_384;
const MAX_JSON_TOTAL_ARRAY_ELEMENTS: usize = 16_384;

/// Walk raw JSON before Value/DTO construction so duplicate members cannot be
/// silently overwritten by serde_json::Value.
struct DuplicateKeySeed {
    depth: usize,
    total_members: Rc<Cell<usize>>,
    total_array_elements: Rc<Cell<usize>>,
}

impl<'de> DeserializeSeed<'de> for DuplicateKeySeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        if self.depth > MAX_JSON_NESTING {
            return Err(de::Error::custom("JSON nesting limit exceeded"));
        }
        deserializer.deserialize_any(DuplicateKeyVisitor {
            depth: self.depth,
            total_members: self.total_members,
            total_array_elements: self.total_array_elements,
        })
    }
}

struct DuplicateKeyVisitor {
    depth: usize,
    total_members: Rc<Cell<usize>>,
    total_array_elements: Rc<Cell<usize>>,
}

impl<'de> Visitor<'de> for DuplicateKeyVisitor {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value without duplicate object keys")
    }

    fn visit_bool<E>(self, _value: bool) -> Result<(), E> { Ok(()) }
    fn visit_i64<E>(self, _value: i64) -> Result<(), E> { Ok(()) }
    fn visit_u64<E>(self, _value: u64) -> Result<(), E> { Ok(()) }
    fn visit_f64<E>(self, _value: f64) -> Result<(), E> { Ok(()) }
    fn visit_str<E>(self, _value: &str) -> Result<(), E> { Ok(()) }
    fn visit_string<E>(self, _value: String) -> Result<(), E> { Ok(()) }
    fn visit_unit<E>(self) -> Result<(), E> { Ok(()) }

    fn visit_seq<A>(self, mut sequence: A) -> Result<(), A::Error>
    where
        A: SeqAccess<'de>,
    {
        loop {
            let next = sequence.next_element_seed(DuplicateKeySeed {
                depth: self.depth + 1,
                total_members: Rc::clone(&self.total_members),
                total_array_elements: Rc::clone(&self.total_array_elements),
            })?;
            if next.is_none() {
                break;
            }
            let total = self.total_array_elements.get()
                .checked_add(1)
                .ok_or_else(|| de::Error::custom("total JSON array element limit exceeded"))?;
            if total > MAX_JSON_TOTAL_ARRAY_ELEMENTS {
                return Err(de::Error::custom("total JSON array element limit exceeded"));
            }
            self.total_array_elements.set(total);
        }
        Ok(())
    }

    fn visit_map<A>(self, mut object: A) -> Result<(), A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut keys = HashSet::new();
        let mut object_members = 0usize;
        while let Some(key) = object.next_key::<String>()? {
            object_members = object_members
                .checked_add(1)
                .ok_or_else(|| de::Error::custom("JSON object member limit exceeded"))?;
            if object_members > MAX_JSON_OBJECT_MEMBERS {
                return Err(de::Error::custom("JSON object member limit exceeded"));
            }
            let total = self.total_members.get()
                .checked_add(1)
                .ok_or_else(|| de::Error::custom("total JSON member limit exceeded"))?;
            if total > MAX_JSON_TOTAL_MEMBERS {
                return Err(de::Error::custom("total JSON member limit exceeded"));
            }
            self.total_members.set(total);
            if !keys.insert(key) {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
            object.next_value_seed(DuplicateKeySeed {
                depth: self.depth + 1,
                total_members: Rc::clone(&self.total_members),
                total_array_elements: Rc::clone(&self.total_array_elements),
            })?;
        }
        Ok(())
    }
}

/// Validate raw bytes first, then materialize the ordinary JSON value. Keys
/// are compared after JSON escape decoding, so equivalent spellings collide.
fn parse_frame_value(frame: &[u8]) -> Result<Value, String> {
    let text = std::str::from_utf8(frame).map_err(|_| "frame is not UTF-8".to_string())?;
    let mut deserializer = serde_json::Deserializer::from_str(text);
    DuplicateKeySeed {
        depth: 0,
        total_members: Rc::new(Cell::new(0)),
        total_array_elements: Rc::new(Cell::new(0)),
    }
        .deserialize(&mut deserializer)
        .map_err(|error| error.to_string())?;
    deserializer.end().map_err(|error| error.to_string())?;
    serde_json::from_str(text).map_err(|error| error.to_string())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ShutdownRequestV2 {
    protocol_version: String,
    message_type: String,
    request_id: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EvaluateRequestV2 {
    protocol_version: String,
    message_type: String,
    request_id: String,
    proposal: ActionProposal,
}

fn read_frame<R: BufRead>(reader: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut limited = reader.take((MAX_FRAME_BYTES + 1) as u64);
    let mut frame = Vec::with_capacity(4096);
    let count = limited.read_until(b'\n', &mut frame)?;
    if count == 0 {
        return Ok(None);
    }
    if count > MAX_FRAME_BYTES || frame.last() != Some(&b'\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid frame length"));
    }
    frame.pop();
    if frame.last() == Some(&b'\r') {
        frame.pop();
    }
    if frame.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "blank frame"));
    }
    Ok(Some(frame))
}

fn write_message<W: Write>(writer: &mut W, value: &Value) -> io::Result<()> {
    serde_json::to_writer(&mut *writer, value)?;
    writer.write_all(b"\n")?;
    writer.flush()
}

fn send_error<W: Write>(
    writer: &mut W,
    request_id: &str,
    code: &str,
    message: &str,
    retryable: bool,
) -> io::Result<()> {
    write_message(writer, &json!({
        "protocolVersion": AUTHORITY_PROTOCOL_V2,
        "messageType": "error",
        "requestId": request_id,
        "error": { "code": code, "message": message, "retryable": retryable }
    }))
}

fn random_workspace_identity() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|_| "workspace identity entropy unavailable".to_string())?;
    let mut output = String::with_capacity(64);
    for byte in bytes {
        use std::fmt::Write as _;
        write!(&mut output, "{byte:02x}").map_err(|_| "workspace identity encoding failed".to_string())?;
    }
    Ok(output)
}

fn request_id(value: &Value) -> Option<&str> {
    value.get("requestId").and_then(Value::as_str)
}

fn session_error(error: ProtocolV2SessionError) -> (&'static str, &'static str) {
    match error {
        ProtocolV2SessionError::InvalidRequestId => ("MALFORMED_MESSAGE", "Request identifier is invalid."),
        ProtocolV2SessionError::HandshakeRequired => ("HANDSHAKE_REQUIRED", "A valid handshake is required."),
        ProtocolV2SessionError::UnexpectedHandshake => ("MALFORMED_MESSAGE", "Unexpected handshake."),
        ProtocolV2SessionError::DuplicateRequestId => ("DUPLICATE_REQUEST_ID", "Request identifier was already used."),
        ProtocolV2SessionError::RequestLimitExceeded => ("REQUEST_LIMIT_EXCEEDED", "Process request limit reached."),
        ProtocolV2SessionError::SessionTerminated => ("MALFORMED_MESSAGE", "Protocol session is closed."),
    }
}

/// Handle the first v2 hello and all subsequent requests. The caller has already
/// consumed the first bounded frame; this function owns all remaining state.
pub fn run<R: BufRead, W: Write>(
    first_frame: Vec<u8>,
    reader: &mut R,
    writer: &mut W,
) -> Result<(), String> {
    let first_value = parse_frame_value(&first_frame)
        .map_err(|_| "frame is not valid JSON or contains duplicate keys".to_string())?;
    let hello: HelloRequestV2 = serde_json::from_value(first_value)
        .map_err(|_| "invalid protocol v2 hello".to_string())?;
    hello.validate().map_err(|_| "invalid protocol v2 hello".to_string())?;
    if hello.client.name != "loco-vscode-extension" {
        return Err("unsupported client metadata".into());
    }

    let mut session = AuthorityProtocolV2Session::new();
    session.accept_hello(&hello.request_id).map_err(|_| "invalid protocol v2 handshake state".to_string())?;
    let mut registry = WorkspaceRegistry::new();

    write_message(writer, &json!({
        "protocolVersion": AUTHORITY_PROTOCOL_V2,
        "messageType": "hello",
        "requestId": hello.request_id,
        "server": {
            "name": "loco-rust-authority",
            "version": env!("CARGO_PKG_VERSION"),
            "capabilities": [
                "proposal_evaluation",
                "workspace_registration",
                "workspace_capture",
                "workspace_revocation"
            ]
        }
    })).map_err(|e| e.to_string())?;

    loop {
        let frame = match read_frame(reader).map_err(|e| format!("invalid stdio frame: {e}"))? {
            Some(frame) => frame,
            None => return Ok(()), // EOF drops the registry and every retained root handle.
        };
        let value = parse_frame_value(&frame)
            .map_err(|_| "frame is not valid JSON or contains duplicate keys".to_string())?;
        let message_type = value.get("messageType").and_then(Value::as_str)
            .ok_or_else(|| "messageType is missing or invalid".to_string())?;
        let id = request_id(&value).unwrap_or("");

        match message_type {
            "registerWorkspace" => {
                let request: RegisterWorkspaceRequestV2 = serde_json::from_value(value)
                    .map_err(|_| "invalid registerWorkspace message".to_string())?;
                request.validate().map_err(|_| "invalid registerWorkspace message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| {
                    let (code, _) = session_error(e);
                    format!("{code}: invalid protocol session")
                })?;
                let workspace_id = random_workspace_identity()?;
                match registry.register_selected_workspace(Path::new(&request.selected_root), workspace_id) {
                    Ok(handle) => write_message(writer, &json!({
                        "protocolVersion": AUTHORITY_PROTOCOL_V2,
                        "messageType": "workspaceRegistered",
                        "requestId": request.request_id,
                        "workspaceHandle": handle.as_str()
                    })).map_err(|e| e.to_string())?,
                    Err(_) => {
                        send_error(writer, &request.request_id, "INVALID_WORKSPACE_SELECTION",
                            "Workspace selection could not be registered.", false).map_err(|e| e.to_string())?;
                    }
                }
            }
            "captureWorkspaceFile" => {
                let request: CaptureWorkspaceFileRequestV2 = serde_json::from_value(value)
                    .map_err(|_| "invalid captureWorkspaceFile message".to_string())?;
                request.validate().map_err(|_| "invalid captureWorkspaceFile message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| {
                    let (code, _) = session_error(e);
                    format!("{code}: invalid protocol session")
                })?;
                let capture_request = SnapshotCaptureRequest::new(&request.relative_path, request.max_bytes)
                    .map_err(|_| "invalid capture request".to_string())?;
                match registry.capture_by_wire_handle(&request.workspace_handle, &capture_request) {
                    Ok(captured) => {
                        let byte_length = captured.bytes().len();
                        drop(captured); // trusted bytes and metadata remain Rust-internal and are discarded.
                        write_message(writer, &json!({
                            "protocolVersion": AUTHORITY_PROTOCOL_V2,
                            "messageType": "workspaceFileCaptured",
                            "requestId": request.request_id,
                            "captured": true,
                            "byteLength": byte_length
                        })).map_err(|e| e.to_string())?;
                    }
                    Err(_) => send_error(writer, &request.request_id, "CAPTURE_DENIED",
                        "Workspace file capture was denied.", false).map_err(|e| e.to_string())?,
                }
            }
            "revokeWorkspace" => {
                let request: RevokeWorkspaceRequestV2 = serde_json::from_value(value)
                    .map_err(|_| "invalid revokeWorkspace message".to_string())?;
                request.validate().map_err(|_| "invalid revokeWorkspace message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| {
                    let (code, _) = session_error(e);
                    format!("{code}: invalid protocol session")
                })?;
                if registry.revoke_by_wire_handle(&request.workspace_handle) {
                    write_message(writer, &json!({
                        "protocolVersion": AUTHORITY_PROTOCOL_V2,
                        "messageType": "workspaceRevoked",
                        "requestId": request.request_id,
                        "revoked": true
                    })).map_err(|e| e.to_string())?;
                } else {
                    send_error(writer, &request.request_id, "WORKSPACE_NOT_FOUND",
                        "Workspace registration was not found.", false).map_err(|e| e.to_string())?;
                }
            }
            "evaluate" => {
                let request: EvaluateRequestV2 = serde_json::from_value(value)
                    .map_err(|_| "invalid evaluate message".to_string())?;
                if request.protocol_version != AUTHORITY_PROTOCOL_V2 || request.message_type != "evaluate" {
                    return Err("unsupported protocol version".into());
                }
                session.accept_operation(&request.request_id).map_err(|e| {
                    let (code, _) = session_error(e);
                    format!("{code}: invalid protocol session")
                })?;
                let decision = evaluate(&request.proposal, PolicyConfig::default());
                write_message(writer, &json!({
                    "protocolVersion": AUTHORITY_PROTOCOL_V2,
                    "messageType": "decision",
                    "requestId": request.request_id,
                    "decision": decision
                })).map_err(|e| e.to_string())?;
            }
            "shutdown" => {
                let request: ShutdownRequestV2 = serde_json::from_value(value)
                    .map_err(|_| "invalid shutdown message".to_string())?;
                if request.protocol_version != AUTHORITY_PROTOCOL_V2 || request.message_type != "shutdown" {
                    return Err("unsupported protocol version".into());
                }
                session.accept_shutdown(&request.request_id).map_err(|_| "invalid shutdown lifecycle".to_string())?;
                drop(registry);
                write_message(writer, &json!({
                    "protocolVersion": AUTHORITY_PROTOCOL_V2,
                    "messageType": "shutdown",
                    "requestId": request.request_id,
                    "accepted": true
                })).map_err(|e| e.to_string())?;
                return Ok(());
            }
            "hello" => return Err("duplicate or unexpected handshake".into()),
            _ => {
                let _ = id;
                return Err("unknown protocol v2 message type".into());
            }
        }
    }
}


#[cfg(test)]
mod duplicate_key_handler_tests {
    use super::*;
    use std::io::Cursor;

    fn hello() -> Vec<u8> {
        br#"{"protocolVersion":"2.0","messageType":"hello","requestId":"hello-1","client":{"name":"loco-vscode-extension","version":"0.1.0"}}"#.to_vec()
    }

    fn run_with(first: Vec<u8>, subsequent: Vec<u8>) -> (Result<(), String>, Vec<u8>) {
        let mut reader = io::BufReader::new(Cursor::new(subsequent));
        let mut writer = Vec::new();
        let result = run(first, &mut reader, &mut writer);
        (result, writer)
    }

    #[test]
    fn duplicate_keys_in_initial_hello_are_rejected_before_handshake_response() {
        let first = br#"{"protocolVersion":"2.0","messageType":"hello","requestId":"hello-1","client":{"name":"loco-vscode-extension","name":"attacker","version":"0.1.0"}}"#.to_vec();
        let (result, output) = run_with(first, Vec::new());
        assert!(result.unwrap_err().contains("duplicate keys"));
        assert!(output.is_empty(), "invalid hello must not receive a success response");
    }

    #[test]
    fn escaped_equivalent_keys_in_initial_hello_are_rejected() {
        let first = br#"{"protocolVersion":"2.0","messageType":"hello","requestId":"hello-1","request\u0049d":"hello-2","client":{"name":"loco-vscode-extension","version":"0.1.0"}}"#.to_vec();
        let (result, output) = run_with(first, Vec::new());
        assert!(result.unwrap_err().contains("duplicate keys"));
        assert!(output.is_empty());
    }

    #[test]
    fn duplicate_envelope_keys_in_followup_frame_are_rejected() {
        let request = br#"{"protocolVersion":"2.0","messageType":"shutdown","requestId":"shutdown-1","requestId":"shutdown-2"}"#;
        let (result, output) = run_with(hello(), [request.as_slice(), b"\n"].concat());
        assert!(result.unwrap_err().contains("duplicate keys"));
        assert_eq!(String::from_utf8(output).unwrap().lines().count(), 1,
            "duplicate-key frame must not receive a success response");
    }

    #[test]
    fn duplicate_nested_proposal_action_keys_are_rejected() {
        let request = br#"{"protocolVersion":"2.0","messageType":"evaluate","requestId":"evaluate-1","proposal":{"contractVersion":"1.0","proposalId":"p-1","taskId":"task-1","createdAt":"2026-12-04T00:00:00Z","action":{"path":"src/main.rs","path":"src/other.rs"}}}"#;
        let (result, output) = run_with(hello(), [request.as_slice(), b"\n"].concat());
        assert!(result.unwrap_err().contains("duplicate keys"));
        assert_eq!(String::from_utf8(output).unwrap().lines().count(), 1,
            "duplicate nested proposal frame must not produce a decision");
    }

    #[test]
    fn duplicate_scanner_rejects_excessive_nesting() {
        let nested = format!("{}0{}", "[".repeat(MAX_JSON_NESTING + 2), "]".repeat(MAX_JSON_NESTING + 2));
        assert!(parse_frame_value(nested.as_bytes()).is_err());
    }

    fn object_with_members(count: usize) -> String {
        let members = (0..count)
            .map(|index| format!(r#""key{index}":0"#))
            .collect::<Vec<_>>()
            .join(",");
        format!("{{{members}}}")
    }

    #[test]
    fn duplicate_scanner_accepts_exact_per_object_member_limit() {
        let frame = object_with_members(MAX_JSON_OBJECT_MEMBERS);
        assert!(parse_frame_value(frame.as_bytes()).is_ok());
    }

    #[test]
    fn duplicate_scanner_rejects_per_object_member_limit_plus_one() {
        let frame = object_with_members(MAX_JSON_OBJECT_MEMBERS + 1);
        assert!(parse_frame_value(frame.as_bytes()).is_err());
    }

    #[test]
    fn duplicate_scanner_accepts_exact_total_member_limit_across_objects() {
        let child = object_with_members(MAX_JSON_OBJECT_MEMBERS);
        let frame = format!("[{child},{child},{child},{}]", object_with_members(
            MAX_JSON_TOTAL_MEMBERS - 3 * MAX_JSON_OBJECT_MEMBERS
        ));
        assert!(parse_frame_value(frame.as_bytes()).is_ok());
    }

    #[test]
    fn duplicate_scanner_rejects_total_member_limit_plus_one_across_objects() {
        let child = object_with_members(MAX_JSON_OBJECT_MEMBERS);
        let frame = format!("[{child},{child},{child},{}]", object_with_members(
            MAX_JSON_TOTAL_MEMBERS - 3 * MAX_JSON_OBJECT_MEMBERS + 1
        ));
        assert!(parse_frame_value(frame.as_bytes()).is_err());
    }

    #[test]
    fn duplicate_scanner_allows_same_key_in_distinct_sibling_objects() {
        let frame = br#"{"left":{"shared":1},"right":{"shared":2}}"#;
        assert!(parse_frame_value(frame).is_ok());
    }

    #[test]
    fn duplicate_scanner_allows_same_key_in_separate_array_objects() {
        let frame = br#"[{"shared":1},{"shared":2},{"nested":[{"shared":3}]}]"#;
        assert!(parse_frame_value(frame).is_ok());
    }

    fn array_with_elements(count: usize) -> String {
        format!("[{}]", std::iter::repeat("null").take(count).collect::<Vec<_>>().join(","))
    }

    #[test]
    fn duplicate_scanner_accepts_exact_total_array_element_limit_across_nested_arrays() {
        // The outer array contributes two elements; each inner array contributes 8,191.
        let first = array_with_elements(8_191);
        let second = array_with_elements(8_191);
        let frame = format!("[{first},{second}]");
        assert!(parse_frame_value(frame.as_bytes()).is_ok());
    }

    #[test]
    fn duplicate_scanner_rejects_total_array_element_limit_plus_one_across_nested_arrays() {
        let first = array_with_elements(8_192);
        let second = array_with_elements(8_191);
        let frame = format!("[{first},{second}]");
        assert!(parse_frame_value(frame.as_bytes()).is_err());
    }

}
