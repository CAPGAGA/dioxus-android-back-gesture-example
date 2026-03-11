use dioxus::prelude::*;
use crate::router::Route;

#[component]
pub fn Articles() -> Element {

    let navigator = use_navigator();

    rsx! {
        h1 { "Articles" }
        ul {
            li {
                onclick: move |_| {
                    match navigator.push(Route::Article { id: 1 }) {
                        None => println!("none"),
                        Some(e) => println!("{:?}", e),
                    }
                },
                "Article 1"
            }
            li {
                onclick: move |_| {
                    match navigator.push(Route::Article { id: 2 }) {
                        None => println!("none"),
                        Some(e) => println!("{:?}", e),
                    }
                },
                "Article 2"
            }
            li {
                onclick: move |_| {
                    match navigator.push(Route::Article { id: 3 }) {
                        None => println!("none"),
                        Some(e) => println!("{:?}", e),
                    }
                },
                "Article 3"
            }
        }
    }
}