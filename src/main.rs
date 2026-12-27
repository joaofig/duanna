use duanna::{models::sample_chats, view_models::ChatsViewModel, views::MainView};
use gpui::{
    App, AppContext as _, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, WindowBounds,
    WindowOptions, actions, px, size,
};
use gpui_component::Root;

actions!(duanna, [Quit]);

fn main() {
    gpui_platform::application()
        .with_assets(gpui_kit_assets::Assets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);

            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.bind_keys([KeyBinding::new("cmd-q", Quit, None)]);
            cx.set_menus(vec![
                Menu::new("Duanna").items([MenuItem::action("Quit Duanna", Quit)]),
            ]);
            cx.on_window_closed(|cx, _| cx.quit()).detach();

            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(px(1100.), px(750.)),
                    cx,
                ))),
                window_min_size: Some(size(px(640.), px(400.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Duanna".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            let window = cx.open_window(options, |window, cx| {
                let chats = cx.new(|_| ChatsViewModel::new(sample_chats()));
                let view = cx.new(|cx| MainView::new(chats, window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            });
            cx.spawn(async move |_| {
                window.await.expect("failed to open the main window");
            })
            .detach();
            cx.activate(true);
        });
}
