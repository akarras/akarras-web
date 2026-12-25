//! Mash the button, get code. The code is the sand toy's actual source.
use leptos::prelude::*;

const SOURCE: &str = include_str!("toys/oxide.rs");
/// Lines already written when the page loads
const START: usize = 13;
const LINES_PER_PRESS: usize = 4;
/// Lines that fit in the window
const WINDOW: usize = 13;

const LABELS: [&str; 8] = [
    "Accept",
    "Yes",
    "Looks good",
    "Sure",
    "Keep going",
    "Yes, and don't ask again",
    "LGTM",
    "Accept all",
];

#[component]
pub(crate) fn Masher() -> impl IntoView {
    let total = SOURCE.lines().count();
    let presses = RwSignal::new(0usize);
    let written = move || (START + presses.get() * LINES_PER_PRESS).min(total);
    let done = move || written() == total;

    let code = move || {
        let end = written();
        let fresh = if presses.get() == 0 { end } else { end - LINES_PER_PRESS.min(end) };
        SOURCE
            .lines()
            .enumerate()
            .take(end)
            .skip(end.saturating_sub(WINDOW))
            .map(|(i, line)| {
                view! {
                    <span class="code-line" class:fresh={i >= fresh}>
                        <i>{i + 1}</i>
                        {line}
                    </span>
                }
            })
            .collect_view()
    };

    view! {
        <div class="masher">
            <pre aria-label="Source of the sand toy"><code>{code}</code></pre>
            <div class="masher-bar">
                <button
                    class="button"
                    on:click=move |_| presses.set(if done() { 0 } else { presses.get_untracked() + 1 })
                >
                    {move || if done() { "Ship it and start over" } else { LABELS[presses.get() % LABELS.len()] }}
                </button>
                <p>{move || format!("{} of {total} lines", written())}</p>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_is_long_enough_to_mash() {
        assert!(SOURCE.lines().count() > START + LINES_PER_PRESS * LABELS.len());
    }
}
