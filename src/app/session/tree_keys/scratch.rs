use gpui::Keystroke;

#[derive(Debug, PartialEq)]
pub(super) enum Motion {
    Prefix,
    Key(&'static str),
    Half(bool),
}

pub(super) fn motion(k: &Keystroke, pending_g: &mut bool) -> Option<Motion> {
    let second = std::mem::take(pending_g);
    let m = &k.modifiers;
    if m.platform || m.alt || m.function { return None }
    Some(match (m.control, m.shift, k.key.as_str()) {
        (false, false, "j") | (true, false, "n") => Motion::Key("down"),
        (false, false, "k") | (true, false, "p") => Motion::Key("up"),
        (false, false, "h") => Motion::Key("left"),
        (false, false, "l") => Motion::Key("right"),
        (false, false, "g") if second => Motion::Key("home"),
        (false, false, "g") => { *pending_g = true; Motion::Prefix }
        (false, true, "g") => Motion::Key("end"),
        (true, false, "d") => Motion::Half(true),
        (true, false, "u") => Motion::Half(false),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_vim_motions() {
        let mut pending = false;
        let mut press = |key| motion(&Keystroke::parse(key).unwrap(), &mut pending);
        for (key, name) in [("j", "down"), ("ctrl-n", "down"), ("k", "up"), ("ctrl-p", "up"),
            ("h", "left"), ("l", "right"), ("shift-g", "end")] {
            assert_eq!(press(key), Some(Motion::Key(name)));
        }
        assert_eq!(press("ctrl-d"), Some(Motion::Half(true)));
        assert_eq!(press("ctrl-u"), Some(Motion::Half(false)));
        assert_eq!(press("g"), Some(Motion::Prefix));
        assert_eq!(press("cmd-j"), None);
        assert_eq!(press("g"), Some(Motion::Prefix));
        assert_eq!(press("g"), Some(Motion::Key("home")));
        assert_eq!(press("ctrl-shift-p"), None);
    }
}
