use std::sync::OnceLock;
use tokio::sync::mpsc::UnboundedSender;

static BACK_TX: OnceLock<UnboundedSender<()>> = OnceLock::new();

#[no_mangle]
pub extern "C" fn Java_dev_dioxus_main_MainActivity_onBack(
    _env: jni::JNIEnv,
    _class: jni::objects::JClass,
) {
    if let Some(tx) = BACK_TX.get() {
        let _ = tx.send(());
    }
}

/// Register sender from Dioxus runtime
pub fn register_back_handler(tx: UnboundedSender<()>) {
    let _ = BACK_TX.set(tx);
}



