//! Answers what a metafield is and what its `value` holds, by its definition. The field of a
//! metaobject is a metafield too.
//!
//! From Shopify's TypeSystem.ts at 2c67a54: `metafieldDefinitionsObjectMap`,
//! `METAFIELD_TYPE_TO_TYPE`, `metafieldReturnType` and `customMetafieldTypeEntries`.

use crate::core::model::definition_file::Definition;
use crate::core::model::definitions::Answer;
use crate::core::model::definitions::belongs_to_an_app;
use crate::core::model::typing::context::Context;
use crate::core::model::typing::property::property_of;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;
use crate::core::objects::types::FieldName;
use crate::core::objects::types::Origin;
use crate::core::objects::types::Type;

/// What `product.metafields.custom.key` is. A metafield without a definition is unknown and
/// not missing, because `UndefinedMetafield` reports it and the other checks shouldn't.
pub fn metafield(kind: &str, namespace: &str, key: &str, context: &Context) -> Property {
    let reason = match context.definitions.metafield(kind, namespace, key) {
        Answer::Defined(definition) => {
            let name = FieldName::Metafield {
                kind: kind.to_string(),
                namespace: namespace.to_string(),
                key: key.to_string(),
            };
            return Property::Exists(defined_metafield(name, &definition));
        }
        Answer::NotDefined | Answer::NotInReducedFile
            if matches!(key, "size" | "first" | "last") =>
        {
            Reason::BuiltInName
        }
        Answer::NotDefined | Answer::NotInReducedFile => Reason::NoDefinition,
        Answer::NotRead if belongs_to_an_app(namespace) => Reason::AppDefinition,
        Answer::NotRead => Reason::DefinitionNotRead,
        Answer::Conflict => Reason::ConflictingDefinitions,
    };
    Property::Unknown(reason)
}

/// `value`, `type` or `list?` of a defined metafield. What only its value has is unknown and
/// not missing, because `MetafieldValue` reports that.
pub fn property_of_metafield(
    field: &FieldName,
    value: &Type,
    name: &str,
    context: &Context,
) -> Property {
    if name == "value" {
        return Property::Exists(value.with_origin(&Origin::Metafield(field.clone())));
    }
    let property = context.objects.property("metafield", name);
    let value_has_it = || matches!(property_of(value, Some(name), context), Property::Exists(_));
    if property == Property::Missing && value_has_it() {
        return Property::Unknown(Reason::OnlyOnValue);
    }
    property
}

pub fn defined_metafield(name: FieldName, definition: &Definition) -> Type {
    Type::Metafield {
        name,
        value: Box::new(type_of_value(definition)),
    }
}

fn type_of_value(definition: &Definition) -> Type {
    let type_name = definition.type_name.as_str();
    let item = type_name.strip_prefix("list.");
    let is_list = item.is_some();
    let item = item.unwrap_or(type_name);
    if matches!(item, "metaobject_reference" | "mixed_reference") {
        let target = type_of_target(definition);
        return if is_list {
            Type::References(Box::new(target))
        } else {
            target
        };
    }
    let its_type = type_of_one(item);
    if !is_list {
        return its_type;
    }
    match its_type {
        // It isn't a plain list, and only references to metaobjects are followed.
        Type::Object(_) if item.ends_with("_reference") => Type::Unknown(Reason::MetafieldType),
        Type::Unknown(reason) => Type::Unknown(reason),
        // Shopify's code leaves texts out here by accident: `url_reference` is a text, so texts
        // count as references there.
        known => Type::list_of(known),
    }
}

/// The metaobject that a reference points to. A mixed reference allows several types.
fn type_of_target(definition: &Definition) -> Type {
    let targets = definition.metaobjects.iter().flatten();
    let types: Vec<Type> = targets.cloned().map(Type::Metaobject).collect();
    if types.is_empty() {
        return Type::UnclearMetaobject(Reason::UnknownMetaobjectType);
    }
    Type::one_of(types)
}

fn type_of_one(type_name: &str) -> Type {
    match type_name {
        "single_line_text_field"
        | "multi_line_text_field"
        | "url_reference"
        | "date"
        | "date_time" => Type::Text,
        "number_integer" | "number_decimal" => Type::Number,
        "boolean" => Type::Boolean,
        "product_reference" => Type::object("product"),
        "collection_reference" => Type::object("collection"),
        "variant_reference" => Type::object("variant"),
        "page_reference" => Type::object("page"),
        "weight" | "volume" | "dimension" => Type::object("measurement"),
        "color" | "rating" | "money" => Type::object(type_name),
        _ => Type::Unknown(Reason::MetafieldType),
    }
}

#[cfg(test)]
mod tests {
    use crate::core::model::definitions::definitions_of;
    use crate::core::model::theme::theme_with_definitions;
    use crate::core::objects::reason::Reason;
    use crate::core::objects::types::Type;

    /// What `code` reads `probe` from, when the product has a metafield `custom.x` of this type.
    fn type_before_probe(type_name: &str, code: &str) -> Type {
        let definitions = format!(
            r#"{{ "version": 1, "source": null, "reduced": false,
                "read": {{ "metafields": ["product", "variant"], "metaobjects": false }},
                "metafields": {{ "product": {{ "custom": {{ "x": {{ "type": "{type_name}" }} }} }} }},
                "metaobjects": {{}} }}"#
        );
        let theme = theme_with_definitions(
            &[("sections/a.liquid", code)],
            definitions_of(&[("definitions.json", &definitions)]),
        );
        let reads = theme.types.unwrap().reads.into_iter();
        let mut probes = reads.filter(|placed| placed.read.key.name.as_deref() == Some("probe"));
        probes.next().unwrap().read.owner
    }

    #[test]
    fn a_value_has_the_type_of_its_definition() {
        let measurement = Type::object("measurement");
        let not_known = Type::Unknown(Reason::MetafieldType);
        // These definitions have no targets.
        let no_target = Type::UnclearMetaobject(Reason::UnknownMetaobjectType);
        for (type_name, expected) in [
            ("single_line_text_field", Type::Text),
            ("multi_line_text_field", Type::Text),
            ("url_reference", Type::Text),
            ("date", Type::Text),
            ("date_time", Type::Text),
            ("number_integer", Type::Number),
            ("number_decimal", Type::Number),
            ("product_reference", Type::object("product")),
            ("collection_reference", Type::object("collection")),
            ("variant_reference", Type::object("variant")),
            ("page_reference", Type::object("page")),
            ("metaobject_reference", no_target.clone()),
            ("boolean", Type::Boolean),
            ("color", Type::object("color")),
            ("weight", measurement.clone()),
            ("volume", measurement.clone()),
            ("dimension", measurement),
            ("rating", Type::object("rating")),
            ("money", Type::object("money")),
            ("json", not_known.clone()),
            ("mixed_reference", no_target.clone()),
            (
                "list.metaobject_reference",
                Type::References(Box::new(no_target)),
            ),
            ("rich_text_field", not_known.clone()),
            ("file_reference", not_known.clone()),
            // Not in Shopify's mapping.
            ("disclosure_reference", not_known.clone()),
            ("list.number_integer", Type::list_of(Type::Number)),
            // Shopify's own code doesn't know this one.
            ("list.single_line_text_field", Type::list_of(Type::Text)),
            ("list.product_reference", not_known.clone()),
            ("list.file_reference", not_known),
        ] {
            let code = "{{ product.metafields.custom.x.value.probe }}";
            assert_eq!(type_before_probe(type_name, code), expected, "{type_name}");
        }
    }

    #[test]
    fn a_metafield_is_followed_through_names_loops_and_branches() {
        for (code, expected) in [
            (
                "{% assign m = product.metafields %}{% assign n = m.custom %}\
                 {% for item in n['x'].value %}{{ item.probe }}{% endfor %}",
                Type::Text,
            ),
            ("{{ product.metafields.custom.x.type.probe }}", Type::Text),
            (
                "{{ product.metafields.custom.x.list?.probe }}",
                Type::Boolean,
            ),
            // Only products have it, so there's no other type it can have.
            (
                "{% if a %}{% assign o = product %}{% else %}{% assign o = variant %}{% endif %}\
                 {{ o.metafields.custom.x.value.size.probe }}",
                Type::Number,
            ),
            (
                "{{ product.metafields.custom.y.probe }}",
                Type::Unknown(Reason::NoDefinition),
            ),
        ] {
            let found = type_before_probe("list.single_line_text_field", code);
            assert_eq!(found, expected, "{code}");
        }
    }
}
