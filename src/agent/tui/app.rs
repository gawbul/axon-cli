use ratatui::style::Style;
use tui_textarea::TextArea;

#[derive(Clone, Debug)]
pub enum MessageRole {
    User,
    Agent,
    System,
    Error,
}

#[derive(Clone, Debug)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
}

pub enum Action {
    SendMessage(String),
    AgentResponse(String),
    SetStatus(String),
    ShowError(String),
    Exit,
}

pub struct App {
    pub messages: Vec<Message>,
    pub input: TextArea<'static>,
    pub status: String,
    pub scroll_offset: u16,
    pub should_exit: bool,
    pub show_welcome: bool,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        let mut input = TextArea::default();
        input.set_cursor_line_style(Style::default());
        input.set_placeholder_text("Ask Axon anything...");

        Self {
            messages: Vec::new(),
            input,
            status: "Ready".to_string(),
            scroll_offset: 0,
            should_exit: false,
            show_welcome: true,
        }
    }

    pub fn push_message(&mut self, role: MessageRole, content: String) {
        if self.show_welcome {
            self.show_welcome = false;
        }
        self.messages.push(Message { role, content });
        self.scroll_to_bottom();
    }

    pub fn scroll_to_bottom(&mut self) {
        self.scroll_offset = u16::MAX;
    }

    pub fn scroll_up(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_sub(3);
    }

    pub fn scroll_down(&mut self) {
        self.scroll_offset = self.scroll_offset.saturating_add(3);
    }

    pub fn total_content_height(&self) -> u16 {
        self.messages
            .iter()
            .map(|m| {
                let content_lines = m.content.lines().count().max(1) as u16;
                // 1 for role line + content lines + 1 blank separator
                1 + content_lines + 1
            })
            .sum()
    }
}
