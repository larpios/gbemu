use std::{
    io::Read,
    time::{Duration, Instant},
};

use gb_core::{
    cpu::Cpu,
    utils::{SCREEN_HEIGHT, SCREEN_WIDTH},
};
use sdl3::{event::Event, keyboard::Keycode};

const SCALE: u32 = 6;
const WINDOW_WIDTH: u32 = (SCREEN_WIDTH as u32) * SCALE;
const WINDOW_HEIGHT: u32 = (SCREEN_HEIGHT as u32) * SCALE;

const FPS: f64 = 59.73;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 1 {
        eprintln!("Please specify a ROM path: cargo run path/to/game");
        return;
    }

    let mut gb = Cpu::new();
    let filename = &args[1];
    let rom = load_rom(filename);
    gb.load_rom(&rom);

    let sdl_context = sdl3::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    let window = video_subsystem
        .window("My Game Boy Emulator", WINDOW_WIDTH, WINDOW_HEIGHT)
        .position_centered()
        .opengl()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas();
    canvas.clear();
    canvas.present();

    let mut events = sdl_context.event_pump().unwrap();
    let frame_delay = Duration::from_secs_f64(1.0 / FPS);
    let mut next_frame = Instant::now();
    'gameloop: loop {
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    break 'gameloop;
                }
                _ => {}
            }
        }

        let now = Instant::now();
        next_frame += frame_delay;
        if now < next_frame {
            std::thread::sleep(next_frame - now);
        } else {
            next_frame = now;
        }
    }
}

fn load_rom(path: &str) -> Vec<u8> {
    let mut buffer: Vec<u8> = vec![];

    let mut f = std::fs::File::open(path).expect("Error opening ROM file");
    f.read_to_end(&mut buffer).expect("Error loading ROM");
    buffer
}
