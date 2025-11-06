use std::{io::Error, sync::{Arc, atomic::{AtomicBool, Ordering}}};

use ratatui::{Terminal, crossterm::{event::{self, Event}, execute, terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode}}, prelude::CrosstermBackend};
use ratatui_test::log::Logger;

#[tokio::main]
async fn main() -> Result<(), Error>{
     let mut logger = Logger::new().await;

    let show_ui = Arc::new(AtomicBool::new(true));
    let mut stdout = std::io::stdout();
    enable_raw_mode().unwrap();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.unwrap();
        disable_raw_mode().unwrap();
        execute!(std::io::stdout(), LeaveAlternateScreen).unwrap();
        println!("👋 Ctrl+C received. Exiting...");
        std::process::exit(0);
    });

    let mut run = 0;
    loop {
        run += 1;
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                logger.handle_keycode(key).await;
            }
        }

        if show_ui.load(Ordering::Relaxed) { 
            // let term_clone =  term_buf_clone.clone();
            terminal.draw(|f| {
                logger.render_log_win(f);
            })?;
        }
       
    }
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
