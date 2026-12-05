"""Validate minimized audit-event examples against the v1.0 contract."""
import json
from pathlib import Path
from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = json.loads((ROOT / "audit-event.schema.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(SCHEMA)
VALIDATOR = Draft202012Validator(SCHEMA, format_checker=FormatChecker())
EXAMPLE_PATH = ROOT / "examples" / "audit-event.json"

def load_example():
    return json.loads(EXAMPLE_PATH.read_text(encoding="utf-8"))

def test_audit_event_example_validates():
    errors = list(VALIDATOR.iter_errors(load_example()))
    assert not errors, "; ".join(e.message for e in errors)

def test_audit_event_rejects_unknown_top_level_fields():
    event = load_example()
    event["unexpected"] = "data"
    assert list(VALIDATOR.iter_errors(event))

def test_audit_event_details_are_scalar_only():
    event = load_example()
    event["details"]["nested"] = {"secret": "value"}
    assert list(VALIDATOR.iter_errors(event))

def test_audit_event_details_are_bounded_to_32_fields():
    event = load_example()
    event["details"] = {f"field{i}": i for i in range(33)}
    assert list(VALIDATOR.iter_errors(event))

def test_audit_event_requires_core_metadata():
    event = load_example()
    del event["outcome"]
    assert list(VALIDATOR.iter_errors(event))

def test_audit_event_identifier_and_timestamp_bounds_match_rust():
    event = load_example()
    for field in ("eventId", "taskId", "proposalId"):
        invalid = dict(event)
        invalid[field] = "   "
        assert list(VALIDATOR.iter_errors(invalid))
    event = load_example()
    event["occurredAt"] = "2026-02-30T10:30:00Z"
    assert list(VALIDATOR.iter_errors(event))
    event = load_example()
    event["occurredAt"] = "2" * 65
    assert list(VALIDATOR.iter_errors(event))


def test_audit_event_detail_keys_and_strings_are_bounded():
    event = load_example()
    event["details"] = {"k" * 129: True}
    assert list(VALIDATOR.iter_errors(event))
    event = load_example()
    event["details"] = {"value": "é" * 2001}
    assert list(VALIDATOR.iter_errors(event))

def test_rfc3339_format_checker_is_available_and_assertive():
    checker = FormatChecker()
    assert checker.conforms("2026-11-18T10:30:00Z", "date-time")
    assert not checker.conforms("2026-02-30T10:30:00Z", "date-time")

def test_audit_timestamp_requires_canonical_uppercase_rfc3339_delimiters():
    for timestamp in (
        "2026-11-18t10:30:00Z",
        "2026-11-18T10:30:00z",
        "2026-11-18t10:30:00z",
    ):
        event = load_example()
        event["occurredAt"] = timestamp
        assert list(VALIDATOR.iter_errors(event)), timestamp


def test_optional_audit_fields_accept_explicit_null_like_rust_options():
    event = load_example()
    for field in ("proposalId", "actionType", "reasonCode", "actionDigest", "details"):
        event[field] = None
    assert not list(VALIDATOR.iter_errors(event))
