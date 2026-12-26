use super::run;
use crate::engine::Stop;
use std::{
    fs, thread,
    time::{Duration, Instant},
};
use tempfile::tempdir;

#[test]
fn runs_the_command_as_it_is_written() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("two words.txt");
    run(&format!("echo \"one & two\">\"{}\"", file.display()), &Stop::default()).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap().trim(), "\"one & two\"");
}

#[test]
fn tells_why_a_command_failed() {
    let error = run("echo the reason 1>&2 & exit 3", &Stop::default()).unwrap_err();
    assert!(error.contains('3') && error.contains("the reason"), "{error}");
}

#[test]
fn finishes_a_command_with_a_long_output() {
    run("for /L %i in (1,1,3000) do @echo a line that is long enough to fill up the pipe %i 1>&2", &Stop::default())
        .unwrap();
}

#[test]
fn stops_everything_the_command_started_whenever_it_is_stopped() {
    let dir = tempdir().unwrap();
    let start = Instant::now();
    thread::scope(|scope| {
        for number in 0..12 {
            let file = dir.path().join(format!("terlambat-{number}.txt"));
            let stop = Stop::default();
            let later = stop.clone();
            scope.spawn(move || {
                let command = format!("cmd /c \"ping -n 3 127.0.0.1 >nul & echo x>\"{}\"\"", file.display());
                run(&command, &stop).unwrap();
            });
            scope.spawn(move || {
                thread::sleep(Duration::from_millis(25 * number));
                later.set();
            });
        }
    });
    assert!(start.elapsed() < Duration::from_secs(2));
    thread::sleep(Duration::from_millis(2500));
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
}
