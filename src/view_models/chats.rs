use gpui::Context;

use crate::models::{Chat, ChatId, Message};

/// Stands in for the assistant until an AI backend is connected.
pub const PLACEHOLDER_REPLY: &str = "This is a placeholder reply. No AI backend is connected yet.";

/// The chat history and the currently selected chat.
pub struct ChatsViewModel {
    /// Newest first, never empty.
    chats: Vec<Chat>,
    /// Always a valid index into `chats`.
    selected: usize,
}

impl ChatsViewModel {
    /// Selects the first chat, creating an empty one if there is no history.
    pub fn new(chats: Vec<Chat>) -> Self {
        let chats = if chats.is_empty() {
            vec![Chat::new(ChatId(1), Vec::new())]
        } else {
            chats
        };
        Self { chats, selected: 0 }
    }

    pub fn chats(&self) -> &[Chat] {
        &self.chats
    }

    pub fn selected_chat(&self) -> &Chat {
        &self.chats[self.selected]
    }

    pub fn select_chat(&mut self, id: ChatId, cx: &mut Context<Self>) {
        if let Some(index) = self.chats.iter().position(|chat| chat.id == id) {
            self.selected = index;
            cx.notify();
        }
    }

    /// Selects a blank chat, reusing an existing one so blanks don't pile up.
    pub fn new_chat(&mut self, cx: &mut Context<Self>) {
        let blank = self.chats.iter().position(|chat| chat.messages.is_empty());
        self.selected = blank.unwrap_or_else(|| {
            let id = self.chats.iter().map(|chat| chat.id.0).max().unwrap_or(0) + 1;
            self.chats.insert(0, Chat::new(ChatId(id), Vec::new()));
            0
        });
        cx.notify();
    }

    /// Adds a question and its reply to the selected chat. Blank text is ignored.
    pub fn send_message(&mut self, text: &str, cx: &mut Context<Self>) {
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        self.chats[self.selected]
            .messages
            .extend([Message::user(text), Message::assistant(PLACEHOLDER_REPLY)]);
        cx.notify();
    }
}
