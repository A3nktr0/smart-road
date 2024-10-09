use std::time::{Duration, Instant};

use obj::road;
use sdl2::event::Event;
use sdl2::image;
use sdl2::image::{InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;

use obj::stats::Statistics;

mod obj;

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let _image_context = image::init(InitFlag::PNG | InitFlag::JPG)?;
    let ttf_context = sdl2::ttf::init().map_err(|e| e.to_string())?;

    let window = video_subsystem
        .window("Smart Road", 1000, 1000)
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window
        .into_canvas()
        .software()
        .build()
        .map_err(|e| e.to_string())?;

    let texture_creator = canvas.texture_creator();
    let texture = texture_creator.load_texture("assets/intersection.png")?;
    let vehicle_texture = texture_creator.load_texture("assets/car.png")?;

    canvas.copy(&texture, None, None)?;

    let mut stats = Statistics::new();
    let mut road = road::Road::new(1000, 1000);

    // road.intersection.draw(&mut canvas);

    let mut event_pump = sdl_context.event_pump()?;
    let mut last_key_time = Instant::now();
    let key_throttle = Duration::from_millis(500);
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    // stats.display(&mut canvas);
                    break 'running;
                }
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => {
                    if last_key_time.elapsed() >= key_throttle {
                        road.add_vehicle(keycode, &vehicle_texture);
                        stats.update_max_vehicles();
                        last_key_time = Instant::now();
                    }
                }

                _ => {}
            }
        }

        for (_, vehicles) in road.routes.iter_mut() {
            for vehicle in vehicles.iter() {
                stats.update_velocity(vehicle.speed.get());
            }
        }

        road.update(&mut canvas, &texture, &mut stats);

        canvas.present();
        std::thread::sleep(std::time::Duration::from_millis(1000 / 60));
    }


    stats.display(&ttf_context, event_pump);

    Ok(())
}
