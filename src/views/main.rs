use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div, px,
};
use gpui_component::{ActiveTheme as _, h_resizable, resizable_panel};

use super::{ChatView, SidebarView};
use crate::view_models::ChatsViewModel;

/// The window content: sidebar and chat separated by a draggable splitter.
pub struct MainView {
    sidebar: Entity<SidebarView>,
    chat: Entity<ChatView>,
}

impl MainView {
    pub fn new(chats: Entity<ChatsViewModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            sidebar: cx.new(|cx| SidebarView::new(chats.clone(), cx)),
            chat: cx.new(|cx| ChatView::new(chats, window, cx)),
        }
    }
}

impl Render for MainView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                h_resizable("main-splitter")
                    .child(
                        resizable_panel()
                            .size(px(260.))
                            .size_range(px(180.)..px(480.))
                            .child(self.sidebar.clone()),
                    )
                    .child(resizable_panel().child(self.chat.clone())),
            )
    }
}
