use gpui::{Context, Entity, IntoElement, Render, Styled as _, Window, relative};
use gpui_component::{
    ActiveTheme as _, IconName, Theme, ThemeMode,
    button::{Button, ButtonVariants as _},
    sidebar::{Sidebar, SidebarCollapsible, SidebarGroup, SidebarMenu, SidebarMenuItem},
};

use crate::view_models::ChatsViewModel;

/// The left panel. Add further options as extra `SidebarGroup`s in `render`.
pub struct SidebarView {
    chats: Entity<ChatsViewModel>,
}

impl SidebarView {
    pub fn new(chats: Entity<ChatsViewModel>, cx: &mut Context<Self>) -> Self {
        cx.observe(&chats, |_, _, cx| cx.notify()).detach();
        Self { chats }
    }

    fn chat_items(&self, cx: &mut Context<Self>) -> Vec<SidebarMenuItem> {
        let chats = self.chats.read(cx);
        let selected = chats.selected_chat().id;
        chats
            .chats()
            .iter()
            .map(|chat| {
                let id = chat.id;
                let view_model = self.chats.clone();
                SidebarMenuItem::new(chat.title().to_owned())
                    .id(("chat", id.0))
                    .active(id == selected)
                    .on_click(move |_, _, cx| {
                        view_model.update(cx, |chats, cx| chats.select_chat(id, cx));
                    })
            })
            .collect()
    }
}

impl Render for SidebarView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme_label, theme_icon, next_mode) = if cx.theme().is_dark() {
            ("Light theme", IconName::Sun, ThemeMode::Light)
        } else {
            ("Dark theme", IconName::Moon, ThemeMode::Dark)
        };

        Sidebar::new("sidebar")
            .collapsible(SidebarCollapsible::None)
            .w(relative(1.))
            .border_0()
            .header(
                Button::new("new-chat")
                    .primary()
                    .w_full()
                    .icon(IconName::Plus)
                    .label("New chat")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.chats.update(cx, |chats, cx| chats.new_chat(cx));
                    })),
            )
            .child(
                SidebarGroup::new("Chats").child(SidebarMenu::new().children(self.chat_items(cx))),
            )
            .footer(
                Button::new("toggle-theme")
                    .ghost()
                    .w_full()
                    .icon(theme_icon)
                    .label(theme_label)
                    .on_click(move |_, window, cx| Theme::change(next_mode, Some(window), cx)),
            )
    }
}
