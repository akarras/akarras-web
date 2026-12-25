mod components;
mod flickr;
mod home_page;
mod masher;
pub mod not_found;
mod pictures;
mod projects;
mod toys;
mod viewer;

use crate::{
    home_page::*,
    not_found::NotFound,
    pictures::*,
    projects::*,
    toys::{OxidePage, ToyPage, VehicleSim},
    viewer::PhotoPage,
};
use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};

pub mod error_template;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Title formatter=|title: String| if title.is_empty() { "Aaron Karras".to_string() } else { format!("{title} | Aaron Karras") } text="" />
        <Meta name="description" content="Aaron Karras is a Rust enthusiast who likes exploring AI, niche programming languages and formal verification, and takes photos of large, quiet places." />
        <Router>
            <a class="skip" href="#main">"Skip to content"</a>
            <nav class="wrap site-nav" aria-label="Main">
                <A href="/" exact=true attr:class="wordmark">"akarras"</A>
                <A href="/projects">"Projects"</A>
                <A href="/toys">"Toys"</A>
                <A href="/photos">"Photos"</A>
                <a class="nav-github" href="https://github.com/akarras">"GitHub"</a>
            </nav>
            <main id="main">
                <Routes fallback=NotFound>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/projects") view=Projects />
                    <Route path=path!("/photos") view=Pictures />
                    <Route path=path!("/photo/:photo") view=PhotoPage />
                    <Route path=path!("/toys") view=ToyPage />
                    <Route path=path!("/toys/oxide") view=OxidePage />
                    <Route path=path!("/toys/ev-charger-sim") view=VehicleSim />
                </Routes>
            </main>
            <Footer />
        </Router>
    }
}

#[component]
fn Footer() -> impl IntoView {
    view! {
        <footer class="scene dark">
            <Backdrop photo=&HAYSTACK />
            <div class="wrap">
                <h2>"Say hi"</h2>
                <a class="mail" href="mailto:aaron@akarras.com">"aaron@akarras.com"</a>
                <p class="foot-links">
                    <a href="https://github.com/akarras">"GitHub"</a>
                    <a href="https://www.linkedin.com/in/adkarras">"LinkedIn"</a>
                    <a href="https://www.flickr.com/photos/198236541@N06">"Flickr"</a>
                    <a href="https://github.com/akarras/akarras-web">"Source for this site"</a>
                </p>
            </div>
            <div class="wrap foot-credit">
                <PhotoCredit photo=&HAYSTACK closer="Walk down to the beach" />
            </div>
        </footer>
    }
}
