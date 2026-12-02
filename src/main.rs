use std::ops::Index;

use color_eyre::{eyre::{Ok, Result}, owo_colors::style};
use crossterm::event::KeyCode;
use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event, KeyEventKind}, layout::{self, Constraint, Layout}, style::{Color, Style, Stylize}, widgets::{Block, List, ListItem, ListState, Paragraph, Widget, Wrap}
};

//comit

#[derive(Debug, Default)]
struct AppState {
    items:Vec<TodoItem>,
    list_state: ListState,
}

#[derive(Debug, Default)]
struct TodoItem { 
    is_done: bool,
    description: String,
}

fn main() -> Result<()> {
    let mut state = AppState::default();
    state.items.push(TodoItem {
          is_done: false,
          description: String::from("Run Installer"), 
        });
    state.items.push(TodoItem {
          is_done: false,
          description: String::from("View Status"), 
        });
    state.items.push(TodoItem {
          is_done: false,
          description: String::from("Help"), 
        });
    state.items.push(TodoItem {
          is_done: false,
          description: String::from("Exit"), 
        });
    state.list_state.select(Some(0));
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal,&mut state);

    ratatui::restore();

    result
}

fn showhelp(app_state: &mut AppState) {
    app_state.items.drain(0..4);

    app_state.items.push(TodoItem {
        is_done: false,
        description: String::from(
            "Kiwi OS comes preinstalled with an installer. This installer fully installs the operating system. The installer may take up to 15 hours to complete. It is highly recommended that you do not let your system shut down during this time, as it can lead to corruption or an incomplete installation. For more help, please visit the GitHub link below!"
        ),
    });

    app_state.items.push(TodoItem {
          is_done: false,
          description: String::from("https://github.com/unseasonedchicn/KiwiOS"), 
        });

    app_state.items.push(TodoItem {
          is_done: false,
          description: String::from("Exit"), 
        });
}

fn run(mut terminal: DefaultTerminal, app_state: &mut AppState) -> Result<()> {
    loop {
        //rendering
        terminal.draw(|f| render(f, app_state))?;
        //input handling
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                ratatui::crossterm::event::KeyCode::Down => {
                    app_state.list_state.select_next();
                }
                ratatui::crossterm::event::KeyCode::Up => {
                    app_state.list_state.select_previous();
                }
                ratatui::crossterm::event::KeyCode::Enter => {
                    if let Some(index) = app_state.list_state.selected() {
                        if index == 2 {
                            showhelp(app_state);
                        }
                        if index == 3 {
                            break;
                        }
                    }
                }
                _ => {}
            }
            }
        }

    }
    Ok(())
}

fn render(frame: &mut Frame, app_state:&mut AppState) {
    let [border_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(frame.area());
    let [inner_area] = Layout::vertical([Constraint::Fill(1)])
        .margin(1)
        .areas(border_area);

    Block::bordered()
    .border_type(ratatui::widgets::BorderType::Rounded)
    .fg(Color::LightGreen)
    .render(border_area, frame.buffer_mut());
 
    let list = List::new(
        app_state
        .items
        .iter()
        .map(|x| ListItem::from(x.description.clone()))
    )
    .highlight_style(Style::default().fg(Color::White))
    .highlight_symbol(">> ");

    frame.render_stateful_widget(list, inner_area, &mut app_state.list_state);

    Paragraph::new("| KIWI OS INSTALLER |")
    .render(border_area, frame.buffer_mut());
}