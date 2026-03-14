use gpui::*;
use std::sync::{Arc, Mutex};
use crate::model::serial_state::SerialState;

// pub fn render(
//     _cx: &mut ViewContext<impl 'static>,
//     state: &Arc<Mutex<SerialState>>,
// ) -> impl IntoElement {
//     let s = state.lock().unwrap();

//     scroll_view(
//         label(s.rx_buffer.clone())
//             .font_size(12.0)
//             .line_height(1.4),
//     )
//     .height(300.0)
//     .border(1.0)
//     // 自动滚动到底部
//     .scroll_to_end(true)

//     // 等宽字体（串口必备）
//     .font_family("monospace")

// }
pub fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .bg(rgb(0x505050))
        .size(px(500.0))
        .justify_center()
        .items_center()
        .shadow_lg()
        .border_1()
        .border_color(rgb(0x0000ff))
        .text_xl()
        .text_color(rgb(0xffffff))
        .child(format!("Hello, {}!", &self.text))
        .child(
            div()
                .flex()
                .gap_2()
                .child(div().size_8().bg(gpui::red()))
                .child(div().size_8().bg(gpui::green()))
                .child(div().size_8().bg(gpui::blue()))
                .child(div().size_8().bg(gpui::yellow()))
                .child(div().size_8().bg(gpui::black()))
                .child(div().size_8().bg(gpui::white())),
        )
}