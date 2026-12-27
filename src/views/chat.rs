use gpui::{
    AnyElement, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Window, div, px,
};
use gpui_component::{
    ActiveTheme as _, Disableable as _, IconName,
    bubble::{Bubble, BubbleVariant},
    button::{Button, ButtonVariants as _},
    h_flex,
    input::{InputEvent, Textarea, TextareaState},
    message::{Message as MessageRow, MessageAlignment, MessageContent},
    message_scroller::{MessageScroller, MessageScrollerState},
    text::TextView,
    v_flex,
};

use crate::{
    models::{ChatId, Message, Role},
    view_models::ChatsViewModel,
};

const CONTENT_WIDTH: f32 = 760.;

/// The right panel: the selected chat's messages and the message composer.
pub struct ChatView {
    chats: Entity<ChatsViewModel>,
    input: Entity<TextareaState>,
    scroller: Entity<MessageScrollerState>,
    /// The chat whose messages `scroller` currently tracks.
    shown_chat: ChatId,
}

impl ChatView {
    pub fn new(chats: Entity<ChatsViewModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 8)
                .submit_on_enter(true)
                .placeholder("Ask anything (Shift+Enter for a new line)")
        });
        input.update(cx, |input, cx| input.focus(window, cx));

        let chat = chats.read(cx).selected_chat();
        let (shown_chat, message_count) = (chat.id, chat.messages.len());
        let scroller = cx.new(|cx| MessageScrollerState::new(message_count, cx));

        cx.observe_in(&chats, window, Self::on_chats_changed)
            .detach();
        cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::PressEnter { shift: false, .. } => this.send(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        })
        .detach();

        Self {
            chats,
            input,
            scroller,
            shown_chat,
        }
    }

    fn on_chats_changed(
        &mut self,
        chats: Entity<ChatsViewModel>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let chat = chats.read(cx).selected_chat();
        let (id, count) = (chat.id, chat.messages.len());
        let switched = id != self.shown_chat;
        self.shown_chat = id;

        self.scroller.update(cx, |scroller, cx| {
            if switched {
                scroller.reset(count, cx);
            } else {
                scroller.append(count.saturating_sub(scroller.item_count()), cx);
            }
            scroller.scroll_to_end(cx);
        });
        self.input.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value();
        self.chats
            .update(cx, |chats, cx| chats.send_message(&text, cx));
        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    fn render_messages(&self, cx: &App) -> AnyElement {
        if self.chats.read(cx).selected_chat().messages.is_empty() {
            return v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .text_xl()
                .text_color(cx.theme().muted_foreground)
                .child("How can I help you today?")
                .into_any_element();
        }

        let chats = self.chats.clone();
        MessageScroller::new("messages", self.scroller.clone(), move |index, _, cx| {
            let chat = chats.read(cx).selected_chat();
            chat.messages
                .get(index)
                .map(|message| render_message(chat.id, index, message))
                .unwrap_or_else(|| div().into_any_element())
        })
        .size_full()
        .into_any_element()
    }

    fn render_composer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let is_blank = self.input.read(cx).value().trim().is_empty();
        h_flex()
            .w_full()
            .max_w(px(CONTENT_WIDTH))
            .mx_auto()
            .items_end()
            .gap_2()
            .p_2()
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius_lg)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Textarea::new(&self.input).appearance(false)),
            )
            .child(
                Button::new("send")
                    .primary()
                    .icon(IconName::ArrowUp)
                    .tooltip("Send")
                    .disabled(is_blank)
                    .on_click(cx.listener(|this, _, window, cx| this.send(window, cx))),
            )
    }
}

impl Render for ChatView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .child(div().flex_1().min_h_0().child(self.render_messages(cx)))
            .child(div().w_full().p_4().child(self.render_composer(cx)))
    }
}

/// Questions are right-aligned bubbles; answers are plain full-width text.
fn render_message(chat: ChatId, index: usize, message: &Message) -> AnyElement {
    let (alignment, variant) = match message.role {
        Role::User => (MessageAlignment::End, BubbleVariant::Secondary),
        Role::Assistant => (MessageAlignment::Start, BubbleVariant::Ghost),
    };
    let id = SharedString::from(format!("message-{}-{index}", chat.0));
    let text = TextView::markdown(id, message.text.clone()).selectable(true);

    div()
        .w_full()
        .max_w(px(CONTENT_WIDTH))
        .mx_auto()
        .px_4()
        .child(
            MessageRow::new().alignment(alignment).content(
                MessageContent::new().bubble(
                    Bubble::new()
                        .alignment(alignment)
                        .with_variant(variant)
                        .child(text),
                ),
            ),
        )
        .into_any_element()
}
