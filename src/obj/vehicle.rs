use super::road::{self, Intersection, Lane, Start};
// use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Texture;
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};

use super::sensor::Sensor;

pub const V_SIZE: f32 = 35.0;
const SCREEN_SIZE: u32 = 1000;

#[derive(Clone)]
pub struct Vehicle<'a> {
    pub id: String,
    pub speed: Cell<Speed>,
    pub start_time: Instant,
    pub end_time: Option<Instant>,
    pub from: Start,
    pub lane: Lane,
    pub x: i32,
    pub y: i32,
    pub prev_x: i32,
    pub prev_y: i32,
    pub rect: Rect,
    pub texture: &'a Texture<'a>,
    pub sensor: RefCell<Sensor>,
    pub rotate: f64,
    pub crossing: bool,
}

#[derive(Copy, Clone, PartialEq)]
pub enum Speed {
    Stop,
    Slow,
    Normal,
    Fast,
}

impl<'a> Vehicle<'a> {
    pub fn new(id: String, from: Start, lane: Lane, texture: &'a Texture<'a>) -> Vehicle<'a> {
        let (x, y) = match (from, lane) {
            (Start::North, Lane::Left) => (SCREEN_SIZE as i32 / 2 - 55, 0),
            (Start::North, Lane::Straight) => (SCREEN_SIZE as i32 / 2 - 130, 0),
            (Start::North, Lane::Right) => (SCREEN_SIZE as i32 / 2 - 200, 0),
            (Start::South, Lane::Left) => (
                SCREEN_SIZE as i32 / 2 + 55 - V_SIZE as i32,
                SCREEN_SIZE as i32 - V_SIZE as i32,
            ),
            (Start::South, Lane::Straight) => (
                SCREEN_SIZE as i32 / 2 + 130 - V_SIZE as i32,
                SCREEN_SIZE as i32 - V_SIZE as i32,
            ),
            (Start::South, Lane::Right) => (
                SCREEN_SIZE as i32 / 2 + 200 - V_SIZE as i32,
                SCREEN_SIZE as i32 - V_SIZE as i32,
            ),
            (Start::East, Lane::Left) => (
                SCREEN_SIZE as i32 - V_SIZE as i32,
                SCREEN_SIZE as i32 / 2 - 55,
            ),
            (Start::East, Lane::Straight) => (
                SCREEN_SIZE as i32 - V_SIZE as i32,
                SCREEN_SIZE as i32 / 2 - 130,
            ),
            (Start::East, Lane::Right) => (
                SCREEN_SIZE as i32 - V_SIZE as i32,
                SCREEN_SIZE as i32 / 2 - 200,
            ),
            (Start::West, Lane::Left) => (0, SCREEN_SIZE as i32 / 2 + 55 - V_SIZE as i32),
            (Start::West, Lane::Straight) => (0, SCREEN_SIZE as i32 / 2 + 130 - V_SIZE as i32),
            (Start::West, Lane::Right) => (0, SCREEN_SIZE as i32 / 2 + 200 - V_SIZE as i32),
        };

        let speed = Cell::new(Speed::Normal);
        let sensor = RefCell::new(Sensor::new(x, y, from));

        Vehicle {
            id,
            speed,
            start_time: Instant::now(),
            end_time: None,
            from,
            lane,
            x,
            y,
            prev_x: 0,
            prev_y: 0,
            rect: Rect::new(x, y, V_SIZE as u32, V_SIZE as u32),
            texture,
            sensor,
            rotate: match from {
                Start::North => 270.0,
                Start::South => 90.0,
                Start::East => 0.0,
                Start::West => 180.0,
            },
            crossing: false,
        }
    }

    pub fn update_position(&mut self, intersection: &Intersection) {
        self.prev_x = self.x;
        self.prev_y = self.y;

        let current_speed = match self.speed.get() {
            Speed::Stop => 0,
            Speed::Slow => 1,
            Speed::Normal => 3, // or 5
            Speed::Fast => 5, // or 8
        };

        if self.rect.has_intersection(intersection.shape) {
            if !self.crossing && self.lane != Lane::Right {
                self.slow_down();
            }
            self.crossing = true;
        } else {
            self.crossing = false;
            self.speed_up();
        }

        if self.is_in_turn_zone(intersection) {
            self.rotate_vehicle();
            match (self.from, &self.lane) {
                (Start::North, Lane::Left) => self.x += current_speed,
                (Start::North, Lane::Straight) => self.y += current_speed,
                (Start::North, Lane::Right) => self.x -= current_speed,
                (Start::South, Lane::Left) => self.x -= current_speed,
                (Start::South, Lane::Straight) => self.y -= current_speed,
                (Start::South, Lane::Right) => self.x += current_speed,
                (Start::East, Lane::Left) => self.y += current_speed,
                (Start::East, Lane::Straight) => self.x -= current_speed,
                (Start::East, Lane::Right) => self.y -= current_speed,
                (Start::West, Lane::Left) => self.y -= current_speed,
                (Start::West, Lane::Straight) => self.x += current_speed,
                (Start::West, Lane::Right) => self.y += current_speed,
            }
        } else {
            match self.from {
                Start::North => self.y += current_speed,
                Start::South => self.y -= current_speed,
                Start::East => self.x -= current_speed,
                Start::West => self.x += current_speed,
            }
        }

        self.rect.set_x(self.x);
        self.rect.set_y(self.y);
        self.sensor
            .borrow_mut()
            .update_sensor(self.x, self.y, self.rotate, self.speed.get());
    }

    pub fn clear_previous(
        &self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        background_texture: &Texture,
    ) {
        let prev_rect = Rect::new(self.prev_x, self.prev_y, V_SIZE as u32, V_SIZE as u32);

        canvas
            .copy(background_texture, prev_rect, prev_rect)
            .unwrap();
    }

    pub fn draw(&mut self, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
        let original_width = 225.0;
        let original_height = 120.0;

        let scale_x = V_SIZE / original_width as f32;
        let scale_y = V_SIZE / original_height as f32;

        let src_rect = Rect::new(0, 0, original_width as u32, original_height as u32);
        let dest_rect = Rect::new(
            self.x,
            self.y,
            (original_width * scale_x) as u32,
            (original_height * scale_y) as u32,
        );

        // Uncomment this line to draw the vehicle's hit box
        // canvas.set_draw_color(Color::RGB(0, 200, 0));
        // canvas.draw_rect(dest_rect).unwrap();

        canvas
            .copy_ex(
                self.texture,
                src_rect,
                dest_rect,
                self.rotate,
                None,
                false,
                false,
            )
            .unwrap();

        // self.sensor.borrow().draw_sensor(canvas); // Uncomment this line to draw the sensor
    }

    pub fn slow_down(&self) {
        match self.speed.get() {
            Speed::Fast => self.speed.set(Speed::Normal),
            Speed::Normal => self.speed.set(Speed::Slow),
            Speed::Slow => self.speed.set(Speed::Stop),
            Speed::Stop => {}
        }
    }

    pub fn speed_up(&self) {
        match self.speed.get() {
            Speed::Stop => self.speed.set(Speed::Slow),
            Speed::Slow => self.speed.set(Speed::Normal),
            Speed::Normal => {
                if !self.crossing {
                    self.speed.set(Speed::Fast)
                } else {
                    self.speed.set(Speed::Normal)
                }
            }
            Speed::Fast => {}
        }
    }

    pub fn is_out_of_bounds(&self) -> bool {
        match self.from {
            Start::North => {
                self.y >= SCREEN_SIZE as i32
                    || (self.x + V_SIZE as i32) <= 0
                    || self.x >= SCREEN_SIZE as i32
            }
            Start::South => {
                (self.y + V_SIZE as i32) <= 0
                    || (self.x + V_SIZE as i32) <= 0
                    || self.x >= SCREEN_SIZE as i32
            }
            Start::East => {
                (self.x + V_SIZE as i32) <= 0
                    || (self.y + V_SIZE as i32) <= 0
                    || self.y >= SCREEN_SIZE as i32
            }
            Start::West => {
                self.x >= SCREEN_SIZE as i32
                    || (self.y + V_SIZE as i32) <= 0
                    || self.y >= SCREEN_SIZE as i32
            }
        }
    }

    fn is_in_turn_zone(&self, intersection: &road::Intersection) -> bool {
        const TURN_RIGHT: i32 = -35;
        const TURN_LEFT_N_W: i32 = 185;
        const TURN_LEFT_S_E: i32 = 150;

        let i_x = intersection.x;
        let i_y = intersection.y;
        let i_w = intersection.width as i32;
        let i_h = intersection.height as i32;

        match (self.from, &self.lane) {
            (road::Start::North, Lane::Right) => self.y >= i_y + TURN_RIGHT,
            (road::Start::North, Lane::Straight) => self.y >= i_y + i_h,
            (road::Start::North, Lane::Left) => self.y >= i_y + TURN_LEFT_N_W,
            (road::Start::South, Lane::Right) => self.y + V_SIZE as i32 <= i_y + i_h - TURN_RIGHT,
            (road::Start::South, Lane::Straight) => self.y + V_SIZE as i32 <= i_y + i_h,
            (road::Start::South, Lane::Left) => self.y + V_SIZE as i32 <= i_y + TURN_LEFT_S_E,
            (road::Start::West, Lane::Right) => self.x >= i_x + TURN_RIGHT,
            (road::Start::West, Lane::Straight) => self.x >= i_x + i_w,
            (road::Start::West, Lane::Left) => self.x >= i_x + TURN_LEFT_N_W,
            (road::Start::East, Lane::Right) => self.x + V_SIZE as i32 <= i_x + i_w - TURN_RIGHT,
            (road::Start::East, Lane::Straight) => self.x + V_SIZE as i32 <= i_x + i_w,
            (road::Start::East, Lane::Left) => self.x + V_SIZE as i32 <= i_x + TURN_LEFT_S_E,
        }
    }

    fn rotate_vehicle(&mut self) {
        self.rotate = match (&self.from, &self.lane) {
            (Start::North, Lane::Left) => 180.0,
            (Start::North, Lane::Straight) => 270.0,
            (Start::North, Lane::Right) => 0.0,
            (Start::South, Lane::Left) => 0.0,
            (Start::South, Lane::Straight) => 90.0,
            (Start::South, Lane::Right) => 180.0,
            (Start::East, Lane::Left) => 270.0,
            (Start::East, Lane::Straight) => 0.0,
            (Start::East, Lane::Right) => 90.0,
            (Start::West, Lane::Left) => 90.0,
            (Start::West, Lane::Straight) => 180.0,
            (Start::West, Lane::Right) => 270.0,
        };
    }

    pub fn predict_position(&self, time: f32) -> (i32, i32) {
        let speed = match self.speed.get() {
            Speed::Stop => 0,
            Speed::Slow => 1,
            Speed::Normal => 2,
            Speed::Fast => 3,
        };

        let distance = speed as f32 * time;
        let (dx, dy) = match (&self.from, &self.lane) {
            (Start::North, Lane::Left) => (0, distance as i32),
            (Start::North, Lane::Straight) => (distance as i32, 0),
            (Start::North, Lane::Right) => (0, -distance as i32),
            (Start::South, Lane::Left) => (0, -distance as i32),
            (Start::South, Lane::Straight) => (-distance as i32, 0),
            (Start::South, Lane::Right) => (0, distance as i32),
            (Start::East, Lane::Left) => (-distance as i32, 0),
            (Start::East, Lane::Straight) => (0, distance as i32),
            (Start::East, Lane::Right) => (distance as i32, 0),
            (Start::West, Lane::Left) => (distance as i32, 0),
            (Start::West, Lane::Straight) => (0, -distance as i32),
            (Start::West, Lane::Right) => (-distance as i32, 0),
        };

        (self.x + dx, self.y + dy)
    }
}
