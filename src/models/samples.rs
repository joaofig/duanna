use super::{Chat, ChatId, Message};

/// Placeholder history shown until chats are loaded from a real source.
pub fn sample_chats() -> Vec<Chat> {
    vec![
        Chat::new(
            ChatId(1),
            vec![
                Message::user("What is ownership in Rust?"),
                Message::assistant(
                    "Ownership is how Rust manages memory without a garbage collector:\n\n\
                     1. Each value has a single **owner**.\n\
                     2. Assigning or passing a value can *move* it to a new owner.\n\
                     3. The value is dropped when its owner goes out of scope.\n\n\
                     ```rust\n\
                     let a = String::from(\"hello\");\n\
                     let b = a; // `a` can no longer be used\n\
                     ```",
                ),
                Message::user("And borrowing?"),
                Message::assistant(
                    "Borrowing lets you use a value without owning it. You can have either \
                     many shared references (`&T`) or one mutable reference (`&mut T`) at a time.",
                ),
            ],
        ),
        Chat::new(
            ChatId(2),
            vec![
                Message::user("Suggest a name for a desktop chat app"),
                Message::assistant("How about one of these?\n\n- Parley\n- Banter\n- Duanna"),
            ],
        ),
        Chat::new(
            ChatId(3),
            vec![
                Message::user("Explain the MVVM pattern in one sentence"),
                Message::assistant(
                    "MVVM keeps **views** thin by moving state and behaviour into **view models**, \
                     which expose **model** data that the views observe.",
                ),
            ],
        ),
    ]
}
