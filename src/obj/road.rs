use super::{stats::Statistics, vehicle::Vehicle};
use rand::{rngs::ThreadRng, Rng};
use sdl2::{keyboard::Keycode, rect::Rect};
use std::{collections::HashMap, time::Instant};
use uuid::Uuid;

use Lane::*;
use Start::*;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Lane {
    Left,
    Right,
    Straight,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Start {
    North,
    South,
    East,
    West,
}

pub struct Road<'a> {
    pub routes: HashMap<(Start, Lane), Vec<Vehicle<'a>>>,
    pub intersection: Intersection,
    rng: ThreadRng,
}

pub struct Intersection {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub shape: Rect,
    pub center_shape: Rect,
}

impl<'a> Road<'a> {
    pub fn new(width: u32, height: u32) -> Road<'static> {
        Road {
            routes: HashMap::new(),
            intersection: Intersection {
                x: width as i32 / 3,
                y: height as i32 / 3,
                width: 333,
                height: 333,
                shape: Rect::new(width as i32 / 3, height as i32 / 3, 333, 333),
                center_shape: Rect::new(
                    (width as i32 / 2) - 50,
                    (height as i32 / 2) - 50,
                    100,
                    100,
                ),
            },
            rng: rand::thread_rng(),
        }
    }

    pub fn add_vehicle(&mut self, keycode: Keycode, texture: &'a sdl2::render::Texture) {
        let from = match keycode {
            Keycode::Up => South,
            Keycode::Down => North,
            Keycode::Left => East,
            Keycode::Right => West,
            Keycode::R => match self.rng.gen_range(0..=3) {
                0 => North,
                1 => East,
                2 => West,
                3 => South,
                _ => unreachable!(),
            },
            _ => return,
        };
        let to = match self.rng.gen_range(0..=2) {
            0 => Straight,
            1 => Left,
            2 => Right,
            _ => unreachable!(),
        };

        let id = Uuid::new_v4().to_string();
        let vehicle = Vehicle::new(id, from, to, texture);

        self.routes
            .entry((from, to))
            .or_insert_with(Vec::new)
            .push(vehicle);
    }

    pub fn update(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        texture: &sdl2::render::Texture,
        stats: &mut Statistics,
    ) {
        self.check_collision(stats);

        let vehicles_at_center = self
            .intersection
            .count_vehicles_at_center(&self.routes.values().cloned().flatten().collect::<Vec<_>>());


        for (_, vehicles) in self.routes.iter_mut() {
            for vehicle in vehicles.iter_mut() {
                if vehicles_at_center >= 2 && vehicle.lane == Left && !vehicle.rect.has_intersection(self.intersection.center_shape) {
                    vehicle.slow_down();
                }

                vehicle.clear_previous(canvas, texture);
                // vehicle
                //     .sensor
                //     .borrow()
                //     .clear_previous_sensor(canvas, texture); // Uncomment this line if you want to see the sensor

                vehicle.update_position(&self.intersection);
                vehicle.draw(canvas);
            }
        }
        self.check_collision(stats);

        self.routes.values_mut().for_each(|vehicles| {
            vehicles.retain_mut(|vehicle| {
                if vehicle.is_out_of_bounds() {
                    if vehicle.end_time.is_none() {
                        vehicle.end_time = Some(Instant::now());
                        stats.update_time(vehicle.start_time.elapsed());
                    }
                    false
                } else {
                    true
                }
            });
        });

        // println!(
        //     "Lane count: {}, Vehicle count: {}",
        //     self.routes.len(),
        //     self.routes.values().flatten().count()
        // );
    }

    pub fn check_collision(&mut self, stats: &mut Statistics) {
        let pred_time = 5.0;
        let routes_values = self.routes.values().cloned().collect::<Vec<_>>();
        for vehicles in self.routes.values_mut() {
            for vehicle in vehicles.iter_mut() {
                let mut has_collision = false;
                let mut recoreded_close_calls = false;
                let mut recoreded_collision = false;
                for other_vehicles in routes_values.iter() {
                    for other in other_vehicles {
                        if vehicle.id != other.id {
                            if vehicle.lane == Left
                                && other.from != vehicle.from
                                && self.intersection.center_shape.has_intersection(other.rect)
                                && self
                                    .intersection
                                    .center_shape
                                    .has_intersection(vehicle.rect)
                            {
                                vehicle.slow_down();
                            }

                            let (pred_x, pred_y) = vehicle.predict_position(pred_time);
                            let (other_pred_x, other_pred_y) = other.predict_position(pred_time);

                            let predicted_rect = Rect::new(
                                pred_x,
                                pred_y,
                                vehicle.sensor.borrow().rect.width(),
                                vehicle.sensor.borrow().rect.height(),
                            );
                            let other_predicted_rect = Rect::new(
                                other_pred_x,
                                other_pred_y,
                                other.sensor.borrow().rect.width(),
                                other.sensor.borrow().rect.height(),
                            );

                            let intersection_area =
                                vehicle.sensor.borrow().intersection_area(&other.rect);
                            let sensor_area = vehicle.sensor.borrow().area();
                            let overlap_percentage = (intersection_area / sensor_area) * 100.0;

                            if overlap_percentage > 90.0 && !recoreded_close_calls {
                                recoreded_close_calls = true;
                                // println!("Overlap percentage: {:.2}%", overlap_percentage);
                                stats.increment_close_calls();
                            }

                            if predicted_rect.has_intersection(other_predicted_rect)
                                || vehicle
                                    .sensor
                                    .borrow_mut()
                                    .collision_detector(other_predicted_rect)
                                || vehicle.sensor.borrow_mut().collision_detector(other.rect)
                            {
                                vehicle.slow_down();
                                other.speed_up();
                                has_collision = true;
                            }

                            if vehicle
                                .sensor
                                .borrow_mut()
                                .collision_detector(other.sensor.borrow().rect)
                            {
                                vehicle.slow_down();
                                other.speed_up();
                            }

                            if vehicle.rect.has_intersection(other.rect)  && !recoreded_collision {
                                recoreded_collision = true;
                                stats.incremment_collision();
                                // println!("Crash!");
                            }
                        }
                    }
                }
                if !has_collision {
                    vehicle.speed_up();
                } else {
                    vehicle.slow_down();
                }
            }
        }
    }
}

impl Intersection {
    // pub fn draw(&self, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>) {
    //     canvas.set_draw_color(sdl2::pixels::Color::RGB(255, 255, 255));
    //     canvas.fill_rect(self.shape).unwrap();
    //     canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
    //     canvas.fill_rect(self.center_shape).unwrap();
    // }

    pub fn count_vehicles_at_center(&self, vehicles: &Vec<Vehicle>) -> usize {
        vehicles
            .iter()
            .filter(|vehicle| self.center_shape.has_intersection(vehicle.rect))
            .count()
    }
}
