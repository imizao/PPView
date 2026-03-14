use gpui::*;
use std::sync::{Arc, Mutex};

use crate::model::serial_state::SerialState;
use crate::serial::manager::SerialManager;

// pub fn render(
//     cx: &mut ViewContext<impl 'static>,
//     state: &Arc<Mutex<SerialState>>,
//     serial: &SerialManager,
// ) -> impl IntoElement {
//     let s = state.lock().unwrap();

//     h_stack((
//         text_input(s.tx_input.clone())
//             .on_input({
//                 let state = state.clone();
//                 move |v, _| {
//                     state.lock().unwrap().tx_input = v;
//                 }
//             })
//             .width(400.0),

//         button("发送")
//             .on_click(cx.listener({
//                 let state = state.clone();
//                 move |_, _| {
//                     let mut s = state.lock().unwrap();
//                     serial.send_text(&s.tx_input);
//                     s.tx_input.clear();
//                 }
//             })),
//     ))
//     .padding(8.0)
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
