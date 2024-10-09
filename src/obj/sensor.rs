use super::road::*;
use super::vehicle::*;
// use sdl2::pixels::Color;
use sdl2::rect::Rect;

#[derive(Clone)]
pub struct Sensor {
    pub x_offset: i32,
    pub y_offset: i32,
    pub width: i32,
    pub height: i32,
    pub rect: Rect,
}
impl Sensor {
    pub fn new(x: i32, y: i32, from: Start) -> Sensor {
        let (x_offset, y_offset) = match from {
            Start::North => (x, y + V_SIZE as i32),
            Start::South => (x, y - V_SIZE as i32),
            Start::East => (x - V_SIZE as i32, y),
            Start::West => (x + V_SIZE as i32, y),
        };
        let rect = Rect::new(x_offset, y_offset, V_SIZE as u32, V_SIZE as u32);
        Sensor {
            x_offset,
            y_offset,
            width: V_SIZE as i32,
            height: V_SIZE as i32,
            rect,
        }
    }

    pub fn update_sensor(&mut self, x: i32, y: i32, rotate: f64, speed: Speed) {
        self.adjust_size(rotate, speed);
        let (x_offset, y_offset) = match rotate {
            270.0 => (x, y + 2 + V_SIZE as i32), // North
            90.0 => (x, y - 2 - self.height),    // South
            0.0 => (x - self.width - 2, y),      // East
            180.0 => (x + 2 + V_SIZE as i32, y), // West
            _ => (x, y),
        };
        self.x_offset = x_offset;
        self.y_offset = y_offset;
        self.rect.set_x(x_offset);
        self.rect.set_y(y_offset);
    }

    // Uncomment this function to draw the sensor
    // pub fn draw_sensor(&self, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
    //     let src_rect = Rect::new(
    //         self.x_offset,
    //         self.y_offset,
    //         self.width as u32,
    //         self.height as u32,
    //     );
    //     canvas.set_draw_color(Color::RGB(255, 100, 0));
    //     canvas.draw_rect(src_rect).unwrap();
    // }
    
    // Uncomment this function to clear the previous sensor
    // pub fn clear_previous_sensor(
    //     &self,
    //     canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    //     background_texture: &sdl2::render::Texture,
    // ) {
    //     let src_rect = Rect::new(
    //         self.x_offset,
    //         self.y_offset,
    //         self.width as u32,
    //         self.height as u32,
    //     );
    //     canvas.copy(background_texture, src_rect, src_rect).unwrap();
    // }

    pub fn collision_detector(&mut self, other: Rect) -> bool {
        self.rect.has_intersection(other)
    }
    pub fn adjust_size(&mut self, rotate: f64, speed: Speed) {
        let scale_factor = match speed {
            Speed::Fast => 2.0,
            Speed::Normal => 1.5,
            Speed::Slow => 1.0,
            Speed::Stop => 0.2,
        };

        if rotate == 90.0 || rotate == 270.0 {
            self.height = (V_SIZE * scale_factor) as i32;
            self.width = V_SIZE as i32;
        } else {
            self.width = (V_SIZE * scale_factor) as i32;
            self.height = V_SIZE as i32;
        }

        self.rect.set_width(self.width as u32);
        self.rect.set_height(self.height as u32);
    }

    pub fn intersection_area(&self, other: &Rect) -> f32 {
        let x_overlap = (self.x_offset + self.width).min(other.x() + other.width() as i32)
            - self.x_offset.max(other.x());
        let y_overlap = (self.y_offset + self.height).min(other.y() + other.height() as i32)
            - self.y_offset.max(other.y());

        if (x_overlap as f32) > 0.0 && (y_overlap as f32) > 0.0 {
            (x_overlap * y_overlap) as f32
        } else {
            0.0
        }
    }

    pub fn area(&self) -> f32 {
        self.width as f32 * self.height as f32
    }
}
