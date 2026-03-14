mod utils;

use std::io::{Read, Write};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::JoinHandle;
use std::time::Duration;

use anyhow::{Result, anyhow};
use crossbeam_channel::{Receiver, Sender, unbounded};
use gpui::{
    App, Application, Bounds, Context, Entity, Render, SharedString, Task, Timer, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_component::{
    Disableable, Root, StyledExt, button::Button, button::ButtonVariants, checkbox::Checkbox,
    h_flex, input::Input, input::InputState, select::Select, select::SelectState, v_flex,
};
use serialport::SerialPort;

use crate::utils::hex::{bytes_to_hex, hex_to_bytes};
use crate::utils::ports;

const BAUD_RATES: &[&str] = &[
    "1200", "2400", "4800", "9600", "19200", "38400", "57600", "115200", "230400",
];
const POLL_INTERVAL: Duration = Duration::from_millis(60);
const READ_TIMEOUT: Duration = Duration::from_millis(150);
const MAX_LOG_CHARS: usize = 32 * 1024;

enum SerialEvent {
    Received(Vec<u8>),
    Closed(String),
}

struct SerialConnection {
    writer: Box<dyn SerialPort>,
    stop_flag: Arc<AtomicBool>,
    reader_thread: Option<JoinHandle<()>>,
}

struct SerialController {
    events_tx: Sender<SerialEvent>,
    events_rx: Receiver<SerialEvent>,
    connection: Option<SerialConnection>,
}

impl SerialController {
    fn new() -> Self {
        let (events_tx, events_rx) = unbounded();
        Self {
            events_tx,
            events_rx,
            connection: None,
        }
    }

    fn list_ports(&self) -> Vec<String> {
        ports::list_ports()
    }

    fn open(&mut self, port_name: &str, baud_rate: u32) -> Result<()> {
        self.close();

        let writer = serialport::new(port_name, baud_rate)
            .timeout(READ_TIMEOUT)
            .open()
            .map_err(|err| anyhow!("打开串口失败: {err}"))?;

        let mut reader = writer
            .try_clone()
            .map_err(|err| anyhow!("克隆串口句柄失败: {err}"))?;
        let stop_flag = Arc::new(AtomicBool::new(false));
        let thread_stop_flag = stop_flag.clone();
        let events_tx = self.events_tx.clone();

        let reader_thread = std::thread::spawn(move || {
            let mut buffer = [0_u8; 1024];

            while !thread_stop_flag.load(Ordering::Relaxed) {
                match reader.read(&mut buffer) {
                    Ok(size) if size > 0 => {
                        let _ = events_tx.send(SerialEvent::Received(buffer[..size].to_vec()));
                    }
                    Ok(_) => {}
                    Err(err) if err.kind() == std::io::ErrorKind::TimedOut => {}
                    Err(err) => {
                        let _ = events_tx.send(SerialEvent::Closed(err.to_string()));
                        break;
                    }
                }
            }
        });

        self.connection = Some(SerialConnection {
            writer,
            stop_flag,
            reader_thread: Some(reader_thread),
        });

        Ok(())
    }

    fn close(&mut self) {
        if let Some(mut connection) = self.connection.take() {
            connection.stop_flag.store(true, Ordering::Relaxed);
            drop(connection.writer);
            if let Some(reader_thread) = connection.reader_thread.take() {
                let _ = reader_thread.join();
            }
        }
    }

    fn send(&mut self, payload: &[u8]) -> Result<usize> {
        let connection = self
            .connection
            .as_mut()
            .ok_or_else(|| anyhow!("串口未连接"))?;

        connection
            .writer
            .write_all(payload)
            .and_then(|_| connection.writer.flush())
            .map_err(|err| anyhow!("发送失败: {err}"))?;

        Ok(payload.len())
    }

    fn try_recv(&self) -> Option<SerialEvent> {
        self.events_rx.try_recv().ok()
    }
}

impl Drop for SerialController {
    fn drop(&mut self) {
        self.close();
    }
}

struct SerialAssistant {
    controller: SerialController,
    port_select: Entity<SelectState<Vec<String>>>,
    baud_select: Entity<SelectState<Vec<String>>>,
    send_input: Entity<InputState>,
    receive_input: Entity<InputState>,
    status: SharedString,
    connected: bool,
    show_hex: bool,
    append_newline: bool,
    received_bytes: usize,
    sent_bytes: usize,
    receive_log: String,
    receive_dirty: bool,
    poll_task: Task<()>,
}

impl SerialAssistant {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let controller = SerialController::new();
        let ports = controller.list_ports();
        let selected_port = if ports.is_empty() { None } else { Some(0) };
        let selected_baud = BAUD_RATES.iter().position(|item| *item == "115200");

        let port_select = cx.new(|cx| {
            SelectState::new(
                ports.clone(),
                selected_port.map(|row| gpui_component::IndexPath::default().row(row)),
                window,
                cx,
            )
            .searchable(true)
        });
        let baud_select = cx.new(|cx| {
            SelectState::new(
                BAUD_RATES.iter().map(|item| item.to_string()).collect::<Vec<_>>(),
                selected_baud.map(|row| gpui_component::IndexPath::default().row(row)),
                window,
                cx,
            )
        });
        let send_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("输入要发送的文本，或切换 HEX 发送")
                .default_value("")
        });
        let receive_input = cx.new(|cx| {
            InputState::new(window, cx)
                .multi_line()
                .rows(18)
                .placeholder("接收区")
                .default_value("")
        });

        let mut this = Self {
            controller,
            port_select,
            baud_select,
            send_input,
            receive_input,
            status: "就绪".into(),
            connected: false,
            show_hex: false,
            append_newline: true,
            received_bytes: 0,
            sent_bytes: 0,
            receive_log: String::new(),
            receive_dirty: false,
            poll_task: Task::ready(()),
        };

        this.start_polling(cx);
        this
    }

    fn start_polling(&mut self, cx: &mut Context<Self>) {
        self.poll_task = cx.spawn(async move |this, cx| loop {
            Timer::after(POLL_INTERVAL).await;

            let Some(this) = this.upgrade() else {
                break;
            };

            if this.update(cx, |this, cx| this.poll_serial(cx)).is_err() {
                break;
            }
        });
    }

    fn poll_serial(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;

        while let Some(event) = self.controller.try_recv() {
            match event {
                SerialEvent::Received(bytes) => {
                    self.received_bytes += bytes.len();
                    let line = if self.show_hex {
                        format!("{}\n", bytes_to_hex(&bytes))
                    } else {
                        format!("{}", String::from_utf8_lossy(&bytes))
                    };
                    self.push_log(&line);
                    self.status = "收到新数据".into();
                    changed = true;
                }
                SerialEvent::Closed(reason) => {
                    self.connected = false;
                    self.controller.close();
                    self.status = format!("串口已断开: {reason}").into();
                    changed = true;
                }
            }
        }

        if changed {
            self.receive_dirty = true;
            cx.notify();
        }
    }

    fn push_log(&mut self, message: &str) {
        self.receive_log.push_str(message);

        if self.receive_log.len() > MAX_LOG_CHARS {
            let drain = self.receive_log.len() - MAX_LOG_CHARS;
            self.receive_log.drain(..drain);
        }
    }

    fn refresh_ports(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ports = self.controller.list_ports();
        let previous = self
            .port_select
            .read(cx)
            .selected_value()
            .map(|value| value.to_string());
        let selected_index = previous
            .as_ref()
            .and_then(|value| ports.iter().position(|item| item == value))
            .or_else(|| if ports.is_empty() { None } else { Some(0) })
            .map(|row| gpui_component::IndexPath::default().row(row));

        self.port_select.update(cx, |state, cx| {
            state.set_items(ports.clone(), window, cx);
            state.set_selected_index(selected_index, window, cx);
        });

        self.status = if ports.is_empty() {
            "未检测到可用串口".into()
        } else {
            format!("已刷新，发现 {} 个串口", ports.len()).into()
        };
    }

    fn selected_port(&self, cx: &App) -> Option<String> {
        self.port_select
            .read(cx)
            .selected_value()
            .map(|value| value.to_string())
    }

    fn selected_baud_rate(&self, cx: &App) -> u32 {
        self.baud_select
            .read(cx)
            .selected_value()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(115200)
    }

    fn on_refresh_ports(&mut self, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_ports(window, cx);
        cx.notify();
    }

    fn on_toggle_connection(
        &mut self,
        _: &gpui::ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.connected {
            self.controller.close();
            self.connected = false;
            self.status = "串口已关闭".into();
            cx.notify();
            return;
        }

        let Some(port) = self.selected_port(cx) else {
            self.status = "请先选择串口".into();
            cx.notify();
            return;
        };
        let baud_rate = self.selected_baud_rate(cx);

        match self.controller.open(&port, baud_rate) {
            Ok(()) => {
                self.connected = true;
                self.status = format!("已连接 {port} @ {baud_rate}").into();
            }
            Err(err) => {
                self.connected = false;
                self.status = err.to_string().into();
            }
        }

        self.refresh_ports(window, cx);
        cx.notify();
    }

    fn on_clear_log(&mut self, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.receive_log.clear();
        self.received_bytes = 0;
        self.receive_dirty = true;
        self.receive_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.status = "接收区已清空".into();
        cx.notify();
    }

    fn on_send(&mut self, _: &gpui::ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        let mut text = self.send_input.read(cx).value().to_string();

        if text.trim().is_empty() {
            self.status = "发送内容为空".into();
            cx.notify();
            return;
        }

        let payload = if self.show_hex {
            match hex_to_bytes(&text) {
                Ok(bytes) => bytes,
                Err(err) => {
                    self.status = format!("HEX 解析失败: {err}").into();
                    cx.notify();
                    return;
                }
            }
        } else {
            if self.append_newline {
                text.push('\n');
            }
            text.into_bytes()
        };

        match self.controller.send(&payload) {
            Ok(size) => {
                self.sent_bytes += size;
                self.status = format!("已发送 {size} 字节").into();
                self.send_input
                    .update(cx, |input, cx| input.set_value("", window, cx));
            }
            Err(err) => {
                self.status = err.to_string().into();
            }
        }

        cx.notify();
    }
}

impl Render for SerialAssistant {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let status = self.status.clone();
        let connected = self.connected;
        let show_hex = self.show_hex;
        let append_newline = self.append_newline;

        if self.receive_dirty {
            self.receive_dirty = false;
            self.receive_input
                .update(cx, |input, cx| input.set_value(self.receive_log.clone(), window, cx));
        }

        div()
            .size_full()
            .bg(gpui::rgb(0x0f172a))
            .text_color(gpui::rgb(0xe2e8f0))
            .child(
                v_flex()
                    .size_full()
                    .gap_4()
                    .p_4()
                    .child(
                        v_flex()
                            .gap_3()
                            .p_4()
                            .bg(gpui::rgb(0x111827))
                            .rounded_xl()
                            .border_1()
                            .border_color(gpui::rgb(0x334155))
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .child(
                                                div()
                                                    .text_xl()
                                                    .font_semibold()
                                                    .child("Windows GPUI 串口助手"),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(gpui::rgb(0x94a3b8))
                                                    .child("端口管理、日志查看、文本 / HEX 发送"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px_3()
                                            .py_1()
                                            .rounded_full()
                                            .text_sm()
                                            .bg(if connected {
                                                gpui::rgb(0x14532d)
                                            } else {
                                                gpui::rgb(0x3f3f46)
                                            })
                                            .text_color(if connected {
                                                gpui::rgb(0xbbf7d0)
                                            } else {
                                                gpui::rgb(0xe4e4e7)
                                            })
                                            .child(if connected { "已连接" } else { "未连接" }),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_3()
                                    .items_end()
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .flex_1()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(gpui::rgb(0x94a3b8))
                                                    .child("串口"),
                                            )
                                            .child(
                                                Select::new(&self.port_select)
                                                    .placeholder("选择串口")
                                                    .search_placeholder("搜索串口")
                                                    .w_full(),
                                            ),
                                    )
                                    .child(
                                        v_flex()
                                            .gap_1()
                                            .w_40()
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(gpui::rgb(0x94a3b8))
                                                    .child("波特率"),
                                            )
                                            .child(Select::new(&self.baud_select).w_full()),
                                    )
                                    .child(
                                        Button::new("refresh")
                                            .label("刷新")
                                            .ghost()
                                            .on_click(cx.listener(Self::on_refresh_ports)),
                                    )
                                    .child(
                                        Button::new("toggle-connect")
                                            .label(if connected { "断开" } else { "连接" })
                                            .primary()
                                            .on_click(cx.listener(Self::on_toggle_connection)),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_3()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(gpui::rgb(0xcbd5e1))
                                            .child(format!(
                                                "状态: {}",
                                                status.as_ref()
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(gpui::rgb(0x94a3b8))
                                            .child(format!("接收 {} B", self.received_bytes)),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(gpui::rgb(0x94a3b8))
                                            .child(format!("发送 {} B", self.sent_bytes)),
                                    ),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .flex_1()
                            .p_4()
                            .bg(gpui::rgb(0x111827))
                            .rounded_xl()
                            .border_1()
                            .border_color(gpui::rgb(0x334155))
                            .child(
                                h_flex()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_lg()
                                            .font_semibold()
                                            .child("接收日志"),
                                    )
                                    .child(
                                        Button::new("clear-log")
                                            .label("清空")
                                            .ghost()
                                            .on_click(cx.listener(Self::on_clear_log)),
                                    ),
                            )
                            .child(
                                Input::new(&self.receive_input)
                                    .h_full()
                                    .disabled(true)
                                    .w_full(),
                            ),
                    )
                    .child(
                        v_flex()
                            .gap_3()
                            .p_4()
                            .bg(gpui::rgb(0x111827))
                            .rounded_xl()
                            .border_1()
                            .border_color(gpui::rgb(0x334155))
                            .child(
                                div()
                                    .text_lg()
                                    .font_semibold()
                                    .child("发送面板"),
                            )
                            .child(
                                Input::new(&self.send_input)
                                    .h(px(96.))
                                    .w_full(),
                            )
                            .child(
                                h_flex()
                                    .gap_4()
                                    .items_center()
                                    .child(
                                        Checkbox::new("show-hex")
                                            .label("HEX 发送 / 显示")
                                            .checked(show_hex)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.show_hex = *checked;
                                                this.status = if *checked {
                                                    "已切换到 HEX 模式".into()
                                                } else {
                                                    "已切换到文本模式".into()
                                                };
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Checkbox::new("append-newline")
                                            .label("文本发送自动换行")
                                            .checked(append_newline)
                                            .on_click(cx.listener(|this, checked, _, cx| {
                                                this.append_newline = *checked;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("send")
                                            .label("发送")
                                            .primary()
                                            .disabled(!connected)
                                            .on_click(cx.listener(Self::on_send)),
                                    ),
                            ),
                    ),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        gpui_component::init(cx);

        let bounds = Bounds::centered(None, size(px(1080.0), px(820.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| SerialAssistant::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .unwrap();

        cx.activate(true);
    });
}