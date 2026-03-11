use dioxus::prelude::*;
use crate::android::component::GlobalBackHandler;
use crate::pages::articles::Articles;
use crate::pages::article::Article;


#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Wrapper)]
    #[route("/")]
    Articles,
    #[route("/article/:id")]
    Article { id: u16 },
}

#[component]
fn Wrapper() -> Element {
    rsx! {
        GlobalBackHandler {}
        Outlet::<Route> {}
    }
}
