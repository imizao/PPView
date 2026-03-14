// use gpui::*;
// use std::sync::{Arc, Mutex};

// use crate::model::serial_state::SerialState;
// use crate::serial::manager::SerialManager;
// use crate::ui::{toolbar, console, sender};

// pub struct SerialView {
//     state: Arc<Mutex<SerialState>>,
//     serial: SerialManager,
// }

// impl SerialView {
//     pub fn new(_cx: &mut WindowContext) -> Self {
//         let state = Arc::new(Mutex::new(SerialState::new()));

//         Self {
//             serial: SerialManager::new(state.clone()),
//             state,
//         }
//     }
// }

// impl Render for SerialView {
//     fn render(&mut self, cx: &mut ViewContext<Self>) -> impl IntoElement {
//         v_stack((
//             toolbar::render(cx, &self.state, &self.serial),
//             console::render(cx, &self.state),
//             sender::render(cx, &self.state, &self.serial),
//         ))
//     }
// }
