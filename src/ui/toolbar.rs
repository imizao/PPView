use gpui::*;
use std::sync::{Arc, Mutex};

use crate::model::serial_state::SerialState;
use crate::serial::manager::SerialManager;

// pub fn render(
//     cx: &mut Context<'_, impl Sized>,
//     state: Arc<Mutex<SerialState>>,
//     serial: SerialManager,
// ) -> impl IntoElement {
//     let s = state.lock().unwrap().clone();

//     h_stack((
//         dropdown(
//             s.ports,
//             s.selected_port,
//             cx.listener(move |_, p| {
//                 state.lock().unwrap().selected_port = Some(p);
//             }),
//         ),
//         button(if s.opened { "关闭" } else { "打开" })
//             .on_click(cx.listener(move |_, _| {
//                 serial.toggle();
//             })),
//     ))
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
