use super::{copy_into, is_ours, is_ready, matches, move_into, recycle, rename};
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

#[test]
fn copies_without_touching_the_original() {
    let dir = tempdir().unwrap();
    let (from, to) = (dir.path().join("a.pdf"), dir.path().join("tujuan"));
    fs::write(&from, "isi").unwrap();
    copy_into(&from, &to).unwrap();
    copy_into(&from, &to).unwrap();
    assert!(from.exists() && to.join("a.pdf").exists() && to.join("a (2).pdf").exists());
    // A copy beside the original would start a macro that watches this folder again and again.
    assert!(copy_into(&from, dir.path()).is_err());
}

#[test]
fn renames_and_keeps_the_extension() {
    let dir = tempdir().unwrap();
    let path = |name: &str| dir.path().join(name);
    fs::write(path("a.pdf"), "satu").unwrap();
    fs::write(path("laporan.pdf"), "lama").unwrap();
    rename(&path("a.pdf"), "laporan").unwrap();
    assert_eq!(fs::read_to_string(path("laporan (2).pdf")).unwrap(), "satu");
    rename(&path("laporan.pdf"), "Arsip-laporan.PDF").unwrap();
    assert!(path("Arsip-laporan.PDF").exists());
    rename(&path("Arsip-laporan.PDF"), "Arsip-laporan").unwrap();
    assert!(path("Arsip-laporan.PDF").exists());
    for name in ["..\\keluar", "a/b", "a:b", "a?", ".."] {
        assert!(rename(&path("Arsip-laporan.PDF"), name).is_err(), "{name}");
    }
}

#[test]
fn a_renamed_file_is_known_as_our_own_once() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("a.pdf"), "isi").unwrap();
    rename(&dir.path().join("a.pdf"), "b").unwrap();
    assert!(is_ours(&dir.path().join("b.pdf")));
    assert!(!is_ours(&dir.path().join("a.pdf")));
}

#[test]
fn deleted_files_go_to_the_recycle_bin() {
    let dir = tempdir().unwrap();
    let name = format!("gulapilot-uji-{}.txt", std::process::id());
    let file = dir.path().join(&name);
    fs::write(&file, "isi").unwrap();
    recycle(&file).unwrap();
    assert!(!file.exists());
    assert!(recycle(&file).unwrap_err().contains(&name));

    // The bin keeps "$I..." with the old path beside "$R..." with the contents. Only our own pair is removed.
    let drive = dir.path().components().next().unwrap().as_os_str().to_string_lossy().into_owned();
    let wanted: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let bins = fs::read_dir(format!("{drive}\\$Recycle.Bin"))
        .unwrap()
        .flatten()
        .filter_map(|bin| fs::read_dir(bin.path()).ok());
    let found = bins.flat_map(|bin| bin.flatten()).map(|entry| entry.path()).find(|path| {
        path.file_name().unwrap().to_string_lossy().starts_with("$I")
            && fs::read(path).is_ok_and(|data| data.windows(wanted.len()).any(|part| part == wanted))
    });
    let record = found.expect("ada di Recycle Bin");
    let contents = record.with_file_name(record.file_name().unwrap().to_string_lossy().replacen("$I", "$R", 1));
    assert_eq!(fs::read_to_string(&contents).unwrap(), "isi");
    fs::remove_file(contents).unwrap();
    fs::remove_file(record).unwrap();
}
