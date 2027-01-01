//! Coordinate transforms, viewport changes and pointer interaction for boards.

use super::{
    AppState, PlanningBoardDrag, PlanningBoardView, Workspace, format_planning_board_markdown,
    write_board_svg_export,
};
use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;

pub(super) fn planning_board_bounds(
    items: &[story_storage::PlanningBoardItemRecord],
) -> ([f64; 2], [f64; 2]) {
    fn bounds(values: impl Iterator<Item = f64>) -> [f64; 2] {
        let values = values.collect::<Vec<_>>();
        let Some(minimum) = values.iter().copied().reduce(f64::min) else {
            return [0.0, 10.0];
        };
        let maximum = values.iter().copied().reduce(f64::max).unwrap_or(minimum);
        let padding = ((maximum - minimum) * 0.1).max(1.0);
        [minimum - padding, maximum + padding]
    }
    (
        bounds(items.iter().flat_map(|item| [item.x, item.x + item.width])),
        bounds(items.iter().map(|item| item.y + item.height)),
    )
}

pub(super) fn planning_canvas_to_world(
    area: Rect,
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
    column: u16,
    row: u16,
) -> Option<(f64, f64)> {
    if area.width == 0 || area.height == 0 || !area.contains((column, row).into()) {
        return None;
    }
    let x_fraction = (column - area.x) as f64 / area.width as f64;
    let y_fraction = (row - area.y) as f64 / area.height as f64;
    Some((
        x_bounds[0] + x_fraction * (x_bounds[1] - x_bounds[0]),
        y_bounds[1] - y_fraction * (y_bounds[1] - y_bounds[0]),
    ))
}

#[cfg(test)]
pub(super) fn planning_world_to_canvas(
    area: Rect,
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
    x: f64,
    y: f64,
) -> Option<(u16, u16)> {
    if area.width == 0 || area.height == 0 {
        return None;
    }
    let x_fraction = ((x - x_bounds[0]) / (x_bounds[1] - x_bounds[0])).clamp(0.0, 0.999_999);
    let y_fraction = ((y_bounds[1] - y) / (y_bounds[1] - y_bounds[0])).clamp(0.0, 0.999_999);
    Some((
        area.x + (x_fraction * area.width as f64).floor() as u16,
        area.y + (y_fraction * area.height as f64).floor() as u16,
    ))
}

fn move_bounds(bounds: [f64; 2], delta: f64) -> [f64; 2] {
    [bounds[0] + delta, bounds[1] + delta]
}

fn zoom_bounds(bounds: [f64; 2], focus: f64, scale: f64) -> [f64; 2] {
    [
        focus + (bounds[0] - focus) * scale,
        focus + (bounds[1] - focus) * scale,
    ]
}

pub(super) fn handle_planning_board_mouse(
    state: &mut AppState,
    mouse: MouseEvent,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(board) = state
        .planning_board_id
        .filter(|_| state.workspace == Workspace::PlanningBoards)
    else {
        return Ok(());
    };
    if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
        state.planning_drag = None;
        return Ok(());
    }
    let Some(area) = state.planning_board_area else {
        return Ok(());
    };
    if matches!(
        mouse.kind,
        MouseEventKind::ScrollUp
            | MouseEventKind::ScrollDown
            | MouseEventKind::ScrollLeft
            | MouseEventKind::ScrollRight
    ) && !area.contains((mouse.column, mouse.row).into())
    {
        return Ok(());
    }
    let items = state.app.list_planning_board_items(board)?;
    let default_bounds = planning_board_bounds(&items);
    let (x_bounds, y_bounds) = state
        .planning_board_view
        .as_ref()
        .filter(|view| view.board_id == board)
        .map(|view| (view.x_bounds, view.y_bounds))
        .unwrap_or(default_bounds);
    if matches!(
        mouse.kind,
        MouseEventKind::ScrollUp
            | MouseEventKind::ScrollDown
            | MouseEventKind::ScrollLeft
            | MouseEventKind::ScrollRight
    ) {
        let mut next_x = x_bounds;
        let mut next_y = y_bounds;
        match mouse.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown
                if mouse
                    .modifiers
                    .contains(crossterm::event::KeyModifiers::CONTROL) =>
            {
                let focus =
                    planning_canvas_to_world(area, x_bounds, y_bounds, mouse.column, mouse.row)
                        .unwrap_or((
                            (x_bounds[0] + x_bounds[1]) / 2.0,
                            (y_bounds[0] + y_bounds[1]) / 2.0,
                        ));
                let scale = if mouse.kind == MouseEventKind::ScrollUp {
                    0.8
                } else {
                    1.25
                };
                next_x = zoom_bounds(x_bounds, focus.0, scale);
                next_y = zoom_bounds(y_bounds, focus.1, scale);
                state.message = if scale < 1.0 {
                    "Planning board zoomed in".into()
                } else {
                    "Planning board zoomed out".into()
                };
            }
            MouseEventKind::ScrollUp => {
                next_y = move_bounds(y_bounds, (y_bounds[1] - y_bounds[0]) * 0.1);
                state.message = "Panned planning board up".into();
            }
            MouseEventKind::ScrollDown => {
                next_y = move_bounds(y_bounds, -(y_bounds[1] - y_bounds[0]) * 0.1);
                state.message = "Panned planning board down".into();
            }
            MouseEventKind::ScrollLeft => {
                next_x = move_bounds(x_bounds, -(x_bounds[1] - x_bounds[0]) * 0.1);
                state.message = "Panned planning board left".into();
            }
            MouseEventKind::ScrollRight => {
                next_x = move_bounds(x_bounds, (x_bounds[1] - x_bounds[0]) * 0.1);
                state.message = "Panned planning board right".into();
            }
            _ => {}
        }
        state.planning_board_view = Some(PlanningBoardView {
            board_id: board,
            x_bounds: next_x,
            y_bounds: next_y,
        });
        return Ok(());
    }
    match mouse.kind {
        MouseEventKind::Down(MouseButton::Left) => {
            let Some((x, y)) =
                planning_canvas_to_world(area, x_bounds, y_bounds, mouse.column, mouse.row)
            else {
                return Ok(());
            };
            if let Some((index, item)) = items.iter().enumerate().rev().find(|(_, item)| {
                x >= item.x && x <= item.x + item.width && y >= item.y && y <= item.y + item.height
            }) {
                state.selected = index;
                state.planning_drag = Some(PlanningBoardDrag {
                    item_id: item.id,
                    origin: (item.x, item.y),
                    pointer_origin: (x, y),
                    x_bounds,
                    y_bounds,
                });
                state.message = format!("Selected {} planning card", item.entity_kind);
            }
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            let Some(drag) = state.planning_drag.clone() else {
                return Ok(());
            };
            let Some((x, y)) = planning_canvas_to_world(
                area,
                drag.x_bounds,
                drag.y_bounds,
                mouse.column,
                mouse.row,
            ) else {
                return Ok(());
            };
            let position = (
                drag.origin.0 + x - drag.pointer_origin.0,
                drag.origin.1 + y - drag.pointer_origin.1,
            );
            state
                .app
                .move_planning_board_item(drag.item_id, position.0, position.1)?;
            if let Some(index) = state
                .app
                .list_planning_board_items(board)?
                .iter()
                .position(|item| item.id == drag.item_id)
            {
                state.selected = index;
            }
            state.message = format!(
                "Moved planning card to ({:.1}, {:.1})",
                position.0, position.1
            );
        }
        _ => {}
    }
    Ok(())
}

impl AppState {
    pub(super) fn handle_legacy_planning_board_command(
        &mut self,
        cmd: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if cmd == "board-back" {
            self.planning_board_id = None;
            self.planning_connector_source = None;
            self.planning_board_view = None;
            self.selected = 0;
            self.message = "Planning board list".into();
        } else if let Some(value) = cmd.strip_prefix("board-open ") {
            let id = story_core::PlanningBoardId(value.trim().parse()?);
            if !self
                .app
                .list_planning_boards()?
                .iter()
                .any(|board| board.id == id)
            {
                return Err("planning board no longer exists".into());
            }
            self.planning_board_id = Some(id);
            self.planning_connector_source = None;
            self.planning_board_view = None;
            self.selected = 0;
            self.switch(Workspace::PlanningBoards);
            self.message = format!("Opened planning board {id} · Ctrl+arrows move cards");
        } else if let Some(title) = cmd.strip_prefix("board ") {
            let id = self.app.create_planning_board(title.trim())?;
            self.planning_board_id = Some(id);
            self.planning_connector_source = None;
            self.planning_board_view = None;
            self.selected = 0;
            self.switch(Workspace::PlanningBoards);
            self.message = format!("Created planning board {id}");
        } else if let Some(rest) = cmd.strip_prefix("board-list ") {
            let board = story_core::PlanningBoardId(rest.trim().parse()?);
            self.message = self
                .app
                .list_planning_board_items(board)?
                .into_iter()
                .map(|item| {
                    format!(
                        "{} · {} {} at ({}, {})",
                        item.id, item.entity_kind, item.entity_id, item.x, item.y
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ");
        } else if let Some(rest) = cmd.strip_prefix("board-export ") {
            let board = story_core::PlanningBoardId(rest.trim().parse()?);
            let title = self
                .app
                .list_planning_boards()?
                .into_iter()
                .find(|candidate| candidate.id == board)
                .ok_or("planning board not found")?
                .title;
            self.message =
                format_planning_board_markdown(&title, &self.app.list_planning_board_items(board)?);
        } else if let Some(rest) = cmd.strip_prefix("board-export-svg ") {
            let board = story_core::PlanningBoardId(rest.trim().parse()?);
            let bytes = self.app.planning_board_svg(board)?;
            let output = write_board_svg_export(
                self.app.project_root(),
                &format!("board-{board}.svg"),
                bytes.as_bytes(),
            )?;
            self.message = format!("Exported SVG planning board to {}", output.display());
        } else if let Some(rest) = cmd.strip_prefix("board-move ") {
            let mut parts = rest.split_whitespace();
            let item = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing board item UUID")?.parse()?,
            );
            let x = parts.next().ok_or("missing x coordinate")?.parse()?;
            let y = parts.next().ok_or("missing y coordinate")?.parse()?;
            self.app.move_planning_board_item(item, x, y)?;
            self.message = format!("Moved planning card to ({x}, {y})");
        } else if let Some(rest) = cmd.strip_prefix("board-resize ") {
            let mut parts = rest.split_whitespace();
            let item = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing board item UUID")?.parse()?,
            );
            let width = parts.next().ok_or("missing width")?.parse()?;
            let height = parts.next().ok_or("missing height")?.parse()?;
            self.app.resize_planning_board_item(item, width, height)?;
            self.message = format!("Resized planning card to {width:.1}×{height:.1}");
        } else if let Some(rest) = cmd.strip_prefix("board-connect ") {
            let mut parts = rest.split_whitespace();
            let board =
                story_core::PlanningBoardId(parts.next().ok_or("missing board UUID")?.parse()?);
            let source = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing source item UUID")?.parse()?,
            );
            let target = story_core::PlanningBoardItemId(
                parts.next().ok_or("missing target item UUID")?.parse()?,
            );
            let label = parts.next().unwrap_or("");
            let id = self
                .app
                .connect_planning_board_items(board, source, target, label)?;
            self.message = format!("Added board connector {id}");
        } else if let Some(rest) = cmd.strip_prefix("board-add ") {
            let mut parts = rest.split_whitespace();
            let board =
                story_core::PlanningBoardId(parts.next().ok_or("missing board UUID")?.parse()?);
            let kind = parts.next().ok_or("missing entity kind")?;
            let entity = parts.next().ok_or("missing entity UUID")?;
            let x: f64 = parts.next().ok_or("missing x coordinate")?.parse()?;
            let y: f64 = parts.next().ok_or("missing y coordinate")?.parse()?;
            let note = parts.collect::<Vec<_>>().join(" ");
            let id = self
                .app
                .add_planning_board_item(board, kind, entity, x, y, &note)?;
            self.message = format!("Placed {kind} on planning board as {id}");
        } else {
            return Ok(false);
        }
        Ok(true)
    }
}
