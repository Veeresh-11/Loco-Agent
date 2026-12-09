"""Validate the protocol-v2 capture request schema and UTF-8 path extension."""
import json
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker, ValidationError, validators

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = json.loads(
    (ROOT / "authority-protocol-v2-capture-request.schema.json").read_text(encoding="utf-8")
)
FIXTURE = json.loads(
    (ROOT / "authority-protocol-v2-relative-path-vectors.json").read_text(encoding="utf-8")
)


def _validate_max_utf8_bytes(validator, max_bytes, instance, schema):
    if isinstance(instance, str) and len(instance.encode("utf-8")) > max_bytes:
        yield ValidationError(
            f"UTF-8 encoded value exceeds the {max_bytes}-byte contract limit"
        )


def _validate_max_utf8_component_bytes(validator, max_bytes, instance, schema):
    if isinstance(instance, str):
        for component in instance.split("/"):
            if len(component.encode("utf-8")) > max_bytes:
                yield ValidationError(
                    f"UTF-8 encoded path component exceeds the {max_bytes}-byte contract limit"
                )


Utf8ByteLimitedValidator = validators.extend(
    Draft202012Validator,
    {
        "x-maxUtf8Bytes": _validate_max_utf8_bytes,
        "x-maxUtf8ComponentBytes": _validate_max_utf8_component_bytes,
    },
)


def _request(relative_path):
    return {
        "protocolVersion": "2.0",
        "messageType": "captureWorkspaceFile",
        "requestId": "capture-1",
        "workspaceHandle": "a" * 64,
        "relativePath": relative_path,
        "maxBytes": 1,
    }


def test_capture_request_schema_is_valid_and_strict():
    Draft202012Validator.check_schema(SCHEMA)
    validator = Utf8ByteLimitedValidator(SCHEMA, format_checker=FormatChecker())
    valid = _request("src/main.rs")
    assert validator.is_valid(valid)

    missing = dict(valid)
    del missing["relativePath"]
    assert not validator.is_valid(missing)

    unknown = dict(valid, snapshotDigest="caller-controlled")
    assert not validator.is_valid(unknown)

    invalid_handle = dict(valid, workspaceHandle="A" * 64)
    assert not validator.is_valid(invalid_handle)

    invalid_limit = dict(valid, maxBytes=10 * 1024 * 1024 + 1)
    assert not validator.is_valid(invalid_limit)


def test_capture_request_schema_enforces_shared_utf8_byte_vectors():
    validator = Utf8ByteLimitedValidator(SCHEMA, format_checker=FormatChecker())
    byte_limit = SCHEMA["properties"]["relativePath"]["x-maxUtf8Bytes"]
    assert byte_limit == FIXTURE["maxUtf8Bytes"] == 4096

    for case in FIXTURE["cases"]:
        path = case["path"]
        assert len(path.encode("utf-8")) == case["utf8Bytes"], case["name"]
        errors = list(validator.iter_errors(_request(path)))
        assert (not errors) is case["valid"], (
            case["name"],
            "; ".join(error.message for error in errors),
        )



def test_capture_request_schema_enforces_shared_component_utf8_byte_vectors():
    validator = Utf8ByteLimitedValidator(SCHEMA, format_checker=FormatChecker())
    byte_limit = SCHEMA["properties"]["relativePath"]["x-maxUtf8ComponentBytes"]
    assert byte_limit == FIXTURE["maxComponentUtf8Bytes"] == 255

    for case in FIXTURE["componentCases"]:
        assert len(case["component"].encode("utf-8")) == case["componentUtf8Bytes"], case["name"]
        errors = list(validator.iter_errors(_request(case["path"])))
        assert (not errors) is case["valid"], (
            case["name"],
            "; ".join(error.message for error in errors),
        )
