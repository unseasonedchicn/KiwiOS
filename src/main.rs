use core::num;
use std::{process::Command, string};
use std::ops::Index;
use std::thread;
use color_eyre::{eyre::{Ok, Result}, owo_colors::style};
use crossterm::event::KeyCode;
use ratatui::{
    DefaultTerminal, Frame, crossterm::event::{self, Event, KeyEventKind}, layout::{self, Constraint, Layout}, style::{Color, Style, Stylize}, widgets::{Block, List, ListItem, ListState, Paragraph, Widget, Wrap}
};

mod  commands;

#[derive(Debug, Default)]
struct AppState {
    items:Vec<TodoItem>,
    list_state: ListState,
}

#[derive(Debug, Default)]
struct TodoItem { 
    is_done: bool,
    selectable: bool,
    tag: String,
    description: String,
}

fn openmainmenu(app_state: &mut AppState) {
    app_state.items.clear();

    app_state.items.push(TodoItem {
          is_done: false,
          selectable: true,
          tag: String::from("run"),
          description: String::from("Run Installer"), 
        });
    app_state.items.push(TodoItem {
          is_done: false,
          selectable: true,
          tag: String::from("viewstatus"),
          description: String::from("View Status"), 
        });
    app_state.items.push(TodoItem {
          is_done: false,
          selectable: true,
          tag: String::from("help"),
          description: String::from("Help"), 
        });
    app_state.items.push(TodoItem {
          is_done: false,
          selectable: true,
          tag: String::from("exitmain"),
          description: String::from("Exit"), 
        });

    app_state.list_state.select(Some(0));
}

fn main() -> Result<()> {
    let mut state = AppState::default();
    openmainmenu(&mut state);
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal,&mut state);

    ratatui::restore();

    if result? {
        commands::runinstallstart();
    }

    Ok(())
}

fn selectdisk(app_state: &mut AppState) {
    app_state.items.clear();

    let output = Command::new("lsblk")
        .arg("-l")
        .arg("-a")
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut numi = 0;

    for i in stdout.lines() {
        numi += 1;
        if numi == 1 {
            app_state.items.push(TodoItem {
            is_done: false,
            selectable: true,
            tag: String::from("lsbl") + &numi.to_string(),
            description: i.to_string(), 
        });
        } else {
            app_state.items.push(TodoItem {
            is_done: false,
            selectable: true,
            tag: String::from("lsblk") + &numi.to_string(),
            description: i.to_string(), 
        });
        }
    }

    app_state.items.push(TodoItem {
        is_done: false,
        selectable: true,
        tag: String::from("exitlsblk"),
        description: String::from("Exit"), 
    });
}

fn selecteddisk(app_state: &mut AppState, num: &mut String) {
    app_state.items.clear();
    app_state.list_state.select(Some(1));
    *app_state.list_state.offset_mut() = 0;

    let output = Command::new("lsblk")
        .arg("-l")
        .arg("-a")
        .arg("-n")
        .arg("-o")
        .arg("NAME")
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut numi = 1;

    for i in stdout.lines() {
        numi += 1;
        if &mut numi.to_string() == num {
            app_state.items.push(TodoItem {
                is_done: false,
                selectable: false,
                tag: String::from("lsblkselectedlabel"),
                description: format!("Selected disk:  {i}"), 
            });
        }
    }

    app_state.items.push(TodoItem {
        is_done: false,
        selectable: true,
        tag: String::from("exitselectedlsblk"),
        description: String::from(
            "Abort"
        ),
    });
}

fn showhelp(app_state: &mut AppState) {
    app_state.items.clear();

    app_state.items.push(TodoItem {
        is_done: false,
        selectable: false,
        tag: String::from("longhelp"),
        description: String::from(
            "Get help from the link below!"
        ),
    });

    app_state.items.push(TodoItem {
          is_done: false,
          selectable: false,
          tag: String::from("githublink"),
          description: String::from("https://github.com/unseasonedchicn/KiwiOS"), 
        });

    app_state.items.push(TodoItem {
          is_done: false,
          selectable: true,
          tag: String::from("exithelp"),
          description: String::from("Back"), 
        });

    app_state.list_state.select(Some(2));
}

fn runinstall(app_state: &mut AppState) {
    app_state.items.clear();

    app_state.items.push(TodoItem {
        is_done: false,
        selectable: false,
        tag: String::from("runinstalllabel"),
        description: String::from(
            "Run Install?"
        ),
    });
    app_state.items.push(TodoItem {
        is_done: false,
        selectable: false,
        tag: String::from("warning"),
        description: String::from(
            "WARNING!!! The install may take hours!!"
        )
    });
    app_state.items.push(TodoItem {
        is_done: false,
        selectable: true,
        tag: String::from("noinstall"),
        description: String::from(
            "No"
        ),
    });
    app_state.items.push(TodoItem {
        is_done: false,
        selectable: true,
        tag: String::from("yesinstall"),
        description: String::from(
            "Yes"
        ),
    });
    
    app_state.list_state.select(Some(2));
}

fn selectnext(app_state: &mut AppState) {
    if let Some(index) = app_state.list_state.selected() {
        app_state.list_state.select(Some(index + 1));   
    }
}

fn selectprev(app_state: &mut AppState) {
    if let Some(index) = app_state.list_state.selected() {
        if index > 0 {
            if app_state.items[index - 1].selectable == true {
                app_state.list_state.select(Some(index - 1));   
            }
        }
    }
}


fn run(mut terminal: DefaultTerminal, app_state: &mut AppState) -> Result<bool> {
    loop {
        //rendering
        terminal.draw(|f| render(f, app_state))?;
        //input handling
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                ratatui::crossterm::event::KeyCode::Down => {
                    selectnext(app_state);
                }
                ratatui::crossterm::event::KeyCode::Up => {
                    selectprev(app_state);
                }
                ratatui::crossterm::event::KeyCode::Enter => {
                    if let Some(index) = app_state.list_state.selected() {
                        let mut lsblk = String::from(app_state.items[index].tag.as_str());
                        match app_state.items[index].tag.as_str() {
                            "help" => showhelp(app_state),
                            "exitmain" => return Ok(false),
                            "exithelp" => openmainmenu(app_state),
                            "noinstall" => openmainmenu(app_state),
                            "exitlsblk" => openmainmenu(app_state),
                            "run" => selectdisk(app_state),
                            "yesinstall" => return Ok(true),
                            "exitselectedlsblk" => openmainmenu(app_state),
                            _ if lsblk.starts_with("lsblk") => {
                                lsblk.retain(|c| !c.is_alphabetic());
                                selecteddisk(app_state, &mut lsblk);
                            }
                            _ => {}
                        }
 
                    }
                }
                _ => {}
            }
            }
        }

    }
    Ok(false)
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
        .map(|x| {
            let item = ListItem::from(x.description.clone());

            if x.tag == "warning" {
                item.style(Style::default().fg(Color::Yellow))
            } else if x.selectable == false {
                item.style(Style::default().fg(Color::Rgb(4, 41, 3)))
            } else {
                item
            }
        })
    )
    .highlight_style(Style::default().fg(Color::White))
    .highlight_symbol(">> ");

    frame.render_stateful_widget(list, inner_area, &mut app_state.list_state);

    Paragraph::new("| KIWI OS INSTALLER |")
    .render(border_area, frame.buffer_mut());
}