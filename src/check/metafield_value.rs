//! `MetafieldValue` reports code that uses a metafield, or the field of a metaobject, in a way
//! that its definition rules out: without `.value`, or compared with something that it never
//! holds. Liquid gives no error for it, so the page takes the wrong branch.

use crate::check::computed_key::judge_read;
use crate::check::from_callers::verdict_from_callers;
use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::similar_name::closest_spelling;
use crate::check::undefined_metafield::IMPORT_AGAIN;
use crate::core::model::definitions::Definitions;
use crate::core::model::theme::ThemeModel;
use crate::core::model::typing::follow::TypedComparison;
use crate::core::model::typing::follow::TypedOperand;
use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::model::typing::theme_types::PlacedComparison;
use crate::core::model::typing::with_callers::FromCallers;
use crate::core::objects::types::FieldName;
use crate::core::objects::types::Origin;
use crate::core::objects::types::Type;
use crate::core::report::Place;
use crate::core::report::Severity;
use crate::core::shopify::expressions::Expression;
use crate::core::shopify::steps::Operand;

pub const CHECK: OwnCheck = OwnCheck {
    name: "MetafieldValue",
    severity: Severity::Warning,
    is_on_by_default: false,
    uses_types: true,
    looks_at: "comparisons and loops with metafields",
    run: |theme, _| run(theme),
};

const NOT_WRITTEN_OUT: &str = "it's compared with something that isn't written out";
const CHANGED: &str = "the value went through a filter or into another text";
const DIFFERENT_CHOICES: &str = "the definitions files have different choices";
const HOLDS_MORE: &str = "the name can also hold something that isn't from a metafield";
const WITHOUT_VALUE: &str = "Shopify doesn't say what a metafield without `.value` does here";
const OBJECT: &str = "Shopify doesn't say what an object from a metafield equals";
const OTHER_OPERATOR: &str = "gate doesn't know this kind of comparison";
const EMPTY_TEXT: &str = "Shopify doesn't say whether an empty metafield equals an empty text";

/// More of them would hide the rest of the message.
const MOST_CHOICES: usize = 10;
const LONGEST_CHOICE: usize = 40;

const COUNT_ITEMS: &str = "Compare its `.size` for the number of items.";

/// What the definition says about one use of a metafield.
enum Judgement {
    Fine,
    Unchecked(&'static str),
    Wrong(Mistake),
}

struct Mistake {
    message: String,
    hint: String,
    /// Whether to mark what the metafield is compared with, and not the metafield.
    is_about_literal: bool,
}

/// A comparison of a value with something that's written out.
struct Comparison<'a> {
    operator: &'a str,
    literal: &'a Operand,
    definitions: &'a Definitions,
}

fn run(theme: &ThemeModel) -> Vec<Looked> {
    let mut looked = Vec::new();
    let Some(types) = &theme.types else {
        return looked;
    };
    let definitions = &types.definitions;
    let mut reported = Vec::new();
    for placed in &types.comparisons {
        let Some((place, judgement)) = look_at_comparison(placed, definitions) else {
            continue;
        };
        // `{% case product.metafields.custom.new %}` lacks `.value` once, not for each `when`.
        if let Judgement::Wrong(mistake) = &judgement {
            let this_one = (place.clone(), mistake.message.clone());
            if reported.contains(&this_one) {
                continue;
            }
            reported.push(this_one);
        }
        looked.push(to_looked(place, judgement, placed.from_callers.as_ref()));
    }
    for placed in &types.loops {
        if let Some(judgement) = judge_loop(&placed.list, definitions) {
            let callers = placed.from_callers.as_ref();
            looked.push(to_looked(placed.place.clone(), judgement, callers));
        }
    }
    for placed in &types.reads {
        let judge = |read: &PropertyRead| judge_property(read, definitions).map(to_verdict);
        if let Some(verdict) = judge_read(&placed.read, judge) {
            looked.push(Looked {
                place: placed.place.clone(),
                verdict: verdict_from_callers(verdict, placed.from_callers.as_ref()),
            });
        }
    }
    looked
}

fn to_looked(place: Place, judgement: Judgement, callers: Option<&FromCallers>) -> Looked {
    Looked {
        place,
        verdict: verdict_from_callers(to_verdict(judgement), callers),
    }
}

fn to_verdict(judgement: Judgement) -> Verdict {
    match judgement {
        Judgement::Fine => Verdict::Fine,
        Judgement::Unchecked(reason) => Verdict::Unchecked(reason),
        Judgement::Wrong(mistake) => Verdict::Mistake {
            message: mistake.message,
            hint: Some(mistake.hint),
        },
    }
}

/// Nothing when neither side is from a metafield.
fn look_at_comparison(
    placed: &PlacedComparison,
    definitions: &Definitions,
) -> Option<(Place, Judgement)> {
    let TypedComparison {
        left,
        operator,
        right,
    } = &placed.comparison;
    let value_is_left = is_from_metafield(left);
    if !value_is_left && !is_from_metafield(right) {
        return None;
    }
    let (value, value_place, other, other_place) = if value_is_left {
        (left, &placed.left, right, &placed.right)
    } else {
        (right, &placed.right, left, &placed.left)
    };

    let comparison = Comparison {
        operator,
        literal: &other.operand,
        definitions,
    };
    let judgement = if *operator == "contains" && !value_is_left {
        // `'s, m' contains size` looks for the value in a text.
        Judgement::Unchecked(OTHER_OPERATOR)
    } else {
        comparison.judge(&value.its_type)
    };
    let place = match &judgement {
        Judgement::Wrong(mistake) if mistake.is_about_literal => other_place,
        _ => value_place,
    };
    Some((place.clone(), judgement))
}

fn is_from_metafield(side: &TypedOperand) -> bool {
    let is_unknown = matches!(side.its_type, Type::Unknown(_));
    side.its_type.is_from_metafield() || is_unknown && reads_metafields(&side.operand)
}

/// Such as `card.metafields.custom.size.value`, when it isn't known what a card is.
fn reads_metafields(side: &Operand) -> bool {
    match &side.expression {
        Expression::Lookup(lookup) => {
            let mut keys = lookup.keys.iter();
            keys.any(|key| key.name.as_deref() == Some("metafields"))
        }
        _ => false,
    }
}

/// It's only wrong when it's wrong for each thing that the value can be.
fn judge_each(its_type: &Type, judge: impl Fn(&Type) -> Judgement) -> Judgement {
    let mut mistakes: Vec<Mistake> = Vec::new();
    let mut unchecked = None;
    for one in its_type.possible() {
        match judge(one) {
            Judgement::Fine => return Judgement::Fine,
            Judgement::Unchecked(reason) => unchecked = Some(reason),
            Judgement::Wrong(mistake) => mistakes.push(mistake),
        }
    }
    if let Some(reason) = unchecked {
        return Judgement::Unchecked(reason);
    }
    let messages: Vec<String> = mistakes.iter().map(|one| one.message.clone()).collect();
    match mistakes.into_iter().next() {
        Some(first) => Judgement::Wrong(Mistake {
            message: messages.join(" "),
            ..first
        }),
        None => Judgement::Fine,
    }
}

impl Comparison<'_> {
    fn judge(&self, value: &Type) -> Judgement {
        match self.literal.expression {
            // `blank`, `empty` and `nil`
            Expression::Nothing => return Judgement::Fine,
            Expression::Text(_) if self.literal.written.is_empty() => {
                return Judgement::Unchecked(EMPTY_TEXT);
            }
            Expression::Text(_) | Expression::Number | Expression::Boolean => {}
            Expression::Lookup(_) | Expression::Range | Expression::Filtered { .. } => {
                return Judgement::Unchecked(NOT_WRITTEN_OUT);
            }
        }
        judge_each(value, |one| match one {
            Type::Unknown(reason) => Judgement::Unchecked(reason.text()),
            Type::ValueOf(stored) => match (&stored.origin, &stored.holds) {
                (Origin::Changed, _) => Judgement::Unchecked(CHANGED),
                (Origin::Unsure, _) => Judgement::Unchecked(HOLDS_MORE),
                (Origin::Metafield(_), Type::Unknown(reason)) => {
                    Judgement::Unchecked(reason.text())
                }
                (Origin::Metafield(field), holds) => self.judge_value(field, holds),
            },
            Type::Metafield { name, value } => self.judge_without_value(name, value),
            _ => Judgement::Unchecked(HOLDS_MORE),
        })
    }

    fn judge_value(&self, field: &FieldName, holds: &Type) -> Judgement {
        let is_same_kind = is_kind_of(&self.literal.expression, holds);
        match (self.operator, holds) {
            ("==" | "!=", Type::Text) if is_same_kind => self.judge_choice(field, false),
            ("==" | "!=", Type::Number | Type::Boolean) if is_same_kind => Judgement::Fine,
            ("==" | "!=", Type::Text | Type::Number | Type::Boolean | Type::List(_)) => {
                self.wrong_kind(field, holds)
            }
            ("<" | "<=" | ">" | ">=", Type::Text | Type::Number) if is_same_kind => Judgement::Fine,
            ("<" | "<=" | ">" | ">=", Type::Text | Type::Number | Type::List(_)) => {
                self.wrong_kind(field, holds)
            }
            // Liquid turns what it looks for in a text into a text.
            ("contains", Type::Text) => self.judge_choice(field, true),
            ("contains", Type::List(item)) => match item.as_ref() {
                Type::Text if is_kind_of(&self.literal.expression, item) => {
                    self.judge_choice(field, false)
                }
                item if is_kind_of(&self.literal.expression, item) => Judgement::Fine,
                Type::Text | Type::Number | Type::Boolean => self.wrong_kind(field, item),
                _ => Judgement::Unchecked(OBJECT),
            },
            ("==" | "!=", _) => Judgement::Unchecked(OBJECT),
            _ => Judgement::Unchecked(OTHER_OPERATOR),
        }
    }

    /// Shopify documents that the metafield is an object, whose `value` has the value. So it
    /// isn't `true`, and a list can't be looped over. Printed, it gives the value as a text,
    /// and nothing says whether a comparison uses that text. So what's reported here is
    /// wrong for both the object and the text.
    fn judge_without_value(&self, field: &FieldName, value: &Type) -> Judgement {
        match (self.operator, &self.literal.expression, value) {
            ("==" | "!=", Expression::Boolean, Type::Boolean) => {
                return Judgement::Wrong(Mistake {
                    message: format!(
                        "The {} is compared with a boolean without `.value`, so it never equals it. \
                         It's a `boolean` in {}.",
                        name_of(field),
                        self.files(field)
                    ),
                    hint: "Compare its `.value`.".to_string(),
                    is_about_literal: false,
                });
            }
            ("==" | "!=", Expression::Boolean, Type::Text | Type::Number) => {
                return self.wrong_kind(field, value);
            }
            ("==" | "!=", Expression::Text(_), Type::Text) => {
                if let Judgement::Wrong(mistake) = self.judge_choice(field, false) {
                    return Judgement::Wrong(mistake);
                }
            }
            ("contains", _, Type::Text) => {
                if let Judgement::Wrong(mistake) = self.judge_choice(field, true) {
                    return Judgement::Wrong(mistake);
                }
            }
            _ => {}
        }
        Judgement::Unchecked(WITHOUT_VALUE)
    }

    /// `part_is_enough` is for `contains` on a text.
    fn judge_choice(&self, field: &FieldName, part_is_enough: bool) -> Judgement {
        let Some(choices) = self.definitions.choices(field) else {
            return Judgement::Unchecked(DIFFERENT_CHOICES);
        };
        let choices: Vec<String> = choices.into_iter().collect();
        let written = &self.literal.written;
        let fits =
            |choice: &String| choice == written || part_is_enough && choice.contains(written);
        if choices.is_empty() || choices.iter().any(fits) {
            return Judgement::Fine;
        }
        let hint = match closest_choice(written, &choices) {
            Some(choice) => format!("Did you mean `{choice}`? {IMPORT_AGAIN}"),
            None => IMPORT_AGAIN.to_string(),
        };
        let written = shorten(written);
        let name = name_of(field);
        let files = self.files(field);
        let problem = if part_is_enough {
            format!("None of the choices of the {name} in {files} contains `{written}`.")
        } else {
            format!("`{written}` isn't one of the choices of the {name} in {files}.")
        };
        Judgement::Wrong(Mistake {
            message: format!("{problem} They are {}.", list_choices(&choices)),
            hint,
            is_about_literal: true,
        })
    }

    /// With `contains`, `holds` is what each item of the list is.
    fn wrong_kind(&self, field: &FieldName, holds: &Type) -> Judgement {
        let is_list = matches!(holds, Type::List(_));
        let kind = match (self.operator, holds) {
            ("contains", Type::Text) => "texts",
            ("contains", Type::Number) => "numbers",
            ("contains", _) => "booleans",
            (_, Type::Text) => "a text",
            (_, Type::Number) => "a number",
            (_, Type::Boolean) => "a boolean",
            _ => "a list",
        };
        let other = match self.literal.expression {
            Expression::Text(_) => "a text",
            Expression::Number => "a number",
            _ => "a boolean",
        };
        Judgement::Wrong(Mistake {
            message: format!(
                "The {} holds {kind}, by its definition in {}, so comparing it with {other} never \
                 works.",
                name_of(field),
                self.files(field)
            ),
            hint: self.hint_on_kind(holds),
            // With a list every value of a `case` is wrong for the same reason.
            is_about_literal: !is_list,
        })
    }

    fn hint_on_kind(&self, holds: &Type) -> String {
        let written = &self.literal.written;
        let without_quotes = match holds {
            Type::Number => written.parse::<f64>().is_ok(),
            Type::Boolean => written == "true" || written == "false",
            _ => false,
        };
        match (holds, &self.literal.expression) {
            _ if without_quotes => format!("Write `{written}` without quotes."),
            (Type::List(_), Expression::Number) => COUNT_ITEMS.to_string(),
            (Type::List(_), _) if self.operator.starts_with(['<', '>']) => COUNT_ITEMS.to_string(),
            (Type::List(_), _) => "Loop over it, or use `contains`.".to_string(),
            (_, Expression::Boolean) => {
                "To see whether it has a value, compare it with `blank`.".to_string()
            }
            (Type::Text, Expression::Number) => format!("Write `'{written}'`, with quotes."),
            _ => IMPORT_AGAIN.to_string(),
        }
    }

    fn files(&self, field: &FieldName) -> String {
        self.definitions.files_with(field).join(" and ")
    }
}

fn is_kind_of(literal: &Expression, holds: &Type) -> bool {
    matches!(
        (literal, holds),
        (Expression::Text(_), Type::Text)
            | (Expression::Number, Type::Number)
            | (Expression::Boolean, Type::Boolean)
    )
}

/// Nothing when the loop isn't over something from a metafield.
fn judge_loop(list: &TypedOperand, definitions: &Definitions) -> Option<Judgement> {
    if !is_from_metafield(list) {
        return None;
    }
    Some(judge_each(&list.its_type, |one| match one {
        Type::Unknown(reason) => Judgement::Unchecked(reason.text()),
        Type::ValueOf(stored) => match stored.origin {
            // Shopify may not say what the value holds, but the code does read the value.
            Origin::Metafield(_) => Judgement::Fine,
            // Whether it had its `.value` before the filter isn't known any more.
            Origin::Changed => Judgement::Unchecked(CHANGED),
            Origin::Unsure => Judgement::Unchecked(HOLDS_MORE),
        },
        Type::Metafield { name, .. } if is_list(name, definitions) => Judgement::Wrong(Mistake {
            message: format!(
                "The {} is looped over without `.value`, so it doesn't go over the list's items. \
                 It's a list in {}.",
                name_of(name),
                definitions.files_with(name).join(" and ")
            ),
            hint: "Loop over its `.value`.".to_string(),
            is_about_literal: false,
        }),
        Type::Metafield { .. } => Judgement::Unchecked(WITHOUT_VALUE),
        _ => Judgement::Unchecked(HOLDS_MORE),
    }))
}

/// The type alone doesn't tell: what a list of products holds is unknown.
fn is_list(field: &FieldName, definitions: &Definitions) -> bool {
    let definition = definitions.definition(field);
    definition.is_some_and(|definition| definition.type_name.starts_with("list."))
}

/// Only for `product.metafields.custom.photo.width`, where the value has a `width`. The other
/// checks judge every other read.
fn judge_property(read: &PropertyRead, definitions: &Definitions) -> Option<Judgement> {
    if read.only_on_value_of.is_empty() {
        return None;
    }
    let property = read.key.name.as_ref()?;
    let messages = read.only_on_value_of.iter().map(|field| {
        format!(
            "The {} has no property `{property}`. Its value has, by the definition in {}.",
            name_of(field),
            definitions.files_with(field).join(" and ")
        )
    });
    Some(Judgement::Wrong(Mistake {
        message: messages.collect::<Vec<String>>().join(" "),
        hint: format!("Read `.value.{property}`."),
        is_about_literal: false,
    }))
}

fn name_of(field: &FieldName) -> String {
    match field {
        FieldName::Metafield {
            kind,
            namespace,
            key,
        } => format!("metafield `{kind}.metafields.{namespace}.{key}`"),
        FieldName::MetaobjectField { metaobject, field } => {
            format!("field `{field}` of the metaobject `{metaobject}`")
        }
    }
}

fn closest_choice(written: &str, choices: &[String]) -> Option<String> {
    let in_other_case = choices
        .iter()
        .find(|choice| choice.to_lowercase() == written.to_lowercase());
    let names: Vec<&str> = choices.iter().map(String::as_str).collect();
    in_other_case
        .cloned()
        .or_else(|| closest_spelling(written, &names))
}

fn list_choices(choices: &[String]) -> String {
    let shown = choices.iter().take(MOST_CHOICES);
    let shown: Vec<String> = shown
        .map(|choice| format!("`{}`", shorten(choice)))
        .collect();
    let shown = shown.join(", ");
    match choices.len().saturating_sub(MOST_CHOICES) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= LONGEST_CHOICE {
        return text.to_string();
    }
    let start: String = text.chars().take(LONGEST_CHOICE).collect();
    format!("{start}…")
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::check::own_check::Verdict;
    use crate::core::model::definitions::Definitions;
    use crate::core::model::definitions::definitions_of;
    use crate::core::model::theme::theme_with_definitions;

    const STORE: &str = r#"{
        "version": 1, "source": "example.myshopify.com", "reduced": false,
        "read": { "metafields": ["product", "variant"], "metaobjects": true },
        "metafields": {
            "product": { "custom": {
                "fit": { "type": "single_line_text_field", "choices": ["slim", "regular", "Wide"] },
                "sizes": { "type": "list.single_line_text_field", "choices": ["s", "m", "l"] },
                "note": { "type": "single_line_text_field" },
                "stock": { "type": "number_integer" },
                "years": { "type": "list.number_integer" },
                "new": { "type": "boolean" },
                "photo": { "type": "color" },
                "data": { "type": "json" },
                "related": { "type": "list.product_reference" },
                "maker": { "type": "metaobject_reference", "metaobjects": ["maker"] }
            } },
            "variant": { "custom": {
                "fit": { "type": "single_line_text_field", "choices": ["slim", "loose"] },
                "note": { "type": "boolean" }
            } }
        },
        "metaobjects": { "maker": {
            "rank": { "type": "single_line_text_field", "choices": ["gold", "silver"] },
            "active": { "type": "boolean" },
            "tags": { "type": "list.single_line_text_field" }
        } }
    }"#;
    const FILE: &str = "store.json (from example.myshopify.com)";
    const REFRESH: &str = "If the store has it, save and import the definitions again.";
    /// Gives `x` a product in one case and a variant in the other.
    const EITHER: &str = "{% if a %}{% assign x = product %}{% else %}\
                          {% assign x = product.selected_variant %}{% endif %}";

    fn store() -> Definitions {
        definitions_of(&[("store.json", STORE)])
    }

    /// Each verdict with the code that it marks: `fine`, a message with its hint, or why it
    /// isn't checked. A word `m.` in the code stands for `product.metafields.custom.`.
    fn marked_verdicts(code: &str, definitions: Definitions) -> Vec<(String, String)> {
        marked_verdicts_in("sections/a.liquid", code, definitions)
    }

    fn marked_verdicts_in(
        path: &str,
        code: &str,
        definitions: Definitions,
    ) -> Vec<(String, String)> {
        let code = code.replace(" m.", " product.metafields.custom.");
        let theme = theme_with_definitions(&[(path, &code)], definitions);
        let mut verdicts = Vec::new();
        for looked in run(&theme) {
            let marked = &code[looked.place.start.column - 1..looked.place.end.column - 1];
            let verdict = match looked.verdict {
                Verdict::Fine => "fine".to_string(),
                Verdict::Mistake { message, hint } => format!("{message} {}", hint.unwrap()),
                Verdict::Unchecked(reason) => reason.to_string(),
            };
            verdicts.push((marked.to_string(), verdict));
        }
        verdicts
    }

    fn verdicts(code: &str) -> Vec<String> {
        let marked = marked_verdicts(code, store()).into_iter();
        marked.map(|(_, verdict)| verdict).collect()
    }
    /// The code has one use of a metafield, which is wrong.
    fn mistake(code: &str) -> (String, String) {
        let marked = marked_verdicts(code, store());
        assert_eq!(marked.len(), 1, "{code}: {marked:?}");
        marked.into_iter().next().unwrap()
    }

    fn pair(marked: &str, verdict: String) -> (String, String) {
        (marked.to_string(), verdict)
    }

    fn not_a_choice(name: &str, written: &str, choices: &str, hint: &str) -> String {
        format!(
            "`{written}` isn't one of the choices of the {name} in {FILE}. They are {choices}. \
             {hint}{REFRESH}"
        )
    }

    const FIT: &str = "metafield `product.metafields.custom.fit`";
    const FIT_CHOICES: &str = "`Wide`, `regular`, `slim`";
    const HINT: &str = "Did you mean `regular`? ";

    #[test]
    fn a_text_that_is_not_a_choice_is_reported_in_every_kind_of_comparison() {
        for code in [
            "{% if m.fit.value == 'CHOICE' %}{% endif %}",
            "{% if 'CHOICE' == m.fit.value %}{% endif %}",
            "{% if m.fit.value != 'CHOICE' %}{% endif %}",
            "{% unless m.fit.value == 'CHOICE' %}{% endunless %}",
            "{% if a %}{% elsif b and m.fit.value == \"CHOICE\" or c %}{% endif %}",
            "{% case m.fit.value %}{% when 'CHOICE' %}{% endcase %}",
            "{% liquid if m.fit.value == 'CHOICE'\n endif %}",
            "{% assign f = product.metafields['custom']['fit'].value %}\
             {% if f == 'CHOICE' %}{% endif %}",
            "{% assign f = m.fit.value | append: '' %}{% if f == 'CHOICE' %}{% endif %}",
            "{% assign f = m.fit.value | prepend: '' %}{% if f == 'CHOICE' %}{% endif %}",
            "{% assign is_it = m.fit.value == 'CHOICE' %}",
            // Without `.value` it's wrong too, whatever a metafield itself equals.
            "{% if m.fit == 'CHOICE' %}{% endif %}",
        ] {
            let right = verdicts(&code.replace("CHOICE", "regular"));
            assert_eq!(right.len(), 1, "{code}");
            let is_bare = code.contains("m.fit ==");
            let expected = if is_bare {
                super::WITHOUT_VALUE
            } else {
                "fine"
            };
            assert_eq!(right, [expected], "{code}");
            let expected = not_a_choice(FIT, "regulr", FIT_CHOICES, HINT);
            let (marked, verdict) = mistake(&code.replace("CHOICE", "regulr"));
            assert_eq!(verdict, expected, "{code}");
            assert_eq!(marked.trim_matches(['\'', '"']), "regulr", "{code}");
        }
    }

    #[test]
    fn each_value_of_a_when_is_compared() {
        let code = "{% case m.fit.value %}{% when 'slim' or 'x1' %}{% when 'x2', 'Wide' %}\
                    {% else %}{% if m.fit.value == 'x3' %}{% endif %}{% endcase %}";
        let wrong = |written: &str| {
            let verdict = not_a_choice(FIT, written, FIT_CHOICES, "");
            pair(&format!("'{written}'"), verdict)
        };
        let fine = pair("product.metafields.custom.fit.value", "fine".to_string());
        let expected = [fine.clone(), wrong("x1"), wrong("x2"), fine, wrong("x3")];
        assert_eq!(marked_verdicts(code, store()), expected);
    }

    #[test]
    fn capitals_count_and_the_hint_knows_them() {
        let (_, verdict) = mistake("{% if m.fit.value == 'SLIM' %}{% endif %}");
        let hint = "Did you mean `slim`? ";
        assert_eq!(verdict, not_a_choice(FIT, "SLIM", FIT_CHOICES, hint));
    }

    #[test]
    fn the_items_of_a_list_have_its_choices() {
        let sizes = "metafield `product.metafields.custom.sizes`";
        for code in [
            "{% for s in m.sizes.value %}{% if s == 'CHOICE' %}{% endif %}{% endfor %}",
            "{% assign all = m.sizes.value %}{% for s in all %}{% assign t = s %}\
             {% case t %}{% when 'CHOICE' %}{% endcase %}{% endfor %}",
            "{% if m.sizes.value.first == 'CHOICE' %}{% endif %}",
            "{% if m.sizes.value[0] == 'CHOICE' %}{% endif %}",
        ] {
            // The loop itself comes after the comparison.
            let first = |choice: &str| verdicts(&code.replace("CHOICE", choice)).remove(0);
            assert_eq!(first("s"), "fine", "{code}");
            assert_eq!(
                first("xl"),
                not_a_choice(sizes, "xl", "`l`, `m`, `s`", ""),
                "{code}"
            );
        }
        let (_, verdict) = mistake("{% if m.sizes.value contains 'xl' %}{% endif %}");
        assert_eq!(verdict, not_a_choice(sizes, "xl", "`l`, `m`, `s`", ""));
        let right = "{% if m.sizes.value contains 'm' %}{% endif %}";
        assert_eq!(verdicts(right), ["fine"]);
    }

    #[test]
    fn a_part_of_a_choice_is_enough_for_contains_on_a_text() {
        for (written, is_right) in [("reg", true), ("zzz", false)] {
            let found = verdicts(&format!(
                "{{% if m.fit.value contains '{written}' %}}{{% endif %}}"
            ));
            let wrong = format!(
                "None of the choices of the {FIT} in {FILE} contains `zzz`. They are \
                 {FIT_CHOICES}. {REFRESH}"
            );
            let expected = if is_right { "fine".to_string() } else { wrong };
            assert_eq!(found, [expected]);
        }
    }

    #[test]
    fn a_part_of_a_choice_without_value_stays_open() {
        let code = |written: &str| format!("{{% if m.fit contains '{written}' %}}{{% endif %}}");
        assert_eq!(verdicts(&code("reg")), [super::WITHOUT_VALUE]);
        assert!(mistake(&code("zzz")).1.starts_with("None of the choices"));
    }

    #[test]
    fn a_field_of_a_metaobject_has_choices_too() {
        let rank = "field `rank` of the metaobject `maker`";
        for code in [
            "{% if m.maker.value.rank.value == 'bronze' %}{% endif %}",
            "{% for one in metaobjects.maker.values %}{% if one.rank.value == 'bronze' %}\
             {% endif %}{% endfor %}",
        ] {
            let (_, verdict) = mistake(code);
            assert_eq!(
                verdict,
                not_a_choice(rank, "bronze", "`gold`, `silver`", ""),
                "{code}"
            );
        }
    }

    #[test]
    fn a_value_never_equals_something_of_another_kind() {
        let blank = "To see whether it has a value, compare it with `blank`.";
        let kinds = [
            (
                "m.stock.value == '5'",
                "'5'",
                "stock",
                "a number",
                "a text",
                "Write `5` without quotes.",
            ),
            (
                "'few' == m.stock.value",
                "'few'",
                "stock",
                "a number",
                "a text",
                REFRESH,
            ),
            (
                "m.stock.value > '5'",
                "'5'",
                "stock",
                "a number",
                "a text",
                "Write `5` without quotes.",
            ),
            (
                "m.stock.value != true",
                "true",
                "stock",
                "a number",
                "a boolean",
                blank,
            ),
            (
                "m.new.value == 'true'",
                "'true'",
                "new",
                "a boolean",
                "a text",
                "Write `true` without quotes.",
            ),
            (
                "m.new.value == 1",
                "1",
                "new",
                "a boolean",
                "a number",
                REFRESH,
            ),
            (
                "m.note.value == 5",
                "5",
                "note",
                "a text",
                "a number",
                "Write `'5'`, with quotes.",
            ),
            (
                "m.note.value == true",
                "true",
                "note",
                "a text",
                "a boolean",
                blank,
            ),
            // Without `.value`, but neither the metafield nor its text is `true`.
            (
                "m.note == true",
                "true",
                "note",
                "a text",
                "a boolean",
                blank,
            ),
            (
                "m.years.value contains '5'",
                "'5'",
                "years",
                "numbers",
                "a text",
                "Write `5` without quotes.",
            ),
        ];
        for (condition, marked, key, kind, other, hint) in kinds {
            let expected = format!(
                "The metafield `product.metafields.custom.{key}` holds {kind}, by its definition \
                 in {FILE}, so comparing it with {other} never works. {hint}"
            );
            let code = format!("{{% if {condition} %}}{{% endif %}}");
            assert_eq!(mistake(&code), pair(marked, expected), "{condition}");
        }
    }

    #[test]
    fn a_list_never_equals_one_value() {
        let expected = format!(
            "The metafield `product.metafields.custom.sizes` holds a list, by its definition in \
             {FILE}, so comparing it with a text never works. Loop over it, or use `contains`."
        );
        let list = "product.metafields.custom.sizes.value";
        // With a number, or by size, the number of items was probably meant.
        for condition in [
            "m.sizes.value > 0",
            "m.sizes.value == 0",
            "m.sizes.value >= 'a'",
        ] {
            let (_, verdict) = mistake(&format!("{{% if {condition} %}}{{% endif %}}"));
            let hint = "never works. Compare its `.size` for the number of items.";
            assert!(verdict.ends_with(hint), "{verdict}");
        }
        // Once, though it's compared with two.
        for code in [
            "{% if m.sizes.value == 's' %}{% endif %}",
            "{% case m.sizes.value %}{% when 's', 'm' %}{% endcase %}",
        ] {
            assert_eq!(mistake(code), pair(list, expected.clone()), "{code}");
        }
    }

    #[test]
    fn a_boolean_needs_its_value() {
        let bare = "product.metafields.custom.new";
        let expected = |name: &str| {
            format!(
                "{name} is compared with a boolean without `.value`, so it never equals it. It's \
                 a `boolean` in {FILE}. Compare its `.value`."
            )
        };
        let name = format!("The metafield `{bare}`");
        for (code, marked) in [
            ("{% if m.new == true %}{% endif %}", bare),
            ("{% if false != m.new %}{% endif %}", bare),
            (
                "{% case m.new %}{% when true %}{% when false %}{% endcase %}",
                bare,
            ),
            ("{% assign n = m.new %}{% if n == true %}{% endif %}", "n"),
        ] {
            assert_eq!(mistake(code), pair(marked, expected(&name)), "{code}");
        }
        // Still one mistake, with something else in between.
        let code = "{% case m.new %}{% when true, nil, false %}{% endcase %}";
        assert_eq!(verdicts(code), [expected(&name), "fine".to_string()]);
        let (_, verdict) = mistake("{% if m.maker.value.active == true %}{% endif %}");
        assert_eq!(
            verdict,
            expected("The field `active` of the metaobject `maker`")
        );
        assert_eq!(
            verdicts("{% if m.new.value == true %}{% endif %}"),
            ["fine"]
        );
    }

    #[test]
    fn a_loop_over_a_list_needs_its_value() {
        for (code, name) in [
            (
                "{% for s in m.sizes %}{% if s == 'xl' %}{% endif %}{% endfor %}",
                "sizes",
            ),
            ("{% tablerow p in m.related %}{% endtablerow %}", "related"),
        ] {
            let bare = format!("product.metafields.custom.{name}");
            let expected = format!(
                "The metafield `{bare}` is looped over without `.value`, so it doesn't go over \
                 the list's items. It's a list in {FILE}. Loop over its `.value`."
            );
            assert_eq!(mistake(code), pair(&bare, expected), "{code}");
        }
        for (list, verdict) in [
            ("m.sizes.value", "fine"),
            ("m.related.value", "fine"),
            // Shopify documents a loop over the `value` of JSON, and says nothing about this.
            ("m.data", super::WITHOUT_VALUE),
        ] {
            let code = format!("{{% for one in {list} %}}{{% endfor %}}");
            assert_eq!(verdicts(&code), [verdict], "{list}");
        }
    }

    #[test]
    fn a_property_of_the_value_needs_it() {
        for (read, name, property) in [
            (
                "m.photo.red",
                "The metafield `product.metafields.custom.photo`",
                "red",
            ),
            (
                "m.sizes.size",
                "The metafield `product.metafields.custom.sizes`",
                "size",
            ),
            (
                "m.maker.rank.value",
                "The metafield `product.metafields.custom.maker`",
                "rank",
            ),
            (
                "metaobjects.maker.one.tags.first",
                "The field `tags` of the metaobject `maker`",
                "first",
            ),
        ] {
            let expected = format!(
                "{name} has no property `{property}`. Its value has, by the definition in {FILE}. \
                 Read `.value.{property}`."
            );
            let code = format!("{{{{ {read} }}}}");
            assert_eq!(mistake(&code), pair(property, expected), "{read}");
        }
        for read in [
            "m.photo.value.red",
            "m.photo.type",
            "m.photo.zzz",
            "m.data.zzz",
        ] {
            assert!(verdicts(&format!("{{{{ {read} }}}}")).is_empty(), "{read}");
        }
    }

    #[test]
    fn a_property_is_reported_with_every_metafield_whose_value_has_it() {
        let has_it = |kind: &str, name: &str, property: &str| {
            format!(
                "The metafield `{kind}.metafields.custom.{name}` has no property `{property}`. Its \
                 value has, by the definition in {FILE}."
            )
        };
        // The product's `note` is a text and the variant's a boolean, which has no size.
        let variant_first = "{% if a %}{% assign x = product.selected_variant %}{% else %}\
                             {% assign x = product %}{% endif %}";
        let code = |name: &str| format!("{variant_first}{{{{ x.metafields.custom.{name}.size }}}}");
        let note = format!("{} Read `.value.size`.", has_it("product", "note", "size"));
        assert_eq!(verdicts(&code("note")), [note]);
        let both = format!(
            "{} {} Read `.value.size`.",
            has_it("variant", "fit", "size"),
            has_it("product", "fit", "size")
        );
        assert_eq!(verdicts(&code("fit")), [both]);
    }

    #[test]
    fn a_property_that_something_else_has_is_left_alone() {
        let code = "{% if a %}{% assign x = m.sizes %}{% else %}{% assign x = product.title %}\
                    {% endif %}{{ x.size }}";
        assert!(verdicts(code).is_empty());
    }

    #[test]
    fn code_in_a_loop_counts_once() {
        // The second round finds that `f` can have a value.
        let code = "{% for i in (1..2) %}{% if m.fit.value == 'slim' %}{% endif %}\
                    {% for s in m.sizes.value %}{% endfor %}{{ f }}{% assign f = 1 %}{% endfor %}";
        assert_eq!(verdicts(code), ["fine", "fine"]);
    }

    #[test]
    fn code_in_too_many_loops_counts_once_and_stays_open() {
        let mut code = "{% if m.fit.value == 'x' %}{% endif %}".to_string();
        for level in 0..40 {
            code = format!(
                "{{% assign x{level} = '' %}}{{% for item in cart.items %}}{code}\
                 {{% assign x{level} = item %}}{{% endfor %}}"
            );
        }
        assert_eq!(
            verdicts(&code),
            ["the file has too many loops inside each other"]
        );
    }

    #[test]
    fn a_test_for_a_value_is_always_fine() {
        for word in ["blank", "empty", "nil"] {
            for value in [
                "m.fit",
                "m.fit.value",
                "m.stock",
                "m.new.value",
                "m.sizes.value",
            ] {
                let code = format!("{{% if {value} != {word} %}}{{% endif %}}");
                assert_eq!(verdicts(&code), ["fine"], "{code}");
            }
        }
        // These aren't comparisons.
        for code in [
            "{% if m.fit %}{% endif %}",
            "{% unless m.new.value and m.sizes %}{% endunless %}",
            "{{ m.fit }}{{ m.photo | metafield_tag }}",
        ] {
            assert!(verdicts(code).is_empty(), "{code}");
        }
    }

    #[test]
    fn what_cannot_be_decided_is_counted_with_its_reason() {
        for (code, reason) in [
            (
                "{% assign f = m.fit.value | downcase %}{% if f == 'wide' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% assign f = m.fit.value | default: 'none' %}{% if f == 'none' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% assign f = m.fit | strip %}{% if f == 'none' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% assign f = m.fit.value | append: 'er' %}{% if f == 'x' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% assign n = m.stock.value | append: '' %}{% if n == '5' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% if m.fit.value == other %}{% endif %}",
                super::NOT_WRITTEN_OUT,
            ),
            (
                "{% if m.fit.value == m.note.value %}{% endif %}",
                super::NOT_WRITTEN_OUT,
            ),
            ("{% if m.fit.value == '' %}{% endif %}", super::EMPTY_TEXT),
            ("{% if m.photo.value == 'red' %}{% endif %}", super::OBJECT),
            (
                "{% if 'slim fit' contains m.fit.value %}{% endif %}",
                super::OTHER_OPERATOR,
            ),
            // Printed, a number gives a text like this.
            ("{% if m.stock == 5 %}{% endif %}", super::WITHOUT_VALUE),
            ("{% if m.note == 'x' %}{% endif %}", super::WITHOUT_VALUE),
            ("{% if m.new == 'true' %}{% endif %}", super::WITHOUT_VALUE),
            (
                "{% assign f = 'none' %}{% if a %}{% assign f = m.fit.value %}{% endif %}\
                 {% if f == 'none' %}{% endif %}",
                super::HOLDS_MORE,
            ),
            (
                "{% if m.data.value == 'x' %}{% endif %}",
                "Shopify doesn't say what this type of metafield holds",
            ),
            (
                "{% if m.zzz.value == 'x' %}{% endif %}",
                "the metafield isn't defined",
            ),
            (
                "{% if card.metafields.custom.fit.value == 'x' %}{% endif %}",
                "nothing gives the name a value",
            ),
            (
                "{% snippet a %}{% if m.fit.value == 'x' %}{% endif %}{% endsnippet %}",
                "it's inside a `{% snippet %}` tag",
            ),
        ] {
            assert_eq!(verdicts(code), [reason], "{code}");
        }
        for (code, reason) in [
            // The parts of a text aren't choices.
            (
                "{% assign all = m.fit.value | split: ',' %}{% for f in all %}\
                 {% if f == 'x' %}{% endif %}{% endfor %}",
                super::CHANGED,
            ),
            (
                "{% assign f = m.fit | default: 'x' %}{% if f == 'x' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% assign f = product.title | default: m.fit.value %}{% if f == 'x' %}{% endif %}",
                super::CHANGED,
            ),
            (
                "{% assign f = m.data.value %}{% if f == 'x' %}{% endif %}",
                "Shopify doesn't say what this type of metafield holds",
            ),
            (
                "{% snippet a %}{% for s in m.sizes %}{% endfor %}{% endsnippet %}",
                "it's inside a `{% snippet %}` tag",
            ),
        ] {
            assert_eq!(verdicts(code)[0], reason, "{code}");
        }
    }

    #[test]
    fn a_comparison_without_a_metafield_is_not_counted() {
        // These hold no value of a metafield, or no more.
        for value in [
            "{% capture f %}{% if m.new.value %}{{ product.title }}{% endif %}{% endcapture %}",
            "{% capture f %}{{ m.fit.value }}{% endcapture %}{% capture f %}x{% endcapture %}",
            "{{ m.fit.value }}{% capture f %}x{% endcapture %}{{ m.fit.value }}",
            "{% assign f = product.title | append: 'x' %}",
        ] {
            let code = format!("{value}{{% if f == 'x' %}}{{% endif %}}");
            assert!(verdicts(&code).is_empty(), "{code}");
        }
        // Only the loop counts: a number has no items, so `one` has no value.
        let code = "{% for one in m.stock.value %}{% if one == 'x' %}{% endif %}{% endfor %}";
        assert_eq!(verdicts(code), ["fine"]);
        // Nothing here is from a metafield.
        for condition in [
            "product.title == 'x'",
            "a == 'b'",
            "m.fit.type == 'x'",
            "m.sizes.value.size > 0",
        ] {
            let code = format!("{{% if {condition} %}}{{% endif %}}");
            assert!(verdicts(&code).is_empty(), "{condition}");
        }
    }

    #[test]
    fn the_items_of_a_sorted_list_have_the_same_choices() {
        let sizes = "metafield `product.metafields.custom.sizes`";
        let mistake = not_a_choice(sizes, "x", "`l`, `m`, `s`", "");
        for list in ["sort", "sort_natural | reverse", "where: 'x' | uniq"] {
            let code = format!(
                "{{% assign all = m.sizes.value | {list} %}}{{% for one in all %}}\
                 {{% if one == 'x' %}}{{% endif %}}{{% if one == 's' %}}{{% endif %}}{{% endfor %}}"
            );
            // The last one is the loop.
            assert_eq!(verdicts(&code), [&mistake, "fine", "fine"], "{code}");
        }
        let code = "{% assign one = m.sizes.value | first %}{% if one == 'x' %}{% endif %}";
        assert_eq!(verdicts(code), [mistake]);
    }

    #[test]
    fn a_key_in_brackets_that_only_the_value_has() {
        let code = "{% assign keys = 'type,red' | split: ',' %}{% for key in keys %}\
                    {{ product.metafields.custom.photo[key] }}{% endfor %}";
        let found = verdicts(code);
        assert_eq!(found.len(), 1);
        let end = "has no property `red`. Its value has, by the definition in store.json (from \
                   example.myshopify.com). The key in the brackets can be `red`. Read `.value.red`.";
        assert!(found[0].ends_with(end), "{found:?}");
    }

    #[test]
    fn a_value_that_went_into_something_else_is_still_counted() {
        for value in [
            "{% assign f = m.sizes.value | join %}",
            "{% assign f = m.sizes.value | sort | first | strip %}",
            "{% assign f = m.data.value | first %}",
            "{% assign f = m.zzz.value | strip %}",
            "{% assign f = '' | append: m.fit.value %}",
            "{% assign f = '' | append: m.zzz.value %}",
            "{% assign f = 'X' | replace: 'X', m.fit.value %}",
            "{% assign f = 'X' | replace: m.fit.value, 'X' %}",
            "{% assign f = 'X' | default: 'X', allow_false: m.new.value %}",
            "{% capture f %}{{ m.fit.value }}{% endcapture %}",
            "{% capture f %}{% echo m.fit.value %} {% endcapture %}",
            "{% capture f %}{{ m.fit.value }}{{ product.title }}{% endcapture %}",
            "{% capture f %}{% for s in product.tags %}{% if a %}{{ m.new }}{% endif %}{% endfor %}\
             {% endcapture %}",
            "{% capture g %}{{ m.fit.value }}{% endcapture %}\
             {% capture f %}{{ g }}{% capture h %}{% endcapture %}{% endcapture %}",
            "{% liquid capture f\n echo m.fit.value\n endcapture %}",
        ] {
            let code = format!("{value}{{% if f == 'x' %}}{{% endif %}}");
            assert_eq!(verdicts(&code), [super::CHANGED], "{code}");
            // Whether it has a value can still be asked.
            let code = format!("{value}{{% if f == blank %}}{{% endif %}}");
            assert_eq!(verdicts(&code), ["fine"], "{code}");
        }
        // The reason why the metafield's value isn't known says more than that it's one of two.
        let code = "{% assign f = 'x' %}{% if a %}{% assign f = m.data.value %}{% endif %}\
                    {% if f == 'x' %}{% endif %}";
        let reason = "Shopify doesn't say what this type of metafield holds";
        assert_eq!(verdicts(code), [reason]);
        let code = "{% assign all = m.sizes | default: b %}{% for s in all %}{% endfor %}";
        assert_eq!(verdicts(code), [super::CHANGED]);
    }

    #[test]
    fn a_name_that_another_file_can_set_stays_open() {
        let code = "{% unless v %}{% assign v = m.fit.value %}{% endunless %}\
                    {% if v == 'compact' %}{% endif %}{% for one in v %}{% endfor %}";
        let verdicts_in = |path: &str, code: &str| {
            let marked = marked_verdicts_in(path, code, store()).into_iter();
            marked.map(|(_, verdict)| verdict).collect::<Vec<String>>()
        };
        // A snippet can get a parameter.
        assert_eq!(
            verdicts_in("snippets/a.liquid", code),
            [super::HOLDS_MORE; 2]
        );
        assert!(verdicts_in("sections/a.liquid", code)[0].starts_with("`compact` isn't one"));

        let included = "{% assign v = m.fit.value %}{% include 's' %}{% if v == 'x' %}{% endif %}\
                        {% assign w = product.title %}{% if w == 'x' %}{% endif %}";
        let texts = [
            (
                "sections/a.liquid",
                included.replace(" m.", " product.metafields.custom."),
            ),
            (
                "snippets/s.liquid",
                "{% assign v = 1 %}{% assign w = 1 %}".to_string(),
            ),
        ];
        let texts = texts.each_ref().map(|(path, text)| (*path, text.as_str()));
        let looked = run(&theme_with_definitions(&texts, store()));
        assert_eq!(looked.len(), 1);
        assert!(matches!(
            looked[0].verdict,
            Verdict::Unchecked(super::HOLDS_MORE)
        ));
    }

    #[test]
    fn with_several_metafields_all_have_to_be_wrong() {
        let check =
            |condition: &str| verdicts(&format!("{EITHER}{{% if {condition} %}}{{% endif %}}"));
        for (condition, expected) in [
            // A choice of the product's, one of the variant's and one of both.
            ("x.metafields.custom.fit.value == 'regular'", "fine"),
            ("x.metafields.custom.fit.value == 'loose'", "fine"),
            ("x.metafields.custom.fit.value == 'slim'", "fine"),
            // A text for one and a boolean for the other.
            ("x.metafields.custom.note.value == true", "fine"),
            ("x.metafields.custom.note.value == 'true'", "fine"),
        ] {
            assert_eq!(check(condition), [expected], "{condition}");
        }
        let one = not_a_choice(FIT, "zzz", FIT_CHOICES, "");
        let one = one.trim_end_matches(REFRESH);
        let other = "metafield `variant.metafields.custom.fit`";
        let other = not_a_choice(other, "zzz", "`loose`, `slim`", "");
        let expected = format!("{one}{other}");
        assert_eq!(check("x.metafields.custom.fit.value == 'zzz'"), [expected]);
    }

    #[test]
    fn a_changed_definition_reports_every_comparison_with_the_old_choice() {
        let code = "{% if m.fit.value == 'regular' %}{% elsif m.fit.value == 'slim' %}{% endif %}\
                    {% case m.fit.value %}{% when 'slim', 'regular' %}{% endcase %}";
        assert_eq!(verdicts(code), ["fine"; 4]);
        let changed = STORE.replace(r#""slim", "regular", "Wide""#, r#""slim", "Wide""#);
        let found = marked_verdicts(code, definitions_of(&[("store.json", &changed)]));
        let expected = not_a_choice(FIT, "regular", "`Wide`, `slim`", "");
        let wrong = pair("'regular'", expected);
        let fine = pair("product.metafields.custom.fit.value", "fine".to_string());
        assert_eq!(found, [wrong.clone(), fine.clone(), fine, wrong]);
    }

    #[test]
    fn choices_that_two_files_do_not_share_are_not_used() {
        let code = "{% if m.fit.value == 'x' %}{% endif %}{% if m.fit.value == 5 %}{% endif %}";
        let other = STORE.replace(r#""slim", "regular", "Wide""#, r#""x""#);
        let files = definitions_of(&[("a.json", STORE), ("b.json", &other)]);
        let found = marked_verdicts(code, files);
        assert_eq!(found[0].1, super::DIFFERENT_CHOICES);
        // They do agree that it's a text, and the message names both.
        let both = "a.json (from example.myshopify.com) and b.json (from example.myshopify.com)";
        assert!(found[1].1.contains(both), "{found:?}");
        // One without any, such as Shopify's own file, or one with only the used names.
        let without = STORE.replace(r#", "choices": ["slim", "regular", "Wide"]"#, "");
        let reduced = without.replace("\"reduced\": false", "\"reduced\": true");
        for other in [without, reduced] {
            for texts in [[STORE, &other], [&other, STORE]] {
                let files = definitions_of(&[("a.json", texts[0]), ("b.json", texts[1])]);
                assert_eq!(marked_verdicts(code, files)[0].1, super::DIFFERENT_CHOICES);
            }
        }
        // The same choices in both still count.
        let files = definitions_of(&[("a.json", STORE), ("b.json", STORE)]);
        assert!(
            marked_verdicts(code, files)[0]
                .1
                .starts_with("`x` isn't one")
        );
    }

    #[test]
    fn only_the_files_that_have_the_metafield_are_named() {
        let without = STORE.replace(r#""fit""#, r#""other""#);
        let files = definitions_of(&[("a.json", STORE), ("b.json", &without)]);
        let found = marked_verdicts("{% if m.fit.value == 'x' %}{% endif %}", files);
        let expected = "in a.json (from example.myshopify.com). They are";
        assert!(found[0].1.contains(expected), "{found:?}");
    }

    #[test]
    fn long_lists_of_choices_are_cut() {
        let long = "y".repeat(50);
        let mut choices: Vec<String> = (10..22).map(|number| format!("\"{number}\"")).collect();
        choices.push(format!("\"{long}\""));
        let many = STORE.replace(r#""slim", "regular", "Wide""#, &choices.join(","));
        let code = format!("{{% if m.fit.value == 'z{long}' %}}{{% endif %}}");
        let found = marked_verdicts(&code, definitions_of(&[("store.json", &many)]));
        let shown: Vec<String> = (10..20).map(|number| format!("`{number}`")).collect();
        let list = format!("{} and 3 more", shown.join(", "));
        let cut = format!("z{}…", "y".repeat(39));
        let hint = format!("Did you mean `{long}`? ");
        assert_eq!(found[0].1, not_a_choice(FIT, &cut, &list, &hint));
    }
}
