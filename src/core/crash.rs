//! Catches a panic, so one part that crashes doesn't take the rest of the run
//! with it. A panic is always a mistake in a program, Shopify's or ours.

use std::any::Any;
use std::panic;

/// The result of the call or, when it panicked, the panic's message.
pub fn catch_crash<T>(call: impl FnOnce() -> T) -> Result<T, String> {
    // The usual hook prints where the panic happened, which means nothing to a user.
    let usual_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    // Safe to assert, because nothing the call touched is used after a panic.
    let result = panic::catch_unwind(panic::AssertUnwindSafe(call));
    panic::set_hook(usual_hook);
    result.map_err(message_of)
}

/// `panic!("text")` carries a `&str`, and `panic!("{text}")` a `String`.
fn message_of(panic: Box<dyn Any + Send>) -> String {
    match panic.downcast::<String>() {
        Ok(text) => *text,
        Err(panic) => match panic.downcast::<&str>() {
            Ok(text) => text.to_string(),
            Err(_) => "none".to_string(),
        },
    }
}
