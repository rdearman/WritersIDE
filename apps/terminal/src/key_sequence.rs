use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

pub(super) fn parse_effective_shortcut(
    value: &str,
) -> Result<KeyEvent, Box<dyn std::error::Error>> {
    if value.eq_ignore_ascii_case("insert") {
        Ok(KeyEvent::new(KeyCode::Insert, KeyModifiers::NONE))
    } else {
        parse_shortcut(value)
    }
}

pub(super) fn parse_shortcut(value: &str) -> Result<KeyEvent, Box<dyn std::error::Error>> {
    let parts = value.split('+').collect::<Vec<_>>();
    let key = parts.last().copied().ok_or("empty key chord")?;
    let mut modifiers = KeyModifiers::empty();
    for modifier in &parts[..parts.len().saturating_sub(1)] {
        let flag = match modifier.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => KeyModifiers::CONTROL,
            "alt" => KeyModifiers::ALT,
            "shift" => KeyModifiers::SHIFT,
            _ => return Err(format!("unsupported key modifier: {modifier}").into()),
        };
        if modifiers.contains(flag) {
            return Err(format!("duplicate key modifier: {modifier}").into());
        }
        modifiers |= flag;
    }
    let function_number = key
        .strip_prefix('F')
        .or_else(|| key.strip_prefix('f'))
        .filter(|number| !number.is_empty());
    let named_code = match key.to_ascii_lowercase().as_str() {
        "plus" => Some(KeyCode::Char('+')),
        "insert" | "ins" => Some(KeyCode::Insert),
        "delete" | "del" => Some(KeyCode::Delete),
        "up" => Some(KeyCode::Up),
        "down" => Some(KeyCode::Down),
        "left" => Some(KeyCode::Left),
        "right" => Some(KeyCode::Right),
        "home" => Some(KeyCode::Home),
        "end" => Some(KeyCode::End),
        "pageup" | "pgup" => Some(KeyCode::PageUp),
        "pagedown" | "pgdn" => Some(KeyCode::PageDown),
        "tab" => Some(KeyCode::Tab),
        "backtab" => Some(KeyCode::BackTab),
        "enter" | "return" => Some(KeyCode::Enter),
        "backspace" => Some(KeyCode::Backspace),
        "esc" | "escape" => Some(KeyCode::Esc),
        _ => None,
    };
    if modifiers.is_empty() && function_number.is_none() {
        return Err("command shortcuts must include Ctrl, Alt, or Shift".into());
    }
    let code = if key == "\\" && modifiers == KeyModifiers::CONTROL {
        // Legacy terminal protocols encode Ctrl+Backslash as ASCII FS (0x1C).
        // Crossterm decodes that byte as Ctrl+4 because both chords have the
        // same representation without an enhanced keyboard protocol.
        KeyCode::Char('4')
    } else if let Some(code) = named_code {
        code
    } else if let Some(number) = function_number {
        let number: u8 = number.parse()?;
        if !(1..=14).contains(&number) {
            return Err("function shortcut must be F1–F14".into());
        }
        KeyCode::F(number)
    } else {
        let mut chars = key.chars();
        let Some(character) = chars.next() else {
            return Err("missing shortcut key".into());
        };
        if chars.next().is_some() || !character.is_ascii() {
            return Err("shortcut key must be one ASCII character or F-key".into());
        }
        KeyCode::Char(character.to_ascii_lowercase())
    };
    Ok(KeyEvent::new(code, modifiers))
}

pub(super) const KEY_SEQUENCE_TIMEOUT: Duration = Duration::from_millis(900);

pub(super) fn parse_key_sequence(value: &str) -> Result<Vec<KeyEvent>, Box<dyn std::error::Error>> {
    let mut chords = Vec::new();
    let mut current = String::new();
    let mut previous = None;
    for character in value.chars() {
        // A comma after '+' names the comma key (for example Ctrl+,); other
        // commas separate sequential chords, as in Ctrl+\\, 1.
        if (character == ',' && previous != Some('+')) || character.is_whitespace() {
            let chord = current.trim();
            if !chord.is_empty() {
                chords.push(chord.to_owned());
            }
            current.clear();
        } else {
            current.push(character);
        }
        previous = Some(character);
    }
    let chord = current.trim();
    if !chord.is_empty() {
        chords.push(chord.to_owned());
    }
    let sequence = chords
        .iter()
        .enumerate()
        .map(|(index, chord)| {
            if index == 0 {
                parse_shortcut(chord)
            } else {
                parse_sequence_chord(chord)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    if !(1..=4).contains(&sequence.len()) {
        return Err("context key sequences must contain one to four key chords".into());
    }
    Ok(sequence)
}

pub(super) fn parse_sequence_chord(value: &str) -> Result<KeyEvent, Box<dyn std::error::Error>> {
    if let Ok(event) = parse_shortcut(value) {
        return Ok(event);
    }
    let mut chars = value.chars();
    let Some(character) = chars.next() else {
        return Err("missing key in context sequence".into());
    };
    if chars.next().is_some() || !character.is_ascii() {
        return Err(format!("invalid context sequence chord: {value}").into());
    }
    Ok(KeyEvent::new(
        KeyCode::Char(character.to_ascii_lowercase()),
        KeyModifiers::NONE,
    ))
}

pub(super) fn key_sequences_equal(left: &[KeyEvent], right: &[KeyEvent]) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(left, right)| {
            same_keycode(left.code, right.code) && left.modifiers == right.modifiers
        })
}

pub(super) fn key_sequence_starts_with(sequence: &[KeyEvent], prefix: &[KeyEvent]) -> bool {
    prefix.len() <= sequence.len()
        && sequence.iter().zip(prefix).all(|(key, prefix_key)| {
            same_keycode(key.code, prefix_key.code) && key.modifiers == prefix_key.modifiers
        })
}

pub(super) fn is_reserved_command_shortcut(event: KeyEvent) -> bool {
    let ctrl = KeyModifiers::CONTROL;
    let exact = |code, modifiers| event.code == code && event.modifiers == modifiers;
    exact(KeyCode::Char('s'), ctrl)
        || exact(KeyCode::Char('z'), ctrl)
        || exact(KeyCode::Char('y'), ctrl)
        || exact(KeyCode::Char('z'), ctrl | KeyModifiers::SHIFT)
        || exact(KeyCode::Char('g'), ctrl)
        || exact(KeyCode::Tab, ctrl)
        || exact(KeyCode::F(3), KeyModifiers::NONE)
        || exact(KeyCode::F(3), KeyModifiers::SHIFT)
}

pub(super) fn same_keycode(left: KeyCode, right: KeyCode) -> bool {
    match (left, right) {
        (KeyCode::Char(a), KeyCode::Char(b)) => a.eq_ignore_ascii_case(&b),
        _ => left == right,
    }
}

pub(super) fn format_key_event(event: KeyEvent) -> String {
    if event.code == KeyCode::Char('4') && event.modifiers == KeyModifiers::CONTROL {
        // Canonical name for terminal byte 0x1C; Ctrl+4 is indistinguishable
        // on the baseline protocol and is accepted as an alias by the parser.
        return r"Ctrl+\".into();
    }
    let mut parts = Vec::new();
    if event.modifiers.contains(KeyModifiers::CONTROL) {
        parts.push("Ctrl".to_owned());
    }
    if event.modifiers.contains(KeyModifiers::ALT) {
        parts.push("Alt".to_owned());
    }
    if event.modifiers.contains(KeyModifiers::SHIFT) {
        parts.push("Shift".to_owned());
    }
    parts.push(match event.code {
        KeyCode::Char('+') => "Plus".to_owned(),
        KeyCode::Char(ch) => ch.to_ascii_uppercase().to_string(),
        KeyCode::F(number) => format!("F{number}"),
        other => format!("{other:?}"),
    });
    parts.join("+")
}

pub(super) fn format_key_sequence(sequence: &[KeyEvent]) -> String {
    sequence
        .iter()
        .map(|event| format_key_event(*event))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_multichord_sequences() {
        let sequence = parse_key_sequence(r"Ctrl+\, Shift+Tab").expect("valid sequence");

        assert_eq!(sequence.len(), 2);
        assert_eq!(format_key_sequence(&sequence), r"Ctrl+\, Shift+Tab");
        assert!(key_sequences_equal(
            &sequence,
            &parse_key_sequence(r"Ctrl+4, Shift+Tab").expect("terminal alias")
        ));
    }

    #[test]
    fn parses_comma_key_and_rejects_unmodified_command_shortcuts() {
        let comma = parse_key_sequence("Ctrl+,").expect("comma is part of chord");
        assert_eq!(comma[0].code, KeyCode::Char(','));
        assert!(parse_key_sequence("A").is_err());
    }

    #[test]
    fn rejects_reserved_prefixes_and_normalizes_character_case() {
        let save = parse_shortcut("Ctrl+S").expect("valid chord");
        let lower_save = parse_shortcut("ctrl+s").expect("valid chord");

        assert!(is_reserved_command_shortcut(save));
        assert!(key_sequences_equal(&[save], &[lower_save]));
        assert!(key_sequence_starts_with(
            &[lower_save],
            &[parse_shortcut("Ctrl+S").unwrap()]
        ));
    }
}
