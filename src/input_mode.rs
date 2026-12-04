//! Korean/English mode through fcitx5, shared by all Linux desktops.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Run a small fcitx5 command without leaving a stalled child behind.
fn command(program: &str, args: &[&str]) -> Option<String> {
    let mut child = Command::new(program).args(args)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().ok()?;
    let deadline = Instant::now() + Duration::from_millis(300);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                let output = child.wait_with_output().ok()?;
                return String::from_utf8(output.stdout).ok().map(|s| s.trim().to_owned());
            }
            Ok(Some(_)) => return None,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// State 0 is unavailable; an active non-Hangul method is treated as Latin.
fn parse(state: &str, name: Option<&str>) -> Option<bool> {
    match state.trim() {
        "1" => Some(false),
        "2" => name.map(|n| n.to_ascii_lowercase().contains("hangul")),
        _ => None,
    }
}

pub fn read() -> Option<bool> {
    let state = command("fcitx5-remote", &[])?;
    let name = if state == "2" { Some(command("fcitx5-remote", &["-n"])?) } else { None };
    parse(&state, name.as_deref())
}

pub fn set(korean: bool) {
    if read().is_some_and(|current| current != korean) {
        let _ = command("fcitx5-remote", &[if korean { "-o" } else { "-c" }]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_and_method_names() {
        assert_eq!(parse("1", None), Some(false));
        assert_eq!(parse(" 2\n", Some("Hangul")), Some(true));
        assert_eq!(parse("2", Some("fcitx-hANGUL")), Some(true));
        assert_eq!(parse("2", Some("keyboard-us")), Some(false));
        assert_eq!(parse("2", Some("")), Some(false));
        assert_eq!(parse("2", None), None);
        for state in ["0", "", "3", "unavailable"] {
            assert_eq!(parse(state, Some("hangul")), None);
        }
    }

    #[test]
    fn command_trims_output_and_rejects_failures() {
        assert_eq!(command("/bin/sh", &["-c", "printf ' 2\\n'"]), Some("2".into()));
        assert_eq!(command("/bin/sh", &["-c", "printf 2; exit 1"]), None);
        assert_eq!(command("/nonexistent/flockswitch-fcitx5-remote", &[]), None);
    }

    #[test]
    fn stalled_command_is_killed() {
        assert_eq!(command("/bin/sh", &["-c", "exec sleep 30"]), None);
    }
}
