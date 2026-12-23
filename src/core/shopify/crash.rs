//! Turns a panic inside Shopify's library into an error.

use std::any::Any;
use std::panic;

use crate::core::error::Error;

pub fn catch_crash<T>(call: impl FnOnce() -> T) -> Result<T, Error> {
    // The usual hook prints where the panic happened, which means nothing to a user.
    let usual_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    // Safe to assert, because nothing the call touched is used after a panic.
    let result = panic::catch_unwind(panic::AssertUnwindSafe(call));
    panic::set_hook(usual_hook);

    result.map_err(|panic| {
        let message = message_of(&*panic);
        Error::new(format!(
            "Shopify's checks crashed, so the theme wasn't checked. Their message: {message}"
        ))
    })
}

/// `panic!` gives its message as one of two kinds of text, or as something else.
fn message_of(panic: &(dyn Any + Send)) -> String {
    if let Some(text) = panic.downcast_ref::<&str>() {
        return (*text).to_string();
    }
    match panic.downcast_ref::<String>() {
        Some(text) => text.clone(),
        None => "none".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use theme_check::{Check, Checker, Create, Docs, MemoryFs, Severity};

    use super::catch_crash;

    static CRASHING: Check = Check {
        code: "Crashing",
        name: "Crashes on every file",
        aliases: &[],
        severity: Severity::Error,
        recommended: true,
        deprecated: false,
        schema: &[],
        create: Create::Liquid(|_| panic!("forced")),
    };

    #[test]
    fn a_crash_inside_the_library_becomes_an_error() {
        let files: MemoryFs = [("/theme/snippets/a.liquid", "a")].into_iter().collect();
        // With its own docs and schemas it leaves the shared object list alone.
        let checker = Checker::new()
            .docs(Docs::from_json("[]", "[]", "[]", "{}").unwrap())
            .schemas(Vec::new())
            .checks([&CRASHING]);

        let error = catch_crash(|| checker.run(&files, "/theme")).err().unwrap();

        let message = error.to_string();
        assert!(message.contains("Shopify's checks crashed"), "{message}");
        assert!(message.ends_with("forced"), "{message}");
    }
}
