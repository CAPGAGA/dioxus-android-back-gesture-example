use std::time::{Instant, Duration};
use dioxus::prelude::*;
use tokio::sync::mpsc;

use crate::android::bridge::register_back_handler;

#[component]
pub fn GlobalBackHandler() -> Element {

    let navigator = use_navigator();

    use_effect(move || {
        // This effect runs only once when the component is created
        let (tx, mut rx) = mpsc::unbounded_channel::<()>();

        #[cfg(target_os = "android")]
        register_back_handler(tx);

        // Spawn a persistent task to listen for back-press events
        spawn(async move {
            let mut last_back: Option<Instant> = None;

            while rx.recv().await.is_some() {

                if navigator.can_go_back() {
                    navigator.go_back();
                    last_back = None;
                    continue;
                }

                let now = Instant::now();

                if last_back
                    .map(|t| now.duration_since(t) <= Duration::from_secs(2))
                    .unwrap_or(false)
                {
                    // TODO: Make your alert that user is exiting app here
                    info!("Exiting...");
                } else {
                    // TODO: Make your logic to exit app here
                    last_back = Some(now);
                    info!("Spawning toast...");
                }
            }
        });
    });

    // This component does not render any UI
    rsx! {}
}
