//! Drives the real views in a headless test window.

use duanna::{
    models::{Message, sample_chats},
    view_models::{ChatsViewModel, PLACEHOLDER_REPLY},
    views::MainView,
};
use gpui::{AppContext as _, Entity, TestAppContext, VisualTestContext};
use gpui_component::Root;

fn open(cx: &mut TestAppContext) -> (Entity<ChatsViewModel>, &mut VisualTestContext) {
    cx.update(gpui_component::init);
    let chats = cx.update(|cx| cx.new(|_| ChatsViewModel::new(sample_chats())));
    let view_model = chats.clone();
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| MainView::new(view_model, window, cx));
        Root::new(view, window, cx)
    });
    cx.run_until_parked();
    (chats, cx)
}

fn messages(chats: &Entity<ChatsViewModel>, cx: &mut VisualTestContext) -> Vec<Message> {
    chats.read_with(cx, |vm, _| vm.selected_chat().messages.clone())
}

#[gpui::test]
fn should_send_typed_text_and_clear_input_on_enter(cx: &mut TestAppContext) {
    let (chats, cx) = open(cx);
    chats.update(cx, |vm, cx| vm.new_chat(cx));
    cx.run_until_parked();

    cx.simulate_input("Hello");
    // The second Enter must do nothing: the first one cleared the input.
    cx.simulate_keystrokes("enter enter");

    assert_eq!(
        messages(&chats, cx),
        [
            Message::user("Hello"),
            Message::assistant(PLACEHOLDER_REPLY)
        ]
    );
}

#[gpui::test]
fn should_insert_newline_on_shift_enter(cx: &mut TestAppContext) {
    let (chats, cx) = open(cx);
    chats.update(cx, |vm, cx| vm.new_chat(cx));
    cx.run_until_parked();

    cx.simulate_input("One");
    cx.simulate_keystrokes("shift-enter");
    cx.simulate_input("Two");
    cx.simulate_keystrokes("enter");

    assert_eq!(messages(&chats, cx)[0], Message::user("One\nTwo"));
}
