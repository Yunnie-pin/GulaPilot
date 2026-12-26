use super::{is_ready, matches, move_into};
use std::fs;
use tempfile::tempdir;

#[test]
fn matches_patterns_without_case() {
    assert!(matches("*.pdf", "Laporan.PDF"));
    assert!(matches("*.jpg; *.png", "foto.png"));
    assert!(matches("", "apa saja.zip"));
    assert!(matches("lap*2026*.pdf", "laporan-2026-12.pdf"));
    assert!(!matches("*.pdf", "laporan.pdf.crdownload"));
    assert!(!matches("lap*.pdf", "tiket.pdf"));
}

#[test]
fn never_overwrites_a_file_with_the_same_name() {
    let dir = tempdir().unwrap();
    let (from, to) = (dir.path().join("a.pdf"), dir.path().join("tujuan"));
    for text in ["satu", "dua", "tiga"] {
        fs::write(&from, text).unwrap();
        move_into(&from, &to).unwrap();
    }
    assert!(!from.exists());
    assert_eq!(fs::read_to_string(to.join("a.pdf")).unwrap(), "satu");
    assert_eq!(fs::read_to_string(to.join("a (2).pdf")).unwrap(), "dua");
    assert_eq!(fs::read_to_string(to.join("a (3).pdf")).unwrap(), "tiga");
}

#[test]
fn leaves_a_file_that_is_already_there() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("a.pdf");
    fs::write(&file, "isi").unwrap();
    move_into(&file, dir.path()).unwrap();
    assert!(file.exists());
}

#[test]
fn reports_a_missing_file() {
    let dir = tempdir().unwrap();
    assert!(move_into(&dir.path().join("hilang.pdf"), dir.path()).unwrap_err().contains("hilang.pdf"));
}

#[test]
fn a_file_still_being_written_is_not_ready() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("a.pdf");
    let file = fs::File::create(&path).unwrap();
    assert!(!is_ready(&path));
    fs::write(&path, "isi").unwrap();
    assert!(!is_ready(&path));
    drop(file);
    assert!(is_ready(&path));
}
