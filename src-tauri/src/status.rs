use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct Status {
    pub name: &'static str,
    pub hotkey: &'static str,
    pub action: &'static str,
    pub runs: u32,
    pub error: Option<String>,
}

impl Status {
    pub fn record(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.runs += 1;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Status;

    fn status() -> Status {
        Status {
            name: "Hitung",
            hotkey: "Ctrl + Alt + K",
            action: "Buka Kalkulator",
            runs: 0,
            error: None,
        }
    }

    #[test]
    fn counts_successful_runs() {
        let mut status = status();
        status.record(Ok(()));
        status.record(Ok(()));
        assert_eq!(status.runs, 2);
    }

    #[test]
    fn keeps_the_reason_of_a_failure() {
        let mut status = status();
        status.record(Err("gagal".into()));
        assert_eq!((status.runs, status.error.as_deref()), (0, Some("gagal")));
    }

    #[test]
    fn clears_the_failure_after_a_success() {
        let mut status = status();
        status.error = Some("gagal".into());
        status.record(Ok(()));
        assert_eq!(status.error, None);
    }
}
