// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn a_new_id_is_a_version_4_uuid() {
    let id = new_session_id();
    assert!(is_session_id(&id), "{id}");
    assert_eq!(id.as_bytes()[14], b'4');
    assert!(matches!(id.as_bytes()[19], b'8' | b'9' | b'a' | b'b'), "{id}");
}

#[test]
fn two_ids_differ() {
    assert_ne!(new_session_id(), new_session_id());
}

#[test]
fn uuid_v4_formats_fixed_bytes() {
    assert_eq!(uuid_v4([0; 16]), "00000000-0000-4000-8000-000000000000");
    assert_eq!(uuid_v4([0xff; 16]), "ffffffff-ffff-4fff-bfff-ffffffffffff");
}

#[test]
fn only_uuids_are_session_ids() {
    assert!(is_session_id("123e4567-e89b-42d3-a456-426614174000"));
    assert!(!is_session_id("sess_r"));
    assert!(!is_session_id("123e4567-e89b-42d3-a456-42661417400"));
    assert!(!is_session_id("123e4567-e89b-42d3-a456-42661417400g"));
}
