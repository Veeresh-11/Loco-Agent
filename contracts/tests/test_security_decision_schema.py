"""Validate security decision examples against their published JSON Schema."""
import json
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker

ROOT = Path(__file__).resolve().parents[1]
SCHEMA = json.loads((ROOT / "security-decision.schema.json").read_text(encoding="utf-8"))
Draft202012Validator.check_schema(SCHEMA)
VALIDATOR = Draft202012Validator(SCHEMA, format_checker=FormatChecker())


def test_security_decision_example_validates():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    errors = list(VALIDATOR.iter_errors(example))
    assert not errors, "; ".join(e.message for e in errors)


def test_security_decision_rejects_unknown_field():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    example["untrustedExtra"] = "unexpected"
    assert list(VALIDATOR.iter_errors(example))


def test_approval_challenge_digest_format_is_enforced():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    example["approvalChallenge"]["actionDigest"] = "bad"
    assert list(VALIDATOR.iter_errors(example))


def test_message_is_required():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    del example["message"]
    assert list(VALIDATOR.iter_errors(example))


def test_message_length_uses_unicode_scalar_count():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))

    # Empty is permitted by the published schema; the contract requires presence,
    # not non-empty prose. Python len() counts Unicode code points/scalar values.
    for message in ("", "x", "界" * 2000, "😀" * 2000):
        candidate = {**example, "message": message}
        assert not list(VALIDATOR.iter_errors(candidate))

    for message in ("界" * 2001, "😀" * 2001):
        candidate = {**example, "message": message}
        assert list(VALIDATOR.iter_errors(candidate))


def test_expires_at_is_required():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    del example["expiresAt"]
    assert list(VALIDATOR.iter_errors(example))


def test_approval_required_requires_challenge():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    del example["approvalChallenge"]
    assert list(VALIDATOR.iter_errors(example))


def test_deny_and_allow_forbid_approval_challenge():
    example = json.loads((ROOT / "examples" / "security-decision.json").read_text(encoding="utf-8"))
    for decision in ("deny", "allow"):
        candidate = {**example, "decision": decision}
        assert list(VALIDATOR.iter_errors(candidate))


def test_approval_required_example_validates():
    example = json.loads(
        (ROOT / "examples" / "security-decision.approval-required.json").read_text(encoding="utf-8")
    )
    errors = list(VALIDATOR.iter_errors(example))
    assert not errors, "; ".join(e.message for e in errors)
