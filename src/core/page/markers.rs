//! The values that only settings have, written so that theme_data.rb can tell them from
//! the store's data. setting_values.rb says how each one behaves.

use serde_json::Value;
use serde_json::json;

/// `value` depends on the kind, see `read_setting` in theme_data.rb.
fn setting(kind: &str, value: Value) -> Value {
    json!({ "$setting": kind, "value": value })
}

/// A value that gate can't know. The cause is shown to the user.
pub fn unknown(cause: impl Into<String>) -> Value {
    json!({ "$unknown": cause.into() })
}

/// A setting that picks something, such as a `product`, when nothing is picked.
pub fn nothing_chosen(setting_type: &str) -> Value {
    setting("nothing", json!(setting_type))
}

/// A setting for a text when nothing has been entered.
pub fn empty_text() -> Value {
    setting("empty_text", Value::Null)
}

/// The object with this ID, such as `product/linen-shirt`.
pub fn chosen(id: &str) -> Value {
    setting("chosen", json!(id))
}

pub fn chosen_list(items: Vec<Value>) -> Value {
    setting("list", json!(items))
}

/// A text that also has properties, such as the `type` of a link.
pub fn address(text: &str, properties: Value) -> Value {
    setting("address", json!({ "text": text, "properties": properties }))
}

/// Colors by their name.
pub fn palette(colors: Value) -> Value {
    setting("palette", colors)
}

/// Settings inside a value, as those of a color scheme.
pub fn settings(values: Value) -> Value {
    setting("settings", values)
}

/// What gate renders by itself, such as the template inside a layout. There is a comment in
/// its place, between `before` and `after`.
pub fn rendered_apart(what: &str, before: &str, after: &str) -> Value {
    json!({ "$rendered_apart": what, "before": before, "after": after })
}
