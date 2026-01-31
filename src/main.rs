use chrono::Local;
use color_eyre::Result;
use dirs::home_dir;
use figlet_rs::FIGfont;
use ratatui::{
    DefaultTerminal,
    buffer::Buffer,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Stylize, palette::tailwind},
    widgets::{Block, BorderType, List, Paragraph, Tabs, Widget},
};
use std::{
    fs,
    io::Read,
    path::Path,
    time::{Duration, Instant},
};
use strum::{Display, EnumIter, FromRepr, IntoEnumIterator};

use serde::Deserialize;

#[derive(Deserialize)]
struct Config {
    tab_bar: bool,
    time: Time,
    stopwatch: Stopwatch,
    timer: Timer,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            tab_bar: true,
            time: Time::default(),
            stopwatch: Stopwatch::default(),
            timer: Timer::default(),
        }
    }
}

#[derive(Deserialize, Default)]
struct Time {
    border: String,
    time: Option<String>,
    date: Option<String>,
    time_large: bool,
}

#[derive(Deserialize, Default)]
struct Stopwatch {
    border: String,
    time: String,
    time_large: bool,
}

#[derive(Deserialize, Default)]
struct Timer {
    border: String,
    time: String,
    time_large: bool,
}

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let app_result = App::default().run(terminal);
    ratatui::restore();
    app_result
}

struct StopwatchState {
    laps: Vec<Duration>,
    instant: Option<Instant>,
}

impl Default for StopwatchState {
    fn default() -> Self {
        Self {
            laps: Vec::new(),
            instant: None,
        }
    }
}

#[derive(Debug)]
struct TimerState {
    activity: ActivityState,
    start_string: String,
}

#[derive(Debug, PartialEq, Eq)]
enum ActivityState {
    Active(ActiveState),
    Inactive,
}

#[derive(Debug, Eq, PartialEq)]
struct ActiveState {
    time: Duration,
    running: RunningState,
}

#[derive(Debug, Eq, PartialEq)]
enum RunningState {
    Running(Instant),
    Paused,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            start_string: String::new(),
            activity: ActivityState::Inactive,
        }
    }
}

struct App {
    running: bool,
    selected_tab: SelectedTab,
    state: AppState,
    config: Config,
}

impl Default for App {
    fn default() -> Self {
        let mut path_str = home_dir().unwrap();
        path_str.push(".config");
        path_str.push("termtime");
        path_str.push("config.toml");
        let config = if let Ok(mut file) = fs::File::open(&path_str) {
            let mut buffer = String::new();
            file.read_to_string(&mut buffer)
                .expect("File reading failed");
            toml::from_str(&buffer).unwrap()
        } else {
            let path = Path::new(&path_str);

            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("Parent directory create failed");
            }
            fs::File::create(path).expect("File creation failed");
            Config::default()
        };
        Self {
            running: true,
            selected_tab: SelectedTab::default(),
            state: AppState::default(),
            config: config,
        }
    }
}

#[derive(Default)]
struct AppState {
    stopwatch: StopwatchState,
    timer: TimerState,
}

#[derive(Default, Clone, Copy, Display, FromRepr, EnumIter)]
enum SelectedTab {
    #[default]
    #[strum(to_string = "Time")]
    Time,
    #[strum(to_string = "Stopwatch")]
    Stopwatch,
    #[strum(to_string = "Timer")]
    Timer,
}

fn duration_from_digits(input: &str) -> Duration {
    // Keep only digits
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();

    if digits.is_empty() {
        return Duration::ZERO;
    }

    // Limit to last 6 digits
    let digits = if digits.len() > 6 {
        digits[digits.len() - 6..].to_string()
    } else {
        digits
    };

    // Split hours + last 4 digits (MMSS)
    let (hours_part, mmss_part) = if digits.len() > 4 {
        digits.split_at(digits.len() - 4)
    } else {
        ("", digits.as_str())
    };

    let padded_mmss = format!("{:0>4}", mmss_part);

    let hours: u64 = hours_part.parse().unwrap_or(0);
    let minutes: u64 = padded_mmss[..2].parse().unwrap_or(0);
    let seconds: u64 = padded_mmss[2..].parse().unwrap_or(0);

    // Convert to total seconds (overflow is handled naturally)
    let total_seconds = hours * 3600 + minutes * 60 + seconds;

    Duration::from_secs(total_seconds)
}

/// Format a start string like "123" into "0:01:23" using `duration_from_digits`
pub fn format_timer_string(input: &str) -> String {
    // Keep only digits
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();

    // Limit to last 6 digits
    let digits = if digits.len() > 6 {
        digits[digits.len() - 6..].to_string()
    } else {
        digits
    };

    // Split hours + last 4 digits (MMSS)
    let (hours_part, mmss_part) = if digits.len() > 4 {
        digits.split_at(digits.len() - 4)
    } else {
        ("", digits.as_str())
    };

    // Pad MMSS to 4 digits
    let padded_mmss = format!("{:0>4}", mmss_part);

    let hours = hours_part.parse::<u64>().unwrap_or(0);
    let minutes = padded_mmss[..2].to_string();
    let seconds = padded_mmss[2..].to_string();

    format!("{:0>2}:{}:{}", hours, minutes, seconds)
}

pub fn format_timer_time(duration: Duration) -> String {
    let total_secs = duration.as_secs();

    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    format!("{:0>2}:{:02}:{:02}", hours, minutes, seconds)
}
pub fn format_stopwatch_time(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    let millis = duration.subsec_millis();

    format!("{}:{:02}:{:02}:{:03}", hours, minutes, seconds, millis)
}
pub fn format_stopwatch_lap(duration: &Duration) -> String {
    let total_secs = duration.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    let millis = duration.subsec_millis();

    if hours > 0 {
        format!("{}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
    } else if minutes > 0 {
        format!("{}:{:02}.{:03}", minutes, seconds, millis)
    } else if seconds > 0 {
        format!("{}.{:03}", seconds, millis)
    } else {
        format!("0.{:03}", millis)
    }
}
impl App {
    fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if event::poll(Duration::from_millis(10))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('l') | KeyCode::Right => self.next_tab(),
                        KeyCode::Char('h') | KeyCode::Left => self.previous_tab(),
                        KeyCode::Char('q') | KeyCode::Esc => self.quit(),
                        _ => match self.selected_tab {
                            SelectedTab::Stopwatch => match key.code {
                                KeyCode::Char(' ') => {
                                    if let Some(instant) = self.state.stopwatch.instant {
                                        self.state.stopwatch.laps.push(instant.elapsed());
                                        self.state.stopwatch.instant = None;
                                    } else {
                                        self.state.stopwatch.instant = Some(Instant::now());
                                    }
                                }
                                KeyCode::Enter => {
                                    self.state.stopwatch.laps.clear();
                                    self.state.stopwatch.instant = None;
                                }
                                _ => {}
                            },
                            SelectedTab::Timer => match key.code {
                                KeyCode::Char(' ') => {
                                    match &mut self.state.timer.activity {
                                        ActivityState::Inactive => {
                                            self.state.timer.activity =
                                                ActivityState::Active(ActiveState {
                                                    time: duration_from_digits(
                                                        &self.state.timer.start_string,
                                                    ),
                                                    running: RunningState::Running(Instant::now()),
                                                });
                                        }
                                        ActivityState::Active(active_state) => {
                                            match active_state.running {
                                                RunningState::Running(ref instant) => {
                                                    // Subtract elapsed time from remaining
                                                    active_state.time = active_state
                                                        .time
                                                        .saturating_sub(instant.elapsed());
                                                    active_state.running = RunningState::Paused;
                                                }
                                                RunningState::Paused => {
                                                    active_state.running =
                                                        RunningState::Running(Instant::now());
                                                }
                                            }
                                        }
                                    }
                                }
                                KeyCode::Enter => {
                                    self.state.timer.activity = ActivityState::Inactive;
                                }
                                KeyCode::Char(c) => {
                                    if c.is_ascii_digit()
                                        && self.state.timer.activity == ActivityState::Inactive
                                    {
                                        self.state.timer.start_string.push(c);
                                    }
                                }
                                KeyCode::Backspace => {
                                    if self.state.timer.activity == ActivityState::Inactive {
                                        self.state.timer.start_string.pop();
                                    }
                                }
                                _ => {}
                            },
                            _ => {}
                        },
                    }
                }
            }
        }
        Ok(())
    }

    pub fn next_tab(&mut self) {
        self.selected_tab = self.selected_tab.next();
    }

    pub fn previous_tab(&mut self) {
        self.selected_tab = self.selected_tab.previous();
    }

    pub fn quit(&mut self) {
        self.running = false;
    }

    fn render_tab(&self, tab: SelectedTab, area: Rect, buf: &mut Buffer) {
        match tab {
            SelectedTab::Time => self.render_time(area, buf),
            SelectedTab::Stopwatch => self.render_stopwatch(area, buf),
            SelectedTab::Timer => self.render_timer(area, buf),
        }
    }

    fn render_time(&self, area: Rect, buf: &mut Buffer) {
        // Text
        let time_format = self.config.time.time.as_deref().unwrap_or("%I:%M:%S %p");
        let time = Local::now().format(time_format).to_string();
        let date_format = self.config.time.date.as_deref().unwrap_or("%B %d, %Y");
        let date = Local::now().format(date_format).to_string();

        // Layout
        let full_block = match self.config.time.border.as_str() {
            "full" => Block::bordered().border_type(BorderType::Rounded),
            _ => Block::new(),
        };
        let full_area_inner = full_block.inner(area);
        full_block.render(area, buf);

        let time_output;
        let time_width;
        let content_height;
        if self.config.time.time_large {
            let small_font = FIGfont::from_file(
                "/Users/parkermalzahn/Programming/Rust/termtime/src/resources/ansi-regular.flf",
            )
            .unwrap();
            let dirty_figure = small_font.convert(&time).unwrap();

            let figure = dirty_figure
                .to_string()
                .lines()
                .map(|line| line.trim_end())
                .collect::<Vec<_>>()
                .join("\n");
            time_output = figure.to_string();
            time_width = figure.to_string().lines().nth(0).unwrap().len() as u16 / 2;
            content_height = dirty_figure.height as u16 + 1;
        } else {
            time_width = time.len().max(date.len()) as u16 + 2;
            time_output = time;
            content_height = 4;
        }

        let center_block = match self.config.time.border.as_str() {
            "center" => Block::bordered().border_type(BorderType::Rounded),
            _ => Block::new(),
        };
        let center_area = full_area_inner.centered(
            Constraint::Length(time_width + 2),
            Constraint::Length(content_height + 2),
        );

        let center_area_inner = center_block.inner(center_area);
        center_block.render(center_area, buf);

        let chunks = Layout::new(
            Direction::Vertical,
            [
                Constraint::Length(content_height - 1),
                Constraint::Length(1),
            ],
        )
        .split(center_area_inner);

        // Rendering
        let time_area = chunks[0].centered_horizontally(Constraint::Length(time_width));
        let date_area = chunks[1].centered_horizontally(Constraint::Length(date.len() as u16));

        Paragraph::new(time_output).render(time_area, buf);
        Paragraph::new(date).render(date_area, buf);
    }

    fn render_stopwatch(&self, area: Rect, buf: &mut Buffer) {
        let stopwatch = &self.state.stopwatch;

        // Text
        let elapsed = stopwatch.instant.map_or(Duration::ZERO, |i| i.elapsed());

        let total =
            format_stopwatch_time(elapsed + stopwatch.laps.iter().copied().sum::<Duration>());
        let time = format!("{}", total);

        let laps: Vec<String> = stopwatch
            .laps
            .iter()
            .enumerate()
            .map(|(i, lap)| format!("{}. {}", i + 1, format_stopwatch_lap(lap)))
            .collect();

        // Layout
        let content_width =
            time.len()
                .max(laps.iter().map(String::len).max().unwrap_or(0)) as u16
                + 2;

        let content_height = laps.len() as u16 + 3;

        let block = tab_block();
        let area = area.centered(
            Constraint::Length(content_width),
            Constraint::Length(content_height),
        );

        let inner = block.inner(area);

        block.render(area, buf);

        let chunks = Layout::new(
            Direction::Vertical,
            [Constraint::Length(1), Constraint::Percentage(100)],
        )
        .split(inner);

        // Rendering
        let time_area = chunks[0].centered_horizontally(Constraint::Length(time.len() as u16));

        Paragraph::new(time).render(time_area, buf);
        List::new(laps).render(chunks[1], buf);
    }

    fn render_timer(&self, area: Rect, buf: &mut Buffer) {
        // Text
        // let time = format_duration_hh_mm_ss(
        //     self.state.timer.time.unwrap_or(Duration::ZERO)
        //         - self
        //             .state
        //             .timer
        //             .instant
        //             .map_or(Duration::ZERO, |v| v.elapsed()),
        // );
        let text = match &self.state.timer.activity {
            ActivityState::Inactive => "Inactive",
            ActivityState::Active(active_state) => match active_state.running {
                RunningState::Running(_) => "Running",
                RunningState::Paused => "Paused",
            },
        };
        let time = match &self.state.timer.activity {
            ActivityState::Inactive => format_timer_string(&self.state.timer.start_string),
            ActivityState::Active(active_state) => {
                let mut duration = active_state.time;
                if let RunningState::Running(instant) = active_state.running {
                    duration = duration.saturating_sub(instant.elapsed());
                }
                format_timer_time(duration)
            }
        };

        // Layout
        let content_width = time.len() as u16 + 2;
        let content_height = 4;

        let block = tab_block();
        let centered_area = area.centered(
            Constraint::Length(content_width),
            Constraint::Length(content_height),
        );

        let inner = block.inner(centered_area);

        block.render(centered_area, buf);

        Paragraph::new(format!("{text}\n{time}")).render(inner, buf);
    }

    fn render_tabs(&self, area: Rect, buf: &mut Buffer) {
        let titles = SelectedTab::iter().map(SelectedTab::title);
        let selected_tab_index = self.selected_tab as usize;
        Tabs::new(titles)
            .select(selected_tab_index)
            .padding("", "")
            .divider(" ")
            .render(area, buf);
    }
}

impl SelectedTab {
    fn title(self) -> ratatui::text::Line<'static> {
        format!("  {self}  ").fg(tailwind::SLATE.c200).into()
    }

    fn previous(self) -> Self {
        let current_index: usize = self as usize;
        let previous_index = current_index.saturating_sub(1);
        Self::from_repr(previous_index).unwrap_or(self)
    }

    fn next(self) -> Self {
        let current_index = self as usize;
        let next_index = current_index.saturating_add(1);
        Self::from_repr(next_index).unwrap_or(self)
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        use Constraint::{Length, Min};
        let vertical = Layout::vertical([Length(1), Min(0)]);
        let [header_area, inner_area] = vertical.areas(area);

        let text = "TermTime";
        let horizontal = Layout::horizontal([Min(0), Length(text.len() as u16)]);
        let [tabs_area, title_area] = horizontal.areas(header_area);

        render_title(title_area, text, buf);
        self.render_tabs(tabs_area, buf);
        self.render_tab(self.selected_tab, inner_area, buf);
    }
}

fn render_title(area: Rect, text: &str, buf: &mut Buffer) {
    text.bold().render(area, buf);
}

fn tab_block() -> Block<'static> {
    Block::bordered().border_type(BorderType::Rounded)
}
