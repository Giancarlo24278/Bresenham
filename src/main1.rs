//Prueba 1 Ecuacion de la recta 
use raylib::prelude::*;

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

fn plot(framebuffer: &mut Vec<Color>, x: i32, y: i32) {
    if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
        framebuffer[y as usize * WIDTH + x as usize] = Color::WHITE;
    }
}

fn linea_ecuacion(
    framebuffer: &mut Vec<Color>,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
) {
    // m = (y1 - y0) / (x1 - x0)
    let m = (y1 - y0) as f32 / (x1 - x0) as f32;

    // b = y0 - m * x0
    let b = y0 as f32 - m * x0 as f32;

    // for x in range(x0, x1 + 1)
    for x in x0..=x1 {
        // y = m * x + b
        let y = m * x as f32 + b;

        // plot(x, round(y))
        plot(framebuffer, x, y.round() as i32);
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(WIDTH as i32, HEIGHT as i32)
        .title("Algoritmo de la ecuacion de la recta")
        .build();

    rl.set_target_fps(60);

    // Framebuffer
    let mut framebuffer = vec![Color::BLACK; WIDTH * HEIGHT];

    while !rl.window_should_close() {
        // Limpiar framebuffer
        framebuffer.fill(Color::BLACK);

        // Dibujar una línea
        linea_ecuacion(&mut framebuffer, 100, 100, 700, 350);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);

        // Mostrar framebuffer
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