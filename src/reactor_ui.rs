//! Native WinUI 3 view; no HTML, XAML templates, egui or web runtime.
use std::rc::Rc;
use windows_reactor::*;
use winova_calculator::{
    expression::Angle,
    graph::{Point, MAX_FUNCTIONS},
    model::{Command, Mode, Model, Panel, Theme, MODE_LABELS},
    number,
    programmer::Radix,
    ui_layout::{body_size, navigation_range, page_bounds, scientific_keys, INITIAL_WIDTH, INITIAL_HEIGHT,
        MIN_WIDTH, MIN_HEIGHT, INSET, HEADER_HEIGHT},
};

const TITLE: &str = "Winova Calculator";
const GAP: f64 = 5.0;

// System font glyphs, not copied Calculator assets.
const MENU: &str = "\u{e700}";
const CLOSE: &str = "\u{e711}";
const COPY: &str = "\u{e8c8}";
const HISTORY: &str = "\u{e81c}";
const MEMORY: &str = "\u{e74e}";
const SETTINGS: &str = "\u{e713}";
const ADD: &str = "\u{e710}";
const DELETE: &str = "\u{e74d}";
const LEFT: &str = "\u{e76b}";
const RIGHT: &str = "\u{e76c}";
const MODE_ICONS: [&str; 6] = [
    "\u{e8ef}", "\u{e94b}", "\u{e9d9}", "\u{e943}", "\u{e787}", "\u{e8c7}",
];
// Unit symbols are unambiguous, compact icons for the converter categories.
const UNIT_ICONS: [&str; 13] = [
    "m³", "m", "kg", "°C", "J", "m²", "m/s", "s", "W", "B", "Pa", "∠", "L/km",
];

#[derive(Clone)]
pub enum Message {
    Command(Command),
    Copy(String),
    Resize(f64, f64),
    GraphPress(Point),
    GraphMove(Point, bool),
    GraphEnd,
    GraphLeave,
    Navigation(bool),
    NavigationPage(usize),
    RecordsPage(usize),
    GraphFunction(usize),
    Noop,
}

pub struct CalculatorWindow {
    model: Model,
    width: f64,
    height: f64,
    copy_status: String,
    drag_anchor: Option<Point>,
    nav_open: bool,
    nav_page: usize,
    records_page: usize,
    graph_function: usize,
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
            nav_open: false,
            nav_page: 0,
            records_page: 0,
            graph_function: 0,
        }
    }

    fn update(&mut self, message: Message, _: &ComponentContext<Self>) {
        match message {
            Message::Command(command) => {
                self.copy_status.clear();
                match &command {
                    Command::SelectMode(_) => {
                        self.nav_open = false;
                        self.records_page = 0;
                        self.model.panel = Panel::None;
                    }
                    Command::TogglePanel(_) | Command::ClearHistory => self.records_page = 0,
                    Command::Memory(key) if key == "MC" => self.records_page = 0,
                    Command::HistoryRecall(_) | Command::MemoryRecall(_) => self.model.panel = Panel::None,
                    _ => {}
                }
                let graph_added = matches!(&command, Command::GraphAdd);
                self.model.dispatch(command);
                if graph_added { self.graph_function = self.model.graph.expressions.len().saturating_sub(1); }
                self.graph_function = self.graph_function.min(self.model.graph.expressions.len().saturating_sub(1));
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
            Message::Navigation(open) => {
                self.nav_open = open;
                if open {
                    self.nav_page = match self.model.mode_index() { 0..=5 => 0, 6..=12 => 1, _ => 2 };
                }
            }
            Message::NavigationPage(page) => self.nav_page = page.min(2),
            Message::RecordsPage(page) => self.records_page = page,
            Message::GraphFunction(index) => self.graph_function = index.min(self.model.graph.expressions.len().saturating_sub(1)),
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
                .constraints(WindowConstraints { min_width: Some(MIN_WIDTH), min_height: Some(MIN_HEIGHT), max_width: None, max_height: None })
                .backdrop(SystemBackdrop::Mica)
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
        let (width, height) = self.body_dimensions();
        let content = Grid::new()
            .margin(Thickness::uniform(INSET))
            .rows([GridLength::Pixel(HEADER_HEIGHT), GridLength::STAR])
            .row_spacing(GAP)
            .children((
                self.header(context).grid_row(0),
                Viewbox::new().stretch(Stretch::Uniform)
                    .content(Grid::new().width(width).height(height).children((body,)))
                    .grid_row(1),
            ));
        // Native overlay pane provides light dismiss without squeezing the calculator.
        let root = SplitView::new()
            .display_mode(SplitViewDisplayMode::Overlay)
            .open_pane_length((self.width - 48.0).clamp(272.0, 300.0))
            .is_pane_open(self.nav_open)
            .on_pane_closed(context.callback(|_: bool| Message::Navigation(false)))
            .pane(self.sidebar(context))
            .content(content);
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
fn glyph(value: &str, size: f64) -> FontIcon {
    FontIcon::new().glyph(value).font_size(size).is_hit_test_visible(false)
}

fn mode_icon(index: usize) -> View {
    if let Some(icon) = MODE_ICONS.get(index) {
        glyph(icon, 18.0).width(40.0).into()
    } else {
        text(UNIT_ICONS.get(index - MODE_ICONS.len()).copied().unwrap_or("↔"))
            .font_size(13.0).font_weight(FontWeight::SEMI_BOLD)
            .width(40.0).text_alignment(TextAlignment::Center)
            .vertical_alignment(VerticalAlignment::Center).into()
    }
}

fn icon_button(context: &ViewContext<CalculatorWindow>, icon: &str, label: &str, message: Message) -> Button {
    Button::new()
        .content(glyph(icon, 17.0))
        .automation_name(label)
        .automation_help_text(label)
        .style(ButtonStyle::Subtle)
        .min_width(34.0).min_height(32.0)
        .padding(Thickness::uniform(5.0))
        .on_click(context.message(message))
}

fn key_icon(key: &str) -> Option<&'static str> {
    match key {
        "×" => Some("\u{e947}"), "+" => Some("\u{e948}"), "−" => Some("\u{e949}"),
        "÷" => Some("\u{e94a}"), "√x" => Some("\u{e94b}"), "%" => Some("\u{e94c}"),
        "+/−" => Some("\u{e94d}"), "=" => Some("\u{e94e}"), "⌫" => Some("\u{e94f}"),
        _ => None,
    }
}

// Auto-sized tool rows above a single stretching workspace; no scroll container.
fn workspace(rows: Vec<View>, fill: impl Into<View>) -> Grid {
    let last = rows.len();
    let mut children: Vec<View> = rows.into_iter().enumerate().map(|(i, content)| {
        Border::new().content(content).grid_row(i as i32).into()
    }).collect();
    children.push(Border::new().content(fill).grid_row(last as i32).into());
    let mut heights = vec![GridLength::Auto; last];
    heights.push(GridLength::STAR);
    Grid::new().rows(heights).row_spacing(GAP).children(children)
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
        .padding(Thickness::uniform(8.0))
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
    context: &ViewContext<CalculatorWindow>, keys: &[&str], cols: usize,
    available: impl Fn(&str) -> bool,
) -> Grid {
    keypad_with_second(context, keys, cols, available, None)
}

fn keypad_with_second(
    context: &ViewContext<CalculatorWindow>, keys: &[&str], cols: usize,
    available: impl Fn(&str) -> bool, second: Option<bool>,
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
            "∛x" => "Cube root",
            "x²" => "Square",
            "x³" => "Cube",
            "xʸ" => "Raise to a power",
            "10ˣ" => "Ten to the power",
            "2ˣ" => "Two to the power",
            "eˣ" => "Exponential",
            "log₂" => "Base two logarithm",
            "EXP" => "Enter scientific exponent",
            "n!" => "Factorial",
            "|x|" => "Absolute value",
            "2nd" if second == Some(true) => "Second functions on",
            "2nd" => "Second functions off",
            _ => key,
        };
        let content: View = match key_icon(key) {
            Some(icon) => glyph(icon, 18.0).into(),
            None if second.is_some() && key != "=" && !key.chars().all(|c| c.is_ascii_digit()) =>
                text(key).font_size(16.0).into(),
            None => text(key).font_size(17.0).font_weight(FontWeight::SEMI_BOLD).into(),
        };
        let command = if key == "2nd" && second.is_some() {
            Command::ToggleScientificSecond
        } else { Command::Key(key.into()) };
        Button::new()
            .content(content)
            .automation_name(label)
            .is_enabled(available(key))
            .style(if key == "=" || (key == "2nd" && second == Some(true)) { ButtonStyle::Accent } else { ButtonStyle::Default })
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .horizontal_content_alignment(HorizontalAlignment::Center)
            .vertical_content_alignment(VerticalAlignment::Center)
            .padding(Thickness::xy(2.0, 4.0))
            .vertical_alignment(VerticalAlignment::Stretch)
            .min_height(28.0)
            .grid_row((i / cols) as i32)
            .grid_column((i % cols) as i32)
            .on_click(context.message(Message::Command(command)))
            .into()
    }).collect();
    equal_grid(children, cols).rows(vec![GridLength::STAR; keys.len().div_ceil(cols)])
}

impl CalculatorWindow {
    fn body_dimensions(&self) -> (f64, f64) {
        let minimum = if self.model.panel != Panel::None { 430.0 } else { match self.model.mode {
            Mode::Scientific => 530.0,
            Mode::Programmer => 560.0,
            Mode::Convert => 510.0,
            Mode::Graphing => 470.0,
            _ => 480.0,
        }};
        body_size(self.width, self.height, minimum)
    }

    fn header(&self, context: &ViewContext<Self>) -> Grid {
        let mode = self.model.mode_index();
        let mut children: Vec<View> = vec![
            icon_button(context, MENU, "Open navigation", Message::Navigation(true)).grid_column(0).into(),
            text(MODE_LABELS[mode]).font_size(21.0).font_weight(FontWeight::SEMI_BOLD)
                .vertical_alignment(VerticalAlignment::Center).grid_column(1).into(),
        ];
        if matches!(self.model.mode, Mode::Standard | Mode::Scientific | Mode::Programmer) {
            let history = self.model.mode != Mode::Programmer;
            children.push(icon_button(context, MEMORY, "Memory", Message::Command(Command::TogglePanel(Panel::Memory)))
                .style(if self.model.panel == Panel::Memory { ButtonStyle::Accent } else { ButtonStyle::Subtle })
                .grid_column(2).into());
            if history {
                children.push(icon_button(context, HISTORY, "History", Message::Command(Command::TogglePanel(Panel::History)))
                    .style(if self.model.panel == Panel::History { ButtonStyle::Accent } else { ButtonStyle::Subtle })
                    .grid_column(3).into());
            }
        }
        Grid::new().columns([GridLength::Auto, GridLength::STAR, GridLength::Auto, GridLength::Auto])
            .column_spacing(GAP).children(children)
    }

    fn sidebar(&self, context: &ViewContext<Self>) -> Border {
        let theme = match self.model.theme { Theme::System => 0, Theme::Light => 1, Theme::Dark => 2 };
        let active = self.model.mode_index();
        let page = self.nav_page;
        let mut entries: Vec<View> = vec![Grid::new().columns([GridLength::STAR, GridLength::Auto]).children((
            heading("Navigation").vertical_alignment(VerticalAlignment::Center).grid_column(0),
            icon_button(context, CLOSE, "Close navigation", Message::Navigation(false)).grid_column(1),
        )).into()];
        let tabs: Vec<View> = ["Calculator", "Units", "More units"].into_iter().enumerate().map(|(i, label)| {
            Button::new().content(text(label).font_size(12.0)).automation_name(label)
                .style(if page == i { ButtonStyle::Accent } else { ButtonStyle::Subtle })
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .padding(Thickness::xy(3.0, 5.0)).min_height(32.0)
                .grid_column(i as i32)
                .on_click(context.message(Message::NavigationPage(i))).into()
        }).collect();
        entries.push(equal_grid(tabs, 3).into());
        for index in navigation_range(page) {
            let item = Button::new()
                .content(horizontal((mode_icon(index), text(MODE_LABELS[index]).font_size(15.0).vertical_alignment(VerticalAlignment::Center))))
                .automation_name(MODE_LABELS[index])
                .style(if index == active { ButtonStyle::Accent } else { ButtonStyle::Subtle })
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .horizontal_content_alignment(HorizontalAlignment::Left)
                .padding(Thickness::xy(10.0, 6.0)).min_height(38.0)
                .on_click(context.message(Message::Command(Command::SelectMode(index))));
            entries.push(item.into());
        }
        // Appearance remains available directly in the pane, not on the main keypad.
        let appearance = vertical((
            horizontal((glyph(SETTINGS, 16.0), text("Appearance").font_size(14.0))),
            choice(context, "Appearance", ["System", "Light", "Dark"], theme, Command::SelectTheme),
        ));
        Border::new().padding(Thickness::uniform(14.0))
            .background(theme_brush(ThemeBrush::SolidBackground))
            .content(Grid::new().rows([GridLength::STAR, GridLength::Auto]).row_spacing(10.0).children((
                vertical(entries).grid_row(0),
                appearance.grid_row(1),
            )))
    }

    fn display(&self, context: &ViewContext<Self>, caption: &str, value: &str, error: bool) -> Border {
        let size = if value.chars().count() > 50 { 15.0 } else if value.chars().count() > 25 { 23.0 }
            else if value.chars().count() > 15 { 28.0 } else if self.model.mode == Mode::Standard { 44.0 } else { 34.0 };
        let result = text(value).font_size(size).font_weight(FontWeight::SEMI_BOLD)
            .text_alignment(TextAlignment::Right)
            .text_wrapping(TextWrapping::Wrap)
            .is_text_selection_enabled(true)
            .automation_name(format!("Result: {value}"));
        let result = if self.model.mode == Mode::Programmer { result.font_family("Consolas") } else { result };
        let result = if error { result.foreground(theme_brush(ThemeBrush::SystemCritical)) } else { result };
        let caption_row = Grid::new().columns([GridLength::STAR, GridLength::Auto]).children((
            text(if self.copy_status.is_empty() { caption } else { &self.copy_status }).font_size(12.0).text_trimming(TextTrimming::CharacterEllipsis).automation_name(if self.copy_status.is_empty() { caption } else { &self.copy_status }).vertical_alignment(VerticalAlignment::Center).grid_column(0),
            icon_button(context, COPY, "Copy result", Message::Copy(value.to_owned())).grid_column(1)
                .is_enabled(!error),
        ));
        card(vertical((caption_row, result)))
    }

    fn memory_panel(&self, context: &ViewContext<Self>, data: &[String], history: &[String]) -> View {
        let panel = self.model.panel;
        let title = if panel == Panel::History { "History" } else { "Memory" };
        let clear = if panel == Panel::History { Command::ClearHistory } else { Command::Memory("MC".into()) };
        let records = if panel == Panel::History { history } else { data };
        let (start, end, page, pages) = page_bounds(records.len(), self.records_page);
        let header = Grid::new().columns([GridLength::STAR, GridLength::Auto, GridLength::Auto]).children((
            heading(title).vertical_alignment(VerticalAlignment::Center).grid_column(0),
            icon_button(context, DELETE, "Clear all records", Message::Command(clear)).grid_column(1).is_enabled(!records.is_empty()),
            icon_button(context, CLOSE, "Return to calculator", Message::Command(Command::TogglePanel(panel))).grid_column(2),
        ));
        let mut rows: Vec<View> = Vec::new();
        if records.is_empty() {
            rows.push(text(if panel == Panel::History { "No calculations yet." } else { "No saved values." }).into());
        }
        for index in (start..end).rev() {
            let value = &records[index];
            let recall = if panel == Panel::History { Command::HistoryRecall(index) } else { Command::MemoryRecall(index) };
            let entry = Button::new()
                .content(text(value).text_trimming(TextTrimming::CharacterEllipsis).font_size(15.0))
                .automation_name(format!("Recall {value}"))
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .horizontal_content_alignment(HorizontalAlignment::Left)
                .min_height(40.0).on_click(context.message(Message::Command(recall)));
            if panel == Panel::Memory {
                rows.push(Grid::new().columns([GridLength::STAR, GridLength::Auto]).column_spacing(GAP).children((
                    entry.grid_column(0),
                    icon_button(context, DELETE, "Remove value", Message::Command(Command::MemoryRemove(index))).grid_column(1),
                )).into());
            } else { rows.push(entry.into()); }
        }
        let pager = Grid::new().columns([GridLength::Auto, GridLength::STAR, GridLength::Auto]).children((
            icon_button(context, LEFT, "Newer records", Message::RecordsPage(page.saturating_sub(1))).is_enabled(page > 0).grid_column(0),
            text(format!("{} / {}", page + 1, pages)).text_alignment(TextAlignment::Center)
                .vertical_alignment(VerticalAlignment::Center).grid_column(1),
            icon_button(context, RIGHT, "Older records", Message::RecordsPage(page + 1)).is_enabled(page + 1 < pages).grid_column(2),
        ));
        card(Grid::new().rows([GridLength::Auto, GridLength::STAR, GridLength::Auto]).row_spacing(GAP).children((
            header.grid_row(0), vertical(rows).grid_row(1), pager.grid_row(2),
        ))).into()
    }

    fn memory_bar(&self, context: &ViewContext<Self>, keys: &[&str], has_memory: bool) -> Grid {
        let actions: Vec<View> = keys.iter().enumerate().map(|(i, key)| {
            button(context, key, Command::Memory((*key).to_owned()))
                .style(ButtonStyle::Subtle)
                .padding(Thickness::xy(2.0, 3.0))
                .is_enabled(has_memory || !["MC", "MR"].contains(key))
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .grid_column(i as i32)
                .into()
        }).collect();
        equal_grid(actions, keys.len())
    }

    fn standard_view(&self, context: &ViewContext<Self>) -> View {
        let engine = &self.model.standard;
        let history = engine.history.iter().map(|(e, r)| format!("{e}  {r}")).collect::<Vec<_>>();
        let memory = engine.memory.iter().copied().map(number).collect::<Vec<_>>();
        let keys = ["CE", "C", "⌫", "÷", "%", "1/x", "x²", "√x", "7", "8", "9", "×",
            "4", "5", "6", "−", "1", "2", "3", "+", "+/−", "0", ".", "="];
        if self.model.panel != Panel::None { return self.memory_panel(context, &memory, &history); }
        let content = workspace(vec![
            self.display(context, &engine.expression, &engine.display, engine.error.is_some()).into(),
            self.memory_bar(context, &["MC", "MR", "M+", "M−", "MS"], !memory.is_empty()).into(),
        ], keypad(context, &keys, 4, |_| true));
        self.keyboard_surface(context, content, false)
    }

    fn scientific_view(&self, context: &ViewContext<Self>) -> View {
        let m = &self.model;
        let angle_index = match m.angle { Angle::Degrees => 0, Angle::Radians => 1, Angle::Gradians => 2 };
        let angle = ["DEG", "RAD", "GRAD"][angle_index];
        let history = m.scientific_history.iter().map(|(e,r)| format!("{e} = {r}")).collect::<Vec<_>>();
        if m.panel != Panel::None { return self.memory_panel(context, &m.scientific_memory, &history); }

        // One compact expression/result surface, with the expression still editable
        // using the native TextBox. Enter commits; normal text editing stays native.
        let (value, error) = m.scientific_display();
        let size = if value.chars().count() > 25 { 22.0 } else if value.chars().count() > 15 { 28.0 } else { 36.0 };
        let result = text(&value).font_size(size).font_weight(FontWeight::SEMI_BOLD)
            .text_alignment(TextAlignment::Right).text_trimming(TextTrimming::CharacterEllipsis)
            .vertical_alignment(VerticalAlignment::Center).is_text_selection_enabled(true)
            .automation_name(format!("Scientific result: {value}"));
        let result = if error { result.foreground(theme_brush(ThemeBrush::SystemCritical)) } else { result };
        let enter = context.sender();
        let editor = Border::new().content(TextBox::new()
            .automation_name("Scientific expression")
            .text(&m.scientific).placeholder_text("Enter an expression")
            .text_alignment(TextAlignment::Right)
            .horizontal_alignment(HorizontalAlignment::Stretch)
            .on_text_changed(context.callback(|value: Rc<str>| Message::Command(Command::ScientificText(value.to_string())))))
            .on_preview_key_down(RoutedCallback::new(move |event: KeyEventInfo| {
                if event.key == VirtualKey::ENTER && !event.modifiers.contains(InputModifiers::CONTROL)
                    && !event.modifiers.contains(InputModifiers::ALT) {
                    enter.send(Message::Command(Command::Key("=".into())))
                } else { false }
            }));
        let display = card(Grid::new().rows([GridLength::Auto, GridLength::Auto]).row_spacing(6.0).children((
            editor.grid_row(0),
            Grid::new().columns([GridLength::Auto, GridLength::STAR]).column_spacing(GAP).children((
                icon_button(context, COPY, if self.copy_status.is_empty() { "Copy result" } else { &self.copy_status },
                    Message::Copy(value.clone())).is_enabled(!error && value != "—").grid_column(0),
                result.grid_column(1),
            )).grid_row(1),
        )));

        let tools = Grid::new().columns([GridLength::Auto, GridLength::Auto, GridLength::STAR])
            .column_spacing(GAP).children((
                button(context, angle, Command::Angle((angle_index + 1) % 3))
                    .style(ButtonStyle::Subtle).automation_name(format!("Angle units: {angle}; activate to change")).grid_column(0),
                selected_button(context, "F-E", Command::ToggleNotation, m.notation)
                    .automation_name("Toggle scientific notation").grid_column(1),
                text(if self.copy_status.is_empty() { if m.scientific_second { "Alternate functions" } else { "" } } else { &self.copy_status })
                    .font_size(12.0).text_alignment(TextAlignment::Right)
                    .vertical_alignment(VerticalAlignment::Center).grid_column(2),
            ));
        let functions = Grid::new().columns([GridLength::STAR; 2]).column_spacing(GAP).children((
            self.scientific_menu(context, "∠", "Trigonometry", vec![
                MenuItem::item("sin", "sin"), MenuItem::item("cos", "cos"), MenuItem::item("tan", "tan"),
                MenuItem::separator("inverse-separator"),
                MenuItem::item("asin", "sin⁻¹"), MenuItem::item("acos", "cos⁻¹"), MenuItem::item("atan", "tan⁻¹"),
                MenuItem::separator("hyperbolic-separator"),
                MenuItem::item("sinh", "sinh"), MenuItem::item("cosh", "cosh"), MenuItem::item("tanh", "tanh"),
                MenuItem::item("asinh", "sinh⁻¹"), MenuItem::item("acosh", "cosh⁻¹"), MenuItem::item("atanh", "tanh⁻¹"),
            ], 0),
            self.scientific_menu(context, "ƒ", "Function", vec![
                MenuItem::item("abs", "Absolute value  |x|"), MenuItem::item("floor", "Floor"),
                MenuItem::item("ceil", "Ceiling"), MenuItem::item("round", "Round"),
                MenuItem::item("trunc", "Truncate"), MenuItem::separator("math-separator"),
                MenuItem::item("log2", "Logarithm₂"), MenuItem::item("cbrt", "Cube root"),
                MenuItem::item("exp", "Exponential  eˣ"),
            ], 1),
        ));
        let keys = scientific_keys(m.scientific_second);
        workspace(vec![
            display.into(), tools.into(),
            self.memory_bar(context, &["MC", "MR", "M+", "M−", "MS"], !m.scientific_memory.is_empty()).into(),
            functions.into(),
        ], self.keyboard_surface(context, keypad_with_second(context, &keys, 5, |_| true, Some(m.scientific_second)), false)).into()
    }

    fn scientific_menu(&self, context: &ViewContext<Self>, symbol: &str, label: &str,
        items: Vec<MenuItem>, column: i32) -> View {
        Border::new().grid_column(column).content(DropDownButton::new().automation_name(label)
            .content(horizontal((
                text(symbol).font_size(17.0).vertical_alignment(VerticalAlignment::Center),
                text(label).font_size(13.0).vertical_alignment(VerticalAlignment::Center),
            )))
            .horizontal_alignment(HorizontalAlignment::Stretch).min_height(32.0)
            .menu(Menu::new(items, context.callback(|key: Key| {
                key.as_str().map(|value| Message::Command(Command::Key(value.to_owned()))).unwrap_or(Message::Noop)
            })))).into()
    }

    fn programmer_view(&self, context: &ViewContext<Self>) -> View {
        let m = &self.model;
        let p = &m.program;
        let display = p.error.map(str::to_owned).unwrap_or_else(|| p.format(p.radix));
        let radix_rows: Vec<View> = [Radix::Hex, Radix::Dec, Radix::Oct, Radix::Bin].into_iter().map(|radix| {
            Grid::new().columns([GridLength::Pixel(66.0), GridLength::STAR]).column_spacing(8.0).children((
                selected_button(context, radix.label(), Command::Radix(radix), p.radix == radix).grid_column(0),
                text(p.format(radix)).font_family("Consolas").font_size(14.0)
                    .text_trimming(TextTrimming::CharacterEllipsis).is_text_selection_enabled(true)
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
        let keys_area: View = if m.bits_view {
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
            workspace(vec![ops.into()], self.keyboard_surface(context, keypad(context, &keys, 5, |key| {
                if key.len() == 1 && key.chars().next().is_some_and(|c| c.is_ascii_hexdigit()) {
                    key.chars().next().is_some_and(|c| c.is_digit(base))
                } else { true }
            }), true)).into()
        };
        if m.panel != Panel::None { return self.memory_panel(context, &memory, &[]); }
        workspace(vec![
            self.display(context, p.radix.label(), &display, p.error.is_some()).into(),
            card(StackPanel::new().spacing(2.0).children(radix_rows)).into(),
            tools.into(),
            self.memory_bar(context, &["MC", "MR", "MS"], !memory.is_empty()).into(),
        ], keys_area).into()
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
                        .vertical_alignment(VerticalAlignment::Stretch).min_height(24.0).padding(Thickness::uniform(2.0))
                        .grid_column(column as i32)
                        .on_click(context.message(Message::Command(Command::Bit(bit))))
                        .into(),
                );
            }
            rows.push(Grid::new().columns([GridLength::Pixel(38.0), GridLength::STAR])
                .column_spacing(6.0).children((
                    text(format!("{:02}–{:02}", start + 7, start)).font_size(11.0).vertical_alignment(VerticalAlignment::Center).grid_column(0),
                    equal_grid(bits, 8).grid_column(1),
                )).grid_row((7 - row) as i32).into());
        }
        card(Grid::new().rows([GridLength::STAR; 8]).row_spacing(3.0).children(rows)).into()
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
        let (body_width, body_height) = self.body_dimensions();
        let width = (body_width - 4.0).max(236.0);
        let height = (body_height - 194.0).max(200.0);
        let colors = [Color::rgb(0, 118, 215), Color::rgb(224, 78, 88), Color::rgb(34, 158, 106),
            Color::rgb(154, 85, 215), Color::rgb(224, 145, 25), Color::rgb(20, 164, 177)];
        let index = self.graph_function.min(graph.expressions.len().saturating_sub(1));
        let function_count = graph.expressions.len();
        let functions: Vec<String> = (0..function_count).map(|i| format!("Function {}", i + 1)).collect();
        let editor = Grid::new().columns([GridLength::STAR, GridLength::Auto, GridLength::Auto]).column_spacing(GAP).children((
            ComboBox::new().automation_name("Choose function to edit")
                .items_source(functions).selected_index(Some(index)).horizontal_alignment(HorizontalAlignment::Stretch)
                .on_selection_changed(context.callback(|index: Option<usize>| index.map(Message::GraphFunction).unwrap_or(Message::Noop))).grid_column(0),
            icon_button(context, ADD, "Add function", Message::Command(Command::GraphAdd))
                .is_enabled(function_count < MAX_FUNCTIONS).grid_column(1),
            icon_button(context, DELETE, "Remove function", Message::Command(Command::GraphRemove(index))).grid_column(2),
        ));
        let expression = Grid::new().columns([GridLength::Auto, GridLength::STAR]).column_spacing(GAP).children((
            text("●").foreground(Brush::Solid(colors[index])).font_size(20.0)
                .vertical_alignment(VerticalAlignment::Center).grid_column(0),
            TextBox::new().automation_name(format!("Expression for function {}", index + 1)).text(&graph.expressions[index])
                .placeholder_text("y = f(x), e.g. sin(x)")
                .on_text_changed(context.callback(move |value: Rc<str>| Message::Command(Command::GraphEdit(index, value.to_string()))))
                .grid_column(1),
        ));
        let mut graph_status = String::new();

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
            if segments.is_empty() && !expression.trim().is_empty() && index == self.graph_function {
                graph_status = "No visible samples for selected function.".into();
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
            icon_button(context, "\u{e710}", "Zoom in", Message::Command(Command::GraphZoom(1.25))).grid_column(0)
                .horizontal_alignment(HorizontalAlignment::Stretch),
            icon_button(context, "\u{e949}", "Zoom out", Message::Command(Command::GraphZoom(0.8))).grid_column(1)
                .horizontal_alignment(HorizontalAlignment::Stretch),
            button(context, "Reset", Command::GraphReset).grid_column(2)
                .horizontal_alignment(HorizontalAlignment::Stretch),
            selected_button(context, "Cursor", Command::GraphPointer(!self.model.graph_pointer), self.model.graph_pointer).grid_column(3)
                .horizontal_alignment(HorizontalAlignment::Stretch),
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
        }).unwrap_or(graph_status);
        vertical((editor, expression, tools, plot, arrows, text(coord).font_size(12.0))).into()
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
        workspace(vec![
            labeled_choice(context,"From",labels.clone(),m.unit_from,Command::UnitFrom).into(),
            TextBox::new().automation_name("Value").text(&m.conversion_input)
                .on_text_changed(context.callback(|value: Rc<str>| Message::Command(Command::ConversionText(value.to_string())))).into(),
            button(context,"⇅  Swap units",Command::SwapUnits).horizontal_alignment(HorizontalAlignment::Stretch).into(),
            labeled_choice(context,"To",labels,m.unit_to,Command::UnitTo).into(),
            self.display(context, units[m.unit_to].0, &result, error).into(),
        ], keypad(context,&keys,3, |_| true)).into()
    }
}
