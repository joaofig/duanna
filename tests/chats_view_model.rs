use duanna::{
    models::{Chat, ChatId, Message, sample_chats},
    view_models::{ChatsViewModel, PLACEHOLDER_REPLY},
};
use gpui::{AppContext as _, Entity, TestAppContext};

fn view_model(chats: Vec<Chat>, cx: &mut TestAppContext) -> Entity<ChatsViewModel> {
    cx.update(|cx| cx.new(|_| ChatsViewModel::new(chats)))
}

#[gpui::test]
fn should_create_blank_chat_when_history_is_empty(cx: &mut TestAppContext) {
    let vm = view_model(vec![], cx);
    vm.read_with(cx, |vm, _| {
        assert!(vm.selected_chat().messages.is_empty());
    });
}

#[gpui::test]
fn should_select_chat_by_id(cx: &mut TestAppContext) {
    let vm = view_model(sample_chats(), cx);
    vm.update(cx, |vm, cx| vm.select_chat(ChatId(2), cx));
    vm.read_with(cx, |vm, _| assert_eq!(vm.selected_chat().id, ChatId(2)));
}

#[gpui::test]
fn should_keep_selection_when_id_is_unknown(cx: &mut TestAppContext) {
    let vm = view_model(sample_chats(), cx);
    vm.update(cx, |vm, cx| vm.select_chat(ChatId(99), cx));
    vm.read_with(cx, |vm, _| assert_eq!(vm.selected_chat().id, ChatId(1)));
}

#[gpui::test]
fn should_put_new_chat_first_and_select_it(cx: &mut TestAppContext) {
    let vm = view_model(sample_chats(), cx);
    vm.update(cx, |vm, cx| vm.new_chat(cx));
    vm.read_with(cx, |vm, _| {
        assert_eq!(vm.chats()[0].id, ChatId(4));
        assert_eq!(vm.selected_chat().id, ChatId(4));
    });
}

#[gpui::test]
fn should_reuse_blank_chat(cx: &mut TestAppContext) {
    let vm = view_model(sample_chats(), cx);
    vm.update(cx, |vm, cx| {
        vm.new_chat(cx);
        vm.select_chat(ChatId(2), cx);
        vm.new_chat(cx);
    });
    vm.read_with(cx, |vm, _| {
        assert_eq!(vm.chats().len(), 4);
        assert_eq!(vm.selected_chat().id, ChatId(4));
    });
}

#[gpui::test]
fn should_append_trimmed_question_and_reply(cx: &mut TestAppContext) {
    let vm = view_model(vec![], cx);
    vm.update(cx, |vm, cx| vm.send_message("  Hello \n", cx));
    vm.read_with(cx, |vm, _| {
        assert_eq!(
            vm.selected_chat().messages,
            [
                Message::user("Hello"),
                Message::assistant(PLACEHOLDER_REPLY)
            ]
        );
    });
}

#[gpui::test]
fn should_ignore_blank_message(cx: &mut TestAppContext) {
    let vm = view_model(vec![], cx);
    vm.update(cx, |vm, cx| vm.send_message(" \n ", cx));
    vm.read_with(cx, |vm, _| assert!(vm.selected_chat().messages.is_empty()));
}
