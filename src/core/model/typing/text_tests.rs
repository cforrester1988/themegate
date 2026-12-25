//! Which texts a key can be, and whether each of them is really used.

use crate::core::model::typing::property_reads::PropertyRead;
use crate::core::model::typing::test_themes::reads_in;
use crate::core::model::typing::test_themes::reference_objects;
use crate::core::objects::list::ObjectList;
use crate::core::objects::list::Property;
use crate::core::objects::reason::Reason;

/// What the key can be in each `shop[k]`, such as `a b`. A question mark at the end says that
/// some of them may never be used. `unknown` is for a key that can be anything.
fn keys_of(read: &PropertyRead) -> String {
    if let Some(by_text) = &read.by_text {
        let names = by_text.reads.iter().map(|read| read.key.name.clone());
        let mut keys = names.collect::<Option<Vec<String>>>().unwrap().join(" ");
        if !by_text.each_occurs {
            keys.push_str(" ?");
        }
        return keys;
    }
    match read.property {
        Property::Unknown(Reason::ComputedName) => "unknown".to_string(),
        Property::Unknown(reason) => reason.text().to_string(),
        _ => "decided".to_string(),
    }
}

/// `X` in the code stands for the reads.
fn compare(cases: &[(&str, &[&str])]) {
    let objects: ObjectList = reference_objects();
    for (code, expected) in cases {
        let code = code.replace('X', "{{ shop[k] }}");
        let reads = reads_in(&[("sections/a.liquid", &code)], &objects);
        let from_shop = reads.iter().filter(|read| read.key.variable.is_some());
        let found: Vec<String> = from_shop.map(keys_of).collect();
        assert_eq!(found, *expected, "{code}");
    }
}

const SIZES: &str = "{% assign sizes = 's,m' | split: ',' %}";
const EITHER: &str = "{% if a %}{% assign k = 's' %}{% else %}{% assign k = 'm' %}{% endif %}";

#[test]
fn a_key_is_followed_to_the_texts_it_is_made_of() {
    compare(&[
        ("{% assign k = 's' %}X{% assign k = k %}X", &["s", "s"]),
        (
            "{% assign k = 's' | append: '_x' | prepend: 'y_' %}X",
            &["y_s_x"],
        ),
        (
            "{% assign p = 's' %}{% assign k = '_x' | prepend: p %}X",
            &["s_x"],
        ),
        // `nil` prints nothing.
        ("{% assign k = nothing | append: 's' %}X", &["s"]),
        ("{% for k in 's,m' %}X{% endfor %}", &["unknown"]),
        (
            "{% assign l = 's,m' | split: ',' %}{% for k in l %}X{% endfor %}",
            &["m s"],
        ),
        (
            "{% assign l = ' s  m ' | split: ' ' %}{% for k in l %}X{% endfor %}",
            &["m s"],
        ),
        (
            "{% assign l = 's--m--' | split: '--' %}{% for k in l %}X{% endfor %}",
            &["m s"],
        ),
        (
            "{% assign l = 's,,m' | split: ',' %}{% for k in l %}X{% endfor %}",
            &[" m s"],
        ),
        (
            "{% assign p = 's' %}{% assign k = 'y_[p]_[p]' | replace: '[p]', p %}X",
            &["y_s_s"],
        ),
        (
            "{% assign k = 'y_y_x' | replace_first: 'y', 's' %}X",
            &["s_y_x"],
        ),
        ("{% assign k = 's_x' | replace: '_x', nothing %}X", &["s"]),
        // The rest can give any text, or isn't what it looks like.
        ("{% assign k = 's' | replace: '', 'x' %}X", &["unknown"]),
        ("{% assign k = 's' | replace: 's' %}X", &["unknown"]),
        ("{% assign k = 's' | replace: b.c, 'x' %}X", &["unknown"]),
        ("{% assign k = 's' | replace: 's', b.c %}X", &["unknown"]),
        ("{% assign k = b.c | replace: 's', 'x' %}X", &["unknown"]),
        (r"{% assign k = 's' | replace: 's', '\0x' %}X", &["unknown"]),
        ("{% assign k = 's_x' | remove: '_x' %}X", &["unknown"]),
        (
            "{% assign k = 's,m' | split: ',' | replace: 's', 'x' %}X",
            &["unknown"],
        ),
        // A list isn't a key.
        ("{% assign k = 's,m' | split: ',' %}X", &["unknown"]),
        // Anything else can give any text.
        ("X", &["unknown"]),
        ("{% assign k = nil %}X", &["unknown"]),
        ("{% assign k = 's' | downcase %}X", &["unknown"]),
        ("{% assign k = 's' | append: 1 %}X", &["unknown"]),
        (
            "{% assign k = 's' | append: product.title %}X",
            &["unknown"],
        ),
        (
            "{% assign k = product.title | append: 's' %}X",
            &["unknown"],
        ),
        ("{% assign k = section.settings.size %}X", &["unknown"]),
        ("{% assign k = 's' %}{% increment k %}X", &["unknown"]),
        (
            "{% assign l = 's' | split: '' %}{% for k in l %}X{% endfor %}",
            &["unknown"],
        ),
        (
            "{% assign l = 's' | split: a.b %}{% for k in l %}X{% endfor %}",
            &["unknown"],
        ),
        (
            "{% assign l = 's' | split: ',' | reverse %}{% for k in l %}X{% endfor %}",
            &["unknown"],
        ),
        (
            "{% if a %}{% assign k = 's' %}{% else %}{% assign k = b.c %}{% endif %}X",
            &["unknown"],
        ),
    ]);
}

#[test]
fn a_capture_of_only_text_and_output_is_followed() {
    compare(&[
        (
            "{% assign p = 's' %}{% capture k %}y_{{ p }}_x{% endcapture %}X",
            &["y_s_x"],
        ),
        ("{% capture k %} s {% endcapture %}X", &[" s "]),
        ("{% capture k -%} s {%- endcapture %}X", &["s"]),
        (
            "{% assign p = 's' %}{% capture k %}a {{- p -}} b{% endcapture %}X",
            &["asb"],
        ),
        (
            "{% capture k %}{{ 's' | append: '_x' }}{% endcapture %}X",
            &["s_x"],
        ),
        (
            "{% capture k %}s{{ product.title }}{% endcapture %}X",
            &["unknown"],
        ),
        (
            "{% capture k %}s{% if a %}m{% endif %}{% endcapture %}X",
            &["unknown"],
        ),
        ("{% capture k %}<b>s</b>{% endcapture %}X", &["unknown"]),
        (
            "{% liquid\n capture k\n echo 's'\n endcapture %}X",
            &["unknown"],
        ),
        ("{% liquid\n capture k\n endcapture %}X", &["unknown"]),
    ]);
}

#[test]
fn every_text_that_a_branch_can_give_is_kept() {
    let list_or_text = "{% if a %}{% assign k = 's,m' | split: ',' %}{% else %}\
                        {% assign k = 'l' %}{% endif %}X{% for k in k %}X{% endfor %}";
    let after_either = format!("{EITHER}X");
    let without_else = "{% if a %}{% assign k = 's' %}{% endif %}X";
    let case = "{% case a %}{% when 1 %}{% assign k = 's' %}{% when 2 %}{% assign k = 'm' %}\
                {% else %}{% assign k = 'l' %}{% endcase %}X";
    let in_both = "{% if a %}{% assign k = 's' %}X{% else %}{% assign k = 'm' %}X{% endif %}";
    compare(&[
        (&after_either, &["m s"]),
        (without_else, &["s"]),
        (case, &["l m s"]),
        (list_or_text, &["unknown", "unknown"]),
        (in_both, &["s", "m"]),
    ]);
}

/// A key that never gets to a read can't be reported there.
#[test]
fn a_branch_or_a_loop_can_rule_a_text_out() {
    for (code, expected) in [
        (
            "{% if k == 's' %}X{% else %}X{% endif %}X",
            &["m s ?", "m s ?", "m s"][..],
        ),
        // The first condition always runs, and the others don't.
        (
            "{% if shop[k] %}{% elsif shop[k] %}{% endif %}",
            &["m s", "m s ?"],
        ),
        ("{% if shop[k] and shop[k] %}{% endif %}", &["m s", "m s ?"]),
        ("{% if a or shop[k] %}{% endif %}", &["m s ?"]),
        (
            "{% case k %}{% when 's' %}X{% endcase %}X",
            &["m s ?", "m s"],
        ),
        (
            "{% if a %}{% assign l = k %}{% assign k = l %}X{% endif %}X",
            &["m s ?", "m s ?"],
        ),
        (
            "{% if k == 's' %}{% assign k = 'l' %}{% endif %}X",
            &["l m s ?"],
        ),
        (
            "{% for p in shop[k] %}X{% endfor %}X",
            &["m s", "m s ?", "m s"],
        ),
        ("{% for p in b %}{% else %}X{% endfor %}", &["m s ?"]),
        ("{% capture c %}X{% endcapture %}X", &["m s", "m s"]),
        (
            "{% if a %}{% assign k = k | append: 'x' %}X{% endif %}",
            &["mx sx ?"],
        ),
        // Of two names that get their text in the same branch, not every pair exists.
        ("{% assign k = k | append: k %}X", &["mm ms sm ss ?"]),
        ("{% assign k = k | replace: 's', k %}X", &["m s ?"]),
        (
            "{% assign k = 'y_[k]' | replace: '[k]', k %}X",
            &["y_m y_s"],
        ),
        // Which one it looks for isn't known.
        ("{% assign k = 's_m' | replace: k, 'x' %}X", &["unknown"]),
    ] {
        compare(&[(&format!("{EITHER}{code}"), expected)]);
    }
    let nothing_or = "{% if a %}{% assign k = 's' %}{% endif %}{% unless a %}X{% endunless %}";
    compare(&[(nothing_or, &["s ?"])]);
}

#[test]
fn a_loop_that_can_end_early_may_not_get_to_every_text() {
    for (code, expected) in [
        (
            "{% for k in sizes %}X{% if k == 's' %}X{% endif %}X{% endfor %}",
            &["m s", "m s ?", "m s"][..],
        ),
        ("{% for k in sizes reversed %}X{% endfor %}", &["m s"]),
        (
            "{% tablerow k in sizes cols: 2 %}X{% endtablerow %}",
            &["m s"],
        ),
        ("{% for k in sizes limit: 1 %}X{% endfor %}", &["m s ?"]),
        ("{% for k in sizes offset: 1 %}X{% endfor %}", &["m s ?"]),
        (
            "{% for k in sizes %}X{% if a %}{% break %}{% endif %}{% endfor %}",
            &["m s ?"],
        ),
        (
            "{% for k in sizes %}{% if k == 's' %}{% continue %}{% endif %}X{% endfor %}",
            &["m s ?"],
        ),
        // No condition can take an item out of the list.
        (
            "{% if a %}{% for k in sizes %}X{% endfor %}{% endif %}",
            &["m s"],
        ),
        // It can rule out one of two lists.
        (
            "{% if a %}{% assign sizes = 'l,x' | split: ',' %}{% endif %}\
             {% for k in sizes %}X{% endfor %}{% if a %}{% for k in sizes %}X{% endfor %}{% endif %}",
            &["l m s x", "l m s x ?"],
        ),
        // The other file can have a `break`.
        (
            "{% for k in sizes %}{% include 'a' %}X{% endfor %}",
            &["m s ?"],
        ),
        (
            "{% for k in sizes %}{% render 'a' %}X{% endfor %}",
            &["m s"],
        ),
        (
            "{% for p in b %}{% if a %}{% assign k = 's' %}{% else %}{% assign k = 'm' %}{% endif %}X\
             {% if k == p %}{% continue %}{% endif %}X{% endfor %}",
            &["m s", "m s ?"],
        ),
        // The end of a loop inside doesn't matter outside it.
        (
            "{% for k in sizes %}{% for p in b %}{% if k == p %}{% break %}{% endif %}X{% endfor %}X\
             {% endfor %}",
            &["m s ?", "m s"],
        ),
        // After the loop it's the last one, and in the next round the one before.
        (
            "{% for s in sizes %}X{% assign k = s %}{% endfor %}X",
            &["m s ?", "m s ?"],
        ),
    ] {
        compare(&[(&format!("{SIZES}{code}"), expected)]);
    }
}

#[test]
fn too_many_texts_are_not_followed() {
    let list = |count: usize| {
        let texts: Vec<String> = (0..count).map(|number| format!("a{number:02}")).collect();
        let code = format!(
            "{{% assign l = '{}' | split: ',' %}}{{% for k in l %}}X{{% endfor %}}",
            texts.join(",")
        );
        (code, texts.join(" "))
    };
    let (most, all) = list(50);
    let (more, _) = list(51);
    let too_many = Reason::TooManyTexts.text();
    // Every round adds a text, and there's no end to it.
    let growing =
        "{% assign k = 's' %}{% for p in b %}{% assign k = k | append: 'm' %}{% endfor %}X";
    compare(&[
        (&most, &[&all]),
        (&more, &[too_many]),
        (growing, &["unknown"]),
    ]);
}
