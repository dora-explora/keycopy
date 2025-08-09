use crossterm::event::{self, Event::Key, KeyCode, KeyEvent};
use ratatui::{    
    buffer::Buffer, layout::{Alignment, Rect}, style::Style, text::{Line, Span, Text}, widgets::{Block, BorderType::Rounded, Paragraph, Widget}, DefaultTerminal, Frame
};

use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

const FULL_BLOCK_CHARS: [char; 4] = [' ', '▀', '▄', '█',];
const PART_BLOCK_CHARS: [char; 8] = [' ', '▘', '▝', '▀', '▄', '▙', '▟', '█'];

const LEVEL_COUNT: usize = 5;
const LEVELS: [[[bool; 5]; 4]; LEVEL_COUNT] = [
    [
        [true, true, true, true, true],
        [true, true, true, true, true],
           [true, true, true, true, false],
        [true, true, true, true, true],
    ], 
    [
        [true, true, false, false, true],
        [false, true, false, true, false],
           [false, true, false, true, false],
        [false, true, true, true, true],
    ], 
    [
        [true, false, false, false, false],
        [true, false, false, true, false],
           [true, false, true, true, false],
        [true, true, true, false, true],
    ],
    [
        [true, false, true, false, true],
        [false, true, false, true, false],
           [false, true, true, false, false],
        [false, true, false, true, false],
    ], 
    [
        [true, false, false, false, false],
        [false, false, false, true, false],
           [false, true, false, false, false],
        [true, false, false, true, false],
    ],
];

fn pattern_to_text(pattern: [[bool; 5]; 4]) -> Text<'static> {
    let mut spans: Vec<Vec<Span>> = vec![vec![]; 2];
    for y in 0..2 {
        for x in 0..5 {
            let mut index: usize = 0;
            let span: Span;
            if y == 1 {
                let right = pattern[2][x];
                let mut left = false;
                if x > 0 { left = pattern[2][x - 1]; }
                let bottom = pattern[3][x];
                if left { index += 1 }
                if right { index += 2 }
                if bottom { index += 4 }
                span = Span::raw(PART_BLOCK_CHARS[index].to_string());
            } else {
                if pattern[0][x] == true { index += 1 }
                if pattern[1][x] == true { index += 2 }
                span = Span::raw(FULL_BLOCK_CHARS[index].to_string());
            }

            spans[y].push(span);
        }
    }

    let mut lines = vec![];
    for spanline in spans {
        lines.push(Line::from(spanline));
    }

    return Text {
        alignment: Some(Alignment::Center),
        style: Style::new(),
        lines
    };
}

fn send_input_events(sender: Sender<KeyEvent>) {
    loop {
        match event::read().expect("Could not read crossterm events") {
            Key(key_event) => sender.send(key_event).expect("Could not send key event along inputs mpsc channel"),
            _ => {}
        }
    }
}

struct App {
    exit: bool,
    input_receiver: Receiver<KeyEvent>,
    pattern: [[bool; 5]; 4],
    level: usize
}

impl Widget for &App {
    fn render(self, _area: Rect, buf: &mut Buffer) {
        let block = Block::bordered().border_type(Rounded);
        Paragraph::new(pattern_to_text(self.pattern.clone()))
            .centered()
            .block(block)
            .render(Rect {x: 0, y: 0, width: 7, height: 4 as u16}, buf)
    }
}

impl App {
    fn new(receiver: Receiver<KeyEvent>) -> App {
        return App{
            exit: false,
            input_receiver: receiver,
            pattern: LEVELS[0],
            level: 0
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit = true,
            KeyCode::Char('4') => self.pattern[0][0] ^= true,
            KeyCode::Char('5') => self.pattern[0][1] ^= true,
            KeyCode::Char('6') => self.pattern[0][2] ^= true,
            KeyCode::Char('7') => self.pattern[0][3] ^= true,
            KeyCode::Char('8') => self.pattern[0][4] ^= true,
            KeyCode::Char('r') => self.pattern[1][0] ^= true,
            KeyCode::Char('t') => self.pattern[1][1] ^= true,
            KeyCode::Char('y') => self.pattern[1][2] ^= true,
            KeyCode::Char('u') => self.pattern[1][3] ^= true,
            KeyCode::Char('i') => self.pattern[1][4] ^= true,
            KeyCode::Char('f') => self.pattern[2][0] ^= true,
            KeyCode::Char('g') => self.pattern[2][1] ^= true,
            KeyCode::Char('h') => self.pattern[2][2] ^= true,
            KeyCode::Char('j') => self.pattern[2][3] ^= true,
            KeyCode::Char('c') => self.pattern[3][0] ^= true,
            KeyCode::Char('v') => self.pattern[3][1] ^= true,
            KeyCode::Char('b') => self.pattern[3][2] ^= true,
            KeyCode::Char('n') => self.pattern[3][3] ^= true,
            KeyCode::Char('m') => self.pattern[3][4] ^= true,
            _ => {}
        }
    }

    fn handle_input(&mut self) {
        match self.input_receiver.try_recv() {
            Ok(key_event) => self.handle_key_event(key_event),
            Err(_) => {}
        }
    }

    fn handle_level(&mut self) {
        let mut empty = true;
        for line in &self.pattern {
            for cell in line {
                if *cell == true {
                    empty = false;
                }
            }
        }
        if empty { 
            self.level += 1;
            if self.level == LEVEL_COUNT {
                self.exit = true;
            } else {
                self.pattern = LEVELS[self.level];
            }
        }
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) {
        while !self.exit {            
            terminal.draw(|frame| self.draw(frame)).expect("Could not draw to terminal");
            self.handle_input();
            self.handle_level();
        }
    }
}

fn main() {
    let mut terminal = ratatui::init();
    let (sender, receiver) = channel::<KeyEvent>();
    let mut app = App::new(receiver);
    thread::spawn(move || send_input_events(sender));
    app.run(&mut terminal);
    ratatui::restore();
}
 