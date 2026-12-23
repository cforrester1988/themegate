//! Turns a panic inside Shopify's library into an error.

use crate::core::crash;
use crate::core::error::Error;

pub fn catch_crash<T>(call: impl FnOnce() -> T) -> Result<T, Error> {
    crash::catch_crash(call).map_err(|message| {
        Error::new(format!(
            "Shopify's checks crashed, so the theme wasn't checked. Their message: {message}"
        ))
    })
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
