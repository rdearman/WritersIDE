use crossterm::event::{self, Event, MouseEvent, MouseEventKind};
use std::{io, time::Duration};

fn can_coalesce(current: &Event, next: &Event) -> bool {
    matches!(
        (current, next),
        (Event::Resize(..), Event::Resize(..))
            | (
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Moved,
                    ..
                }),
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Moved,
                    ..
                })
            )
    )
}

/// Coalesce only events whose intermediate positions have no author action.
/// A pending key/click is kept in order, never consumed as coalescing input.
pub(super) fn next(pending: &mut Option<Event>) -> io::Result<(Option<Event>, usize, bool)> {
    let first = if let Some(event) = pending.take() {
        event
    } else {
        if !event::poll(Duration::from_millis(200))? {
            return Ok((None, 0, false));
        }
        event::read()?
    };
    let mut current = first;
    let mut coalesced = 0;
    let replaceable = |event: &Event| {
        matches!(
            event,
            Event::Resize(..)
                | Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Moved,
                    ..
                })
        )
    };
    while replaceable(&current) && coalesced < 128 && event::poll(Duration::ZERO)? {
        let next = event::read()?;
        if can_coalesce(&current, &next) {
            current = next;
            coalesced += 1;
        } else {
            *pending = Some(next);
            break;
        }
    }
    let pressure = pending.is_some() || event::poll(Duration::ZERO)?;
    if matches!(
        current,
        Event::Mouse(MouseEvent {
            kind: MouseEventKind::Moved,
            ..
        })
    ) {
        Ok((None, coalesced + 1, pressure))
    } else {
        Ok((Some(current), coalesced, pressure))
    }
}

#[cfg(test)]
mod tests {
    use crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };

    use super::can_coalesce;

    #[test]
    fn consecutive_resizes_can_be_coalesced() {
        assert!(can_coalesce(
            &Event::Resize(80, 24),
            &Event::Resize(100, 30)
        ));
    }

    #[test]
    fn consecutive_mouse_moves_can_be_coalesced() {
        let moved = Event::Mouse(MouseEvent {
            kind: MouseEventKind::Moved,
            column: 3,
            row: 4,
            modifiers: KeyModifiers::NONE,
        });
        assert!(can_coalesce(&moved, &moved));
    }

    #[test]
    fn author_keys_are_never_coalesced_with_replaceable_events() {
        let key = Event::Key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::NONE));
        let resize = Event::Resize(100, 30);
        let moved = Event::Mouse(MouseEvent {
            kind: MouseEventKind::Moved,
            column: 3,
            row: 4,
            modifiers: KeyModifiers::NONE,
        });
        assert!(!can_coalesce(&moved, &key));
        assert!(!can_coalesce(&resize, &key));
    }

    #[test]
    fn clicks_are_not_coalesced_as_mouse_motion() {
        let moved = Event::Mouse(MouseEvent {
            kind: MouseEventKind::Moved,
            column: 3,
            row: 4,
            modifiers: KeyModifiers::NONE,
        });
        let click = Event::Mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 3,
            row: 4,
            modifiers: KeyModifiers::NONE,
        });
        assert!(!can_coalesce(&moved, &click));
    }
}
