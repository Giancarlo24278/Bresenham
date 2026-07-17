//Prueba 2 DDA
use raylib::prelude::*;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn plot(framebuffer: &mut Vec<Color>, x: i32, y: i32) {
    if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
        framebuffer[y as usize * WIDTH + x as usize] = Color::RED;
    }
}

fn dda(
    framebuffer: &mut Vec<Color>,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
) {
    // dx = x1 - x0
    let dx = x1 - x0;

    // dy = y1 - y0
    let dy = y1 - y0;

    // steps = max(abs(dx), abs(dy))
    let steps = dx.abs().max(dy.abs());

    // x_increment = dx / steps
    let x_increment = dx as f32 / steps as f32;

    // y_increment = dy / steps
    let y_increment = dy as f32 / steps as f32;

    // x = x0
    let mut x = x0 as f32;

    // y = y0
    let mut y = y0 as f32;

    // for _ in range(steps + 1)
    for _ in 0..=steps {
        plot(framebuffer, x.round() as i32, y.round() as i32);

        x += x_increment;
        y += y_increment;
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Algoritmo DDA")
        .build();

    rl.set_target_fps(60);

    let mut framebuffer = vec![Color::BLACK; WIDTH * HEIGHT];

    while !rl.window_should_close() {
        framebuffer.fill(Color::BLACK);

        dda(&mut framebuffer, 100, 100, 700, 400);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                d.draw_pixel(
                    x as i32,
                    y as i32,
                    framebuffer[y * WIDTH + x],
                );
            }
        }
    }
}