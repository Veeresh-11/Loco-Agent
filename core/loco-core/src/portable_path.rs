//! Shared lexical validation for portable workspace-relative paths.
//!
//! This is a lexical portability check only. It does not establish filesystem
//! containment, object identity, secure handle acquisition, or race resistance.

/// Returns true when the input is a non-empty, portable, relative file path.
///
/// The grammar rejects ambiguous separators and names that are invalid or
/// reserved on supported Windows filesystems, even when evaluated on Unix.
/// Each component is capped at 255 UTF-8 bytes, a conservative cross-platform
/// ceiling for common Windows and POSIX filesystems. Some mounted filesystems
/// impose smaller limits; native adapters must still handle those failures.
pub const MAX_PORTABLE_PATH_COMPONENT_BYTES: usize = 255;

/// Platform adapters must still enforce containment during acquisition.
pub fn is_safe_portable_relative_path(path: &str) -> bool {
    if path.is_empty()
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path.contains('\0')
    {
        return false;
    }

    path.split('/').all(is_safe_component)
}

fn is_safe_component(component: &str) -> bool {
    if component.len() > MAX_PORTABLE_PATH_COMPONENT_BYTES
        || component.is_empty()
        || component == "."
        || component == ".."
        || component.ends_with('.')
        || component.ends_with(' ')
    {
        return false;
    }

    if component
        .chars()
        .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return false;
    }

    let stem = component.split('.').next().unwrap_or(component).to_ascii_uppercase();
    !matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "COM¹" | "COM²" | "COM³"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
            | "LPT¹" | "LPT²" | "LPT³"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_and_ambiguous_path_forms() {
        for path in [
            "",
            "/absolute",
            "C:/drive",
            "a\\b",
            "a//b",
            "./file",
            "../file",
            "src/../secret",
            "src/CON.txt",
            "src/com².log",
            "src/name.",
            "src/name ",
            "src/bad?name",
            "src/bad<name",
            "src/bad|name",
            "src/file:stream",
            "src/\0name",
            "src/tab\tname",
            "src/new\nline",
        ] {
            assert!(!is_safe_portable_relative_path(path), "should reject: {path:?}");
        }
    }

    #[test]
    fn enforces_shared_per_component_utf8_byte_vectors() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../contracts/authority-protocol-v2-relative-path-vectors.json"
        )).unwrap();
        let cases = fixture["componentCases"].as_array().unwrap();
        assert_eq!(
            fixture["maxComponentUtf8Bytes"].as_u64(),
            Some(MAX_PORTABLE_PATH_COMPONENT_BYTES as u64)
        );
        for case in cases {
            let path = case["path"].as_str().unwrap();
            let component = case["component"].as_str().unwrap();
            assert_eq!(component.len(), case["componentUtf8Bytes"].as_u64().unwrap() as usize);
            assert_eq!(
                is_safe_portable_relative_path(path),
                case["valid"].as_bool().unwrap(),
                "{}",
                case["name"].as_str().unwrap()
            );
        }
    }

    #[test]
    fn accepts_portable_relative_paths_and_dotfiles() {
        for path in ["src/main.rs", ".env", "src/.config", "docs/readme.md"] {
            assert!(is_safe_portable_relative_path(path), "should accept: {path:?}");
        }
    }
}
