//! TUIアプリケーションのエントリーポイントと
//! メインループを提供するモジュール。
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::prelude::*;
use std::io::{self, stdout};
use std::time::Duration;

/// アプリケーションの状態
pub struct App {
    pub time: f64,
    pub should_quit: bool,
}

/// TUIターミナル管理
struct Tui {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl Tui {
    fn new() -> io::Result<Self> {
        let backend = CrosstermBackend::new(stdout());
        let terminal = Terminal::new(backend)?;
        Ok(Self { terminal })
    }

    fn enter(&mut self) -> io::Result<()> {
        crossterm::terminal::enable_raw_mode()?;
        crossterm::execute!(
            self.terminal.backend_mut(),
            crossterm::terminal::EnterAlternateScreen
        )?;
        Ok(())
    }

    fn exit(&mut self) -> io::Result<()> {
        crossterm::execute!(
            self.terminal.backend_mut(),
            crossterm::terminal::LeaveAlternateScreen
        )?;
        crossterm::terminal::disable_raw_mode()?;
        Ok(())
    }
}

/// TUIアプリケーションを実行するメイン関数。
/// 描画ロジックはクロージャとして外部から受け取る。
pub fn run<F>(mut ui_drawer: F) -> io::Result<()>
where
    F: FnMut(&mut App, &mut Frame),
{
    let mut app = App {
        time: 0.0,
        should_quit: false,
    };
    let mut tui = Tui::new()?;
    tui.enter()?;

    while !app.should_quit {
        tui.terminal.draw(|frame| {
            ui_drawer(&mut app, frame);
        })?;

        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    app.should_quit = true;
                }
            }
        }

        app.time += 0.05;
    }

    tui.exit()?;
    Ok(())
}
