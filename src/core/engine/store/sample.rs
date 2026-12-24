//! The sample store that ships with gate: a small shop, invented for this project. It
//! has no texts or pictures from Shopify's themes or from a real store.

use super::Store;
use crate::core::error::Error;
use crate::core::objects::list::ObjectList;
use crate::core::shopify::source_text::SourceText;

const FILES: [(&str, &str); 4] = [
    ("content.json", include_str!("sample/content.json")),
    ("images.json", include_str!("sample/images.json")),
    ("products.json", include_str!("sample/products.json")),
    ("shop.json", include_str!("sample/shop.json")),
];

pub fn sample_store(list: &ObjectList) -> Result<Store, Error> {
    let files = FILES.map(|(name, text)| {
        let path = format!("the sample store's {name}");
        SourceText::new(&path, text.to_string())
    });
    // Only a newer list from Shopify can bring this about, since a test reads the files.
    Store::read(&files, list).map_err(|mistakes| {
        let lines: Vec<String> = mistakes.iter().map(ToString::to_string).collect();
        Error::new(lines.join("\n"))
    })
}
