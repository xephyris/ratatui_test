use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{LeaveAlternateScreen, disable_raw_mode};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, Borders, Clear, Wrap };
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};
use tracing::info;
use std::cmp::max;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use ratatui::{Frame, text::{Span}, style::{Color, Style}};

pub struct Logger {
    buffer: Arc<Mutex<Vec<String>>>,
    scroll_offset: u32,
    max_log_disp_len: u32,
    scroll: AtomicBool,
}

impl Logger {
    pub async fn new() -> Self {
        let log_file = "test.log".to_string();
        info!("Log file name {}", &log_file);
        let log_disp_length = 200;
        let logger = Logger {
            buffer: Arc::new(Mutex::new(Vec::new())),
            max_log_disp_len: log_disp_length,
            scroll_offset: 0,
            scroll: AtomicBool::new(false),
        };
        let buf_clone = logger.buffer.clone();
        tokio::spawn(async move {
            tail_log_file(log_file, buf_clone, log_disp_length).await;
        });
        logger
    }

    pub fn render_log_win(&self, f: &mut Frame<'_>) {

        use ratatui::widgets::Paragraph;
        let buf = self.buffer.lock().unwrap();
    
        let lines: Vec<Line> = {
            buf.iter().map(|line| highlight_log_line(line)).collect()
        //     buf.iter().map(|line| Line::raw(line)).collect()
        };
        let buf_len = lines.len() as u32;
        let row_num = format!("{}/{}", self.max_log_disp_len.min(buf_len) - self.scroll_offset, self.max_log_disp_len.min(buf_len));
        let paragraph = Paragraph::new(Text::from(lines)).wrap(Wrap {trim: false}).block(Block::default().title(format!("Log: {}", row_num)).borders(Borders::ALL)).scroll(((buf_len.min(self.max_log_disp_len) - self.scroll_offset) as u16, 0));
        f.render_widget(Clear, f.area());
        f.render_widget(paragraph, f.area());

        
    }

    pub async fn handle_keycode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => {
                if key.modifiers.contains(KeyModifiers::CONTROL) && c == 'c' {
                    disable_raw_mode().unwrap();              
                    execute!(std::io::stdout(), LeaveAlternateScreen).unwrap();
                    println!("👋 Ctrl+C received. Exiting...");
                    std::process::exit(0);
                }
            }
            KeyCode::Esc => {
                let currently_scrolling = self.scroll.load(Ordering::Relaxed);
                self.scroll.store(!currently_scrolling, Ordering::Relaxed);
            }
            KeyCode::Up => {
                if self.scroll.load(Ordering::Relaxed) {
                    self.scroll_offset = self.max_log_disp_len.min(self.buffer.lock().unwrap().len() as u32).min(self.scroll_offset + 1);
                }
            }
            KeyCode::Down => {
                if self.scroll.load(Ordering::Relaxed) && self.scroll_offset > 0{
                    self.scroll_offset -= 1;
                }
            }
            _ => {}
        }
    }



}

pub async fn tail_log_file(path: String, buffer: Arc<Mutex<Vec<String>>>, max_len: u32) {
    let file = File::open(path).await.expect("Failed to open log file");
    let reader = BufReader::new(file);
    let mut lines = reader.lines();

    while let Ok(Some(line)) = lines.next_line().await {
        let mut buf = buffer.lock().unwrap();
        buf.push(line);
        let len = buf.len();
        if len > max_len as usize {
            buf.drain(0..len - max_len as usize);
        }
    }
}

fn highlight_log_line(line: &str) -> Line {
    let mut spans = Vec::new();
    let mut remaining = line;

    while let Some((prefix, keyword, suffix)) = find_log_keyword(remaining) {
        spans.push(Span::raw(prefix));
        spans.push(Span::styled(
            keyword,
            Style::default().fg(match keyword {
                "ERROR" => Color::Red,
                "WARN" => Color::Yellow,
                "INFO" => Color::Green,
                "DEBUG" => Color::Blue,
                _ => Color::White,
            }),
        ));
        remaining = suffix;
    }

    spans.push(Span::raw(remaining));
    Line::from(spans)
}

fn find_log_keyword(line: &str) -> Option<(&str, &str, &str)> {
    for keyword in ["ERROR", "WARN", "INFO", "DEBUG"] {
        if let Some(index) = line.find(keyword) {
            let prefix = &line[..index];
            let suffix = &line[index + keyword.len()..];
            return Some((prefix, keyword, suffix));
        }
    }
    None
}
