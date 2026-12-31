//! Native WinUI 3 view; no HTML, XAML templates, egui or web runtime.
use std::rc::Rc;
use windows_reactor::*;
use winova_calculator::{
    expression::Angle,
    graph::{Point, MAX_FUNCTIONS},
    model::{Command, Mode, Model, Panel, Theme, MODE_LABELS},
    number,
    programmer::Radix,
};

const TITLE: &str = "Winova Calculator";
const GAP: f64 = 6.0;
const INSET: f64 = 16.0;
const INITIAL_WIDTH: f64 = 420.0;
const INITIAL_HEIGHT: f64 = 710.0;

#[derive(Clone)]
pub enum Message {
    Command(Command),
    Copy(String),
    Resize(f64, f64),
    GraphPress(Point),
    GraphMove(Point, bool),
    GraphEnd,
    GraphLeave,
    Noop,
}

pub struct CalculatorWindow {
    model: Model,
    width: f64,
    height: f64,
    copy_status: String,
    drag_anchor: Option<Point>,
}

impl Component for CalculatorWindow {
    type Input = ();
    type Message = Message;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            model: Model::default(),
            width: INITIAL_WIDTH,
            height: INITIAL_HEIGHT,
            copy_status: String::new(),
            drag_anchor: None,
        }
    }

    fn update(&mut self, message: Message, _: &ComponentContext<Self>) {
        match message {
            Message::Command(command) => {
                self.copy_status.clear();
                self.model.dispatch(command);
                if self.model.mode != Mode::Graphing { self.drag_anchor = None; }
            }
            Message::Copy(value) => {
                self.copy_status = match copy_text(&value) {
                    Ok(()) => "Copied".into(),
                    Err(_) => "Clipboard unavailable".into(),
                }
            }
            Message::Resize(width, height) => {
                if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 {
                    self.width = width;
                    self.height = height;
                }
            }
            Message::GraphPress(point) => {
                self.drag_anchor = Some(point);
                if self.model.graph_pointer { self.model.dispatch(Command::GraphCursor(Some(point))); }
            }
            Message::GraphMove(point, pressed) => {
                if let Some(last) = self.drag_anchor {
                    if pressed {
                        self.model.dispatch(Command::GraphPan(point.x - last.x, point.y - last.y));
                        self.drag_anchor = Some(point);
                    } else {
                        self.drag_anchor = None;
                    }
                }
                if self.model.graph_pointer { self.model.dispatch(Command::GraphCursor(Some(point))); }
            }
            Message::GraphEnd => self.drag_anchor = None,
            Message::GraphLeave => {
                if self.drag_anchor.is_none() { self.model.dispatch(Command::GraphCursor(None)); }
            }
            Message::Noop => {}
        }
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        let theme = match self.model.theme {
            Theme::System => WindowTheme::System,
            Theme::Light => WindowTheme::Light,
            Theme::Dark => WindowTheme::Dark,
        };
        context.window_visuals(
            WindowVisuals::new()
                .client_size(INITIAL_WIDTH, INITIAL_HEIGHT)
                .constraints(WindowConstraints { min_width: Some(340.0), min_height: Some(465.0), max_width: None, max_height: None })
                .theme(theme),
        );
        let resize = context.callback(|size: WindowSize| Message::Resize(size.width, size.height));
        context.on_window_size(resize);

        let body = match self.model.mode {
            Mode::Standard => self.standard_view(context),
            Mode::Scientific => self.scientific_view(context),
            Mode::Programmer => self.programmer_view(context),
            Mode::Graphing => self.graph_view(context),
            Mode::Date => self.date_view(context),
            Mode::Convert => self.converter_view(context),
            Mode::Currency => vertical((
                heading("Currency"),
                text("Live exchange rates are not available in this development candidate.")
                    .text_wrapping(TextWrapping::Wrap),
            )).into(),
        };
        let root = Grid::new()
            .margin(Thickness::uniform(INSET))
            .rows([GridLength::Auto, GridLength::STAR])
            .row_spacing(14.0)
            .children((
                self.header(context).grid_row(0),
                ScrollView::new()
                    .content(
                        Border::new()
                            .padding(Thickness::new(0.0, 0.0, 2.0, 8.0))
                            .content(body),
                    )
                    .grid_row(1),
            ));
        context.window_frame(TITLE, root)
    }
}

fn copy_text(text: &str) -> windows::core::Result<()> {
    // Only invoked by an explicit Copy command. WinRT manages the clipboard lifetime.
    use windows::ApplicationModel::DataTransfer::{Clipboard, DataPackage};
    use windows::core::HSTRING;
    let package = DataPackage::new()?;
    package.SetText(&HSTRING::from(text))?;
    Clipboard::SetContent(&package)?;
    Clipboard::Flush()
}

fn text(value: impl AsRef<str>) -> TextBlock {
    TextBlock::new().text(value)
}
fn heading(value: &str) -> TextBlock {
    text(value).font_size(19.0).font_weight(FontWeight::SEMI_BOLD)
}
fn vertical(children: impl IntoViews) -> StackPanel {
    StackPanel::new().spacing(GAP).children(children)
}
fn horizontal(children: impl IntoViews) -> StackPanel {
    StackPanel::new().orientation(Orientation::Horizontal).spacing(GAP).children(children)
}

fn button(context: &ViewContext<CalculatorWindow>, label: &str, command: Command) -> Button {
    Button::new()
        .content(label)
        .automation_name(label)
        .on_click(context.message(Message::Command(command)))
        .min_height(32.0)
}
fn selected_button(context: &ViewContext<CalculatorWindow>, label: &str, command: Command, selected: bool) -> Button {
    button(context, label, command)
        .style(if selected { ButtonStyle::Accent } else { ButtonStyle::Default })
}
fn text_input(
    context: &ViewContext<CalculatorWindow>,
    label: &str,
    value: &str,
    command: impl Fn(String) -> Command + 'static,
) -> TextBox {
    TextBox::new().header(label).automation_name(label).text(value)
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .on_text_changed(context.callback(move |value: Rc<str>| Message::Command(command(value.to_string()))))
}
fn choice(
    context: &ViewContext<CalculatorWindow>,
    label: &str,
    options: impl IntoIterator<Item = impl Into<Rc<str>>>,
    index: usize,
    command: impl Fn(usize) -> Command + 'static,
) -> ComboBox {
    ComboBox::new().automation_name(label).items_source(options).selected_index(Some(index))
        .horizontal_alignment(HorizontalAlignment::Stretch)
        .on_selection_changed(context.callback(move |index: Option<usize>| {
            Message::Command(index.map(&command).unwrap_or(Command::Noop))
        }))
}
fn labeled_choice(
    context: &ViewContext<CalculatorWindow>,
    label: &str,
    options: impl IntoIterator<Item = impl Into<Rc<str>>>,
    index: usize,
    command: impl Fn(usize) -> Command + 'static,
) -> StackPanel {
    vertical((text(label).font_size(13.0), choice(context, label, options, index, command)))
}
fn theme_brush(value: ThemeBrush) -> Brush {
    Brush::Theme(value)
}

fn card(content: impl Into<View>) -> Border {
    Border::new()
        .corner_radius(10.0)
        .padding(Thickness::uniform(12.0))
        .background(theme_brush(ThemeBrush::CardBackground))
        .border_brush(theme_brush(ThemeBrush::CardStroke))
        .border_thickness(Thickness::uniform(1.0))
        .content(content)
}

fn equal_grid(children: Vec<View>, columns: usize) -> Grid {
    Grid::new().columns(vec![GridLength::STAR; columns]).column_spacing(GAP)
        .row_spacing(GAP).children(children)
}

fn keypad(
    context: &ViewContext<CalculatorWindow>, keys: &[&str], cols: usize, height: f64,
    available: impl Fn(&str) -> bool,
) -> Grid {
    let children: Vec<View> = keys.iter().enumerate().map(|(i, &key)| {
        let label = match key {
            "⌫" => "Backspace",
            "C" => "C",
            "CE" => "Clear entry",
            "÷" => "Divide",
            "×" => "Multiply",
            "−" => "Subtract",
            "+" => "Add",
            "=" => "Equals",
            "+/−" => "Change sign",
            "√x" => "Square root",
            "1/x" => "Reciprocal",
            _ => key,
        };
        Button::new()
            .content(text(key).font_size(17.0).font_weight(FontWeight::SEMI_BOLD))
            .automation_name(label)
            .is_enabled(available(key))
            .style(if key == "=" { ButtonStyle::Accent } else { ButtonStyle::Default })
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .horizontal_content_alignment(HorizontalAlignment::Center)
            .vertical_content_alignment(VerticalAlignment::Center)
            .padding(Thickness::xy(2.0, 4.0))
            .min_height(height)
            .grid_row((i / cols) as i32)
            .grid_column((i % cols) as i32)
            .on_click(context.message(Message::Command(Command::Key(key.into()))))
            .into()
    }).collect();
    equal_grid(children, cols).rows(vec![GridLength::Auto; keys.len().div_ceil(cols)])
}

impl CalculatorWindow {
    fn header(&self, context: &ViewContext<Self>) -> Grid {
        let theme = match self.model.theme { Theme::System => 0, Theme::Light => 1, Theme::Dark => 2 };
        Grid::new().columns([GridLength::STAR, GridLength::Pixel(112.0)]).column_spacing(10.0)
            .children((
                labeled_choice(context, "Calculator mode", MODE_LABELS, self.model.mode_index(), Command::SelectMode).grid_column(0),
                labeled_choice(context, "Appearance", ["System", "Light", "Dark"], theme, Command::SelectTheme).grid_column(1),
            ))
    }

    fn display(&self, context: &ViewContext<Self>, caption: &str, value: &str, error: bool) -> Border {
        let size = if value.chars().count() > 25 { 23.0 } else if value.chars().count() > 15 { 30.0 } else { 46.0 };
        let result = text(value).font_size(size).font_weight(FontWeight::SEMI_BOLD)
            .text_alignment(TextAlignment::Right)
            .text_wrapping(TextWrapping::Wrap)
            .is_text_selection_enabled(true)
            .automation_name(format!("Result: {value}"));
        let result = if error { result.foreground(theme_brush(ThemeBrush::SystemCritical)) } else { result };
        let caption_row = Grid::new().columns([GridLength::STAR, GridLength::Auto]).children((
            text(caption).font_size(13.0).text_wrapping(TextWrapping::Wrap).vertical_alignment(VerticalAlignment::Center).grid_column(0),
            Button::new().content("Copy").style(ButtonStyle::Subtle).grid_column(1)
                .automation_name("Copy result").is_enabled(!error)
                .on_click(context.message(Message::Copy(value.to_owned()))),
        ));
        let mut content: Vec<View> = vec![caption_row.into(), result.into()];
        if !self.copy_status.is_empty() {
            content.push(text(&self.copy_status).font_size(12.0).text_alignment(TextAlignment::Right).into());
        }
        card(vertical(content))
    }

    fn memory_panel(&self, context: &ViewContext<Self>, data: &[String], history: &[String]) -> View {
        let panel = self.model.panel;
        if panel == Panel::None { return vertical(Vec::<View>::new()).into(); }
        let mut rows: Vec<View> = vec![Grid::new().columns([GridLength::STAR, GridLength::Auto]).children((
            heading(if panel == Panel::History { "History" } else { "Memory" }).grid_column(0),
            if panel == Panel::History {
                button(context, "Clear history", Command::ClearHistory).grid_column(1)
            } else {
                button(context, "Clear memory", Command::Memory("MC".into())).grid_column(1)
            },
        )).into()];
        let records = if panel == Panel::History { history } else { data };
        if records.is_empty() {
            rows.push(text(if panel == Panel::History { "No calculations yet." } else { "No saved values." }).into());
        }
        for (index, value) in records.iter().enumerate().rev() {
            let recall = if panel == Panel::History { Command::HistoryRecall(index) } else { Command::MemoryRecall(index) };
            let entry = Button::new()
                .content(text(value).text_wrapping(TextWrapping::Wrap))
                .automation_name(format!("Recall {value}"))
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .horizontal_content_alignment(HorizontalAlignment::Left)
                .on_click(context.message(Message::Command(recall)));
            if panel == Panel::Memory {
                rows.push(Grid::new().columns([GridLength::STAR, GridLength::Auto]).column_spacing(GAP).children((
                    entry.grid_column(0),
                    button(context, "Remove", Command::MemoryRemove(index)).grid_column(1),
                )).into());
            } else { rows.push(entry.into()); }
        }
        card(ScrollView::new().max_height(180.0).content(vertical(rows))).into()
    }

    fn memory_bar(&self, context: &ViewContext<Self>, keys: &[&str], has_memory: bool, history: bool) -> Grid {
        let actions: Vec<View> = keys.iter().enumerate().map(|(i, key)| {
            button(context, key, Command::Memory((*key).to_owned()))
                .style(ButtonStyle::Subtle)
                .padding(Thickness::xy(2.0, 3.0))
                .is_enabled(has_memory || !["MC", "MR"].contains(key))
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .grid_column(i as i32)
                .into()
        }).collect();
        let mut panels = vec![selected_button(context, "Memory", Command::TogglePanel(Panel::Memory), self.model.panel == Panel::Memory)
            .horizontal_alignment(HorizontalAlignment::Stretch).grid_column(0).into()];
        if history {
            panels.push(selected_button(context, "History", Command::TogglePanel(Panel::History), self.model.panel == Panel::History)
                .horizontal_alignment(HorizontalAlignment::Stretch).grid_column(1).into());
        }
        Grid::new().rows([GridLength::Auto; 2]).row_spacing(GAP).children((
            equal_grid(actions, keys.len()).grid_row(0),
            equal_grid(panels, if history { 2 } else { 1 }).grid_row(1),
        ))
    }

    fn key_height(&self, rows: usize, reserved: f64) -> f64 {
        ((self.height - reserved - GAP * rows.saturating_sub(1) as f64) / rows as f64).clamp(37.0, 77.0)
    }

    fn standard_view(&self, context: &ViewContext<Self>) -> View {
        let engine = &self.model.standard;
        let history = engine.history.iter().map(|(e, r)| format!("{e}  {r}")).collect::<Vec<_>>();
        let memory = engine.memory.iter().copied().map(number).collect::<Vec<_>>();
        let keys = ["CE", "C", "⌫", "÷", "%", "1/x", "x²", "√x", "7", "8", "9", "×",
            "4", "5", "6", "−", "1", "2", "3", "+", "+/−", "0", ".", "="];
        let content = vertical((
            self.display(context, &engine.expression, &engine.display, engine.error.is_some()),
            self.memory_bar(context, &["MC", "MR", "M+", "M−", "MS"], !memory.is_empty(), true),
            self.memory_panel(context, &memory, &history),
            keypad(context, &keys, 4, self.key_height(6, 286.0), |_| true),
        ));
        self.keyboard_surface(context, content, false)
    }

    fn scientific_view(&self, context: &ViewContext<Self>) -> View {
        let m = &self.model;
        let angle_index = match m.angle { Angle::Degrees => 0, Angle::Radians => 1, Angle::Gradians => 2 };
        let history = m.scientific_history.iter().map(|(e,r)| format!("{e} = {r}")).collect::<Vec<_>>();
        let tools = Grid::new().columns([GridLength::STAR, GridLength::Auto, GridLength::STAR])
            .column_spacing(GAP).children((
                choice(context, "Angle units", ["DEG", "RAD", "GRAD"], angle_index, Command::Angle).grid_column(0),
                selected_button(context, "F-E", Command::ToggleNotation, m.notation).grid_column(1),
                ComboBox::new().automation_name("Scientific functions").placeholder_text("Functions")
                    .items_source(["sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh",
                        "abs", "floor", "ceil", "round", "trunc", "log2", "cbrt"])
                    .selected_index(None::<usize>)
                    .horizontal_alignment(HorizontalAlignment::Stretch)
                    .on_selection_changed(context.callback(|index: Option<usize>| {
                        const FUNCTIONS: [&str; 19] = ["sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh",
                            "abs", "floor", "ceil", "round", "trunc", "log2", "cbrt"];
                        Message::Command(index.and_then(|i| FUNCTIONS.get(i)).map(|f| Command::Key((*f).into())).unwrap_or(Command::Noop))
                    })).grid_column(2),
            ));
        let keys = ["π", "e", "(", ")", "C", "x²", "1/x", "|x|", "mod", "⌫", "√x", "x³", "^", "n!", "÷",
            "sin", "7", "8", "9", "×", "10ˣ", "4", "5", "6", "−", "log", "1", "2", "3", "+", "ln", "eˣ", "0", ".", "="];
        vertical((
            text_input(context, "Expression", &m.scientific, Command::ScientificText).placeholder_text("Enter an expression"),
            self.display(context, "Result", &m.scientific_result, m.scientific_result.parse::<f64>().is_err()),
            tools,
            self.memory_bar(context, &["MC", "MR", "M+", "M−", "MS"], !m.scientific_memory.is_empty(), true),
            self.memory_panel(context, &m.scientific_memory, &history),
            keypad(context, &keys, 5, self.key_height(7, 395.0), |_| true),
        )).into()
    }

    fn programmer_view(&self, context: &ViewContext<Self>) -> View {
        let m = &self.model;
        let p = &m.program;
        let display = p.error.map(str::to_owned).unwrap_or_else(|| p.format(p.radix));
        let radix_rows: Vec<View> = [Radix::Hex, Radix::Dec, Radix::Oct, Radix::Bin].into_iter().map(|radix| {
            Grid::new().columns([GridLength::Pixel(66.0), GridLength::STAR]).column_spacing(8.0).children((
                selected_button(context, radix.label(), Command::Radix(radix), p.radix == radix).grid_column(0),
                text(p.format(radix)).font_family("Consolas").font_size(14.0)
                    .text_wrapping(TextWrapping::Wrap).is_text_selection_enabled(true)
                    .vertical_alignment(VerticalAlignment::Center).grid_column(1),
            )).into()
        }).collect();
        let word_index = match p.bits { 64 => 0, 32 => 1, 16 => 2, _ => 3 };
        let tools = Grid::new().columns([GridLength::Auto, GridLength::Auto, GridLength::STAR]).column_spacing(GAP).children((
            selected_button(context, "Keypad", Command::BitsView(false), !m.bits_view).grid_column(0),
            selected_button(context, "Bits", Command::BitsView(true), m.bits_view).grid_column(1),
            choice(context, "Word size", ["QWORD", "DWORD", "WORD", "BYTE"], word_index, |i| Command::Word([64, 32, 16, 8].get(i).copied().unwrap_or(64))).grid_column(2),
        ));
        let memory = p.memory.iter().map(|value| format!("{value:X}")).collect::<Vec<_>>();
        let workspace = if m.bits_view {
            self.bit_grid(context)
        } else {
            let ops = ComboBox::new().automation_name("Bitwise operations").placeholder_text("Bitwise operations")
                .items_source(["AND", "OR", "XOR", "NOT", "NAND", "NOR", "XNOR", "<<", ">>", ">>>"])
                .selected_index(None::<usize>).horizontal_alignment(HorizontalAlignment::Stretch)
                .on_selection_changed(context.callback(|index: Option<usize>| {
                    let ops = ["AND", "OR", "XOR", "NOT", "NAND", "NOR", "XNOR", "<<", ">>", ">>>"];
                    Message::Command(index.and_then(|i| ops.get(i)).map(|op| Command::Key((*op).into())).unwrap_or(Command::Noop))
                }));
            let keys = ["A", "B", "C", "⌫", "÷", "D", "E", "F", "mod", "×", "<<", "7", "8", "9", "−",
                ">>", "4", "5", "6", "+", "NOT", "1", "2", "3", "=", "XOR", "AND", "0", "+/−", "Clear"];
            let base = p.radix.base();
            vertical((ops, self.keyboard_surface(context, keypad(context, &keys, 5, self.key_height(6, 470.0), |key| {
                if key.len() == 1 && key.chars().next().is_some_and(|c| c.is_ascii_hexdigit()) {
                    key.chars().next().is_some_and(|c| c.is_digit(base))
                } else { true }
            }), true))).into()
        };
        let content = vertical((
            self.display(context, p.radix.label(), &display, p.error.is_some()),
            card(vertical(radix_rows)),
            tools,
            self.memory_bar(context, &["MC", "MR", "MS"], !memory.is_empty(), false),
            self.memory_panel(context, &memory, &[]),
            workspace,
        ));
        content.into()
    }

    fn bit_grid(&self, context: &ViewContext<Self>) -> View {
        let p = &self.model.program;
        // Eight bits per row keeps each individual native control usable at narrow widths.
        let mut rows: Vec<View> = Vec::new();
        for row in (0..8).rev() {
            let start = row * 8;
            let mut bits: Vec<View> = Vec::new();
            for (column, bit) in (start..start + 8).rev().enumerate() {
                let on = p.value & (1u64 << bit) != 0;
                let label = if on { "1" } else { "0" };
                bits.push(
                    Button::new().content(text(label).font_family("Consolas").font_size(16.0))
                        .automation_name(format!("Bit {bit}, {label}"))
                        .is_enabled(bit < p.bits)
                        .style(if on { ButtonStyle::Accent } else { ButtonStyle::Default })
                        .horizontal_alignment(HorizontalAlignment::Stretch)
                        .horizontal_content_alignment(HorizontalAlignment::Center)
                        .min_height(30.0).padding(Thickness::uniform(2.0))
                        .grid_column(column as i32)
                        .on_click(context.message(Message::Command(Command::Bit(bit))))
                        .into(),
                );
            }
            rows.push(Grid::new().columns([GridLength::Pixel(38.0), GridLength::STAR])
                .column_spacing(6.0).children((
                    text(format!("{:02}–{:02}", start + 7, start)).font_size(11.0).vertical_alignment(VerticalAlignment::Center).grid_column(0),
                    equal_grid(bits, 8).grid_column(1),
                )).into());
        }
        card(vertical(rows)).into()
    }

    fn keyboard_surface(&self, context: &ViewContext<Self>, body: impl Into<View>, programmer: bool) -> View {
        // Route only calculator characters and editing keys when focus is inside
        // the calculator surface, not in the separate mode or theme ComboBoxes.
        let sender = context.sender();
        let key_sender = context.sender();
        Border::new().content(body)
            .on_character_received(RoutedCallback::new(move |event: CharacterEventInfo| {
                if event.modifiers.contains(InputModifiers::CONTROL)
                    || event.modifiers.contains(InputModifiers::ALT)
                    || event.modifiers.contains(InputModifiers::WINDOWS) { return false; }
                let Some(c) = char::from_u32(u32::from(event.character)) else { return false; };
                let key = match c {
                    '0'..='9' => c.to_string(),
                    'a'..='f' | 'A'..='F' if programmer => c.to_ascii_uppercase().to_string(),
                    '+' => "+".into(), '-' => "−".into(), '*' => "×".into(), '/' => "÷".into(),
                    '=' => "=".into(), '.' if !programmer => ".".into(),
                    '%' => if programmer { "mod".into() } else { "%".into() },
                    _ => return false,
                };
                sender.send(Message::Command(Command::Key(key)))
            }))
            .on_preview_key_down(RoutedCallback::new(move |event: KeyEventInfo| {
                if event.modifiers.contains(InputModifiers::CONTROL) || event.modifiers.contains(InputModifiers::ALT) { return false; }
                let key = match event.key {
                    VirtualKey::ENTER => "=",
                    VirtualKey::BACK => "⌫",
                    VirtualKey::DELETE => if programmer { "Clear" } else { "CE" },
                    VirtualKey::ESCAPE => if programmer { "Clear" } else { "C" },
                    _ => return false,
                };
                key_sender.send(Message::Command(Command::Key(key.into())))
            })).into()
    }

    fn graph_view(&self, context: &ViewContext<Self>) -> View {
        let graph = &self.model.graph;
        let width = (self.width - 2.0 * INSET - 12.0).clamp(236.0, 1600.0);
        let height = (self.height - 315.0).clamp(250.0, 900.0);
        let colors = [Color::rgb(0, 118, 215), Color::rgb(224, 78, 88), Color::rgb(34, 158, 106),
            Color::rgb(154, 85, 215), Color::rgb(224, 145, 25), Color::rgb(20, 164, 177)];
        let mut fields: Vec<View> = Vec::new();
        for (index, expr) in graph.expressions.iter().enumerate() {
            fields.push(Grid::new().columns([GridLength::Auto, GridLength::STAR, GridLength::Auto]).column_spacing(GAP).children((
                text("●").foreground(Brush::Solid(colors[index])).font_size(20.0)
                    .vertical_alignment(VerticalAlignment::Bottom).grid_column(0),
                text_input(context, &format!("Function {}", index + 1), expr, move |value| Command::GraphEdit(index, value))
                    .placeholder_text("y = f(x), e.g. sin(x)").grid_column(1),
                button(context, "Remove", Command::GraphRemove(index)).vertical_alignment(VerticalAlignment::Bottom).grid_column(2),
            )).into());
        }
        fields.push(button(context, "Add function", Command::GraphAdd).is_enabled(graph.expressions.len() < MAX_FUNCTIONS).into());

        let origin = graph.origin(width,height);
        let spacing = if graph.scale < 22.0 { graph.scale * 5.0 } else { graph.scale };
        let mut geometry: Vec<View> = vec![];
        let line = |a: Point, b: Point, stroke: Brush, thickness: f64| -> View {
            Line::new().x1(a.x).y1(a.y).x2(b.x).y2(b.y)
                .stroke(stroke).stroke_thickness(thickness).is_hit_test_visible(false).into()
        };
        let mut x = origin.x.rem_euclid(spacing);
        while x <= width {
            geometry.push(line(Point{x,y:0.0},Point{x,y:height},theme_brush(ThemeBrush::CardStroke),1.0));
            x += spacing;
        }
        let mut y = origin.y.rem_euclid(spacing);
        while y <= height {
            geometry.push(line(Point{x:0.0,y},Point{x:width,y},theme_brush(ThemeBrush::CardStroke),1.0));
            y += spacing;
        }
        if (0.0..=width).contains(&origin.x) {
            geometry.push(line(Point{x:origin.x,y:0.0},Point{x:origin.x,y:height},theme_brush(ThemeBrush::PrimaryText),1.5));
            geometry.push(text("y").font_size(13.0).canvas_left((origin.x + 6.0).min(width - 14.0)).canvas_top(3.0).is_hit_test_visible(false).into());
        }
        if (0.0..=height).contains(&origin.y) {
            geometry.push(line(Point{x:0.0,y:origin.y},Point{x:width,y:origin.y},theme_brush(ThemeBrush::PrimaryText),1.5));
            geometry.push(text("x").font_size(13.0).canvas_left(width - 15.0).canvas_top((origin.y - 20.0).max(2.0)).is_hit_test_visible(false).into());
        }
        for (index, expression) in graph.expressions.iter().enumerate() {
            let segments = graph.segments(expression,width,height);
            if segments.is_empty() && !expression.trim().is_empty() {
                fields.push(text(format!("Function {}: no visible samples in this view.", index + 1))
                    .font_size(12.0).text_wrapping(TextWrapping::Wrap).into());
            }
            for segment in segments {
                geometry.push(line(segment.a, segment.b, Brush::Solid(colors[index]), 2.0));
            }
        }
        if let Some(cursor) = graph.cursor {
            if (0.0..=width).contains(&cursor.x) && (0.0..=height).contains(&cursor.y) {
                geometry.push(line(Point{x:cursor.x,y:0.0},Point{x:cursor.x,y:height},theme_brush(ThemeBrush::PrimaryText),1.0));
                geometry.push(line(Point{x:0.0,y:cursor.y},Point{x:width,y:cursor.y},theme_brush(ThemeBrush::PrimaryText),1.0));
            }
        }
        let inspect = self.model.graph_pointer;
        let plot = Border::new()
            .background(theme_brush(ThemeBrush::SolidBackground))
            .border_thickness(Thickness::uniform(1.0))
            .border_brush(theme_brush(ThemeBrush::CardStroke))
            .corner_radius(8.0).horizontal_alignment(HorizontalAlignment::Center)
            .automation_name("Graph plot, drag to pan")
            .capture_pointer_on_press(true)
            .on_pointer_pressed(context.callback(|p: PointerEventInfo| {
                if p.is_left_button_pressed { Message::GraphPress(Point{x:p.x,y:p.y}) } else { Message::Noop }
            }))
            .on_pointer_moved(context.callback(move |p: PointerEventInfo| {
                if inspect || p.is_left_button_pressed {
                    Message::GraphMove(Point{x:p.x,y:p.y},p.is_left_button_pressed)
                } else { Message::Noop }
            }))
            .on_pointer_released(context.callback(|_: PointerEventInfo| Message::GraphEnd))
            .on_pointer_exited(context.callback(|_: PointerEventInfo| Message::GraphLeave))
            .on_pointer_canceled(context.message(Message::GraphEnd))
            .on_pointer_capture_lost(context.message(Message::GraphEnd))
            .content(Canvas::new().width(width).height(height).children(geometry));
        let tools = Grid::new().columns([GridLength::STAR; 4]).column_spacing(GAP).children((
            button(context, "+ Zoom", Command::GraphZoom(1.25)).grid_column(0),
            button(context, "− Zoom", Command::GraphZoom(0.8)).grid_column(1),
            button(context, "Reset", Command::GraphReset).grid_column(2),
            selected_button(context, "Cursor", Command::GraphPointer(!self.model.graph_pointer), self.model.graph_pointer).grid_column(3),
        ));
        let arrows = horizontal((
            button(context, "←", Command::GraphPan(40.0, 0.0)).automation_name("Pan left"),
            button(context, "→", Command::GraphPan(-40.0, 0.0)).automation_name("Pan right"),
            button(context, "↑", Command::GraphPan(0.0, 40.0)).automation_name("Pan up"),
            button(context, "↓", Command::GraphPan(0.0, -40.0)).automation_name("Pan down"),
            text(format!("Scale: {:.1} px/unit", graph.scale)).font_size(12.0).vertical_alignment(VerticalAlignment::Center),
        ));
        let coord = graph.cursor.map(|p| {
            let world = graph.world_point(p, width, height);
            format!("x: {:.3}   y: {:.3}",world.x,world.y)
        }).unwrap_or_default();
        vertical((vertical(fields), tools, plot, arrows, text(coord).font_size(13.0))).into()
    }

    fn date_view(&self, context: &ViewContext<Self>) -> View {
        let m = &self.model;
        let action = horizontal((
            selected_button(context, "Difference", Command::DateMode(false), !m.date_offset),
            selected_button(context, "Add or subtract", Command::DateMode(true), m.date_offset),
        ));
        let mut fields: Vec<View> = vec![action.into(),
            text_input(context,"From (YYYY-MM-DD)",&m.date_from,Command::DateFrom).into()];
        if m.date_offset {
            fields.push(horizontal((
                selected_button(context,"Add",Command::Subtract(false),!m.subtract),
                selected_button(context,"Subtract",Command::Subtract(true),m.subtract),
            )).into());
            fields.push(Grid::new().columns([GridLength::STAR;3]).column_spacing(GAP).children((
                text_input(context,"Years",&m.years,Command::Years).grid_column(0),
                text_input(context,"Months",&m.months,Command::Months).grid_column(1),
                text_input(context,"Days",&m.days,Command::Days).grid_column(2),
            )).into());
        } else {
            fields.push(text_input(context,"To (YYYY-MM-DD)",&m.date_to,Command::DateTo).into());
        }
        let (result,error) = match m.date_result() {
            Ok(value) => (value, false),
            Err(error) => (error.to_owned(), true),
        };
        fields.push(self.display(context, "Result", &result, error).into());
        vertical(fields).into()
    }

    fn converter_view(&self, context: &ViewContext<Self>) -> View {
        let m = &self.model;
        let units = m.category.units();
        let labels = units.iter().map(|(label,_)| *label);
        let (result,error) = match m.conversion() {
            Ok(value) => (number(value), false),
            Err(error) => (error.to_owned(), true),
        };
        let keys = ["7", "8", "9", "4", "5", "6", "1", "2", "3", "+/−", "0", ".", "⌫", "Clear"];
        vertical((
            labeled_choice(context,"From",labels.clone(),m.unit_from,Command::UnitFrom),
            text_input(context,"Value",&m.conversion_input,Command::ConversionText),
            button(context,"⇅  Swap units",Command::SwapUnits).horizontal_alignment(HorizontalAlignment::Stretch),
            labeled_choice(context,"To",labels,m.unit_to,Command::UnitTo),
            self.display(context, units[m.unit_to].0, &result, error),
            keypad(context,&keys,3,self.key_height(5,365.0), |_| true),
        )).into()
    }
}
