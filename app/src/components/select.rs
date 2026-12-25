use leptos::{
    html::{Div, Input},
    prelude::*,
};
use leptos_use::use_element_hover;
use sublime_fuzzy::{FuzzySearch, Match, Scoring};
use web_sys::wasm_bindgen::JsCast;

use super::MatchFormatter;
pub(crate) fn fuzzy_search(query: &str, target: &str) -> Option<Match> {
    let scoring = Scoring::emphasize_distance();
    let search = FuzzySearch::new(query, target)
        .case_insensitive()
        .score_with(&scoring);
    search.best_match()
}

#[component]
pub fn Select<T, EF, N, L>(
    items: Signal<Vec<T>>,
    as_label: L,
    choice: Signal<Option<T>>,
    set_choice: SignalSetter<Option<T>>,
    children: EF,
) -> impl IntoView
where
    T: Clone + Eq + Send + Sync + 'static,
    EF: Fn(T) -> N + 'static + Copy + Send + Sync,
    N: IntoView + 'static,
    L: Fn(&T) -> String + 'static + Copy + Send + Sync,
{
    let (current_input, set_current_input) = signal("".to_string());
    let (has_focus, set_focused) = signal(false);
    let dropdown = NodeRef::<Div>::new();
    let input = NodeRef::<Input>::new();
    let hovered = use_element_hover(dropdown);
    let labels = Memo::new(move |_| {
        items.with(|i| {
            i.iter()
                .map(|i| as_label(i))
                .enumerate()
                .collect::<Vec<_>>()
        })
    });
    let search_results = Memo::new(move |_| {
        current_input.with(|input| {
            let mut results = labels.with(|s| {
                s.iter()
                    .filter_map(|(i, label)| {
                        fuzzy_search(input, label).map(|m| (*i, label.clone(), m))
                    })
                    .collect::<Vec<_>>()
            });
            results.sort_by_key(|(_, _, l)| l.score());
            results
                .into_iter()
                .map(|(i, l, _)| (i, l))
                .collect::<Vec<_>>()
        })
    });
    let final_result = Memo::new(move |_| {
        let search_results = search_results();
        if search_results.is_empty() {
            labels()
        } else {
            search_results
        }
    });
    // class="invisible"
    view! {
        <div class="relative">
            <input node_ref=input
                class:cursor=move || !has_focus()
                class="field" aria-label="Search cars"
                on:focus=move |_| set_focused(true)
                on:focusout=move |_| set_focused(false)
                on:input=move |e| { set_current_input(event_target_value(&e)); }
                prop:value=current_input />
            <div class="absolute top-2.5 left-3 select-none cursor-text" class:invisible=move || has_focus() || !current_input().is_empty() on:click=move |_| {
                if let Some(input) = input.get() {
                    let _ = input.focus();
                }
            }>
                {move || choice.with(|c| c.as_ref().map(as_label)).unwrap_or_else(|| "Pick a car".to_string())}
            </div>
            <div node_ref=dropdown class:invisible=move || !has_focus() && !hovered()
                class="focus-within:visible select-menu">
                <For each=final_result
                    key=move |(l, _)| *l
                    let:data
                >
                    <button class="flex flex-col w-full text-left" on:click=move |_| {
                        if let Some(item) = items.with(|i| i.get(data.0).cloned()) {
                            set_choice(Some(item));
                            input.get_untracked().unwrap().blur().unwrap();
                            set_focused(false);
                            set_current_input("".to_string());

                            if let Some(element) = document().active_element().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                                element.blur().unwrap();
                            }
                        }
                    }>
                        <div class="select-item" class:select-item-on=move || {
                            choice.with(|choice| choice.as_ref().and_then(|choice| items.with(|i| i.get(data.0).map(|item| item == choice)))).unwrap_or_default()
                        }>{items.with(|i| i.get(data.0).cloned()).map(|c| {move || {
                            let view = if let Some(m) = fuzzy_search(&current_input(), &data.1){
                                let target = data.1.clone();
                                view!{ <div class="flex flex-row"><span><MatchFormatter m=m target=target /></span></div> }.into_any()
                            } else {
                                view!{ <div class="flex flex-row">{data.1.clone()}</div>}.into_any()
                            };
                            view!{
                                {view}
                                {children(c.clone())}
                            }
                        }.into_any()})}</div>
                    </button>
                </For>
            </div>
        </div>
    }
}
