use alacritty_terminal::{
    ansi::Processor,
    event::VoidListener,
    term::{SizeInfo, Term},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BufferSnapshot {
    pub buffer: String,
    pub cursor: usize,
    pub cwd: Option<String>,
    pub grid: CursorGrid,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct CursorGrid {
    pub column: u16,
    pub row: u16,
    pub columns: u16,
    pub rows: u16,
}

pub struct TerminalModel {
    term: Term<VoidListener>,
    parser: Processor,
    cols: u16,
    rows: u16,
}
impl TerminalModel {
    pub fn new(id: &str, cols: u16, rows: u16) -> Self {
        Self {
            term: Term::new(
                SizeInfo::new(rows as usize, cols as usize),
                VoidListener,
                10_000,
                id.into(),
            ),
            parser: Processor::new(),
            cols,
            rows,
        }
    }
    pub fn feed(&mut self, data: &[u8]) {
        for byte in data {
            self.parser.advance(&mut self.term, *byte);
        }
    }
    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.cols = cols;
        self.rows = rows;
        self.term
            .resize(SizeInfo::new(rows as usize, cols as usize));
    }
    pub fn focus_reporting(&self) -> bool {
        self.term
            .mode()
            .contains(alacritty_terminal::term::TermMode::FOCUS_IN_OUT)
    }
    fn grid(&self) -> Option<CursorGrid> {
        Some(CursorGrid {
            column: self.term.grid().cursor.point.column.0.try_into().ok()?,
            row: self.term.grid().cursor.point.line.0.try_into().ok()?,
            columns: self.cols,
            rows: self.rows,
        })
    }
    pub fn remote_panel(&self) -> Option<(String, CursorGrid)> {
        let frame = self.term.shell_state().remote_panel.as_ref()?;
        Some((frame.clone(), self.grid()?))
    }
    pub fn snapshot(&self) -> Option<BufferSnapshot> {
        if self.term.shell_state().preexec || self.term.shell_state().osc_lock {
            return None;
        }
        let value = self.term.get_current_buffer()?;
        let cursor = value.cursor_idx?;
        let cursor = value.buffer.get(..cursor)?.encode_utf16().count();
        Some(BufferSnapshot {
            buffer: value.buffer,
            cursor,
            grid: self.grid()?,
            cwd: self
                .term
                .shell_state()
                .local_context
                .current_working_directory
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned()),
        })
    }
}
