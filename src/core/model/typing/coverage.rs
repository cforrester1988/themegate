//! Counts how many of the property reads could be decided, and why the others couldn't.

use std::collections::BTreeMap;

use crate::core::model::typing::follow::PropertyRead;
use crate::core::objects::list::Property;
use crate::core::objects::types::Type;

#[derive(Debug, Default, PartialEq)]
pub struct TypeCoverage {
    pub decided: usize,
    /// By the text of the reason.
    pub undecided: BTreeMap<&'static str, usize>,
}

impl TypeCoverage {
    pub fn count(reads: &[PropertyRead]) -> TypeCoverage {
        let mut coverage = TypeCoverage::default();
        for read in reads {
            // An item of a list isn't a property, and nothing has none to read.
            if read.key.is_number || read.owner == Type::Nothing {
                continue;
            }
            match read.property {
                Property::Unknown(reason) => {
                    *coverage.undecided.entry(reason.text()).or_default() += 1;
                }
                // `images[index]` is an item of a list as well.
                _ if read.key.name.is_none() => {}
                _ => coverage.decided += 1,
            }
        }
        coverage
    }
}

#[cfg(test)]
mod tests {
    use super::TypeCoverage;
    use crate::core::model::theme::read_liquid_files;
    use crate::core::model::theme::read_settings_schema;
    use crate::core::model::typing::test_themes::reads_in;
    use crate::core::model::typing::test_themes::reads_of_files;
    use crate::core::model::typing::test_themes::reference_folder;
    use crate::core::model::typing::test_themes::reference_objects;
    use crate::core::objects::reason::Reason;

    #[test]
    fn counts_named_properties_and_computed_names() {
        // `title`, `titel`, `images`, `width` and `metafields` are decided.
        let code = "{{ product.title }}{{ product.titel }}{{ product.images[0].width }}\
                    {{ product[key] }}{{ card.title.size }}\
                    {{ card[key] }}{{ card[0] }}{{ product.metafields.custom[key] }}\
                    {% assign x = nil %}{{ x.titel }}";
        let reads = reads_in(&[("layout/theme.liquid", code)], &reference_objects());
        let coverage = TypeCoverage::count(&reads);
        assert_eq!(coverage.decided, 5);
        let undecided = [
            (Reason::Undeclared.text(), 3),
            (Reason::ComputedName.text(), 1),
            (Reason::StoreDefinition.text(), 2),
        ];
        assert_eq!(coverage.undecided, undecided.into());
    }

    /// Far below this, something is broken. `cargo test -- --nocapture reference_themes`
    /// prints the figures.
    #[test]
    fn most_reads_in_the_reference_themes_are_decided() {
        let objects = reference_objects();
        for theme in ["horizon", "dawn"] {
            let folder = reference_folder().join(theme);
            let files = read_liquid_files(&folder).ok().unwrap();
            let settings = read_settings_schema(&folder);
            let reads = reads_of_files(&files, settings, &objects).concat();

            let coverage = TypeCoverage::count(&reads);
            let undecided: usize = coverage.undecided.values().sum();
            let total = coverage.decided + undecided;
            let percent = coverage.decided * 100 / total;
            println!("{theme}: {percent}% of {total} reads, {coverage:#?}");
            assert!(percent >= 60, "{theme}: {percent}%");
        }
    }
}
