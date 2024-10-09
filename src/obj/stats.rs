use std::{time::Duration, u64};

use sdl2::{event::Event, keyboard::Keycode, pixels::Color, rect::Rect, render::TextureQuery};

#[derive(Clone)]
pub struct Statistics {
    pub max_vehicles: usize,
    pub max_velocity: f64,
    pub min_velocity: f64,
    pub max_time: Duration,
    pub min_time: Duration,
    pub collisions: usize,
    pub close_calls: usize,
}

impl Statistics {
    pub fn new() -> Self {
        Statistics {
            max_vehicles: 0,
            max_velocity: 2.0,
            min_velocity: 2.0,
            max_time: Duration::new(0, 0),
            min_time: Duration::new(u64::MAX, 0),
            collisions: 0,
            close_calls: 0,
        }
    }

    pub fn update_max_vehicles(&mut self) {
        self.max_vehicles += 1;
    }

    pub fn update_velocity(&mut self, speed: super::vehicle::Speed) {
        let velocity = match speed {
            super::vehicle::Speed::Stop => 0.0,
            super::vehicle::Speed::Slow => 1.0,
            super::vehicle::Speed::Normal => 3.0,
            super::vehicle::Speed::Fast => 5.0,
        };

        if velocity > self.max_velocity {
            self.max_velocity = velocity;
        }
        if velocity < self.min_velocity {
            self.min_velocity = velocity;
        }
    }

    pub fn update_time(&mut self, time: Duration) {
        if time > self.max_time {
            self.max_time = time;
        }
        if time < self.min_time || self.max_vehicles == 1 {
            self.min_time = time;
        }
    }

    pub fn increment_close_calls(&mut self) {
        self.close_calls += 1;
    }

    pub fn incremment_collision(&mut self) {
        self.close_calls += 1;
    }

    pub fn display(
        &mut self,
        font_context: &sdl2::ttf::Sdl2TtfContext,
        mut event_pump: sdl2::EventPump,
    ) {
        const WIDTH: u32 = 600;
        const HEIGHT: u32 = 400;
        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();

        let window = video_subsystem
            .window("Simulation Statistics", WIDTH, HEIGHT)
            .position_centered()
            .build()
            .unwrap();

        let mut canvas = window.into_canvas().build().unwrap();
        canvas.set_draw_color(Color::RGB(50, 50, 50));
        canvas.clear();
        let font = font_context
            .load_font("assets/Ubuntu-Regular.ttf", 18)
            .unwrap();

        let bold_font = font_context
            .load_font("assets/Ubuntu-Bold.ttf", 28)
            .unwrap();

        let italic_font = font_context
            .load_font("assets/Ubuntu-LightItalic.ttf", 16)
            .unwrap();

        if self.max_vehicles == 0 {
            self.max_velocity = 0.0;
            self.min_velocity = 0.0;
            self.min_time = Duration::new(0, 0);
        }

        let stats_text = vec![
            format!("Statistics"),
            format!("Max vehicles : {}", self.max_vehicles),
            format!("Max velocity : {:.2} pixels/s", self.max_velocity),
            format!("Min velocity : {:.2} pixels/s", self.min_velocity),
            format!("Max time to pass : {:.2} s", self.max_time.as_secs_f64()),
            format!(
                "Min time to pass : {:.2} s",
                if self.min_time > Duration::from_secs(600) {
                    0.0
                } else {
                    self.min_time.as_secs_f64()
                }
            ),
            format!("Collisions : {}", self.collisions),
            format!("Close calls : {}", self.close_calls),
            format!("Press ESC to close"),
        ];

        for (i, stat_text) in stats_text.iter().enumerate() {
            let surface = if i == 0 {
                bold_font
                    .render(&stat_text)
                    .blended(Color::RGB(255, 255, 255))
                    .unwrap()
            } else if i == stats_text.len() - 1 {
                italic_font
                    .render(&stat_text)
                    .blended(Color::RGB(0, 255, 0))
                    .unwrap()
            } else {
                font.render(&stat_text)
                    .blended(Color::RGB(255, 255, 255))
                    .unwrap()
            };

            let texture_creator = canvas.texture_creator();
            let texture = texture_creator
                .create_texture_from_surface(&surface)
                .unwrap();

            let TextureQuery { width, height, .. } = texture.query();

            let x_position = if i == 0 || i == stats_text.len() - 1 {
                (WIDTH as i32 / 2) - (width as i32 / 2)
            } else {
                20
            };

            let target = Rect::new(x_position, (i as i32 * 40) + 20, width, height);

            canvas.copy(&texture, None, target).unwrap();
        }
        canvas.present();

        'stats_window: loop {
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    } => break 'stats_window,
                    _ => {}
                }
            }
        }
    }
}
