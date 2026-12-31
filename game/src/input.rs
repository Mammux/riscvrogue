pub enum GameKey {
    Move { dx: i32, dy: i32 },
    Run { dx: i32, dy: i32 },
    Options,
    Char(u8),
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
        // Shifted arrow keys from the graphical driver.
        0x11 => GameKey::Run { dx: -1, dy: 0 },
        0x12 => GameKey::Run { dx: 1, dy: 0 },
        0x13 => GameKey::Run { dx: 0, dy: -1 },
        0x14 => GameKey::Run { dx: 0, dy: 1 },
        b'O' => GameKey::Options,
        // Backspace / delete for editing extended commands.
        0x08 | 0x7f => GameKey::Char(0x08),
        // Enter submits an extended command.
        b'\r' | b'\n' => GameKey::Char(b'\n'),
        // Escape closes overlays and cancels prompts.
        0x1b => GameKey::Char(0x1b),
        // Ctrl-C / Ctrl-D remain an emergency quit. Plain `q` is quaff,
        // as in Hack and NetHack.
        0x03 | 0x04 => GameKey::Quit,
        b' '..=b'~' => GameKey::Char(byte),
        _ => GameKey::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(matches!(decode_key(0x12), GameKey::Run { dx: 1, dy: 0 }));
    }
}
