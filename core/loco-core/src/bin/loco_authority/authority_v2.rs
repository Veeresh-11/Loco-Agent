//! Protocol v2 stdio handlers. Read-only workspace registration and capture
//! are exposed only through Rust-owned native adapters and process-local handles.

use loco_core::{
    authority_protocol_v2::{
        CaptureWorkspaceFileRequestV2, HelloRequestV2, RegisterWorkspaceRequestV2,
        RevokeWorkspaceRequestV2, AUTHORITY_PROTOCOL_V2,
    },
    authority_protocol_v2_session::{AuthorityProtocolV2Session, ProtocolV2SessionError},
    authority_protocol_v21::{
        CaptureWorkspaceFileRequestV21, ConsumeBindingChallengeRequestV21, EvaluateRequestV21, HelloRequestV21,
        IssueBindingChallengeRequestV21, RegisterWorkspaceRequestV21,
        RevokeWorkspaceRequestV21, ShutdownRequestV21, AUTHORITY_PROTOCOL_V21,
    },
    approval_store::{ApprovalStore, StoreError},
    evaluate, ActionProposal, PolicyConfig, ProposedAction,
};
use loco_core::{
    snapshot_payload::{SnapshotCaptureRequest, MAX_SNAPSHOT_BYTES},
    workspace_registry::WorkspaceRegistry,
};
use serde::{
    de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor},
    Deserialize,
};
use serde_json::{json, Value};
use std::{
    cell::Cell,
    collections::HashSet,
    fmt,
    io::{self, BufRead, Read, Write},
    path::Path,
    rc::Rc,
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

/// Reserve an array slot before walking its value. This prevents an
/// over-budget element from consuming a full nested subtree before rejection.
struct ArrayElementSeed {
    inner: DuplicateKeySeed,
}

impl<'de> DeserializeSeed<'de> for ArrayElementSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let total = self.inner.total_array_elements.get()
            .checked_add(1)
            .ok_or_else(|| de::Error::custom("total JSON array element limit exceeded"))?;
        if total > MAX_JSON_TOTAL_ARRAY_ELEMENTS {
            return Err(de::Error::custom("total JSON array element limit exceeded"));
        }
        self.inner.total_array_elements.set(total);
        self.inner.deserialize(deserializer)
    }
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
            let next = sequence.next_element_seed(ArrayElementSeed {
                inner: DuplicateKeySeed {
                    depth: self.depth + 1,
                    total_members: Rc::clone(&self.total_members),
                    total_array_elements: Rc::clone(&self.total_array_elements),
                },
            })?;
            if next.is_none() {
                break;
            }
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
    // The custom visitor enforces the 128-level limit itself. Disable serde_json's
    // independent recursion ceiling so the declared exact boundary is consistent.
    deserializer.disable_recursion_limit();
    DuplicateKeySeed {
        depth: 0,
        total_members: Rc::new(Cell::new(0)),
        total_array_elements: Rc::new(Cell::new(0)),
    }
        .deserialize(&mut deserializer)
        .map_err(|error| error.to_string())?;
    deserializer.end().map_err(|error| error.to_string())?;

    // The raw visitor has already rejected nesting above MAX_JSON_NESTING, so
    // materialization can use the same bounded input without a second lower limit.
    let mut value_deserializer = serde_json::Deserializer::from_str(text);
    value_deserializer.disable_recursion_limit();
    let value = Value::deserialize(&mut value_deserializer)
        .map_err(|error| error.to_string())?;
    value_deserializer.end().map_err(|error| error.to_string())?;
    Ok(value)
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
        .map_err(|error| format!("frame is not valid JSON or contains duplicate keys: {error}"))?;
    if first_value.get("protocolVersion").and_then(Value::as_str) == Some(AUTHORITY_PROTOCOL_V21) {
        return run_v21(first_value, reader, writer);
    }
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
            .map_err(|error| format!("frame is not valid JSON or contains duplicate keys: {error}"))?;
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


fn capture_request_for_action(action: &ProposedAction) -> Result<SnapshotCaptureRequest, &'static str> {
    let (path, max_bytes) = match action {
        ProposedAction::ReadFile { path, max_bytes } => {
            let limit = max_bytes.unwrap_or(MAX_SNAPSHOT_BYTES as u64);
            if limit == 0 || limit > MAX_SNAPSHOT_BYTES as u64 { return Err("CAPTURE_DENIED"); }
            (path.as_str(), limit as usize)
        }
        ProposedAction::ProposePatch { path, patch, expected_target_sha256 } => {
            if patch.is_empty() || patch.len() > 1_000_000 || expected_target_sha256.is_none() {
                return Err("UNSUPPORTED_ACTION");
            }
            (path.as_str(), MAX_SNAPSHOT_BYTES)
        }
        ProposedAction::RunCommand { .. } => return Err("UNSUPPORTED_ACTION"),
    };
    SnapshotCaptureRequest::new(path, max_bytes).map_err(|_| "CAPTURE_DENIED")
}

fn store_error_code(error: &StoreError) -> &'static str {
    match error {
        StoreError::NotFound | StoreError::AlreadyConsumedOrExpired => "BINDING_CHALLENGE_EXPIRED_OR_CONSUMED",
        StoreError::Binding(_) => "BINDING_MISMATCH",
        StoreError::InvalidChallenge => "BINDING_CHALLENGE_INVALID",
        StoreError::InvalidRegistration => "WORKSPACE_NOT_FOUND",
        StoreError::CapacityExceeded | StoreError::PersistentCapacityExceeded => "CAPACITY_EXCEEDED",
        _ => "BINDING_STORE_UNAVAILABLE",
    }
}

fn send_error_v21<W: Write>(
    writer: &mut W,
    request_id: &str,
    code: &str,
    message: &str,
    retryable: bool,
) -> io::Result<()> {
    write_message(writer, &json!({
        "protocolVersion": AUTHORITY_PROTOCOL_V21,
        "messageType": "error",
        "requestId": request_id,
        "error": { "code": code, "message": message, "retryable": retryable }
    }))
}

fn run_v21<R: BufRead, W: Write>(first_value: Value, reader: &mut R, writer: &mut W) -> Result<(), String> {
    let hello: HelloRequestV21 = serde_json::from_value(first_value).map_err(|_| "invalid protocol v2.1 hello".to_string())?;
    hello.validate().map_err(|_| "unsupported protocol v2.1 handshake".to_string())?;
    let mut session = AuthorityProtocolV2Session::new();
    session.accept_hello(&hello.request_id).map_err(|_| "invalid protocol handshake state".to_string())?;
    let mut registry = WorkspaceRegistry::new();
    let mut approvals = ApprovalStore::in_memory().map_err(|_| "approval store unavailable".to_string())?;

    write_message(writer, &json!({
        "protocolVersion": AUTHORITY_PROTOCOL_V21, "messageType": "hello", "requestId": hello.request_id,
        "negotiatedProtocolVersion": AUTHORITY_PROTOCOL_V21, "supportedProtocolVersions": ["2.0", "2.1"],
        "server": { "name": "loco-rust-authority", "version": env!("CARGO_PKG_VERSION"),
            "capabilities": ["proposal_evaluation", "workspace_registration", "workspace_capture", "workspace_revocation", "approval_binding_challenge"] }
    })).map_err(|e| e.to_string())?;

    loop {
        let frame = match read_frame(reader).map_err(|e| format!("invalid stdio frame: {e}"))? {
            Some(frame) => frame,
            None => {
                approvals.invalidate_all_registrations().map_err(|_| "approval session cleanup failed".to_string())?;
                drop(registry);
                return Ok(());
            },
        };
        let value = parse_frame_value(&frame)
            .map_err(|error| format!("frame is not valid JSON or contains duplicate keys: {error}"))?;
        let message_type = value.get("messageType").and_then(Value::as_str)
            .ok_or_else(|| "messageType is missing or invalid".to_string())?;
        let id = request_id(&value).unwrap_or("");

        match message_type {
            "registerWorkspace" => {
                let request: RegisterWorkspaceRequestV21 = serde_json::from_value(value).map_err(|_| "invalid registerWorkspace message".to_string())?;
                request.validate().map_err(|_| "invalid registerWorkspace message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| { let (code, _) = session_error(e); format!("{code}: invalid protocol session") })?;
                let workspace_id = random_workspace_identity()?;
                match registry.register_selected_workspace(Path::new(&request.selected_root), workspace_id) {
                    Ok(handle) => write_message(writer, &json!({"protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"workspaceRegistered","requestId":request.request_id,"workspaceHandle":handle.as_str()})).map_err(|e|e.to_string())?,
                    Err(_) => send_error_v21(writer,&request.request_id,"INVALID_WORKSPACE_SELECTION","Workspace selection could not be registered.",false).map_err(|e|e.to_string())?,
                }
            }
            "captureWorkspaceFile" => {
                let request: CaptureWorkspaceFileRequestV21 = serde_json::from_value(value).map_err(|_| "invalid captureWorkspaceFile message".to_string())?;
                request.validate().map_err(|_| "invalid captureWorkspaceFile message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| { let (code, _) = session_error(e); format!("{code}: invalid protocol session") })?;
                let capture_request = SnapshotCaptureRequest::new(&request.relative_path, request.max_bytes)
                    .map_err(|_| "invalid capture request".to_string())?;
                match registry.capture_by_wire_handle(&request.workspace_handle, &capture_request) {
                    Ok(captured) => {
                        let byte_length = captured.bytes().len();
                        drop(captured);
                        write_message(writer, &json!({"protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"workspaceFileCaptured",
                            "requestId":request.request_id,"captured":true,"byteLength":byte_length})).map_err(|e|e.to_string())?;
                    }
                    Err(_) => send_error_v21(writer,&request.request_id,"CAPTURE_DENIED","Workspace file capture was denied.",false).map_err(|e|e.to_string())?,
                }
            }
            "issueBindingChallenge" => {
                let request: IssueBindingChallengeRequestV21 = serde_json::from_value(value).map_err(|_| "invalid issueBindingChallenge message".to_string())?;
                request.validate().map_err(|_| "invalid issueBindingChallenge message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| { let (code, _) = session_error(e); format!("{code}: invalid protocol session") })?;
                let capture_request = match capture_request_for_action(&request.action) {
                    Ok(request) => request,
                    Err(code) => { send_error_v21(writer,&request.request_id,code,"The requested action cannot be bound to a workspace snapshot.",false).map_err(|e|e.to_string())?; continue; }
                };
                let registration_id = match registry.registration_id_by_wire_handle(&request.workspace_handle) {
                    Ok(id) => id.to_string(),
                    Err(_) => { send_error_v21(writer,&request.request_id,"CAPTURE_DENIED","Workspace capture was denied.",false).map_err(|e|e.to_string())?; continue; }
                };
                let captured = match registry.capture_by_wire_handle(&request.workspace_handle,&capture_request) {
                    Ok(captured) => captured,
                    Err(_) => { send_error_v21(writer,&request.request_id,"CAPTURE_DENIED","Workspace capture was denied.",false).map_err(|e|e.to_string())?; continue; }
                };
                match approvals.issue_for_registration(&request.action,&captured,&registration_id,request.ttl_seconds) {
                    Ok(challenge) => write_message(writer,&json!({
                        "protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"bindingChallengeIssued","requestId":request.request_id,
                        "challengeId":challenge.challenge_id,"actionDigest":challenge.action_digest,
                        "snapshotDigest":challenge.snapshot_digest,"expiresAtUnix":challenge.expires_at_unix
                    })).map_err(|e|e.to_string())?,
                    Err(error) => { let code=store_error_code(&error); send_error_v21(writer,&request.request_id,code,"Binding challenge could not be issued.",false).map_err(|e|e.to_string())?; }
                }
            }
            "consumeBindingChallenge" => {
                let request: ConsumeBindingChallengeRequestV21 = serde_json::from_value(value).map_err(|_| "invalid consumeBindingChallenge message".to_string())?;
                request.validate().map_err(|_| "invalid consumeBindingChallenge message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| { let (code, _) = session_error(e); format!("{code}: invalid protocol session") })?;
                let capture_request = match capture_request_for_action(&request.action) {
                    Ok(request) => request,
                    Err(code) => { send_error_v21(writer,&request.request_id,code,"The requested action cannot be verified.",false).map_err(|e|e.to_string())?; continue; }
                };
                let registration_id = match registry.registration_id_by_wire_handle(&request.workspace_handle) {
                    Ok(id) => id.to_string(),
                    Err(_) => { send_error_v21(writer,&request.request_id,"BINDING_CHALLENGE_EXPIRED_OR_CONSUMED","Binding challenge is unavailable.",false).map_err(|e|e.to_string())?; continue; }
                };
                let captured = match registry.capture_by_wire_handle(&request.workspace_handle,&capture_request) {
                    Ok(captured) => captured,
                    Err(_) => { send_error_v21(writer,&request.request_id,"BINDING_CHALLENGE_EXPIRED_OR_CONSUMED","Binding challenge is unavailable.",false).map_err(|e|e.to_string())?; continue; }
                };
                match approvals.consume_for_registration(&request.challenge_id,&request.action,&captured,&registration_id) {
                    Ok(()) => write_message(writer,&json!({"protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"bindingVerified","requestId":request.request_id,"bindingVerified":true})).map_err(|e|e.to_string())?,
                    Err(error) => { let code=store_error_code(&error); send_error_v21(writer,&request.request_id,code,"Binding challenge could not be verified.",false).map_err(|e|e.to_string())?; }
                }
            }
            "revokeWorkspace" => {
                let request: RevokeWorkspaceRequestV21 = serde_json::from_value(value).map_err(|_| "invalid revokeWorkspace message".to_string())?;
                request.validate().map_err(|_| "invalid revokeWorkspace message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| { let (code, _) = session_error(e); format!("{code}: invalid protocol session") })?;
                let registration_id = match registry.registration_id_by_wire_handle(&request.workspace_handle) {
                    Ok(id) => id.to_string(),
                    Err(_) => { send_error_v21(writer,&request.request_id,"WORKSPACE_NOT_FOUND","Workspace registration was not found.",false).map_err(|e|e.to_string())?; continue; }
                };
                // Invalidate challenges first. If storage fails, retain the adapter and
                // return an error; never leave a live workspace with stale challenges.
                if approvals.revoke_registration(&registration_id).is_err() {
                    send_error_v21(writer,&request.request_id,"BINDING_STORE_UNAVAILABLE","Workspace revocation could not be completed.",false).map_err(|e|e.to_string())?;
                } else if registry.revoke_by_wire_handle(&request.workspace_handle) {
                    write_message(writer,&json!({"protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"workspaceRevoked","requestId":request.request_id,"revoked":true})).map_err(|e|e.to_string())?;
                } else {
                    send_error_v21(writer,&request.request_id,"WORKSPACE_NOT_FOUND","Workspace registration was not found.",false).map_err(|e|e.to_string())?;
                }
            }
            "evaluate" => {
                let request: EvaluateRequestV21 = serde_json::from_value(value).map_err(|_| "invalid evaluate message".to_string())?;
                request.validate().map_err(|_| "invalid evaluate message".to_string())?;
                session.accept_operation(&request.request_id).map_err(|e| { let (code, _) = session_error(e); format!("{code}: invalid protocol session") })?;
                let decision = evaluate(&request.proposal,PolicyConfig::default());
                write_message(writer,&json!({"protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"decision","requestId":request.request_id,"decision":decision})).map_err(|e|e.to_string())?;
            }
            "shutdown" => {
                let request: ShutdownRequestV21 = serde_json::from_value(value).map_err(|_| "invalid shutdown message".to_string())?;
                request.validate().map_err(|_| "invalid shutdown message".to_string())?;
                session.accept_shutdown(&request.request_id).map_err(|_| "invalid shutdown lifecycle".to_string())?;
                approvals.invalidate_all_registrations().map_err(|_| "approval session cleanup failed".to_string())?;
                drop(registry);
                drop(approvals);
                write_message(writer,&json!({"protocolVersion":AUTHORITY_PROTOCOL_V21,"messageType":"shutdown","requestId":request.request_id,"accepted":true})).map_err(|e|e.to_string())?;
                return Ok(());
            }
            "hello" => return Err("duplicate or unexpected handshake".into()),
            _ => { let _ = id; return Err("unknown protocol v2.1 message type".into()); }
        }
    }
}


#[cfg(test)]
mod raw_frame_parser_tests {
    use super::*;

    fn object_with_members(count: usize) -> String {
        let members = (0..count)
            .map(|index| format!(r#""key{index}":0"#))
            .collect::<Vec<_>>()
            .join(",");
        format!("{{{members}}}")
    }

    #[test]
    fn shared_protocol_hello_fixtures_deserialize_with_rust_dtos() {
        let v20 = include_str!("../../../../../contracts/examples/sidecar-stdio-v2.0.hello.json");
        let request: HelloRequestV2 = serde_json::from_str(v20).expect("v2.0 fixture DTO");
        assert!(request.validate().is_ok());

        let v21 = include_str!("../../../../../contracts/examples/sidecar-stdio-v2.1.hello.json");
        let request: HelloRequestV21 = serde_json::from_str(v21).expect("v2.1 fixture DTO");
        assert!(request.validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_and_escaped_equivalent_keys_before_value_materialization() {
        assert!(parse_frame_value(br#"{"requestId":"a","requestId":"b"}"#).is_err());
        assert!(parse_frame_value(br#"{"requestId":"a","request\u0049d":"b"}"#).is_err());
    }

    #[test]
    fn rejects_duplicate_keys_in_nested_objects_and_arrays() {
        assert!(parse_frame_value(br#"{"outer":[{"path":"a","path":"b"}]}"#).is_err());
    }

    #[test]
    fn accepts_same_key_in_distinct_sibling_objects_and_array_objects() {
        assert!(parse_frame_value(br#"{"left":{"shared":1},"right":{"shared":2}}"#).is_ok());
        assert!(parse_frame_value(br#"[{"shared":1},{"shared":2},{"nested":[{"shared":3}]}]"#).is_ok());
    }

    #[test]
    fn enforces_nesting_limit_and_full_input_consumption() {
        let exact = format!("{}0{}", "[".repeat(MAX_JSON_NESTING), "]".repeat(MAX_JSON_NESTING));
        assert!(parse_frame_value(exact.as_bytes()).is_ok());

        let over = format!("{}0{}", "[".repeat(MAX_JSON_NESTING + 1), "]".repeat(MAX_JSON_NESTING + 1));
        assert!(parse_frame_value(over.as_bytes()).is_err());
        assert!(parse_frame_value(br#"{"ok":true} trailing"#).is_err());
    }

    #[test]
    fn accepts_exact_per_object_member_limit_and_rejects_limit_plus_one() {
        assert!(parse_frame_value(object_with_members(MAX_JSON_OBJECT_MEMBERS).as_bytes()).is_ok());
        assert!(parse_frame_value(object_with_members(MAX_JSON_OBJECT_MEMBERS + 1).as_bytes()).is_err());
    }

    #[test]
    fn accepts_exact_total_member_limit_across_objects_and_rejects_plus_one() {
        let child = object_with_members(MAX_JSON_OBJECT_MEMBERS);
        let exact = format!("[{child},{child},{child},{}]",
            object_with_members(MAX_JSON_TOTAL_MEMBERS - 3 * MAX_JSON_OBJECT_MEMBERS));
        let over = format!("[{child},{child},{child},{}]",
            object_with_members(MAX_JSON_TOTAL_MEMBERS - 3 * MAX_JSON_OBJECT_MEMBERS + 1));
        assert!(parse_frame_value(exact.as_bytes()).is_ok());
        assert!(parse_frame_value(over.as_bytes()).is_err());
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

    #[test]
    fn duplicate_scanner_rejects_over_budget_element_before_scanning_its_subtree() {
        let prefix = std::iter::repeat("null")
            .take(MAX_JSON_TOTAL_ARRAY_ELEMENTS)
            .collect::<Vec<_>>()
            .join(",");
        let frame = format!(r#"[{prefix},{{"duplicate":1,"duplicate":2}}]"#);
        let error = parse_frame_value(frame.as_bytes()).unwrap_err();
        assert!(
            error.contains("total JSON array element limit exceeded"),
            "the array budget must reject before inspecting the over-budget object: {error}"
        );
    }

}
