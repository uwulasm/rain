use std::{io::{Write, stdout}, time::Duration};

use crossterm::{cursor::{Hide, MoveTo, Show}, execute, queue, style::{PrintStyledContent, Stylize}, terminal::{self, Clear, enable_raw_mode, size}};
use rand::random_range;

const FPS_SCALE: f32 = 2.0;

struct Raindrop {
    x: f32,
    y: f32,
    speed: f32,
}

impl Raindrop {
    fn new(width: u16) -> Raindrop {
        Raindrop {
            x: random_range(0.0..(width as f32)),
            y: random_range(-20.0..-1.0),
            speed: random_range(6.0..15.0) * FPS_SCALE,
        }
    }

    fn update(&mut self, width: u16, height: u16) {
        self.y += self.speed * (1.0 / 60.0);
        if self.y > height as f32 {
            *self = Raindrop::new(width);
        }
    }

    fn draw(&self) {
        if self.x >= 0.0 && self.y >= -1.0 {
            if self.speed > 8.0 * FPS_SCALE {
                if self.y >= 0.0 {
                    queue!(stdout(), MoveTo(self.x as u16, self.y as u16), PrintStyledContent("│".blue())).unwrap();
                }
                queue!(stdout(), MoveTo(self.x as u16, self.y as u16 + 1), PrintStyledContent("│".blue())).unwrap();
            } else {
                if self.y >= 0.0 {
                    queue!(stdout(), MoveTo(self.x as u16, self.y as u16), PrintStyledContent("|".dark_grey())).unwrap();
                }
            }
        }
    }
}

fn main() {
    let (width, height) = size().unwrap();
    let mut rain = Vec::new();
    for _ in 0..40 {
        rain.push(Raindrop::new(width));
    }
    execute!(stdout(), Hide).unwrap();
    ctrlc::set_handler(|| {
        execute!(stdout(), Show).unwrap();
        std::process::exit(0);
    }).unwrap();
    loop {
        queue!(stdout(), Clear(terminal::ClearType::All)).unwrap();
        for rain in &mut rain {
            rain.update(width, height);
            rain.draw();
        }
        stdout().flush().unwrap();
        std::thread::sleep(Duration::from_millis((16.0 * FPS_SCALE) as u64));
    }
}
