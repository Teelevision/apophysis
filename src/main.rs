use rand::prelude::*;

fn main() {
    let mut pixels: Image = [[false; WIDTH]; HEIGHT];
    let ifs = IFS::new([
        IteratedFn {
            r#fn: [[0.5, 0.0, 0.0], [0.0, 0.5, 0.0]],
            weight: 1.0,
        },
        IteratedFn {
            r#fn: [[0.5, 0.0, 0.5], [0.0, 0.5, 0.0]],
            weight: 1.0,
        },
        IteratedFn {
            r#fn: [[0.5, 0.0, 0.0], [0.0, 0.5, 0.5]],
            weight: 1.0,
        },
    ]);

    let mut rng = rand::rng();

    let mut p: Point = [rng.random_range(-1.0..=1.0), rng.random_range(-1.0..=1.0)];

    // println!("{:?}", p);

    for _ in 0..20 {
        p = calculate_point(p, ifs.random_fn(&mut rng).r#fn);
        // println!("{:?}: {:?}", m, p);
    }

    // // print empty field
    // print!("\x1b[2J\x1b[H");
    // for row in &pixels {
    //     for &px in row {
    //         print!("{}", if px { 'X' } else { ' ' });
    //     }
    //     println!();
    // }

    for _ in 0..100000 {
        p = calculate_point(p, ifs.random_fn(&mut rng).r#fn);
        // println!("{:?}: {:?}", m, p);
        let Some((x, y)) = apply_point_to_pixels(&mut pixels, p) else {
            continue;
        };
        // print!("\x1b[{};{}HX", x + 1, y + 1);
        // io::stdout().flush().unwrap();
        // thread::sleep(Duration::from_micros(100));
    }

    // print fractal
    for x in (0..pixels.len()).step_by(4) {
        for y in (0..pixels[0].len()).step_by(2) {
            let mut c = 0x2800;
            for b in 0..8 {
                let (xi, yi) = match b {
                    0 => (x, y),
                    1 => (x + 1, y),
                    2 => (x + 2, y),
                    3 => (x, y + 1),
                    4 => (x + 1, y + 1),
                    5 => (x + 2, y + 1),
                    6 => (x + 3, y),
                    7 => (x + 3, y + 1),
                    _ => panic!(),
                };
                if *pixels.get(xi).and_then(|row| row.get(yi)).unwrap_or(&false) {
                    c |= 1 << b;
                }
            }
            print!("{}", std::char::from_u32(c).unwrap_or(' '));
        }
        println!();
    }
}

const DIMENSIONS: usize = 2;
const WIDTH: usize = 120;
const HEIGHT: usize = 120;

type Position = f32; // typically within 0 and |1|

type Point = [Position; DIMENSIONS];

type Matrix = [[Position; 3]; DIMENSIONS];

struct IteratedFn {
    r#fn: Matrix,
    weight: f32,
}

struct IFS {
    fns: [IteratedFn; 3],
    weight: f32,
}

impl IFS {
    fn new(fns: [IteratedFn; 3]) -> IFS {
        IFS {
            weight: fns.iter().fold(0f32, |acc, e| acc + e.weight),
            fns: fns,
        }
    }

    fn random_fn(&self, rng: &mut ThreadRng) -> &IteratedFn {
        let mut w = rng.random_range(0f32..self.weight);
        for r#fn in &self.fns {
            if w < r#fn.weight {
                return r#fn;
            } else {
                w -= r#fn.weight;
            }
        }
        &self.fns[2]
    }
}

type Image = [[bool; WIDTH]; HEIGHT];

fn calculate_point(p: Point, m: Matrix) -> Point {
    let [x, y] = p;
    let mut result: Point = [0.0; DIMENSIONS];
    for i in 0..DIMENSIONS {
        let [a, b, c] = m[i];
        result[i] = a * x + b * y + c
    }
    result
}

fn apply_point_to_pixels(pixels: &mut Image, p: Point) -> Option<(usize, usize)> {
    let [mut x, mut y] = p;
    let (scale_x, scale_y) = (pixels.len() as f32, pixels[0].len() as f32);
    x = (x * scale_x - 0.5).round();
    y = (y * scale_y - 0.5).round();
    if 0.0 <= x && x < pixels.len() as f32 && 0.0 <= y && y < pixels[0].len() as f32 {
        pixels[x as usize][y as usize] = true;
        Some((x as usize, y as usize))
    } else {
        None
    }
}
