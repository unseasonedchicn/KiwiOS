use color_eyre::{eyre::{Ok, Result}};
use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event}, layout::{self, Layout}, style::Stylize, widgets::{Block, Paragraph, Widget}
};

#[derive(Debug, Default)]
struct AppState {
    items:Vec<TodoItem>,
}

#[derive(Debug, Default)]
struct TodoItem { 
    is_done: bool,
    description: String,
}

fn main() -> Result<()> {
    let mut state = AppState::default();
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal,&mut state);

    ratatui::restore();

    result
}

fn run(mut terminal: DefaultTerminal, app_state:&mut AppState) -> Result<()> {
    loop {
        //rendering
        terminal.draw(|f| render(f, app_state));
        //input handling
        if let Event::Key(key) = event::read()? {
            match key.code {
                ratatui::crossterm::event::KeyCode::Esc => {
                    break;
                },
                _ => {},
            }
        }

    }
    Ok(())
}

fn render(frame: &mut Frame, app_state:&AppState) {
    let [border_area] = Layout::vertical([Constrainnt::Fill(1)])
        .margin(1)
        .areas(frame.area());

    Block::bordered()
    .border_type(BorderType::Rounded)
    .fg(Color::Green)
    .render(border_area, frame.buffer_mut());

    //Paragraph::new("| KIWI OS INSTALLER |").render(frame.area(), frame.buffer_mut());
}