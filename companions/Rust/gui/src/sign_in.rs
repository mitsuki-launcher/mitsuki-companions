use std::fmt::Display;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use anyhow::{Result, anyhow};
use eframe::egui::emath::easing::cubic_out;
use eframe::egui::{CentralPanel, Context, Frame, Ui, ViewportBuilder, ViewportCommand};
use eframe::{App, CreationContext, NativeOptions, icon_data};

use crate::prompt::{Message, Prompt};
use crate::theme::{self, PALETTE};
use crate::widgets;

const WINDOW: [f32; 2] = [380.0, 420.0];
const ICON: &[u8] = include_bytes!("../icon.png");
const COLUMNS: usize = 2;

type Work<M, T> = dyn Fn(M, &Prompt) -> Result<T> + Send + Sync;

pub fn sign_in<M, T>(
    title: &str,
    methods: &'static [M],
    work: impl Fn(M, &Prompt) -> Result<T> + Send + Sync + 'static,
) -> Result<Option<T>>
where
    M: Copy + Display + Send + Sync + 'static,
    T: Send + 'static,
{
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon_data::from_png_bytes(ICON)?)
            .with_inner_size(WINDOW)
            .with_resizable(false)
            .with_maximize_button(false),
        centered: true,
        ..Default::default()
    };
    let (outcome, signed_in) = mpsc::channel();
    let title = title.to_string();
    let create = {
        let title = title.clone();
        move |creation: &CreationContext| {
            theme::apply(&creation.egui_ctx);
            Ok(Box::new(Window {
                title,
                methods,
                work: Arc::new(work),
                screen: Screen::Choose { error: None },
                changed_at: 0.0,
                content_height: 0.0,
                outcome,
            }) as Box<dyn App>)
        }
    };
    eframe::run_native(&title, options, Box::new(create))
        .map_err(|e| anyhow!("{e}").context("could not open the sign in window"))?;
    Ok(signed_in.try_recv().ok())
}

struct Attempt<T> {
    messages: Receiver<Message>,
    answers: Sender<String>,
    result: Receiver<Result<T>>,
    current: Message,
}

enum Screen<T> {
    Choose { error: Option<String> },
    Working(Attempt<T>),
}

struct Window<M: 'static, T> {
    title: String,
    methods: &'static [M],
    work: Arc<Work<M, T>>,
    screen: Screen<T>,
    changed_at: f64,
    content_height: f32,
    outcome: Sender<T>,
}

impl<M, T> App for Window<M, T>
where
    M: Copy + Display + Send + Sync + 'static,
    T: Send + 'static,
{
    fn logic(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let Screen::Working(attempt) = &mut self.screen else {
            return;
        };
        if let Some(message) = attempt.messages.try_iter().last() {
            attempt.current = message;
            self.changed_at = now(ctx);
        }
        match attempt.result.try_recv() {
            Ok(Ok(value)) => {
                let _ = self.outcome.send(value);
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Ok(Err(e)) => {
                self.screen = Screen::Choose {
                    error: Some(e.root_cause().to_string()),
                };
                self.changed_at = now(ctx);
            }
            Err(_) => {}
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let frame = Frame::new()
            .fill(PALETTE.background)
            .inner_margin(theme::SPACE_XL);
        CentralPanel::default().frame(frame).show(ui, |ui| {
            ui.add_space(((ui.available_height() - self.content_height) / 2.0).max(0.0));
            let content = ui.vertical_centered(|ui| {
                widgets::headline(ui, &self.title);
                ui.add_space(theme::SPACE_XL);
                self.fade_in(ui);
                self.screen(ui);
            });
            let height = content.response.rect.height();
            if height != self.content_height {
                self.content_height = height;
                ui.ctx().request_repaint();
            }
        });
    }
}

impl<M, T> Window<M, T>
where
    M: Copy + Display + Send + Sync + 'static,
    T: Send + 'static,
{
    fn screen(&mut self, ui: &mut Ui) {
        let next = match &mut self.screen {
            Screen::Choose { error } => choose(ui, self.methods, error.as_deref())
                .map(|method| Screen::Working(self.start(ui.ctx(), method))),
            Screen::Working(attempt) => {
                working(ui, attempt).then_some(Screen::Choose { error: None })
            }
        };
        if let Some(next) = next {
            self.screen = next;
            self.changed_at = now(ui.ctx());
        }
    }

    fn fade_in(&self, ui: &mut Ui) {
        let elapsed = (now(ui.ctx()) - self.changed_at) as f32;
        let progress = (elapsed / theme::SCREEN_FADE_TIME).min(1.0);
        ui.set_opacity(cubic_out(progress));
        if progress < 1.0 {
            ui.ctx().request_repaint();
        }
    }

    fn start(&self, ctx: &Context, method: M) -> Attempt<T> {
        let (messages, on_message) = mpsc::channel();
        let (answers, on_answer) = mpsc::channel();
        let (result, on_result) = mpsc::channel();
        let prompt = Prompt {
            ctx: ctx.clone(),
            messages,
            answers: on_answer,
        };
        let work = self.work.clone();
        thread::spawn(move || {
            let _ = result.send(work(method, &prompt));
            prompt.ctx.request_repaint();
        });
        Attempt {
            messages: on_message,
            answers,
            result: on_result,
            current: Message::Busy(String::new()),
        }
    }
}

fn now(ctx: &Context) -> f64 {
    ctx.input(|input| input.time)
}

fn choose<M: Copy + Display>(ui: &mut Ui, methods: &[M], error: Option<&str>) -> Option<M> {
    if let Some(error) = error {
        widgets::error(ui, error);
        ui.add_space(theme::SPACE_LG);
    }
    let mut chosen = None;
    ui.spacing_mut().item_spacing.y = theme::SPACE_MD;
    for row in methods.chunks(COLUMNS) {
        ui.columns(row.len(), |columns| {
            for (column, method) in columns.iter_mut().zip(row) {
                if widgets::button(column, &method.to_string()) {
                    chosen = Some(*method);
                }
            }
        });
    }
    chosen
}

fn working<T>(ui: &mut Ui, attempt: &mut Attempt<T>) -> bool {
    match &mut attempt.current {
        Message::Busy(text) => {
            widgets::loading(ui);
            ui.add_space(theme::SPACE_LG);
            widgets::paragraph(ui, text.as_str());
            ui.add_space(theme::SPACE_XL);
        }
        Message::Ask { text, action } => {
            widgets::paragraph(ui, text.as_str());
            ui.add_space(theme::SPACE_LG);
            if widgets::primary_button(ui, action) {
                let _ = attempt.answers.send(String::new());
            }
            ui.add_space(theme::SPACE_MD);
        }
        Message::Enter {
            text,
            action,
            value,
        } => {
            widgets::paragraph(ui, text.as_str());
            ui.add_space(theme::SPACE_LG);
            let submitted = widgets::text_field(ui, value);
            ui.add_space(theme::SPACE_LG);
            let clicked = widgets::primary_button(ui, action);
            if (submitted || clicked) && !value.trim().is_empty() {
                let _ = attempt.answers.send(value.trim().to_string());
            }
            ui.add_space(theme::SPACE_MD);
        }
        Message::Scan { text, code } => {
            widgets::qr_code(ui, code);
            ui.add_space(theme::SPACE_MD);
            widgets::paragraph(ui, text.as_str());
            ui.add_space(theme::SPACE_LG);
        }
    }
    widgets::button(ui, "Cancel")
}
