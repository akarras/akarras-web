//! Full screen photo viewer. Loads the photo as tiles, so only the part on screen is fetched.
use crate::not_found::NotFound;
use crate::pictures::{Photo, Spot, PHOTOS};
use leptos::{ev, html, prelude::*};
use leptos_meta::Title;
use leptos_router::{
    components::A,
    hooks::{use_navigate, use_params_map, use_query_map},
};
use leptos_use::{
    use_document, use_event_listener, use_event_listener_with_options, use_media_query, use_raf_fn,
    UseEventListenerOptions, UseRafFnCallbackArgs,
};
use send_wrapper::SendWrapper;
use std::collections::HashMap;
use web_sys::{js_sys, wasm_bindgen::JsCast, CanvasRenderingContext2d, HtmlImageElement};

/// Tile size in scripts/photo_tiles.py
const TILE: f64 = 1024.0;
/// Closest zoom, in css pixels per photo pixel
const MAX_SCALE: f64 = 2.0;
/// Tiles kept around before old ones are dropped
const KEEP: usize = 80;
/// New tiles drawn per frame. The first draw decodes the tile, which takes a while.
const DECODES: usize = 2;

type Pair = (f64, f64);

/// The photo point in the middle of the screen, and css pixels per photo pixel
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct View {
    x: f64,
    y: f64,
    scale: f64,
}

fn fit(photo: Pair, screen: Pair) -> f64 {
    (screen.0 / photo.0).min(screen.1 / photo.1)
}

impl View {
    fn whole(photo: Pair, screen: Pair) -> Self {
        Self {
            x: photo.0 / 2.0,
            y: photo.1 / 2.0,
            scale: fit(photo, screen),
        }
    }

    fn clamped(self, photo: Pair, screen: Pair) -> Self {
        let min = fit(photo, screen);
        let scale = self.scale.clamp(min, MAX_SCALE.max(min));
        let axis = |centre: f64, photo: f64, screen: f64| {
            let half = screen / scale / 2.0;
            // half a pixel of slack for rounding
            if half * 2.0 >= photo - 0.5 {
                photo / 2.0
            } else {
                centre.max(half).min(photo - half)
            }
        };
        Self {
            x: axis(self.x, photo.0, screen.0),
            y: axis(self.y, photo.1, screen.1),
            scale,
        }
    }

    /// Zooms while keeping whatever is under `at` (css pixels from the middle of the screen) there
    fn zoomed(self, factor: f64, at: Pair, photo: Pair, screen: Pair) -> Self {
        let min = fit(photo, screen);
        let scale = (self.scale * factor).clamp(min, MAX_SCALE.max(min));
        let shift = 1.0 / self.scale - 1.0 / scale;
        Self {
            x: self.x + at.0 * shift,
            y: self.y + at.1 * shift,
            scale,
        }
        .clamped(photo, screen)
    }

    /// A point on the flight from `self` to `to`, heading straight for the target
    fn towards(self, to: Self, t: f64) -> Self {
        let t = t * t * (3.0 - 2.0 * t);
        let scale = self.scale * (to.scale / self.scale).powf(t);
        let along = if (to.scale / self.scale - 1.0).abs() < 1e-3 {
            t
        } else {
            (1.0 / scale - 1.0 / self.scale) / (1.0 / to.scale - 1.0 / self.scale)
        };
        Self {
            x: self.x + (to.x - self.x) * along,
            y: self.y + (to.y - self.y) * along,
            scale,
        }
    }
}

#[derive(Clone, Copy, Default)]
enum Motion {
    #[default]
    Still,
    /// Coasting after a flick, in css pixels per millisecond
    Glide(Pair),
    Fly {
        from: View,
        to: View,
        elapsed: f64,
        length: f64,
    },
}

#[derive(Clone, Copy)]
struct Finger {
    id: i32,
    at: Pair,
    time: f64,
}

struct Tile {
    image: SendWrapper<HtmlImageElement>,
    drawn: bool,
    last_used: u32,
}

impl Tile {
    fn loaded(&self) -> bool {
        self.image.complete() && self.image.natural_width() > 0
    }
}

#[derive(Default)]
struct Tiles {
    /// keyed by how much the level is shrunk, then column and row
    all: HashMap<(u32, u32, u32), Tile>,
    draws: u32,
}

impl Tiles {
    fn anything_new(&self) -> bool {
        self.all.values().any(|t| !t.drawn && t.loaded())
    }

    fn draw(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        photo: &Photo,
        view: View,
        screen: Pair,
        density: f64,
    ) {
        self.draws += 1;
        let (w, h) = photo.full();
        let mut decodes = DECODES;
        for step in [2, 1] {
            // the 2800 pixel version is already sharp enough, or the level above is
            let enough = if step == 2 { 2800.0 / w } else { 0.5 };
            if density <= enough * 1.15 {
                break;
            }
            let span = TILE * step as f64;
            let range = |centre: f64, screen: f64, photo: f64| {
                let half = screen / view.scale / 2.0;
                let first = ((centre - half).max(0.0) / span) as u32;
                let last = ((centre + half).min(photo - 1.0) / span) as u32;
                first..=last
            };
            for y in range(view.y, screen.1, h) {
                for x in range(view.x, screen.0, w) {
                    if !self.all.contains_key(&(step, x, y)) {
                        let Ok(image) = HtmlImageElement::new() else {
                            return;
                        };
                        image.set_src(&format!("/photos/{}/{step}/{x}_{y}.avif", photo.file));
                        let tile = Tile {
                            image: SendWrapper::new(image),
                            drawn: false,
                            last_used: 0,
                        };
                        self.all.insert((step, x, y), tile);
                    }
                    let Some(tile) = self.all.get_mut(&(step, x, y)) else {
                        continue;
                    };
                    tile.last_used = self.draws;
                    if !tile.loaded() {
                        continue;
                    }
                    if !tile.drawn {
                        if decodes == 0 {
                            continue;
                        }
                        decodes -= 1;
                        tile.drawn = true;
                    }
                    let (left, top) = (x as f64 * span, y as f64 * span);
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(
                        &tile.image,
                        left,
                        top,
                        span.min(w - left),
                        span.min(h - top),
                    );
                }
            }
        }
        if self.all.len() > KEEP {
            let now = self.draws;
            self.all.retain(|_, t| t.last_used + 60 > now);
        }
    }
}

#[component]
pub(crate) fn PhotoPage() -> impl IntoView {
    let params = use_params_map();
    move || {
        let file = params.with(|p| p.get("photo").unwrap_or_default());
        match PHOTOS.iter().position(|p| p.file == file) {
            Some(index) => view! { <Viewer index /> }.into_any(),
            None => NotFound().into_any(),
        }
    }
}

#[component]
fn Viewer(index: usize) -> impl IntoView {
    let photo = PHOTOS[index];
    let size = photo.full();
    let link = |i: usize| format!("/photo/{}", PHOTOS[i % PHOTOS.len()].file);
    let next = link(index + 1);
    let previous = link(index + PHOTOS.len() - 1);

    let canvas = NodeRef::<html::Canvas>::new();
    let base = NodeRef::<html::Img>::new();
    let view = RwSignal::new(View::default());
    let screen = RwSignal::new((0.0, 0.0));
    let ready = RwSignal::new(false);
    let motion = StoredValue::new(Motion::Still);
    let fingers = StoredValue::new(Vec::<Finger>::new());
    let velocity = StoredValue::new((0.0f64, 0.0f64));
    let tiles = StoredValue::new(Tiles::default());
    // what the canvas shows now
    let shown = StoredValue::new((View::default(), (0.0, 0.0), 0.0));
    let still = use_media_query("(prefers-reduced-motion: reduce)");

    let is_whole = move || view.get().scale <= fit(size, screen.get()) * 1.01;

    let fly = move |to: View, length: f64| {
        let screen = screen.get_untracked();
        if screen.0 == 0.0 {
            return;
        }
        let to = to.clamped(size, screen);
        if still.get_untracked() {
            motion.set_value(Motion::Still);
            view.set(to);
        } else {
            motion.set_value(Motion::Fly {
                from: view.get_untracked(),
                to,
                elapsed: 0.0,
                length,
            });
        }
    };
    let fly_zoom = move |factor: f64, at: Pair| {
        // pressing twice quickly adds up instead of restarting from halfway
        let from = match motion.get_value() {
            Motion::Fly { to, .. } => to,
            _ => view.get_untracked(),
        };
        fly(from.zoomed(factor, at, size, screen.get_untracked()), 280.0);
    };
    let fly_whole = move || fly(View::whole(size, screen.get_untracked()), 900.0);
    let fly_spot = move |spot: &Spot| {
        let screen = screen.get_untracked();
        let to = View {
            x: spot.x,
            y: spot.y,
            scale: (screen.0 / spot.width).min(screen.1 / (spot.width / 1.5)),
        };
        fly(to, 1900.0);
    };
    let pan = move |by: Pair| {
        let screen = screen.get_untracked();
        view.update(|v| {
            v.x -= by.0 / v.scale;
            v.y -= by.1 / v.scale;
            *v = v.clamped(size, screen);
        });
    };

    // links can point at a spot: /photo/haystack?spot=0
    let arrive_at = use_query_map()
        .with_untracked(|q| q.get("spot"))
        .and_then(|i| photo.spots.get(i.parse::<usize>().ok()?));

    let frame = move |delta: f64| {
        let (Some(el), Some(base)) = (canvas.get_untracked(), base.get_untracked()) else {
            return;
        };
        let now = (el.client_width() as f64, el.client_height() as f64);
        if now.0 == 0.0 || now.1 == 0.0 {
            return;
        }
        let before = screen.get_untracked();
        if now != before {
            let v = view.get_untracked();
            let was_whole = before.0 == 0.0 || v.scale <= fit(size, before) * 1.01;
            screen.set(now);
            motion.set_value(Motion::Still);
            view.set(if was_whole {
                View::whole(size, now)
            } else {
                v.clamped(size, now)
            });
        }

        match motion.get_value() {
            Motion::Still => {}
            Motion::Glide((x, y)) => {
                pan((x * delta, y * delta));
                let drag = (-delta / 280.0).exp();
                let speed = (x * drag, y * drag);
                motion.set_value(if speed.0.hypot(speed.1) < 0.02 {
                    Motion::Still
                } else {
                    Motion::Glide(speed)
                });
            }
            Motion::Fly { from, to, elapsed, length } => {
                let elapsed = elapsed + delta;
                if elapsed >= length {
                    view.set(to);
                    motion.set_value(Motion::Still);
                } else {
                    view.set(from.towards(to, elapsed / length));
                    motion.set_value(Motion::Fly { from, to, elapsed, length });
                }
            }
        }

        if !base.complete() || base.natural_width() == 0 {
            return;
        }
        let dpr = window().device_pixel_ratio();
        let state = (view.get_untracked(), now, dpr);
        if state == shown.get_value() && !tiles.with_value(Tiles::anything_new) {
            return;
        }
        shown.set_value(state);

        let (width, height) = ((now.0 * dpr).round() as u32, (now.1 * dpr).round() as u32);
        if el.width() != width || el.height() != height {
            el.set_width(width);
            el.set_height(height);
        }
        let Some(ctx) = el
            .get_context("2d")
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
        else {
            return;
        };
        let v = state.0;
        let density = v.scale * dpr;
        let _ = ctx.reset_transform();
        ctx.clear_rect(0.0, 0.0, width as f64, height as f64);
        // no typed setter for this one
        let _ = js_sys::Reflect::set(&ctx, &"imageSmoothingQuality".into(), &"high".into());
        let _ = ctx.set_transform(
            density,
            0.0,
            0.0,
            density,
            (now.0 / 2.0 - v.x * v.scale) * dpr,
            (now.1 / 2.0 - v.y * v.scale) * dpr,
        );
        let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(&base, 0.0, 0.0, size.0, size.1);
        tiles.update_value(|tiles| tiles.draw(&ctx, photo, v, now, density));
        if !ready.get_untracked() {
            ready.set(true);
            if let Some(spot) = arrive_at {
                fly_spot(spot);
            }
        }
    };
    let _ = use_raf_fn(move |args: UseRafFnCallbackArgs| frame(args.delta));

    let from_middle = move |x: f64, y: f64| {
        let screen = screen.get_untracked();
        (x - screen.0 / 2.0, y - screen.1 / 2.0)
    };

    // needs to be non-passive, or a trackpad pinch zooms the whole page
    let _ = use_event_listener_with_options(
        canvas,
        ev::wheel,
        move |e| {
            e.prevent_default();
            if screen.get_untracked().0 == 0.0 {
                return;
            }
            let lines = if e.delta_mode() == 0 { 1.0 } else { 18.0 };
            let speed = if e.ctrl_key() { 0.01 } else { 0.0018 };
            let factor = (-e.delta_y() * lines * speed).clamp(-0.7, 0.7).exp();
            let at = from_middle(e.offset_x() as f64, e.offset_y() as f64);
            motion.set_value(Motion::Still);
            view.update(|v| *v = v.zoomed(factor, at, size, screen.get_untracked()));
        },
        UseEventListenerOptions::default().passive(false),
    );

    let navigate = use_navigate();
    let (to_next, to_previous) = (next.clone(), previous.clone());
    let _ = use_event_listener(use_document(), ev::keydown, move |e| {
        if e.ctrl_key() || e.meta_key() || e.alt_key() {
            return;
        }
        let whole = untrack(is_whole);
        let step = 140.0;
        match e.key().as_str() {
            "Escape" => navigate("/photos", Default::default()),
            "ArrowRight" if whole => navigate(&to_next, Default::default()),
            "ArrowLeft" if whole => navigate(&to_previous, Default::default()),
            "ArrowRight" => pan((-step, 0.0)),
            "ArrowLeft" => pan((step, 0.0)),
            "ArrowDown" => pan((0.0, -step)),
            "ArrowUp" => pan((0.0, step)),
            "+" | "=" => fly_zoom(1.6, (0.0, 0.0)),
            "-" => fly_zoom(1.0 / 1.6, (0.0, 0.0)),
            "0" => fly_whole(),
            _ => return,
        }
        e.prevent_default();
    });

    let lift = move |e: ev::PointerEvent| {
        let mut last_move = 0.0;
        fingers.update_value(|f| {
            if let Some(i) = f.iter().position(|f| f.id == e.pointer_id()) {
                last_move = f.remove(i).time;
            }
        });
        let v = velocity.get_value();
        let flicked = e.time_stamp() - last_move < 60.0 && v.0.hypot(v.1) > 0.15;
        if flicked && fingers.with_value(Vec::is_empty) && !still.get_untracked() {
            motion.set_value(Motion::Glide(v));
        }
        velocity.set_value((0.0, 0.0));
    };

    // where the screen sits on the little map, in percent
    let map_box = move || {
        let (v, screen) = (view.get(), screen.get());
        if v.scale == 0.0 {
            return String::new();
        }
        let side = |centre: f64, screen: f64, photo: f64| {
            let half = screen / v.scale / 2.0;
            let from = ((centre - half) / photo).max(0.0) * 100.0;
            let to = ((centre + half) / photo).min(1.0) * 100.0;
            (from, to - from)
        };
        let (left, width) = side(v.x, screen.0, size.0);
        let (top, height) = side(v.y, screen.1, size.1);
        format!("left:{left:.2}%;top:{top:.2}%;width:{width:.2}%;height:{height:.2}%")
    };
    let map = NodeRef::<html::Div>::new();
    let go_on_map = move |e: &ev::PointerEvent| {
        if let Some(el) = map.get_untracked() {
            motion.set_value(Motion::Still);
            view.update(|v| {
                v.x = e.offset_x() as f64 / el.client_width() as f64 * size.0;
                v.y = e.offset_y() as f64 / el.client_height() as f64 * size.1;
                *v = v.clamped(size, screen.get_untracked());
            });
        }
    };

    view! {
        <Title text=photo.title />
        <div class="viewer">
            <div class="viewer-stage">
                <img
                    node_ref=base
                    class:gone=ready
                    src=photo.src(2800)
                    alt=photo.alt
                    width=photo.size.0
                    height=photo.size.1
                />
                <canvas
                    node_ref=canvas
                    aria-hidden="true"
                    on:pointerdown=move |e| {
                        if e.button() != 0 {
                            return;
                        }
                        if let Some(el) = canvas.get_untracked() {
                            let _ = el.set_pointer_capture(e.pointer_id());
                        }
                        motion.set_value(Motion::Still);
                        velocity.set_value((0.0, 0.0));
                        fingers.update_value(|f| {
                            f.retain(|f| f.id != e.pointer_id());
                            f.push(Finger {
                                id: e.pointer_id(),
                                at: (e.offset_x() as f64, e.offset_y() as f64),
                                time: e.time_stamp(),
                            });
                        });
                    }
                    on:pointermove=move |e| {
                        let mut held = fingers.get_value();
                        let Some(i) = held.iter().position(|f| f.id == e.pointer_id()) else {
                            return;
                        };
                        let old = held[i];
                        let at = (e.offset_x() as f64, e.offset_y() as f64);
                        let time = e.time_stamp();
                        let by = (at.0 - old.at.0, at.1 - old.at.1);
                        held[i] = Finger { id: old.id, at, time };
                        match held.iter().enumerate().find(|(j, _)| *j != i) {
                            None => {
                                pan(by);
                                let ms = (time - old.time).max(1.0);
                                velocity.update_value(|v| {
                                    v.0 = v.0 * 0.6 + by.0 / ms * 0.4;
                                    v.1 = v.1 * 0.6 + by.1 / ms * 0.4;
                                });
                            }
                            Some((_, other)) => {
                                // the middle moves half as far as the finger does
                                pan((by.0 / 2.0, by.1 / 2.0));
                                let spread = |a: Pair| (a.0 - other.at.0).hypot(a.1 - other.at.1).max(1.0);
                                let middle = from_middle((at.0 + other.at.0) / 2.0, (at.1 + other.at.1) / 2.0);
                                let factor = spread(at) / spread(old.at);
                                view.update(|v| *v = v.zoomed(factor, middle, size, screen.get_untracked()));
                                velocity.set_value((0.0, 0.0));
                            }
                        }
                        fingers.set_value(held);
                    }
                    on:pointerup=lift
                    on:pointercancel=lift
                    on:dblclick=move |e| {
                        if view.get_untracked().scale >= 1.0 {
                            fly_whole();
                        } else {
                            fly_zoom(3.0, from_middle(e.offset_x() as f64, e.offset_y() as f64));
                        }
                    }
                ></canvas>
                <A href="/photos" attr:class="viewer-close">"All photos"</A>
                <div
                    class="viewer-map"
                    class:gone=is_whole
                    node_ref=map
                    aria-hidden="true"
                    on:pointerdown=move |e| {
                        if let Some(el) = map.get_untracked() {
                            let _ = el.set_pointer_capture(e.pointer_id());
                        }
                        go_on_map(&e);
                    }
                    on:pointermove=move |e| if e.buttons() == 1 { go_on_map(&e) }
                >
                    <img src=photo.src(800) alt="" />
                    <i style=map_box></i>
                </div>
            </div>
            <div class="viewer-bar">
                <h1>
                    {photo.title}
                    <small>{format!("{:.0} megapixels", size.0 * size.1 / 1e6)}</small>
                </h1>
                <div class="viewer-spots">
                    {photo.spots.iter().map(|spot| view! {
                        <button type="button" on:click=move |_| fly_spot(spot)>{spot.name}</button>
                    }).collect_view()}
                </div>
                <div class="viewer-zoom" role="group" aria-label="Zoom">
                    <button type="button" aria-label="Zoom out" on:click=move |_| fly_zoom(0.5, (0.0, 0.0))>"−"</button>
                    <button type="button" class="viewer-whole" aria-label="Show the whole photo" on:click=move |_| fly_whole()>
                        {move || format!("{:.0}%", view.get().scale * 100.0)}
                    </button>
                    <button type="button" aria-label="Zoom in" on:click=move |_| fly_zoom(2.0, (0.0, 0.0))>"+"</button>
                </div>
                <div class="viewer-turn">
                    <A href=previous>"Previous"</A>
                    <A href=next>"Next"</A>
                </div>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHOTO: Pair = (9568.0, 6376.0);
    const SCREEN: Pair = (1440.0, 800.0);

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn zoom_keeps_the_point_under_the_cursor() {
        let view = View { x: 4000.0, y: 3000.0, scale: 0.5 };
        let at = (300.0, -120.0);
        let after = view.zoomed(1.7, at, PHOTO, SCREEN);
        assert!(close(view.x + at.0 / view.scale, after.x + at.0 / after.scale));
        assert!(close(view.y + at.1 / view.scale, after.y + at.1 / after.scale));
    }

    #[test]
    fn view_never_leaves_the_photo() {
        let lost = View { x: -900.0, y: 99999.0, scale: 1.0 }.clamped(PHOTO, SCREEN);
        assert_eq!(lost, View { x: 720.0, y: 5976.0, scale: 1.0 });
        let far = View { x: 0.0, y: 0.0, scale: 0.001 }.clamped(PHOTO, SCREEN);
        assert_eq!(far, View::whole(PHOTO, SCREEN));
    }

    #[test]
    fn flights_start_and_land_where_they_should() {
        let from = View::whole(PHOTO, SCREEN);
        for scale in [1.0, from.scale] {
            let to = View { x: 4850.0, y: 5050.0, scale };
            for (t, want) in [(0.0, from), (1.0, to)] {
                let got = from.towards(to, t);
                assert!(close(got.x, want.x) && close(got.y, want.y) && close(got.scale, want.scale));
            }
        }
    }

    #[test]
    fn spots_are_inside_their_photos_and_tiles_exist() {
        for photo in PHOTOS {
            let (w, h) = photo.full();
            for spot in photo.spots {
                assert!(spot.x < w && spot.y < h, "{} in {}", spot.name, photo.file);
            }
            let last = |side: f64| (side / TILE).ceil() as u32 - 1;
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../public/photos");
            let corner = format!("{dir}/{}/1/{}_{}.avif", photo.file, last(w), last(h));
            assert!(std::path::Path::new(&corner).exists(), "missing {corner}");
        }
    }
}
