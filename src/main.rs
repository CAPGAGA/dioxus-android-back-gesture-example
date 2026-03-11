mod router;
// #[cfg(target_os = "android")]
mod android;
mod pages;

use dioxus::prelude::*;
use crate::router::Route;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}