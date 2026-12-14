pub const TARGET_MS: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Idle,
    Running { started_at: f64 },
    Done(Attempt),
}

impl Phase {
    /// One press of the pad. `now` is a monotonic timestamp in ms (performance.now()).
    pub fn press(self, now: f64) -> Phase {
        match self {
            Phase::Idle | Phase::Done(_) => Phase::Running { started_at: now },
            Phase::Running { started_at } => Phase::Done(Attempt {
                elapsed_ms: now - started_at,
            }),
        }
    }
}

/// Whether a keydown should count as a press: any single printable character (letters, digits,
/// symbols, space, Hangul), but not named keys like Enter/Tab/Escape/arrows/F-keys/modifiers,
/// and not shortcuts held with Ctrl/Alt/Meta. `key` is `KeyboardEvent.key`.
pub fn is_play_key(key: &str, shortcut_modifier: bool) -> bool {
    !shortcut_modifier && key.chars().count() == 1
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attempt {
    pub elapsed_ms: f64,
}

impl Attempt {
    pub fn error_ms(self) -> f64 {
        self.elapsed_ms - TARGET_MS
    }

    pub fn grade(self) -> Grade {
        match self.error_ms().abs() {
            e if e <= 10.0 => Grade::Perfect,
            e if e <= 50.0 => Grade::Great,
            e if e <= 150.0 => Grade::Good,
            _ => Grade::Miss,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    Perfect,
    Great,
    Good,
    Miss,
}

impl Grade {
    pub fn label(self) -> &'static str {
        match self {
            Grade::Perfect => "완벽",
            Grade::Great => "훌륭",
            Grade::Good => "좋음",
            Grade::Miss => "아쉬움",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_presses_measure_elapsed_time() {
        let done = Phase::Idle.press(500.0).press(1520.0);
        assert_eq!(done, Phase::Done(Attempt { elapsed_ms: 1020.0 }));
    }

    #[test]
    fn press_after_result_starts_new_round() {
        let done = Phase::Done(Attempt { elapsed_ms: 900.0 });
        assert_eq!(done.press(42.0), Phase::Running { started_at: 42.0 });
    }

    #[test]
    fn printable_keys_play_but_special_keys_do_not() {
        for key in ["a", "Z", "7", " ", "/", "ㅁ"] {
            assert!(is_play_key(key, false), "{key:?} should play");
        }
        for key in ["Enter", "Tab", "Escape", "Shift", "Control", "ArrowUp", "F5", "Backspace", "Process", "Dead"] {
            assert!(!is_play_key(key, false), "{key:?} should not play");
        }
        assert!(!is_play_key("r", true), "Ctrl/Cmd+R is a shortcut, not a press");
    }

    #[test]
    fn grade_uses_absolute_error() {
        let at = |ms| Attempt { elapsed_ms: ms }.grade();
        assert_eq!(at(1000.0), Grade::Perfect);
        assert_eq!(at(990.0), Grade::Perfect);
        assert_eq!(at(1050.0), Grade::Great);
        assert_eq!(at(851.0), Grade::Good);
        assert_eq!(at(1151.0), Grade::Miss);
    }
}
