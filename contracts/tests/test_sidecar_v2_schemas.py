"""Validate the independently versioned Rust sidecar v2.0 and v2.1 contracts."""
import json
from pathlib import Path

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[1]
ACTION_SCHEMA = json.loads((ROOT / "action-proposal.schema.json").read_text(encoding="utf-8"))
REGISTRY = Registry().with_resource(ACTION_SCHEMA["$id"], Resource.from_contents(ACTION_SCHEMA))


def load_validator(version):
    schema = json.loads((ROOT / f"sidecar-stdio-v{version}.schema.json").read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema, registry=REGISTRY)


def test_versioned_hello_fixtures_validate():
    for version in ("2.0", "2.1"):
        fixture = json.loads((ROOT / "examples" / f"sidecar-stdio-v{version}.hello.json").read_text(encoding="utf-8"))
        assert not list(load_validator(version).iter_errors(fixture))


def test_v20_schema_rejects_v21_handshake_fields_and_unknown_fields():
    validator = load_validator("2.0")
    message = {
        "protocolVersion": "2.0",
        "messageType": "hello",
        "requestId": "boot-2",
        "client": {"name": "loco-vscode-extension", "version": "0.1.0"},
        "supportedProtocolVersions": ["2.0", "2.1"],
    }
    assert list(validator.iter_errors(message))


def test_v21_schema_requires_explicit_v21_support():
    validator = load_validator("2.1")
    message = {
        "protocolVersion": "2.1",
        "messageType": "hello",
        "requestId": "boot-2",
        "supportedProtocolVersions": ["2.0"],
        "client": {"name": "loco-vscode-extension", "version": "0.1.0"},
    }
    assert list(validator.iter_errors(message))


def test_v21_schema_rejects_unknown_envelope_and_nested_client_fields():
    validator = load_validator("2.1")
    message = json.loads((ROOT / "examples" / "sidecar-stdio-v2.1.hello.json").read_text(encoding="utf-8"))
    message["client"]["trusted"] = True
    assert list(validator.iter_errors(message))
