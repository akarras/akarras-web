use crate::masher::Masher;
use crate::pictures::{Backdrop, PhotoCredit, SmallPhotos, GREAT_BASIN, SALT_BLUE, SALT_TRUCK};
use crate::projects::{ProjectShot, SmallProjects, Upcoming, ULTROS};
use leptos::prelude::*;
use leptos_router::components::A;

/// The page follows the light: before dawn at the top, late afternoon in the footer.
#[component]
pub(crate) fn HomePage() -> impl IntoView {
    view! {
        <section class="scene photo-top dark hero">
            <Backdrop photo=&SALT_BLUE eager=true />
            // bends the reflection, wide and flat like the water in the photo
            <svg width="0" height="0" aria-hidden="true">
                <filter id="ripple" x="-5%" width="110%">
                    <feTurbulence type="fractalNoise" baseFrequency="0.006 0.11" numOctaves="2" seed="4" />
                    <feDisplacementMap in="SourceGraphic" scale="22" xChannelSelector="R" yChannelSelector="G" />
                </filter>
            </svg>
            <h1 class="skyline">
                "Aaron" <br/> "Karras"
                <span class="reflection" aria-hidden="true">"Aaron" <br/> "Karras"</span>
            </h1>
            <div class="wrap hero-text">
                <p>
                    "Rust enthusiast. I also like exploring AI, niche programming languages and formal verification, and taking photos of large, quiet places."
                </p>
                <PhotoCredit photo=&SALT_BLUE />
            </div>
        </section>

        <section class="night">
            <div class="wrap section">
                <div class="section-head">
                    <h2>"Work"</h2>
                    <A href="/projects">"More about these"</A>
                </div>
                <ProjectShot project=&ULTROS />
                <div class="two-lists">
                    <div>
                        <h3>"On the way"</h3>
                        <Upcoming />
                    </div>
                    <div>
                        <h3>"Out now"</h3>
                        <SmallProjects />
                    </div>
                </div>
            </div>
        </section>

        <section class="scene dark first-light">
            <Backdrop photo=&SALT_TRUCK />
            <div class="wrap">
                <PhotoCredit photo=&SALT_TRUCK closer="Get closer to that truck" />
            </div>
        </section>

        <section class="dusk">
            <div class="wrap section split">
                <div class="split-text">
                    <h2>"Professional AI button masher"</h2>
                    <p>
                        "I like finding out how far coding agents can go. Claude has co-written a good chunk of Ultros this year, and it built most of this site. I pick what's worth building and argue with the result."
                    </p>
                    <p>
                        "Have a go. This is the real source for "
                        <A href="/toys/oxide">"Oxide"</A>
                        ", a sand toy where water rusts my name."
                    </p>
                </div>
                <Masher />
            </div>
        </section>

        <section class="scene light morning">
            <Backdrop photo=&GREAT_BASIN />
            <div class="wrap">
                <h2>"Photos"</h2>
                <p>"Open any of them and zoom right in. They go a long way down."</p>
            </div>
            <div class="wrap">
                <PhotoCredit photo=&GREAT_BASIN closer="Climb to the spire" />
            </div>
        </section>

        <section class="mist">
            <div class="wrap section">
                <SmallPhotos />
                <p class="after-photos"><A href="/photos" attr:class="button">"See all the photos"</A></p>
            </div>
        </section>
    }
}
