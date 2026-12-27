#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChatId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    /// Markdown source.
    pub text: String,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Self {
        Self {
            role: Role::User,
            text: text.into(),
        }
    }

    pub fn assistant(text: impl Into<String>) -> Self {
        Self {
            role: Role::Assistant,
            text: text.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: ChatId,
    pub messages: Vec<Message>,
}

impl Chat {
    pub fn new(id: ChatId, messages: Vec<Message>) -> Self {
        Self { id, messages }
    }

    /// The first line of the first question, or a default for an empty chat.
    pub fn title(&self) -> &str {
        self.messages
            .iter()
            .find(|message| message.role == Role::User)
            .and_then(|message| message.text.lines().next())
            .unwrap_or("New chat")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_use_default_title_when_chat_is_empty() {
        assert_eq!(Chat::new(ChatId(1), vec![]).title(), "New chat");
    }

    #[test]
    fn should_use_first_line_of_first_question_as_title() {
        let chat = Chat::new(
            ChatId(1),
            vec![Message::assistant("Hi"), Message::user("One\nTwo")],
        );
        assert_eq!(chat.title(), "One");
    }
}
