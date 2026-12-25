//! Renders the pages of a theme in one language.

use crate::core::engine::Engine;
use crate::core::engine::Render;
use crate::core::engine::Rendered;
use crate::core::engine::side_by_side::engines_for_this_computer;
use crate::core::error::Error;
use crate::core::page::PlacedPart;
use crate::core::page::ThemePages;
use crate::render::asked::Asked;
use crate::render::asked::who_is_asked_for;

pub struct LanguageRun {
    pub language: String,
    /// Whether it's the one that the theme is written in.
    pub is_default: bool,
    /// The first language of a run is the usual one. What it shows isn't repeated for others.
    pub is_first: bool,
    pub pages: ThemePages,
    /// Both are in the order of the pages' parts.
    pub asked: Vec<Asked>,
    pub results: Vec<Result<Rendered, Error>>,
}

impl LanguageRun {
    pub fn render(
        engine: &Engine,
        pages: ThemePages,
        language: &str,
        is_first: bool,
        is_default: bool,
    ) -> Result<LanguageRun, Error> {
        let renders: Vec<Render> = pages.parts.iter().map(|one| one.render.clone()).collect();
        let engines = engines_for_this_computer();
        let results = engine.render_side_by_side(&pages.shared, &renders, engines)?;
        Ok(LanguageRun {
            language: language.to_string(),
            is_default,
            is_first,
            asked: who_is_asked_for(&pages, &results),
            pages,
            results,
        })
    }

    /// Where a finding was seen, such as `templates/index.json (main), in fr`.
    pub fn place_of(&self, part: &PlacedPart) -> String {
        if self.is_default {
            part.place()
        } else {
            format!("{}, in {}", part.place(), self.language)
        }
    }

    /// Whether a finding here needs no special product, page or language.
    pub fn is_usual(&self, part: &PlacedPart) -> bool {
        self.is_first && part.state.is_none()
    }
}
