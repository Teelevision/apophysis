use std::{f32::consts::PI, rc::Rc};

use rand::prelude::*;

fn main() {
    let variations: Vec<Variation> = vec![
        Variation::Simple(Rc::new(variation0_linear)),
        Variation::Simple(Rc::new(variation1_sinusoidal)),
        Variation::Simple(Rc::new(variation2_spherical)),
        Variation::Simple(Rc::new(variation3_swirl)),
        Variation::Simple(Rc::new(variation4_horseshoe)),
        Variation::Simple(Rc::new(variation5_polar)),
        Variation::Simple(Rc::new(variation6_handkerchief)),
        Variation::Simple(Rc::new(variation7_heart)),
        Variation::Simple(Rc::new(variation8_disc)),
        Variation::Simple(Rc::new(variation9_spiral)),
        Variation::Simple(Rc::new(variation10_hyperbolic)),
        Variation::Simple(Rc::new(variation11_diamond)),
        Variation::Simple(Rc::new(variation12_ex)),
        variation13_julia(Omega::Zero),
        variation13_julia(Omega::Pi),
        Variation::Simple(Rc::new(variation14_bent)),
        Variation::Dependent(Rc::new(variation15_waves)),
        Variation::Simple(Rc::new(variation16_fisheye)),
        Variation::Dependent(Rc::new(variation17_popcorn)),
        variation24_pdj(1.0, 1.0, 1.0, 1.0),
    ];

    let mut rng = rand::rng();

    let n = rng.random_range(2..9); // 2-9 iterated functions
    let symmetries = [0f32, 0.5, 1.0, rng.random_range(0.01..1.0)];
    let mut fns: Vec<IteratedFn> = vec![];

    for _ in 0..n {
        let n = rng.random_range(1..variations.len().min(4)); // 1-4 variations
        let mut vis = vec![];
        while vis.len() < n {
            let i = rng.random_range(0..variations.len());
            if !vis.contains(&i) {
                vis.push(i);
            }
        }

        fns.push(IteratedFn {
            variations: vis
                .iter()
                .map(|i| BlendedVariation {
                    variation: variations[*i].clone(),
                    blending: 1.0 / n as f32,
                })
                .collect(),
            affine: [
                [
                    symmetries[rng.random_range(0..symmetries.len())],
                    symmetries[rng.random_range(0..symmetries.len())],
                    symmetries[rng.random_range(0..symmetries.len())],
                ],
                [
                    symmetries[rng.random_range(0..symmetries.len())],
                    symmetries[rng.random_range(0..symmetries.len())],
                    symmetries[rng.random_range(0..symmetries.len())],
                ],
            ],
            post: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            weight: rng.random_range(0.01..=1.0),
        });
    }

    let mut pixels: Image = [[false; WIDTH]; HEIGHT];
    let ifs = IFS::new(
        fns,
        IteratedFn {
            variations: vec![],
            affine: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            post: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            weight: 1.0,
        },
    );

    let mut p: Point = [rng.random_range(-1.0..=1.0), rng.random_range(-1.0..=1.0)];

    for _ in 0..20 {
        p = ifs.random_fn(&mut rng).calculate_point(p);
    }

    for _ in 0..20000 {
        p = ifs.random_fn(&mut rng).calculate_point(p);
        p = ifs.fin.calculate_point(p);
        apply_point_to_pixels(&mut pixels, p)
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
                if let Some(row) = pixels.get(xi)
                    && let Some(&true) = row.get(yi)
                {
                    c |= 1 << b;
                }
            }
            print!("{}", std::char::from_u32(c).unwrap_or(' '));
        }
        println!();
    }
}

const WIDTH: usize = 120;
const HEIGHT: usize = 120;

type Point = [f32; 2];

type Transform = [[f32; 3]; 2];

fn point_transformation(t: Transform, p: Point) -> Point {
    let [x, y] = p;
    let [[a, b, c], [d, e, f]] = t;
    [a * x + b * y + c, d * x + e * y + f]
}

#[derive(Clone)]
enum Variation {
    Simple(Rc<dyn Fn(Point) -> Point>),
    Dependent(Rc<dyn Fn(Point, Transform) -> Point>),
}

impl Variation {
    // t are the affine transformation parameters, but here they are only used
    // for variations with are dependent on them. No transformation is performed
    // here.
    fn calculate_point(&self, p: Point, t: Transform) -> Point {
        match self {
            Variation::Simple(f) => f(p),
            Variation::Dependent(f) => f(p, t),
        }
    }
}

fn variation0_linear(p: Point) -> Point {
    p
}

fn variation1_sinusoidal(p: Point) -> Point {
    p.map(|v| v.sin())
}

fn variation2_spherical(p: Point) -> Point {
    p.map(|v| v / sum_of_squares(p))
}

fn variation3_swirl(p: Point) -> Point {
    let [x, y] = p;
    let r2 = sum_of_squares(p);
    let (r2sin, r2cos) = (r2.sin(), r2.cos());
    [x * r2sin - y * r2cos, x * r2cos + y * r2sin]
}

fn variation4_horseshoe(p: Point) -> Point {
    let [x, y] = p;
    let r = euclidean_norm(p);
    [(x - y) * (x + y), 2.0 * x * y].map(|v| v / r)
}

fn variation5_polar(p: Point) -> Point {
    let r = euclidean_norm(p);
    [theta(p) / PI, r - 1.0]
}

fn variation6_handkerchief(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta = theta(p);
    [(theta + r).sin(), (theta - r).cos()].map(|v| v * r)
}

fn variation7_heart(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta = theta(p);
    [(theta * r).sin(), -1.0 * (theta * r).cos()].map(|v| v * r)
}

fn variation8_disc(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta_per_pi = theta(p) / PI;
    [(PI * r).sin(), (PI * r).cos()].map(|v| v * theta_per_pi)
}

fn variation9_spiral(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta = theta(p);
    [theta.cos() + r.sin(), theta.sin() - r.cos()].map(|v| v / r)
}

fn variation10_hyperbolic(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta = theta(p);
    [theta.sin() / r, theta.cos() * r]
}

fn variation11_diamond(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta = theta(p);
    [theta.sin() * r.cos(), theta.cos() * r.sin()]
}

fn variation12_ex(p: Point) -> Point {
    let r = euclidean_norm(p);
    let theta = theta(p);
    let [p0, p1] = [(theta + r).sin(), (theta - r).cos()];
    let [p0_qubed, p1_qubed] = [p0, p1].map(|v| v * v * v);
    [p0_qubed + p1_qubed, p0_qubed - p1_qubed]
}

fn variation13_julia(omega: Omega) -> Variation {
    Variation::Simple(Rc::new(move |p: Point| -> Point {
        let r = euclidean_norm(p);
        let theta = theta(p);
        let p0 = theta / 2.0 + omega.value();
        [p0.cos(), p0.sin()].map(|v| v * r.sqrt())
    }))
}

fn variation14_bent(p: Point) -> Point {
    let [x, y] = p;
    [
        if x < 0.0 { 2.0 * x } else { x },
        if y < 0.0 { y / 2.0 } else { y },
    ]
}

fn variation15_waves(p: Point, m: Transform) -> Point {
    let [x, y] = p;
    let [[_, b, c], [_, e, f]] = m;
    [x + b * (y / c / c).sin(), y + e * (x / f / f).sin()]
}

fn variation16_fisheye(p: Point) -> Point {
    let r = euclidean_norm(p);
    p.map(|v| v * 2.0 / (r - 1.0))
}

fn variation17_popcorn(p: Point, m: Transform) -> Point {
    let [x, y] = p;
    let [[_, _, c], [_, _, f]] = m;
    [x + c * (3.0 * y).tan().sin(), y + f * (3.0 * x).tan().sin()]
}

// Ω is a random variable that is
// either 0 or π. Λ is a random variable that is either -1 or 1. Ψ is a random variable
// uniformally distributed on the interval [0, 1]. The ’trunc’ function returns the
// integer part of a floating-point value

fn variation24_pdj(p1: f32, p2: f32, p3: f32, p4: f32) -> Variation {
    Variation::Simple(Rc::new(move |p: Point| -> Point {
        let [x, y] = p;
        [
            (p1 * y).sin() - (p2 * x).cos(),
            (p3 * x).sin() - (p4 * y).cos(),
        ]
    }))
}

fn sum_of_squares(p: Point) -> f32 {
    p.map(|v| v * v).iter().sum()
}

fn euclidean_norm(p: Point) -> f32 {
    sum_of_squares(p).sqrt()
}

// θ
fn theta(p: Point) -> f32 {
    let [x, y] = p;
    (x / y).atan()
}

fn phi(p: Point) -> f32 {
    let [x, y] = p;
    (y / x).atan()
}

enum Omega {
    Zero,
    Pi,
}

impl Omega {
    fn value(&self) -> f32 {
        match self {
            Omega::Zero => 0.0,
            Omega::Pi => PI,
        }
    }
}

struct BlendedVariation {
    variation: Variation,
    blending: f32,
}

impl BlendedVariation {
    fn calculate_point(&self, p: Point, t: Transform) -> Point {
        self.variation
            .calculate_point(p, t)
            .map(|v| v * self.blending)
    }
}

struct IteratedFn {
    variations: Vec<BlendedVariation>,
    affine: Transform,
    post: Transform,
    weight: f32,
}

impl IteratedFn {
    fn calculate_point(&self, mut p: Point) -> Point {
        p = point_transformation(self.affine, p);
        p = self
            .variations
            .iter()
            .map(|v| v.calculate_point(p, self.affine))
            .reduce(|[x, y], [x2, y2]| [x + x2, y + y2])
            .unwrap_or(p);
        point_transformation(self.post, p)
    }
}

struct IFS {
    fns: Vec<IteratedFn>,
    fin: IteratedFn, // final
    weight: f32,
}

impl IFS {
    fn new(fns: Vec<IteratedFn>, fin: IteratedFn) -> IFS {
        IFS {
            weight: fns.iter().map(|v| v.weight).sum(),
            fns,
            fin,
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
        &self.fns[0]
    }
}

type Image = [[bool; WIDTH]; HEIGHT];

fn apply_point_to_pixels(pixels: &mut Image, p: Point) {
    let [mut x, mut y] = p;
    let (scale_x, scale_y) = (pixels.len() as f32, pixels[0].len() as f32);
    x = (x * scale_x - 0.5).round();
    y = (y * scale_y - 0.5).round();
    if 0.0 <= x && x < pixels.len() as f32 && 0.0 <= y && y < pixels[0].len() as f32 {
        pixels[x as usize][y as usize] = true;
    }
}
