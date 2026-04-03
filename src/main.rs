use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListState, StatefulWidget};
use ratatui::{DefaultTerminal, Frame};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read, Write};

#[derive(Debug, Default, Clone)]
enum ViewMode {
    #[default]
    Default,
    NewTask,
    Exit,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Task {
    done: bool,
    name: String,
}

impl Task {
    fn new(name: &str) -> Self {
        Self {
            done: false,
            name: name.to_string(),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Tasks {
    tasks: BTreeMap<String, Task>,
}

#[derive(Debug, Default, Clone)]
struct TaskRat {
    tasks: Tasks,
    new_task: String,
    view_mode: ViewMode,
    list_state: ListState,
}

impl TaskRat {
    fn new(loaded_tasks: &Tasks) -> Self {
        Self {
            tasks: loaded_tasks.clone(),
            new_task: String::default(),
            view_mode: ViewMode::Default,
            list_state: ListState::default().with_selected(Some(0)),
        }
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        loop {
            match self.view_mode {
                ViewMode::Default => {
                    terminal.draw(|frame| self.draw(frame))?;
                    self.handle_events()?;
                }
                ViewMode::NewTask => {
                    terminal.draw(|frame| self.draw(frame))?;
                    self.handle_events()?;
                }
                ViewMode::Exit => break,
            }
        }
        Ok(())
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };

        Ok(())
    }

    fn handle_key_event_default(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Enter => self.enter_new_task_mode(),
            KeyCode::Down => self.list_state.select_next(),
            KeyCode::Up => self.list_state.select_previous(),
            KeyCode::Char(' ') => self.toggle_selected(),
            KeyCode::Delete => self.delete_selected(),
            _ => {}
        }
    }

    fn handle_key_event_new_task(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Esc => self.enter_default_mode(),
            KeyCode::Char(c) => self.new_task.push(c),
            KeyCode::Backspace => match key_event.modifiers {
                KeyModifiers::NONE => {
                    self.new_task.pop();
                }
                KeyModifiers::CONTROL => {}
                _ => {
                    while let Some(c) = self.new_task.pop() {
                        if c == ' ' {
                            break;
                        }
                    }
                }
            },
            KeyCode::Enter => {
                self.tasks
                    .tasks
                    .insert(self.new_task.clone(), Task::new(&self.new_task));
                self.new_task.clear();
                self.enter_default_mode();
            }
            _ => {}
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match self.view_mode {
            ViewMode::Default => self.handle_key_event_default(key_event),
            ViewMode::NewTask => self.handle_key_event_new_task(key_event),
            ViewMode::Exit => {}
        }
    }

    fn enter_new_task_mode(&mut self) {
        self.view_mode = ViewMode::NewTask;
    }

    fn enter_default_mode(&mut self) {
        self.view_mode = ViewMode::Default;
    }

    fn toggle_selected(&mut self) {
        if let Some(selected) = self.list_state.selected() {
            if let Some(curr_task) = self.tasks.tasks.iter_mut().skip(selected).next() {
                curr_task.1.done = !curr_task.1.done;
                return;
            }
        }
    }

    fn delete_selected(&mut self) {
        let mut delete_key: Option<String> = None;

        if let Some(selected) = self.list_state.selected()
            && let Some(curr_task) = self.tasks.tasks.iter().skip(selected).next().clone()
        {
            delete_key = Some(curr_task.0.clone());
        }

        match delete_key {
            None => return,
            Some(key) => self.tasks.tasks.remove(&key),
        };
    }

    fn exit(&mut self) {
        self.save_state();
        self.view_mode = ViewMode::Exit;
    }

    fn draw(&self, frame: &mut Frame) {
        let mut list_state = self.list_state.clone();
        frame.render_stateful_widget(self, frame.area(), &mut list_state);
    }
    fn save_state(&self) {
        let serialized = serde_json::to_string(&self.tasks).unwrap_or("{}".to_string());
        if let Ok(mut file) = File::create("tasks.json") {
            match file.write_all(serialized.as_bytes()) {
                _ => {} // todo
            }
        }
    }
}

impl StatefulWidget for &TaskRat {
    type State = ListState;
    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let list = List::new(self.tasks.tasks.iter().map(|curr_task| {
            let done: String = match curr_task.1.done {
                true => "[x]".to_string(),
                false => "[ ]".to_string(),
            };
            let content = curr_task.1.name.clone();
            format!("{} {}", done, content)
        }))
        .highlight_style(Style::new().bold())
        .highlight_symbol("> ")
        .repeat_highlight_symbol(true)
        .direction(ratatui::widgets::ListDirection::TopToBottom);

        let prefix = match self.view_mode {
            ViewMode::Default => "",
            ViewMode::NewTask => "New task: ",
            ViewMode::Exit => "",
        };

        let bottom_content = match self.view_mode {
            ViewMode::Default => "",
            ViewMode::NewTask => &self.new_task,
            ViewMode::Exit => "",
        };

        let block = Block::bordered()
            .title(" taskrat! ᘛ⁐̤ᕐᐷ ")
            .title_bottom(Line::from(vec![
                Span::styled(prefix, Style::new().green().bold()),
                Span::raw(bottom_content),
            ]));

        list.block(block).render(area, buf, state);
    }
}

fn load_state() -> Tasks {
    if let Ok(mut file) = File::open("tasks.json") {
        let mut serialized = String::new();
        match file.read_to_string(&mut serialized) {
            Ok(_) => {}
            Err(_) => serialized = "{}".to_string(),
        }
        match serde_json::from_str(&serialized) {
            Ok(t) => t,
            Err(_) => Tasks::default(),
        }
    } else {
        Tasks::default()
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut app = TaskRat::new(&load_state());
    app.run(terminal)
}
