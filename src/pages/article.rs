use dioxus::prelude::*;

#[component]
pub fn Article(id: u32) -> Element {
    rsx! {
        h1 { "Article {id}" }
    }
}