use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use serde::{Deserialize, Serialize};

use crate::flickr::PhotoSize;

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Picture {
    url: String,
    id: String,
    title: String,
}

#[derive(Deserialize, Serialize, Clone)]
pub struct Pictures {
    recent_pictures: Vec<Picture>,
}

#[server]
async fn get_pictures(size: Option<PhotoSize>) -> Result<Pictures, ServerFnError> {
    let pictures = crate::flickr::get_flickr_pictures("198236541@N06")
        .await
        .ok_or(ServerFnError::new(
            "Flickr request failed".to_string(),
        ))?;
    let photos = pictures
        .photos
        .photo
        .into_iter()
        .map(|p| Picture {
            url: p.to_image_url(size),
            id: p.id,
            title: p.title,
        })
        .collect();
    Ok(Pictures {
        recent_pictures: photos,
    })
}

const WIDE: &str = "(min-width: 84rem) 77rem, 92vw";
const HALF: &str = "(min-width: 768px) 46vw, 92vw";

const FLICKR: &str = "https://www.flickr.com/photos/198236541@N06";

/// A photo hosted here. scripts/photo_tiles.py makes the files.
pub(crate) struct Photo {
    pub(crate) file: &'static str,
    /// size of the original in pixels
    pub(crate) size: (u32, u32),
    pub(crate) title: &'static str,
    pub(crate) alt: &'static str,
    pub(crate) spots: &'static [Spot],
}

/// Somewhere in a photo worth flying to, in pixels of the original
pub(crate) struct Spot {
    pub(crate) name: &'static str,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
}

const fn spot(name: &'static str, x: f64, y: f64, width: f64) -> Spot {
    Spot { name, x, y, width }
}

/// By time of day, from the middle of the night to late afternoon
pub(crate) static PHOTOS: [&Photo; 8] = [
    &STAR_TRAILS,
    &SALT_BLUE,
    &SALT_TRUCK,
    &SALT_SUN,
    &GREAT_BASIN,
    &OREGON_COAST,
    &FIRST_SNOW,
    &HAYSTACK,
];

pub(crate) static HAYSTACK: Photo = Photo {
    file: "haystack",
    size: (9568, 6376),
    title: "Oregon coast, September 2026",
    alt: "A huge dark sea stack against bright clouds, with silver surf in front of it",
    spots: &[spot("The person", 4850.0, 5050.0, 1800.0)],
};

pub(crate) static SALT_TRUCK: Photo = Photo {
    file: "salt-truck",
    size: (9504, 6336),
    title: "Salt flats, first light",
    alt: "A truck throwing up spray as it drives across flooded salt flats at dusk, two people wading in silhouette",
    spots: &[spot("The truck", 5892.0, 3548.0, 1900.0)],
};

pub(crate) static GREAT_BASIN: Photo = Photo {
    file: "great-basin",
    size: (9568, 6376),
    title: "Great Basin, October 2026",
    alt: "A stone spire on a grey ridge between tall spruces, under a pink and blue sky",
    spots: &[spot("The spire", 4688.0, 2800.0, 1900.0)],
};

pub(crate) static STAR_TRAILS: Photo = Photo {
    file: "star-trails",
    size: (9568, 6376),
    title: "Meteor shower, August 2026",
    alt: "Star trails turning around the left edge of a black sky, crossed by a few faint streaks",
    spots: &[],
};

pub(crate) static FIRST_SNOW: Photo = Photo {
    file: "first-snow",
    size: (6234, 3000),
    title: "First snow, October 2023",
    alt: "A mountain dusted with snow under low cloud, its lower slopes covered in red maples",
    spots: &[spot("The summit", 2868.0, 1417.0, 1560.0)],
};

pub(crate) static SALT_SUN: Photo = Photo {
    file: "salt-sun",
    size: (8956, 5971),
    title: "Salt flats, sunrise",
    alt: "The sun touching the horizon, mirrored in shallow water",
    spots: &[],
};

pub(crate) static SALT_BLUE: Photo = Photo {
    file: "salt-blue",
    size: (9504, 6336),
    title: "Salt flats, before sunrise",
    alt: "A mountain range reflected in still blue water after sunset",
    spots: &[],
};

pub(crate) static OREGON_COAST: Photo = Photo {
    file: "oregon-coast",
    size: (9363, 6055),
    title: "Oregon coast, September 2026",
    alt: "A long curve of beach seen from a forested cliff",
    spots: &[spot("The road", 1217.0, 2543.0, 1870.0)],
};

impl Photo {
    pub(crate) fn full(&self) -> (f64, f64) {
        (self.size.0 as f64, self.size.1 as f64)
    }

    pub(crate) fn src(&self, width: u32) -> String {
        format!("/photos/{}-{width}.avif", self.file)
    }

    fn srcset(&self) -> String {
        [800, 1600, 2800].map(|w| format!("{} {w}w", self.src(w))).join(", ")
    }
}

#[component]
fn PhotoLink(photo: &'static Photo, sizes: &'static str) -> impl IntoView {
    view! {
        <A href=format!("/photo/{}", photo.file)>
            <img
                srcset=photo.srcset()
                sizes=sizes
                src=photo.src(1600)
                alt=photo.alt
                width=photo.size.0
                height=photo.size.1
                loading="lazy"
            />
        </A>
    }
}

#[component]
fn PhotoGrid(size: Option<PhotoSize>, class: &'static str) -> impl IntoView {
    let pictures = Resource::new(|| (), move |_| get_pictures(size));
    view! {
        <Suspense fallback=|| view! { <p class="photo-note">"Loading photos"</p> }>
            {move || pictures.get().map(|result| match result {
                Ok(p) if !p.recent_pictures.is_empty() => view! {
                    <div class=class>
                        {p.recent_pictures.into_iter().map(|p| view! {
                            <a href=format!("{FLICKR}/{}/in/dateposted-public/", p.id)>
                                <img src=p.url alt=p.title loading="lazy" />
                            </a>
                        }).collect_view()}
                    </div>
                }.into_any(),
                _ => view! {
                    <p class="photo-note">
                        "Flickr isn't answering right now. You can "
                        <a href=FLICKR>"see the photos over there"</a>
                        " instead."
                    </p>
                }.into_any(),
            })}
        </Suspense>
    }
}

#[component]
pub(crate) fn Pictures() -> impl IntoView {
    view! {
        <Title text="Photos" />
        <PhotoHead photo=&STAR_TRAILS title="Photos" class="dark">
            <p>"Large, quiet places, in order of daylight. Open one and zoom right in, they go a long way down."</p>
            <PhotoCredit photo=&STAR_TRAILS />
        </PhotoHead>
        <div class="daylight">
            <div class="wrap photo-essay">
                // the first photo is the heading, and the last is the footer
                {PHOTOS[1..PHOTOS.len() - 1].iter().map(|photo| {
                    // the sunrise and the snow get the full width
                    let wide = ["salt-sun", "first-snow"].contains(&photo.file);
                    view! {
                        <figure class:wide=wide>
                            <PhotoLink photo sizes=if wide { WIDE } else { HALF } />
                            <figcaption>{photo.title}</figcaption>
                        </figure>
                    }
                }).collect_view()}
            </div>
        </div>
        <section class="wrap section">
            <div class="section-head">
                <h2>"Latest on Flickr"</h2>
                <a href=FLICKR>"See the full set"</a>
            </div>
            <PhotoGrid size=Some(PhotoSize::Large) class="photo-wall" />
        </section>
    }
}

#[component]
pub(crate) fn SmallPhotos() -> impl IntoView {
    view! {
        <div class="photo-strip">
            {[&FIRST_SNOW, &STAR_TRAILS, &SALT_SUN, &OREGON_COAST]
                .map(|photo: &'static Photo| view! { <PhotoLink photo sizes=if photo.file == "first-snow" { WIDE } else { HALF } /> })
                .collect_view()}
        </div>
    }
}

/// A photo filling its section from edge to edge
#[component]
pub(crate) fn Backdrop(photo: &'static Photo, #[prop(optional)] eager: bool) -> impl IntoView {
    view! {
        <img
            class="backdrop"
            srcset=photo.srcset()
            // cropped to fill, so on tall screens it's wider than the window
            sizes="max(100vw, 150vh)"
            src=photo.src(1600)
            alt=photo.alt
            width=photo.size.0
            height=photo.size.1
            loading=if eager { "eager" } else { "lazy" }
            fetchpriority=if eager { "high" } else { "auto" }
        />
    }
}

/// Says where a backdrop was taken, and opens it in the viewer
#[component]
pub(crate) fn PhotoCredit(
    photo: &'static Photo,
    /// Fly to the photo's first spot, with this as the link text
    #[prop(optional)]
    closer: Option<&'static str>,
) -> impl IntoView {
    let href = match closer {
        Some(_) => format!("/photo/{}?spot=0", photo.file),
        None => format!("/photo/{}", photo.file),
    };
    view! {
        <p class="credit">
            {photo.title}
            <A href=href>{closer.unwrap_or("Look around in it")}</A>
        </p>
    }
}

/// Page heading set in a photo. `class` is `dark` or `light`, for the photo it sits on.
#[component]
pub(crate) fn PhotoHead(
    photo: &'static Photo,
    title: &'static str,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <header class=format!("scene photo-top photo-head {class} head-{}", photo.file)>
            <Backdrop photo eager=true />
            <div class="wrap">
                <h1>{title}</h1>
                {children()}
            </div>
        </header>
    }
}
