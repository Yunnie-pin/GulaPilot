use super::Stored;
use std::fs;
use tempfile::tempdir;

#[test]
fn starts_with_the_defaults_and_keeps_changes() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("baru/data.json");
    let stored = Stored::open(path.clone(), || vec![1]).unwrap();
    stored.update(|numbers| numbers.push(2)).unwrap();
    assert_eq!(Stored::open(path, Vec::<i32>::new).unwrap().get(), [1, 2]);
}

#[test]
fn keeps_a_corrupt_file_aside() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("data.json");
    fs::write(&path, "[1,").unwrap();
    let stored = Stored::open(path.clone(), || vec![9]).unwrap();
    assert_eq!(stored.get(), Vec::<i32>::new());
    assert_eq!(fs::read_to_string(path.with_extension("json.corrupt")).unwrap(), "[1,");
}

#[test]
fn a_failed_write_changes_nothing() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("data.json");
    let stored = Stored::open(path.clone(), || vec![1]).unwrap();
    fs::create_dir(path.with_extension("json.tmp")).unwrap();
    assert!(stored.update(|numbers| numbers.push(2)).is_err());
    assert_eq!(stored.get(), [1]);
}
