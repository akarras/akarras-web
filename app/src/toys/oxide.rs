//! A falling sand toy where the letters are steel: water rusts them, fire smelts them back.
use leptos::{html::Canvas, prelude::*};
use leptos_use::{
    use_element_visibility, use_media_query, use_preferred_dark, use_raf_fn, UseRafFnCallbackArgs,
};
use web_sys::{
    wasm_bindgen::{Clamped, JsCast},
    CanvasRenderingContext2d, ImageData, PointerEvent,
};

/// Size of one grid cell in css pixels
const CELL_PX: f64 = 4.0;
const STEP_MS: f64 = 1000.0 / 60.0;
/// How long the opening drizzle lasts, in simulation steps
const DRIZZLE_STEPS: u32 = 780;

const NEIGHBOURS: [(i32, i32); 4] = [(0, 1), (-1, 0), (1, 0), (0, -1)];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Kind {
    #[default]
    Empty,
    Steel,
    /// Oxidised steel that is still holding its place
    Rust,
    /// Rust that has crumbled off
    Flake,
    Sand,
    Water,
    Seed,
    Plant,
    Flower,
    Fire,
}

#[derive(Clone, Copy, Default)]
struct Cell {
    kind: Kind,
    /// position between the dark and light end of the material's colour
    shade: u8,
    /// remaining burn time for fire, remaining growth for plants
    life: u8,
    /// the last tick this cell moved on, so nothing moves twice in one step
    moved: u8,
}

struct World {
    w: i32,
    h: i32,
    cells: Vec<Cell>,
    rng: u32,
    tick: u8,
}

impl World {
    fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        let mut world = Self {
            w,
            h,
            cells: vec![Cell::default(); (w * h) as usize],
            rng: 0x9E37_79B9 ^ ((w as u32) << 16) ^ h as u32,
            tick: 0,
        };
        world.forge();
        world
    }

    /// Clears the grid and casts fresh letters
    fn forge(&mut self) {
        self.cells.fill(Cell::default());
        let (w, h) = (self.w as f64, self.h as f64);
        // same fit as the svg placeholder: 90% x 70% of the box, centred
        let scale = (w * 0.9 / BLOCK_W).min(h * 0.7 / BLOCK_H);
        let left = (w - BLOCK_W * scale) / 2.0;
        let top = (h - BLOCK_H * scale) / 2.0;
        let strokes = letter_strokes();
        let solid = |x: i32, y: i32| {
            let px = (x as f64 + 0.5 - left) / scale;
            let py = (y as f64 + 0.5 - top) / scale;
            strokes.iter().any(|s| s.contains(px, py))
        };
        for y in 0..self.h {
            // brushed grain runs along each row
            let mut grain = self.below(60) as i32;
            for x in 0..self.w {
                if self.below(9) == 0 {
                    grain = self.below(60) as i32;
                }
                if solid(x, y) {
                    let edge = if !solid(x, y - 1) {
                        120
                    } else if !solid(x, y + 1) {
                        -60
                    } else {
                        0
                    };
                    let shade = (75 + grain + edge).clamp(0, 255) as u8;
                    self.put(x, y, Kind::Steel, shade, 0);
                }
            }
        }
        // a few seeds on the floor, waiting for rain
        for _ in 0..(self.w / 22).max(3) {
            let x = self.below(self.w as u32) as i32;
            self.spawn(x, self.h - 1, Kind::Seed);
        }
    }

    /// xorshift, uniform enough for sand
    fn below(&mut self, n: u32) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng % n.max(1)
    }

    fn one_in(&mut self, n: u32) -> bool {
        self.below(n) == 0
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    fn kind(&self, x: i32, y: i32) -> Option<Kind> {
        self.index(x, y).map(|i| self.cells[i].kind)
    }

    fn put(&mut self, x: i32, y: i32, kind: Kind, shade: u8, life: u8) {
        let moved = self.tick;
        if let Some(i) = self.index(x, y) {
            self.cells[i] = Cell {
                kind,
                shade,
                life,
                moved,
            };
        }
    }

    fn spawn(&mut self, x: i32, y: i32, kind: Kind) {
        let shade = self.below(256) as u8;
        let life = match kind {
            Kind::Fire => 25 + self.below(45) as u8,
            Kind::Seed => 18 + self.below(34) as u8,
            _ => 0,
        };
        self.put(x, y, kind, shade, life);
    }

    /// Swaps two cells if the destination is something `mover` can move into
    fn try_move(&mut self, from: (i32, i32), to: (i32, i32), sinks: bool) -> bool {
        let (Some(a), Some(b)) = (self.index(from.0, from.1), self.index(to.0, to.1)) else {
            return false;
        };
        let target = self.cells[b].kind;
        if target == Kind::Empty || (sinks && target == Kind::Water) {
            self.cells.swap(a, b);
            self.cells[a].moved = self.tick;
            self.cells[b].moved = self.tick;
            true
        } else {
            false
        }
    }

    fn fall(&mut self, x: i32, y: i32, sinks: bool) -> bool {
        let side = if self.one_in(2) { 1 } else { -1 };
        self.try_move((x, y), (x, y + 1), sinks)
            || self.try_move((x, y), (x + side, y + 1), sinks)
            || self.try_move((x, y), (x - side, y + 1), sinks)
    }

    fn step(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        for y in (0..self.h).rev() {
            let rightwards = self.one_in(2);
            for i in 0..self.w {
                let x = if rightwards { i } else { self.w - 1 - i };
                let cell = self.cells[(y * self.w + x) as usize];
                if cell.moved == self.tick {
                    continue;
                }
                match cell.kind {
                    Kind::Empty | Kind::Steel | Kind::Rust | Kind::Flower => {}
                    Kind::Sand | Kind::Flake => {
                        self.fall(x, y, true);
                    }
                    Kind::Seed => self.step_seed(x, y, cell),
                    Kind::Plant => self.step_plant(x, y, cell),
                    Kind::Water => self.step_water(x, y),
                    Kind::Fire => self.step_fire(x, y, cell),
                }
            }
        }
    }

    fn step_seed(&mut self, x: i32, y: i32, cell: Cell) {
        if self.fall(x, y, true) {
            return;
        }
        for (dx, dy) in NEIGHBOURS {
            if self.kind(x + dx, y + dy) == Some(Kind::Water) && self.one_in(12) {
                self.put(x + dx, y + dy, Kind::Empty, 0, 0);
                self.put(x, y, Kind::Plant, cell.shade, cell.life);
                return;
            }
        }
    }

    fn step_plant(&mut self, x: i32, y: i32, cell: Cell) {
        if cell.life == 0 || !self.one_in(5) {
            return;
        }
        let dx = self.below(3) as i32 - 1;
        if !matches!(self.kind(x + dx, y - 1), Some(Kind::Empty | Kind::Water)) {
            return;
        }
        let shade = self.below(256) as u8;
        self.put(x + dx, y - 1, Kind::Plant, shade, cell.life - 1);
        // most cells hand their growth on, a few keep some and branch
        let kept = if self.one_in(12) { cell.life / 2 } else { 0 };
        self.put(x, y, Kind::Plant, cell.shade, kept);
        if cell.life == 1 {
            for (dx2, dy2) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (fx, fy) = (x + dx + dx2, y - 1 + dy2);
                if matches!(
                    self.kind(fx, fy),
                    Some(Kind::Empty | Kind::Water | Kind::Plant)
                ) {
                    let shade = if (dx2, dy2) == (0, 0) { 255 } else { 60 };
                    self.put(fx, fy, Kind::Flower, shade, 0);
                }
            }
        }
    }

    fn step_water(&mut self, x: i32, y: i32) {
        for (dx, dy) in NEIGHBOURS {
            let (nx, ny) = (x + dx, y + dy);
            match self.kind(nx, ny) {
                Some(Kind::Steel) if self.one_in(70) => {
                    self.spawn(nx, ny, Kind::Rust);
                    // oxidising uses the water up, so a drizzle can't eat the whole sign
                    if self.one_in(4) {
                        self.put(x, y, Kind::Empty, 0, 0);
                        return;
                    }
                }
                Some(Kind::Rust) if self.one_in(420) => self.spawn(nx, ny, Kind::Flake),
                _ => {}
            }
        }
        if self.fall(x, y, false) {
            return;
        }
        let dir = if self.one_in(2) { 1 } else { -1 };
        let mut at = x;
        for _ in 0..4 {
            if !self.try_move((at, y), (at + dir, y), false) {
                break;
            }
            at += dir;
        }
    }

    fn step_fire(&mut self, x: i32, y: i32, cell: Cell) {
        if cell.life == 0 {
            self.put(x, y, Kind::Empty, 0, 0);
            return;
        }
        for (dx, dy) in NEIGHBOURS {
            let (nx, ny) = (x + dx, y + dy);
            match self.kind(nx, ny) {
                Some(Kind::Plant | Kind::Flower | Kind::Seed) if self.one_in(5) => {
                    self.spawn(nx, ny, Kind::Fire)
                }
                Some(Kind::Rust | Kind::Flake) if self.one_in(8) => {
                    let shade = 75 + self.below(60) as u8;
                    self.put(nx, ny, Kind::Steel, shade, 0);
                }
                Some(Kind::Water) => {
                    if self.one_in(3) {
                        self.put(nx, ny, Kind::Empty, 0, 0);
                    }
                    self.put(x, y, Kind::Empty, 0, 0);
                    return;
                }
                _ => {}
            }
        }
        if let Some(i) = self.index(x, y) {
            self.cells[i].life = cell.life - 1;
        }
        let dx = self.below(3) as i32 - 1;
        self.try_move((x, y), (x + dx, y - 1), false);
    }

    /// Drops a blob of material, leaving anything solid alone
    fn pour(&mut self, cx: i32, cy: i32, kind: Kind) {
        let r = if kind == Kind::Steel { 2 } else { 4 };
        for y in -r..=r {
            for x in -r..=r {
                if x * x + y * y > r * r + 1 {
                    continue;
                }
                let skip = match kind {
                    Kind::Steel => false,
                    Kind::Seed => !self.one_in(24),
                    _ => !self.one_in(3),
                };
                let free = match self.kind(cx + x, cy + y) {
                    Some(Kind::Empty) => true,
                    Some(Kind::Water) => kind != Kind::Water,
                    _ => false,
                };
                if skip || !free {
                    continue;
                }
                if kind == Kind::Steel {
                    let shade = 75 + self.below(60) as u8;
                    self.put(cx + x, cy + y, kind, shade, 0);
                } else {
                    self.spawn(cx + x, cy + y, kind);
                }
            }
        }
    }

    fn pour_line(&mut self, from: (i32, i32), to: (i32, i32), kind: Kind) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let steps = (dx.abs().max(dy.abs()) / 3).max(1);
        for i in 1..=steps {
            self.pour(from.0 + dx * i / steps, from.1 + dy * i / steps, kind);
        }
    }

    fn paint(&self, dark: bool, out: &mut Vec<u8>) {
        out.clear();
        out.reserve(self.cells.len() * 4);
        for cell in &self.cells {
            let Some((from, to)) = palette(cell.kind, dark) else {
                out.extend_from_slice(&[0; 4]);
                continue;
            };
            let t = match cell.kind {
                Kind::Fire => (cell.life as u32 * 5).min(255),
                _ => cell.shade as u32,
            };
            let mix = |a: u8, b: u8| ((a as u32 * (255 - t) + b as u32 * t) / 255) as u8;
            out.extend_from_slice(&[
                mix(from[0], to[0]),
                mix(from[1], to[1]),
                mix(from[2], to[2]),
                255,
            ]);
        }
    }
}

type Rgb = [u8; 3];

fn palette(kind: Kind, dark: bool) -> Option<(Rgb, Rgb)> {
    Some(match kind {
        Kind::Empty => return None,
        Kind::Steel if dark => ([118, 130, 142], [240, 245, 248]),
        Kind::Steel => ([24, 29, 35], [120, 134, 147]),
        Kind::Rust => ([158, 52, 14], [235, 122, 48]),
        Kind::Flake => ([132, 44, 14], [214, 96, 36]),
        Kind::Sand => ([222, 160, 34], [250, 212, 104]),
        Kind::Water => ([27, 88, 222], [70, 134, 255]),
        Kind::Seed => ([98, 66, 38], [140, 100, 60]),
        Kind::Plant => ([24, 112, 62], [84, 178, 90]),
        Kind::Flower => ([232, 84, 148], [255, 226, 120]),
        Kind::Fire => ([222, 48, 20], [255, 214, 84]),
    })
}

// --- lettering ---------------------------------------------------------------------------------
// Letters are thick strokes on a unit square, so the same shapes can be cast at any grid size and
// also drawn as an svg by the server before the simulation has loaded.

const STROKE: f64 = 0.27;
const LETTER_H: f64 = 1.0;
const LINE_GAP: f64 = 0.13;
const LETTER_GAP: f64 = 0.1;
const BLOCK_W: f64 = 5.6;
const BLOCK_H: f64 = LETTER_H * 2.0 + LINE_GAP;
const LINES: [&str; 2] = ["AARON", "KARRAS"];

type Path = &'static [(f64, f64)];

fn glyph(letter: char) -> &'static [Path] {
    match letter {
        'A' => &[
            &[(0., 1.2), (0., 0.3), (0.3, 0.), (0.7, 0.), (1., 0.3), (1., 1.2)],
            &[(0., 0.68), (1., 0.68)],
        ],
        'R' => &[
            &[(0., 1.2), (0., 0.), (0.75, 0.), (1., 0.22), (1., 0.38), (0.75, 0.6), (0., 0.6)],
            &[(0.45, 0.6), (1.03, 1.2)],
        ],
        'O' => &[&[
            (0.3, 0.),
            (0.7, 0.),
            (1., 0.3),
            (1., 0.7),
            (0.7, 1.),
            (0.3, 1.),
            (0., 0.7),
            (0., 0.3),
            (0.3, 0.),
            (0.7, 0.),
        ]],
        'N' => &[&[(0., 1.2), (0., 0.), (0.12, 0.), (0.88, 1.), (1., 1.), (1., -0.2)]],
        'K' => &[
            &[(0., -0.2), (0., 1.2)],
            &[(1.05, -0.2), (0.35, 0.5), (1.05, 1.2)],
            &[(0., 0.5), (0.4, 0.5)],
        ],
        'S' => &[&[
            (1.2, 0.),
            (0.25, 0.),
            (0., 0.18),
            (0., 0.32),
            (0.25, 0.5),
            (0.75, 0.5),
            (1., 0.68),
            (1., 0.82),
            (0.75, 1.),
            (-0.2, 1.),
        ]],
        _ => &[],
    }
}

struct Stroke {
    points: Vec<(f64, f64)>,
    /// strokes run past their letter and get trimmed to this box, which keeps the ends square
    clip: (f64, f64, f64, f64),
}

impl Stroke {
    fn contains(&self, x: f64, y: f64) -> bool {
        let (l, t, r, b) = self.clip;
        if x < l || x > r || y < t || y > b {
            return false;
        }
        self.points.windows(2).any(|p| {
            let ((ax, ay), (bx, by)) = (p[0], p[1]);
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            let (ex, ey) = (x - ax - dx * t, y - ay - dy * t);
            ex * ex + ey * ey <= (STROKE / 2.0) * (STROKE / 2.0)
        })
    }
}

/// Both lines of the sign, each stretched to the full block width
fn letter_strokes() -> Vec<Stroke> {
    let half = STROKE / 2.0;
    let mut strokes = vec![];
    for (row, line) in LINES.iter().enumerate() {
        let count = line.len() as f64;
        let letter_w = (BLOCK_W - LETTER_GAP * (count - 1.0)) / count;
        let top = row as f64 * (LETTER_H + LINE_GAP);
        for (i, letter) in line.chars().enumerate() {
            let left = i as f64 * (letter_w + LETTER_GAP);
            for path in glyph(letter) {
                strokes.push(Stroke {
                    points: path
                        .iter()
                        .map(|(x, y)| {
                            (
                                left + half + x * (letter_w - STROKE),
                                top + half + y * (LETTER_H - STROKE),
                            )
                        })
                        .collect(),
                    clip: (left, top, left + letter_w, top + LETTER_H),
                });
            }
        }
    }
    strokes
}

/// The sign as static svg, shown until the simulation takes over
#[component]
fn Placeholder() -> impl IntoView {
    letter_strokes()
        .into_iter()
        .map(|s| {
            let (l, t, r, b) = s.clip;
            let points = s
                .points
                .iter()
                .map(|(x, y)| format!("{:.3},{:.3}", x - l, y - t))
                .collect::<Vec<_>>()
                .join(" ");
            view! {
                <svg x=format!("{l:.3}") y=format!("{t:.3}") width=format!("{:.3}", r - l) height=format!("{:.3}", b - t)>
                    <polyline points=points fill="none" stroke="currentColor" stroke-width=STROKE.to_string() stroke-linejoin="round" />
                </svg>
            }
        })
        .collect_view()
}

const TOOLS: [(Kind, &str, &str); 5] = [
    (Kind::Water, "Water", "water"),
    (Kind::Fire, "Fire", "fire"),
    (Kind::Sand, "Sand", "sand"),
    (Kind::Seed, "Seeds", "seed"),
    (Kind::Steel, "Steel", "steel"),
];

#[component]
pub fn Oxide(
    /// Take over the whole page's touch gestures instead of leaving vertical swipes to scroll
    #[prop(optional)]
    full: bool,
) -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let world = StoredValue::new(World {
        w: 0,
        h: 0,
        cells: vec![],
        rng: 1,
        tick: 0,
    });
    let pixels = StoredValue::new(Vec::<u8>::new());
    let tool = RwSignal::new(Kind::Water);
    let ready = RwSignal::new(false);
    // last and current pointer positions, in cells, while pressed
    let pointer = StoredValue::new(None::<((i32, i32), (i32, i32))>);
    let drizzle = StoredValue::new(0u32);
    let backlog = StoredValue::new(0.0f64);
    // a short pour from the top, so picking a material always does something visible
    let shower = StoredValue::new((0u32, 0i32));

    let visible = use_element_visibility(canvas);
    let dark = use_preferred_dark();
    let still = use_media_query("(prefers-reduced-motion: reduce)");

    let frame = move |delta: f64| {
        let Some(el) = canvas.get_untracked() else {
            return;
        };
        let w = (el.client_width() as f64 / CELL_PX).ceil() as i32;
        let h = (el.client_height() as f64 / CELL_PX).ceil() as i32;
        if w == 0 || h == 0 {
            return;
        }
        let resized = world.with_value(|world| world.w != w || world.h != h);
        if resized {
            el.set_width(w as u32);
            el.set_height(h as u32);
            world.set_value(World::new(w, h));
        } else if !visible.get_untracked() {
            return;
        }

        let due = (backlog.get_value() + delta).min(STEP_MS * 3.0);
        let steps = (due / STEP_MS) as u32;
        backlog.set_value(due - steps as f64 * STEP_MS);
        if steps == 0 && !resized {
            return;
        }

        let kind = tool.get_untracked();
        world.update_value(|world| {
            for _ in 0..steps {
                let t = drizzle.get_value();
                if t < DRIZZLE_STEPS && !still.get_untracked() {
                    drizzle.set_value(t + 1);
                    let sweep = (t as f64 * 0.017).sin() * 0.46 + 0.5;
                    let x = (sweep * w as f64) as i32;
                    for _ in 0..2 {
                        let jitter = world.below(9) as i32 - 4;
                        if world.kind(x + jitter, 0) == Some(Kind::Empty) {
                            world.spawn(x + jitter, 0, Kind::Water);
                        }
                    }
                }
                let (left, x) = shower.get_value();
                if left > 0 {
                    shower.set_value((left - 1, x));
                    // steel would hang in the air and fire would leave, so those start lower
                    let y = match kind {
                        Kind::Steel => h / 14,
                        Kind::Fire => h - 6,
                        _ => 4,
                    };
                    world.pour(x + left as i32 % 24 - 12, y, kind);
                }
                if let Some((last, now)) = pointer.get_value() {
                    world.pour_line(last, now, kind);
                    pointer.set_value(Some((now, now)));
                }
                world.step();
            }
            pixels.update_value(|pixels| world.paint(dark.get_untracked(), pixels));
        });

        let Some(ctx) = el
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
        else {
            return;
        };
        let drawn = pixels.with_value(|pixels| {
            ImageData::new_with_u8_clamped_array_and_sh(Clamped(pixels), w as u32, h as u32)
                .and_then(|image| ctx.put_image_data(&image, 0.0, 0.0))
                .is_ok()
        });
        if drawn && !ready.get_untracked() {
            ready.set(true);
        }
    };
    let _ = use_raf_fn(move |args: UseRafFnCallbackArgs| frame(args.delta));

    let at = |e: &PointerEvent| {
        (
            (e.offset_x() as f64 / CELL_PX) as i32,
            (e.offset_y() as f64 / CELL_PX) as i32,
        )
    };

    view! {
        <section class="oxide" class:oxide-full=full aria-label="Falling sand toy">
            <div class="oxide-stage">
                <svg class="oxide-sign" class:gone=ready viewBox=format!("0 0 {BLOCK_W} {BLOCK_H}") aria-hidden="true">
                    <Placeholder />
                </svg>
                <canvas
                    node_ref=canvas
                    role="img"
                    aria-label="The name Aaron Karras in steel letters. Pour water on them and they rust."
                    on:pointerdown=move |e| {
                        if let Some(el) = canvas.get_untracked() {
                            let _ = el.set_pointer_capture(e.pointer_id());
                        }
                        drizzle.set_value(DRIZZLE_STEPS);
                        pointer.set_value(Some((at(&e), at(&e))));
                    }
                    on:pointermove=move |e| {
                        pointer.update_value(|p| if let Some((_, now)) = p { *now = at(&e) });
                    }
                    on:pointerup=move |_| pointer.set_value(None)
                    on:pointercancel=move |_| pointer.set_value(None)
                    on:lostpointercapture=move |_| pointer.set_value(None)
                ></canvas>
            </div>
            <div class="oxide-bar">
                <div class="oxide-tools" role="group" aria-label="Material to pour">
                    {TOOLS.map(|(kind, name, swatch)| view! {
                        <button
                            type="button"
                            aria-pressed=move || (tool.get() == kind).to_string()
                            on:click=move |_| {
                                tool.set(kind);
                                world.update_value(|world| {
                                    let x = world.w / 8 + world.below((world.w * 3 / 4) as u32) as i32;
                                    shower.set_value((40, x));
                                });
                            }
                        >
                            <i class=format!("swatch swatch-{swatch}")></i>
                            {name}
                        </button>
                    }).collect_view()}
                    <button type="button" class="oxide-reset" on:click=move |_| {
                        shower.set_value((0, 0));
                        drizzle.set_value(DRIZZLE_STEPS);
                        world.update_value(World::forge);
                    }>"Start over"</button>
                </div>
                <p>"Drag to pour. Water rusts the letters, fire turns rust back into steel."</p>
            </div>
        </section>
    }
}

#[component]
pub fn OxidePage() -> impl IntoView {
    view! {
        <leptos_meta::Title text="Oxide" />
        <h1 class="sr-only">"Oxide, a falling sand toy"</h1>
        <Oxide full=true />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(world: &World, kind: Kind) -> usize {
        world.cells.iter().filter(|c| c.kind == kind).count()
    }

    #[test]
    fn letters_are_cast_and_stable_when_dry() {
        let mut world = World::new(300, 140);
        let steel = count(&world, Kind::Steel);
        assert!(steel > 5000, "only {steel} steel cells");
        for _ in 0..200 {
            world.step();
        }
        assert_eq!(steel, count(&world, Kind::Steel));
    }

    #[test]
    fn water_rusts_steel_and_fire_smelts_it() {
        let mut world = World::new(300, 140);
        for i in 0..600 {
            world.pour(i % 300, 2, Kind::Water);
            world.step();
        }
        let rusted = count(&world, Kind::Rust);
        assert!(rusted > 50, "only {rusted} rusted");

        world.cells.fill(Cell::default());
        world.spawn(50, 100, Kind::Rust);
        for _ in 0..400 {
            world.pour(50, 104, Kind::Fire);
            world.step();
        }
        assert_eq!(world.kind(50, 100), Some(Kind::Steel));
    }

    #[test]
    fn sand_is_conserved_and_tiny_grids_are_fine() {
        let mut world = World::new(80, 60);
        world.cells.fill(Cell::default());
        world.pour(40, 5, Kind::Sand);
        let sand = count(&world, Kind::Sand);
        for _ in 0..200 {
            world.step();
        }
        assert_eq!(sand, count(&world, Kind::Sand));
        assert_eq!(world.kind(40, 4), Some(Kind::Empty));
        World::new(1, 1).step();
    }
}
