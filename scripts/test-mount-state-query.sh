#!/usr/bin/env bash
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
helper="$script_dir/mount-state-query.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

mock_bin="$tmp/bin"
mkdir -p "$mock_bin"

cat > "$mock_bin/mountpoint" <<'MOCK'
#!/usr/bin/env bash
exit "${MOCK_MOUNTPOINT_STATUS:?}"
MOCK

cat > "$mock_bin/mount" <<'MOCK'
#!/usr/bin/env bash
printf '%s' "${MOCK_MOUNT_OUTPUT:-}"
exit "${MOCK_MOUNT_STATUS:?}"
MOCK

chmod +x "$mock_bin/mountpoint" "$mock_bin/mount"

assert_linux_state() {
  local query_status="$1"
  local expected="$2"
  local actual
  actual="$(
    PATH="$mock_bin:$PATH" MOCK_MOUNTPOINT_STATUS="$query_status" \
      /bin/bash -c 'set -euo pipefail; source "$1"; query_linux_mountpoint_state "$2"' \
      _ "$helper" "$tmp/fixture"
  )"
  [[ "$actual" == "$expected" ]] || {
    printf 'expected Linux state %s for status %s, got %s\n' "$expected" "$query_status" "$actual" >&2
    exit 1
  }
}

assert_linux_failure() {
  local query_status="$1"
  local actual_status
  set +e
  PATH="$mock_bin:$PATH" MOCK_MOUNTPOINT_STATUS="$query_status" \
    /bin/bash -c 'set -euo pipefail; source "$1"; query_linux_mountpoint_state "$2"' \
    _ "$helper" "$tmp/fixture" >"$tmp/stdout" 2>"$tmp/stderr"
  actual_status=$?
  set -e

  [[ "$actual_status" -eq "$query_status" ]] || {
    printf 'expected Linux query failure %s, got %s\n' "$query_status" "$actual_status" >&2
    exit 1
  }
  [[ ! -s "$tmp/stdout" ]] || {
    printf 'Linux query failure unexpectedly returned a state\n' >&2
    exit 1
  }
  grep -q 'mountpoint query failed' "$tmp/stderr"
}

assert_macos_mount_query() {
  local query_status="$1"
  local expected_output="$2"
  local actual
  actual="$(
    PATH="$mock_bin:$PATH" MOCK_MOUNT_STATUS="$query_status" MOCK_MOUNT_OUTPUT="$expected_output" \
      /bin/bash -c 'set -euo pipefail; source "$1"; query_macos_mount_table' \
      _ "$helper"
  )"
  [[ "$actual" == "$expected_output" ]] || {
    printf 'macOS mount table output did not match expectation\n' >&2
    exit 1
  }
}

assert_macos_mount_failure() {
  local query_status="$1"
  local actual_status
  set +e
  PATH="$mock_bin:$PATH" MOCK_MOUNT_STATUS="$query_status" MOCK_MOUNT_OUTPUT='' \
    /bin/bash -c 'set -euo pipefail; source "$1"; query_macos_mount_table' \
    _ "$helper" >"$tmp/stdout" 2>"$tmp/stderr"
  actual_status=$?
  set -e

  [[ "$actual_status" -eq "$query_status" ]] || {
    printf 'expected macOS mount query failure %s, got %s\n' "$query_status" "$actual_status" >&2
    exit 1
  }
  [[ ! -s "$tmp/stdout" ]] || {
    printf 'macOS query failure unexpectedly returned a mount table\n' >&2
    exit 1
  }
  grep -q 'mount command failed' "$tmp/stderr"
}

assert_linux_state 0 mounted
assert_linux_state 32 unmounted
assert_linux_failure 1
assert_linux_failure 127
assert_macos_mount_query 0 'volume on /tmp/fixture (apfs)'
assert_macos_mount_failure 1
assert_macos_mount_failure 127

echo "mount-state query regression tests passed"
