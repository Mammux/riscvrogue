#[derive(Clone, Copy)]
pub enum GameKey {
    Move { dx: i32, dy: i32 },
    Run { dx: i32, dy: i32 },
    Options,
    Char(u8),
    MessageHistoryBack,
    MessageHistoryForward,
    Quit,
    Unknown,
}

pub fn char_direction(byte: u8) -> Option<(i32, i32)> {
    match byte {
        b'h' | b'4' => Some((-1, 0)),
        b'l' | b'6' => Some((1, 0)),
        b'k' | b'8' => Some((0, -1)),
        b'j' | b'2' => Some((0, 1)),
        b'y' | b'7' => Some((-1, -1)),
        b'u' | b'9' => Some((1, -1)),
        b'b' | b'1' => Some((-1, 1)),
        b'n' | b'3' => Some((1, 1)),
        _ => None,
    }
}

pub fn decode_key(byte: u8) -> GameKey {
    match byte {
        b'h' => GameKey::Move { dx: -1, dy: 0 },
        b'l' => GameKey::Move { dx: 1, dy: 0 },
        b'k' => GameKey::Move { dx: 0, dy: -1 },
        b'j' => GameKey::Move { dx: 0, dy: 1 },
        b'y' => GameKey::Move { dx: -1, dy: -1 },
        b'u' => GameKey::Move { dx: 1, dy: -1 },
        b'b' => GameKey::Move { dx: -1, dy: 1 },
        b'n' => GameKey::Move { dx: 1, dy: 1 },
        // Shifted arrow/numpad keys from the graphical driver and browser.
        0x11 => GameKey::Run { dx: -1, dy: 0 },
        0x12 => GameKey::Run { dx: 1, dy: 0 },
        0x13 => GameKey::Run { dx: 0, dy: -1 },
        0x14 => GameKey::Run { dx: 0, dy: 1 },
        0x15 => GameKey::Run { dx: -1, dy: -1 },
        0x16 => GameKey::Run { dx: 1, dy: -1 },
        0x17 => GameKey::Run { dx: -1, dy: 1 },
        0x18 => GameKey::Run { dx: 1, dy: 1 },
        b'O' => GameKey::Options,
        // Backspace / delete for editing extended commands.
        0x08 | 0x7f => GameKey::Char(0x08),
        // Enter submits an extended command.
        b'\r' | b'\n' => GameKey::Char(b'\n'),
        // Escape closes overlays and cancels prompts.
        0x1b => GameKey::Char(0x1b),
        // Ctrl-P / Ctrl-N page through earlier messages.
        0x10 => GameKey::MessageHistoryBack,
        0x0e => GameKey::MessageHistoryForward,
        // Ctrl-C / Ctrl-D remain an emergency quit. Plain `q` is quaff,
        // as in Hack and NetHack.
        0x03 | 0x04 => GameKey::Quit,
        b' '..=b'~' => GameKey::Char(byte),
        _ => GameKey::Unknown,
    }
}

/// Decode an ANSI cursor/navigation key escape sequence from a serial or
/// browser terminal.
///
/// Accepts both CSI (`ESC [`) and SS3 (`ESC O`) cursor keys, the
/// `ESC [ 1 ; 2 X` form terminals send for Shift+Arrow, and the Home/End/
/// PageUp/PageDown forms (`ESC [ H`, `ESC [ 1 ~`, `ESC [ 5 ~`, ...) that
/// serial terminals use for the numpad diagonals.
pub fn decode_escape(sequence: &[u8]) -> Option<GameKey> {
    let body = if sequence.starts_with(&[0x1b, b'[']) || sequence.starts_with(&[0x1b, b'O']) {
        &sequence[2..]
    } else {
        return None;
    };
    let (modifier, key) = match body {
        [key] => (1u8, *key),
        [number, b'~'] if number.is_ascii_digit() => (1u8, *number),
        [number, b';', modifier, b'~']
            if number.is_ascii_digit() && modifier.is_ascii_digit() =>
        {
            (*modifier - b'0', *number)
        }
        [b'1', b';', modifier, key] if modifier.is_ascii_digit() => {
            (*modifier - b'0', *key)
        }
        _ => return None,
    };
    let run = modifier == 2;
    let byte = match key {
        b'A' => if run { 0x13 } else { b'k' },
        b'B' => if run { 0x14 } else { b'j' },
        b'C' => if run { 0x12 } else { b'l' },
        b'D' => if run { 0x11 } else { b'h' },
        // Numpad diagonals with NumLock off: Home (up-left), End (down-left),
        // PgUp (up-right), PgDn (down-right). Some terminals use the 7~/8~
        // forms for Home/End.
        b'H' | b'1' | b'7' => if run { 0x15 } else { b'y' },
        b'F' | b'4' | b'8' => if run { 0x17 } else { b'b' },
        b'5' => if run { 0x16 } else { b'u' },
        b'6' => if run { 0x18 } else { b'n' },
        _ => return None,
    };
    Some(decode_key(byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_escape_sequences_map_to_movement_and_runs() {
        assert!(matches!(decode_escape(b"\x1b[A"), Some(GameKey::Move { dx: 0, dy: -1 })));
        assert!(matches!(decode_escape(b"\x1b[B"), Some(GameKey::Move { dx: 0, dy: 1 })));
        assert!(matches!(decode_escape(b"\x1b[C"), Some(GameKey::Move { dx: 1, dy: 0 })));
        assert!(matches!(decode_escape(b"\x1b[D"), Some(GameKey::Move { dx: -1, dy: 0 })));
        assert!(matches!(decode_escape(b"\x1bOA"), Some(GameKey::Move { dx: 0, dy: -1 })));
        assert!(matches!(decode_escape(b"\x1b[1;2C"), Some(GameKey::Run { dx: 1, dy: 0 })));
        assert!(matches!(decode_escape(b"\x1b[1;2D"), Some(GameKey::Run { dx: -1, dy: 0 })));
        assert!(decode_escape(b"\x1b[Z").is_none());
    }

    #[test]
    fn navigation_escape_sequences_map_to_diagonal_moves() {
        for sequence in [
            &b"\x1b[H"[..],
            &b"\x1bOH"[..],
            &b"\x1b[1~"[..],
            &b"\x1b[7~"[..],
        ] {
            assert!(
                matches!(decode_escape(sequence), Some(GameKey::Move { dx: -1, dy: -1 })),
                "{sequence:?}"
            );
        }
        for sequence in [
            &b"\x1b[F"[..],
            &b"\x1bOF"[..],
            &b"\x1b[4~"[..],
            &b"\x1b[8~"[..],
        ] {
            assert!(
                matches!(decode_escape(sequence), Some(GameKey::Move { dx: -1, dy: 1 })),
                "{sequence:?}"
            );
        }
        assert!(matches!(
            decode_escape(b"\x1b[5~"),
            Some(GameKey::Move { dx: 1, dy: -1 })
        ));
        assert!(matches!(
            decode_escape(b"\x1b[6~"),
            Some(GameKey::Move { dx: 1, dy: 1 })
        ));
        assert!(matches!(
            decode_escape(b"\x1b[5;2~"),
            Some(GameKey::Run { dx: 1, dy: -1 })
        ));
        assert!(matches!(
            decode_escape(b"\x1b[1;2H"),
            Some(GameKey::Run { dx: -1, dy: -1 })
        ));
        assert!(decode_escape(b"\x1b[2~").is_none());
    }

    #[test]
    fn roguelike_commands_are_not_reserved_or_aliased() {
        assert!(matches!(decode_key(b'q'), GameKey::Char(b'q')));
        assert!(matches!(decode_key(b'o'), GameKey::Char(b'o')));
        assert!(matches!(decode_key(b'O'), GameKey::Options));
        assert!(matches!(decode_key(b'y'), GameKey::Move { dx: -1, dy: -1 }));
        assert!(matches!(decode_key(b'1'), GameKey::Char(b'1')));
        assert_eq!(char_direction(b'1'), Some((-1, 1)));
        assert_eq!(char_direction(b'6'), Some((1, 0)));
        assert_eq!(char_direction(b'5'), None);
        assert!(matches!(decode_key(0x03), GameKey::Quit));
        assert!(matches!(decode_key(0x10), GameKey::MessageHistoryBack));
        assert!(matches!(decode_key(0x0e), GameKey::MessageHistoryForward));
        assert!(matches!(decode_key(0x12), GameKey::Run { dx: 1, dy: 0 }));
        assert!(matches!(decode_key(0x15), GameKey::Run { dx: -1, dy: -1 }));
        assert!(matches!(decode_key(0x16), GameKey::Run { dx: 1, dy: -1 }));
        assert!(matches!(decode_key(0x17), GameKey::Run { dx: -1, dy: 1 }));
        assert!(matches!(decode_key(0x18), GameKey::Run { dx: 1, dy: 1 }));
    }
}
