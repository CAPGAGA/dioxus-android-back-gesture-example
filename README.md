# Dioxus Android Back Gesture Example

> This example was created and shared by the development team of [EcoYum](https://eco-yum.com/).

This example demonstrates a robust way to handle the Android back gesture (and physical back button) in a Dioxus application, integrating with the Dioxus router.

This implementation works with Dioxus 0.7.0 and above.

## How It Works: The Big Picture

The solution creates a bridge between the Android native UI layer and the Dioxus webview. The flow is as follows:

1.  **Android Gesture**: The user performs a back gesture or presses the back button.
2.  **`OnBackPressedCallback`**: A modern AndroidX callback in `MainActivity.kt` intercepts this event.
3.  **JNI Bridge**: Instead of performing a default action, the callback calls a Rust function (`onBack`) via the Java Native Interface (JNI).
4.  **Rust Channel**: The JNI function in Rust (`src/android/bridge.rs`) sends a message over an `mpsc` channel to signal that a back event occurred.
5.  **Dioxus Component**: A long-running `GlobalBackHandler` component (`src/android/component.rs`) listens on the receiving end of this channel.
6.  **Router Logic**: Upon receiving a signal, the component uses the Dioxus `use_navigator` hook to check if it can navigate back. If it can, it calls `navigator.go_back()`. If not, it triggers "press back again to exit" logic.

This approach ensures that the back gesture is handled idiomatically within the Dioxus router's state.

---

## Part 1: The Android Side (Kotlin)

To capture the back gesture, we must use a custom `MainActivity`.

### The Code: `android/MainActivity.kt`

```kotlin
package dev.dioxus.main

import android.os.Bundle
import androidx.activity.OnBackPressedCallback
import com.example.Ecoyum.BuildConfig // Adjust this to your project's BuildConfig

typealias BuildConfig = BuildConfig

class MainActivity : WryActivity() {

    // 1. Declare the external Rust function
    private external fun onBack()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        // 2. Create a callback to handle the back press
        val callback: OnBackPressedCallback = object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                // 3. Call the Rust function when the back button is pressed
                onBack()
            }
        }
        // 4. Add the callback to the dispatcher
        onBackPressedDispatcher.addCallback(this, callback)
    }
}
```

### Explanation

1.  **`private external fun onBack()`**: This declares a function that will be implemented in our Rust code. This is the entry point from Kotlin into Rust.
2.  **`OnBackPressedCallback`**: This is the standard, recommended way to intercept back button presses in modern Android development.
3.  **`handleOnBackPressed()`**: When the user triggers a back event, this method is invoked. We override it to call our `onBack()` JNI function, passing control to Rust.
4.  **`onBackPressedDispatcher.addCallback(...)`**: This registers our custom callback, ensuring it's used instead of the default back-press behavior (like closing the app immediately).

To make Dioxus use this file, you must specify it in your `Dioxus.toml`:
```toml
[application]
android_main_activity = "android/MainActivity.kt"
```

---

## Part 2: The Rust Side (Dioxus)

The Rust code is responsible for receiving the event from Android and applying the logic. This is split into a JNI bridge and a Dioxus component.

### The Bridge: `src/android/bridge.rs`

This file establishes the connection from Kotlin.

```rust
use std::sync::OnceLock;
use tokio::sync::mpsc::UnboundedSender;

// 1. A static, thread-safe channel sender
static BACK_TX: OnceLock<UnboundedSender<()>> = OnceLock::new();

// 2. The JNI function called by MainActivity.kt
#[no_mangle]
pub extern "C" fn Java_dev_dioxus_main_MainActivity_onBack(
    _env: jni::JNIEnv,
    _class: jni::objects::JClass,
) {
    if let Some(tx) = BACK_TX.get() {
        // 3. Send a signal that the back button was pressed
        let _ = tx.send(());
    }
}

// 4. A function to let our Dioxus app register the sender
pub fn register_back_handler(tx: UnboundedSender<()>) {
    let _ = BACK_TX.set(tx);
}
```
**Explanation:**
1.  A global `OnceLock` holds the sending part of a channel. This allows the JNI function (which can be called from any thread) to access it safely.
2.  The function name `Java_dev_dioxus_main_MainActivity_onBack` is critical. It must match the package, class, and function name from `MainActivity.kt` as per JNI conventions.
3.  When called, it sends a simple `()` message through the channel.
4.  The `register_back_handler` function allows our Dioxus component to give the sender to this bridge module when the app starts.

### The Component: `src/android/component.rs`

This component contains the actual logic. It doesn't render any UI.

```rust
#[component]
pub fn GlobalBackHandler() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        // 1. Create a channel
        let (tx, mut rx) = mpsc::unbounded_channel::<()>();

        // 2. Register the sender with the JNI bridge
        #[cfg(target_os = "android")]
        register_back_handler(tx);

        // 3. Spawn a task to listen for back-press events
        spawn(async move {
            while rx.recv().await.is_some() {
                // 4. If we can go back in the router, do it
                if navigator.can_go_back() {
                    navigator.go_back();
                    // ... reset exit logic
                } else {
                    // 5. Otherwise, handle the "press again to exit" case
                    // ...
                }
            }
        });
    });

    rsx! {}
}
```
**Explanation:**
1.  An `mpsc` channel is created when the component is first mounted.
2.  The sending half (`tx`) is passed to the JNI bridge via `register_back_handler`.
3.  A long-running task is spawned to listen on the receiving half (`rx`).
4.  When a message arrives, it checks the `navigator` state. If history exists, it navigates back.
5.  If the app is at the top-level page (`!navigator.can_go_back()`), it can implement other logic, such as showing a "Press back again to exit" toast.

---

## Part 3: How to Integrate Into Your App

1.  **Copy the Android Files**:
    *   Copy `android/MainActivity.kt` into your project's `android` folder.
    *   Update `Dioxus.toml` with `android_main_activity = "android/MainActivity.kt"`.

2.  **Copy the Rust Module**:
    *   Copy the entire `src/android` directory into your project's `src` folder.
    *   Add `#[cfg(target_os = "android")] mod android;` to your `main.rs` or `lib.rs`.

3.  **Add the `GlobalBackHandler` to Your Router**:
    *   In your router file, wrap the `<Outlet<Route> />` with the handler. This ensures it's always active.

    ```rust
    // src/router.rs
    use crate::android::component::GlobalBackHandler;

    #[component]
    fn Wrapper() -> Element {
        rsx! {
            // This component handles back gestures globally
            GlobalBackHandler {}
            // Your pages will render here
            Outlet::<Route> {}
        }
    }
    ```

4.  **Use the Navigator as Usual**:
    *   You're all set! The `GlobalBackHandler` will manage all back gestures. In your components, you only need to handle forward navigation.

    ```rust
    // Example of navigating forward
    use dioxus::prelude::*;
    use crate::router::Route;

    #[component]
    pub fn MyPage() -> Element {
        let navigator = use_navigator();
        rsx! {
            button {
                onclick: move |_| navigator.push(Route::SomeOtherPage {}),
                "Go to next page"
            }
        }
    }
    ```
