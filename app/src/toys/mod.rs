use crate::pictures::{PhotoHead, SALT_SUN};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
mod ev_charge_sim;
mod oxide;
use ev_charge_sim::ChargeCurves;
pub use ev_charge_sim::VehicleSim;
pub use oxide::OxidePage;

#[component]
pub fn ToyPage() -> impl IntoView {
    view! {
        <Title text="Toys" />
        <PhotoHead photo=&SALT_SUN title="Toys" class="dark">
            <p>"Small things that run in your browser. No accounts, no point."</p>
        </PhotoHead>
        <section class="band band-water">
            <div class="wrap split">
                <div class="split-text">
                    <h2>"EV charging simulator"</h2>
                    <p>"Pick some cars, pick some chargers, and see how long everyone is stuck there."</p>
                    <A href="/toys/ev-charger-sim" attr:class="button">"Open the simulator"</A>
                </div>
                <ChargeCurves />
            </div>
        </section>
        <section class="wrap section project-list">
            <article>
                <a class="shot-frame" href="/toys/oxide" tabindex="-1" aria-hidden="true">
                    <img src="/assets/oxide.webp" alt="" width="1440" height="540" loading="lazy" />
                </a>
                <div>
                    <h2>"Oxide"</h2>
                    <p>"A falling sand toy with my name in steel. Water rusts the steel, seeds grow, and sand gets everywhere."</p>
                    <p class="links"><A href="/toys/oxide" attr:class="button">"Play Oxide"</A></p>
                </div>
            </article>
        </section>
    }
}
