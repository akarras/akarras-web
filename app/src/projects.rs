use crate::pictures::{PhotoHead, FIRST_SNOW};
use leptos::prelude::*;
use leptos_meta::Title;

pub(crate) struct Project {
    id: &'static str,
    name: &'static str,
    summary: &'static str,
    detail: &'static str,
    url: &'static str,
    /// Source link, when it's public
    source: Option<&'static str>,
    image: &'static str,
    size: (u32, u32),
    alt: &'static str,
}

pub(crate) static ULTROS: Project = Project {
    id: "ultros",
    name: "Ultros",
    summary: "Live market analytics for Final Fantasy XIV, on every data center.",
    detail: "It follows live sales across every world, finds things worth reselling, prices up crafts and pings you when someone undercuts you. Axum and Leptos with Postgres behind them, plus a Discord bot. Rust the whole way through.",
    url: "https://ultros.app",
    source: Some("https://github.com/akarras/ultros"),
    image: "/assets/ultros.webp",
    size: (2160, 1350),
    alt: "An Ultros item page: the fair price for a Fortune Carrot above a chart of its last 90 days of sales",
};

/// Screenshot-led link, used on the home page
#[component]
pub(crate) fn ProjectShot(project: &'static Project) -> impl IntoView {
    view! {
        <a class="shot" href=project.url>
            <div class="shot-frame">
                <img src=project.image alt=project.alt width=project.size.0 height=project.size.1 loading="lazy" />
            </div>
            <h3>{project.name}</h3>
            <p>{project.summary}</p>
        </a>
    }
}

/// Not public yet, so nothing to link to
const UPCOMING: [(&str, &str); 3] = [
    (
        "brilo",
        "A video engine: playback, screen recording, transcoding and HDR compositing on the GPU, for Bevy games or plain wgpu apps.",
    ),
    (
        "Minusten",
        "Screenshots, GIFs and screen recordings for Windows, macOS and Linux that keep HDR intact. Its clip viewer runs on brilo.",
    ),
    (
        "Perigee",
        "PlayStation Remote Play for PS4 and PS5, in pure Rust from the network protocol to the picture.",
    ),
];

const SMALL: [(&str, &str, &str); 3] = [
    (
        "Arbiter",
        "https://akarras.github.io/arbiter/",
        "StarCraft II replay analysis that runs entirely in your browser. Rust compiled to WebAssembly.",
    ),
    (
        "wasm-poke",
        "https://github.com/akarras/wasm-poke",
        "Shows which functions are making your .wasm so big. Entirely vibecoded.",
    ),
    (
        "This site",
        "https://github.com/akarras/akarras-web",
        "Leptos and Axum, designed around my photos, with a deep zoom viewer for them written in Rust.",
    ),
];

#[component]
pub(crate) fn SmallProjects() -> impl IntoView {
    view! {
        <ul class="small-projects">
            {SMALL.map(|(name, url, about)| view! {
                <li><a href=url><strong>{name}</strong><span>{about}</span></a></li>
            }).collect_view()}
        </ul>
    }
}

#[component]
pub(crate) fn Upcoming() -> impl IntoView {
    view! {
        <ul class="small-projects">
            {UPCOMING.map(|(name, about)| view! {
                <li><div><strong>{name}</strong><span>{about}</span></div></li>
            }).collect_view()}
        </ul>
    }
}

#[component]
pub(crate) fn Projects() -> impl IntoView {
    view! {
        <Title text="Projects" />
        <PhotoHead photo=&FIRST_SNOW title="Projects" class="light">
            <p>"What I'm building and keeping running at the moment."</p>
        </PhotoHead>
        <div class="wrap section project-list">
            {[&ULTROS].map(|p: &'static Project| view! {
                <article id=p.id>
                    <a class="shot-frame" href=p.url tabindex="-1" aria-hidden="true">
                        <img src=p.image alt="" width=p.size.0 height=p.size.1 />
                    </a>
                    <div>
                        <h2>{p.name}</h2>
                        <p>{p.detail}</p>
                        <p class="links">
                            <a class="button" href=p.url>"Open " {p.name}</a>
                            {p.source.map(|url| view! { <a href=url>"Source on GitHub"</a> })}
                        </p>
                    </div>
                </article>
            }).collect_view()}
        </div>
        <section class="wrap section">
            <h2>"On the way"</h2>
            <p class="section-note">"I'm working on these now and plan to publish them."</p>
            <Upcoming />
        </section>
        <section class="wrap section">
            <h2>"Smaller things"</h2>
            <SmallProjects />
        </section>
    }
}
