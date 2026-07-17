//Prueba 3 Berssenham
use raylib::prelude::*;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn plot(framebuffer: &mut Vec<Color>, x: i32, y: i32) {
    if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
        framebuffer[y as usize * WIDTH + x as usize] = Color::WHITE;
    }
}

fn bresenham(
    framebuffer: &mut Vec<Color>,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
) {
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();

    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    let mut err = dx - dy;

    loop {
        plot(framebuffer, x0, y0);

        if x0 == x1 && y0 == y1 {
            break;
        }

        let e2 = 2 * err;

        if e2 > -dy {
            err -= dy;
            x0 += sx;
        }

        if e2 < dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Bresenham")
        .build();

    rl.set_target_fps(60);

    let mut framebuffer = vec![Color::BLACK; WIDTH * HEIGHT];

    while !rl.window_should_close() {
        framebuffer.fill(Color::BLACK);

        bresenham(&mut framebuffer, 100, 100, 700, 400);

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