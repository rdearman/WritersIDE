use super::*;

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
        if matches!(
            (&current, &next),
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
        ) {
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
