use super::{forget, load, save};
use std::fs;

#[test]
fn comes_back_for_the_same_user_but_is_not_readable_in_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("new").join("secret");
    save(&path, b"key-secret").unwrap();
    let kept = fs::read(&path).unwrap();
    assert!(!kept.windows(6).any(|part| part == b"secret"));
    assert_eq!(load(&path).unwrap(), b"key-secret");
}

#[test]
fn is_gone_after_it_is_forgotten() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("secret");
    save(&path, b"a").unwrap();
    forget(&path).unwrap();
    assert!(load(&path).is_none() && !path.exists());
    forget(&path).unwrap();
}

#[test]
fn is_missing_when_windows_cannot_decrypt_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("secret");
    fs::write(&path, b"from another computer").unwrap();
    assert!(load(&path).is_none());
}
