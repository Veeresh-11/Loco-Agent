#!/usr/bin/env bash
# Source this file from strict-mode CI cleanup steps. Query errors are not
# equivalent to a confirmed "not mounted" result.
query_linux_mountpoint_state() {
  if [[ $# -ne 1 || -z "${1:-}" ]]; then
    printf 'query_linux_mountpoint_state expects one non-empty path\n' >&2
    return 64
  fi

  local status
  if mountpoint -q "$1"; then
    printf 'mounted'
    return 0
  else
    status=$?
  fi

  # util-linux mountpoint(1): 32 means "not a mountpoint"; 1 means an
  # invocation, permission, or system error. Propagate all other failures.
  if [[ "$status" -eq 32 ]]; then
    printf 'unmounted'
    return 0
  fi

  printf 'mountpoint query failed for %q (exit %s)\n' "$1" "$status" >&2
  return "$status"
}

# Capture the complete mount table before matching an APFS fixture. A failed
# mount query must abort cleanup instead of being confused with grep no-match.
query_macos_mount_table() {
  local output status
  if output="$(mount)"; then
    printf '%s' "$output"
    return 0
  else
    status=$?
  fi

  printf 'mount command failed while checking APFS fixture state (exit %s)\n' "$status" >&2
  return "$status"
}
