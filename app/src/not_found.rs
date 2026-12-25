use crate::pictures::{PhotoHead, SALT_TRUCK};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text="Page not found" />
        <PhotoHead photo=&SALT_TRUCK title="You've driven off the map" class="dark not-found">
            <p>"There's nothing at this address."</p>
            <A href="/" attr:class="button">"Go to the home page"</A>
        </PhotoHead>
    }
}
