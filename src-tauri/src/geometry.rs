use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

// Ghostty 未提供 AXBoundsForRange 时，使用其实际文本视图与 PTY 网格定位。
pub fn grid_caret(view: Rect, grid: crate::terminal_model::CursorGrid) -> Option<Rect> {
    if grid.columns == 0
        || grid.rows == 0
        || grid.column >= grid.columns
        || grid.row >= grid.rows
        || ![view.x, view.y, view.width, view.height]
            .into_iter()
            .all(f64::is_finite)
        || view.width <= 0.
        || view.height <= 0.
    {
        return None;
    }
    let width = view.width / f64::from(grid.columns);
    let height = view.height / f64::from(grid.rows);
    Some(Rect {
        x: view.x + f64::from(grid.column) * width,
        y: view.y + f64::from(grid.row) * height,
        width,
        height,
    })
}

pub fn place_panel(
    caret: Rect,
    screen: Rect,
    width: f64,
    height: f64,
    anchor_x: f64,
    anchor_y: f64,
) -> (Rect, bool, bool) {
    let width = width.clamp(1., screen.width.max(1.));
    let height = height.clamp(1., screen.height.max(1.));
    let above = caret.y + caret.height + height + anchor_y > screen.y + screen.height
        && caret.y - height - anchor_y >= screen.y;
    let desired_x = caret.x + anchor_x;
    let x = desired_x.clamp(screen.x, screen.x + screen.width - width);
    let y = (if above {
        caret.y - height - anchor_y
    } else {
        caret.y + caret.height + anchor_y
    })
    .clamp(screen.y, screen.y + screen.height - height);
    (
        Rect {
            x,
            y,
            width,
            height,
        },
        above,
        x != desired_x,
    )
}
