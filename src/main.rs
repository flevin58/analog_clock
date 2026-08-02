

use clock::AnalogClock;
use raylib::prelude::*;

mod clock;

fn main() {
    const WINDOW_WIDTH: i32 = 600;
    const WINDOW_HEIGHT: i32 = 600;
    const CLOCK_SIZE: f32 = 250.0;
    const CLOCK_POS: Vector2 = Vector2 { x: 300.0, y: 300.0 };

    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Analog Clock")
        .vsync()
        .build();

    let mut clock = AnalogClock::init(CLOCK_SIZE, CLOCK_POS);

    while !rl.window_should_close() {
        // 1. Event Handling

        // 2. Updating
        clock.update();

        // 3. Drawing
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::LIGHTBLUE);
        clock.draw(&mut d);
    }
}




