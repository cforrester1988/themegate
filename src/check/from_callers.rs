//! What a check says about code in a snippet that's only known from the files that render it.

use crate::check::own_check::Verdict;
use crate::core::model::typing::with_callers::FromCallers;

/// `{% if type == 'article' %}{{ item.author }}{% endif %}` isn't wrong when every file passes a
/// product today: it waits for one that passes an article. `{% if item.author %}` can ask which
/// of the two it is.
const FOR_SOMETHING_ELSE: &str =
    "it doesn't work with what other files pass now, but it may be meant for something else";

/// Leaves a mistake unchecked when it isn't sure that the code counts on such a value.
/// Otherwise the hint tells which files pass the values, because the snippet doesn't show it.
/// The baseline knows a finding by its message, so that can't have a line number.
pub fn verdict_from_callers(verdict: Verdict, callers: Option<&FromCallers>) -> Verdict {
    match (verdict, callers) {
        (Verdict::Mistake { .. }, Some(callers)) if !callers.is_sure => {
            Verdict::Unchecked(FOR_SOMETHING_ELSE)
        }
        (Verdict::Mistake { message, hint }, Some(callers)) => {
            let origin = describe_origin(callers);
            let hint = match hint {
                Some(hint) => format!("{hint} {origin}"),
                None => origin,
            };
            Verdict::Mistake {
                message,
                hint: Some(hint),
            }
        }
        (verdict, _) => verdict,
    }
}

fn describe_origin(callers: &FromCallers) -> String {
    let mut arguments: Vec<String> = Vec::new();
    for (name, place) in &callers.arguments {
        arguments.push(format!(
            "`{name}` (as in {}:{})",
            place.path, place.start.line
        ));
    }
    format!(
        "This is about what other files pass as {}.",
        arguments.join(" and ")
    )
}

#[cfg(test)]
mod tests {
    use crate::check::own_check::Verdict;
    use crate::check::property_reads::Owners;
    use crate::check::property_reads::look_at_reads;
    use crate::core::model::theme::extension_of;
    use crate::core::model::theme::typed_theme_of;

    /// What a caller passes: a product, and `product` as the kind of thing.
    const PRODUCT: &str = "{% render 'a', item: product, type: 'product', key: 'titel' %}";
    const ARTICLE: &str = "{% render 'a', item: article, type: 'article', key: 'author' %}";

    /// What's said about each read in the snippets, `fine` when nothing is wrong. Of a mistake
    /// that's the hint.
    fn verdicts_in(files: &[(&str, &str)]) -> Vec<String> {
        let mut verdicts = Vec::new();
        let theme = typed_theme_of(files);
        for owners in [Owners::WellKnown, Owners::OtherObjects] {
            for looked in look_at_reads(&theme, owners) {
                if !looked.place.path.starts_with("snippets/") {
                    continue;
                }
                verdicts.push(match looked.verdict {
                    Verdict::Fine => "fine".to_string(),
                    Verdict::Unchecked(super::FOR_SOMETHING_ELSE) => {
                        "for something else".to_string()
                    }
                    Verdict::Unchecked(reason) => reason.to_string(),
                    Verdict::Mistake { hint, .. } => {
                        let hint = hint.unwrap_or_default();
                        let origin = hint.rsplit_once("This is about what other files pass as ");
                        origin.map_or(format!("alone: {hint}"), |(_, origin)| origin.to_string())
                    }
                });
            }
        }
        verdicts
    }

    fn verdicts(snippet: &str, callers: &[&str]) -> Vec<String> {
        verdicts_in(&[
            ("snippets/a.liquid", snippet),
            ("sections/main.liquid", &callers.join("\n")),
        ])
    }

    const ITEM: &str = "`item` (as in sections/main.liquid:1).";

    #[test]
    fn a_mistake_names_a_file_that_passes_the_value() {
        let snippet = "{{ item.titel }}{{ item.title }}";
        assert_eq!(verdicts(snippet, &[PRODUCT]), [ITEM, "fine"]);
        // Every file that passes something else counts, and one that works is enough.
        assert_eq!(verdicts(snippet, &[ARTICLE, PRODUCT]), [ITEM, "fine"]);
        let only_articles = "{{ item.author }}";
        assert_eq!(verdicts(only_articles, &[PRODUCT]), [ITEM]);
        assert_eq!(verdicts(only_articles, &[PRODUCT, ARTICLE]), ["fine"]);
        // A name that the snippet gives it keeps the origin.
        let renamed = "{% assign x = item %}{{ x.titel }}";
        assert_eq!(verdicts(renamed, &[PRODUCT]), [ITEM]);
        let key = "{{ item[key] }}";
        let both =
            "`item` (as in sections/main.liquid:1) and `key` (as in sections/main.liquid:1).";
        assert_eq!(verdicts(key, &[PRODUCT]), [both]);
    }

    const KEY: &str = "`key` (as in sections/main.liquid:1).";

    #[test]
    fn a_key_can_be_made_from_what_callers_pass() {
        let with_e = "{% assign k = key | append: 'e' %}{{ product[k] }}";
        let computed = "the property's name is only known when the page is built";
        for (snippet, callers, expected) in [
            (
                "{% assign k = '' | append: key %}{{ product[k] }}",
                &["{% render 'a', key: 'titel' %}"][..],
                KEY,
            ),
            (with_e, &["{% render 'a', key: 'titl' %}"], "fine"),
            // The second one makes it `e`.
            (
                with_e,
                &["{% render 'a', key: 'titl' %}", "{% render 'a' %}"],
                KEY,
            ),
            (
                "{{ product[key] }}",
                &["{% assign keys = 'titel,zzz' | split: ',' %}{% render 'a' for keys as key %}"],
                KEY,
            ),
            // Shopify has a `page_title` too, and the second one leaves that as it is.
            (
                "{{ product[page_title] }}",
                &["{% render 'a', page_title: 'title' %}", "{% render 'a' %}"],
                computed,
            ),
        ] {
            assert_eq!(verdicts(snippet, callers), [expected], "{snippet}");
        }
    }

    #[test]
    fn arguments_that_leave_something_unchecked_are_listed_once() {
        let caller = "{% render 'a', x: product.metafields.a.b, y: product, k: 's' %}\n\
                      {% render 'a', x: product[z],\n y: product[z],\n k: 's' %}";
        let doc = "{% doc %}\n @param {product} x\n{% enddoc %}{{ x.title }}{{ y.title }}";
        for (snippet, expected) in [
            ("{{ x.title }}{{ y.title }}{{ y.price }}", &[2, 3][..]),
            // The file says itself what it is, or doesn't read it.
            (doc, &[3]),
            ("{{ x }}", &[]),
            ("{{ y[0] }}", &[]),
            ("{{ y[k] }}", &[3]),
            // Such a comparison or loop is only looked at when it can be a metafield.
            ("{% if y == 's' %}{% endif %}", &[]),
            ("{% if x == 's' %}{% endif %}", &[2]),
            ("{% for z in x %}{% endfor %}", &[2]),
        ] {
            let theme = typed_theme_of(&[
                ("snippets/a.liquid", snippet),
                ("sections/main.liquid", caller),
            ]);
            let places = theme.types.unwrap().unclear_arguments;
            let lines: Vec<usize> = places.iter().map(|place| place.start.line).collect();
            assert_eq!(lines, expected, "{snippet}");
        }
    }

    /// Each file has a setting that renders the snippet for an article, beside a section that
    /// does it for a product. So `author` isn't a mistake, and `titel` is one.
    #[test]
    fn code_in_a_setting_is_a_caller_like_any_file() {
        let in_template = |code: &str| {
            format!(r#"{{"sections": {{"a": {{"settings": {{"custom_liquid": "{code}"}}}}}}}}"#)
        };
        let definition = |default: &str| {
            format!(r#"{{"settings": [{{"id": "l", "type": "liquid", "default": "{default}"}}]}}"#)
        };
        let render = "{% render 'a', item: article %}";
        let default = definition(render);
        let schema = |json: &str| format!("{{% schema %}}{json}{{% endschema %}}");
        for (path, text) in [
            ("templates/page.json", in_template(render)),
            (
                "templates/page.json",
                in_template("{% assign item = article %}{% include 'a' %}"),
            ),
            (
                "templates/page.json",
                in_template("{% render 'a' for blog.articles as item %}"),
            ),
            ("config/settings_data.json", in_template(render)),
            (
                "config/settings_data.json",
                format!(r#"{{"current": {{"l": "{render}"}}}}"#),
            ),
            ("config/settings_schema.json", format!("[{default}]")),
            ("sections/b.liquid", schema(&default)),
            ("blocks/b.liquid", schema(&default)),
            (
                "sections/b.liquid",
                schema(&format!(r#"{{"blocks": [{default}]}}"#)),
            ),
            (
                "locales/en.default.schema.json",
                format!(r#"{{"example": "{render}"}}"#),
            ),
        ] {
            let found = verdicts_in(&[
                ("snippets/a.liquid", "{{ item.author }}{{ item.titel }}"),
                ("sections/main.liquid", PRODUCT),
                (path, &text),
            ]);
            assert!(
                found[0] == "fine" && found[1].starts_with("`item` (as in "),
                "{path}: {text}: {found:?}"
            );
        }

        // The second of two counts as well, though Shopify takes only one.
        let commented_out = format!("{{% comment %}}{}{{% endcomment %}}", schema("{}"));
        for before in [
            &commented_out,
            "{% raw %}{% schema %}{% endraw %}",
            &schema("{}"),
        ] {
            let found = verdicts_in(&[
                ("snippets/a.liquid", "{{ item.author }}"),
                ("sections/main.liquid", PRODUCT),
                (
                    "sections/b.liquid",
                    &format!("{before}{}", schema(&default)),
                ),
            ]);
            assert_eq!(found, ["fine"], "{before}");
        }

        // The snippet is only wrong for the section's product, so these say nothing about it.
        let other_type = default.replace("liquid", "text");
        let commented_out = format!("{{% comment %}}{}{{% endcomment %}}", schema(&default));
        for (path, text) in [
            (
                "templates/page.json",
                in_template("{% render 'b', item: article %}"),
            ),
            ("sections/b.liquid", schema(&other_type)),
            ("sections/b.liquid", commented_out),
        ] {
            let found = verdicts_in(&[
                ("snippets/a.liquid", "{{ item.author }}"),
                ("sections/main.liquid", PRODUCT),
                (path, &text),
            ]);
            assert_eq!(found, [ITEM], "{path}: {text}");
        }

        // Nor does anybody know where a schema starts in a file that can't be parsed.
        let found = verdicts_in(&[
            ("snippets/a.liquid", "{{ item.author }}"),
            ("sections/main.liquid", PRODUCT),
            (
                "sections/b.liquid",
                &format!("{{% endif %}}{}", schema(&default)),
            ),
        ]);
        assert_ne!(found, [ITEM]);

        // Nobody knows what broken JSON renders.
        let found = verdicts_in(&[
            ("snippets/a.liquid", "{{ item.author }}"),
            ("sections/main.liquid", PRODUCT),
            ("templates/page.json", render),
        ]);
        assert_eq!(
            found,
            ["the value comes from the file that renders this one"]
        );
    }

    #[test]
    fn code_in_a_setting_can_leave_out_or_replace_an_object_of_shopify() {
        for (code, others, expected) in [
            (
                "{% render 'a' %}",
                "{% render 'a', product: collection %}",
                "fine",
            ),
            // The price is only on a product, and this passes a collection.
            (
                "{% render 'a', product: collection %}",
                "",
                "`product` (as in templates/page.json:2).",
            ),
            (
                "{% assign product = collection %}{% include 'a' %}",
                "",
                "`product` (as in templates/page.json:2).",
            ),
            (
                "{% assign product = collection %}{% include 'b' %}",
                "",
                "`product` (as in snippets/b.liquid:1).",
            ),
            // Another snippet has set it.
            (
                "{% include 'set' %}{% include 'a' %}",
                "",
                "a file that renders this one passes something unknown",
            ),
        ] {
            let json = format!("{{\n\"settings\": {{\"custom_liquid\": \"{code}\"}}}}");
            let is_used = code.contains("'b'");
            let found = verdicts_in(&[
                ("snippets/a.liquid", "{{ product.price }}"),
                (
                    "snippets/b.liquid",
                    if is_used { "{% include 'a' %}" } else { "" },
                ),
                ("snippets/set.liquid", "{% assign product = collection %}"),
                ("sections/main.liquid", others),
                ("templates/page.json", &json),
            ]);
            assert_eq!(found, [expected], "{code}");
        }
    }

    #[test]
    fn an_app_block_passes_values_to_its_own_snippets() {
        let theme = extension_of(&[
            ("snippets/a.liquid", "{{ item.titel }}{{ item.title }}"),
            ("blocks/b.liquid", "{% render 'a', item: product %}"),
        ]);
        let looked = look_at_reads(&theme, Owners::OtherObjects);
        let verdicts: Vec<Verdict> = looked.into_iter().map(|one| one.verdict).collect();
        assert!(matches!(
            verdicts.as_slice(),
            [Verdict::Mistake { .. }, Verdict::Fine]
        ));
    }

    /// The snippet can be ready for more than the theme uses today.
    #[test]
    fn code_that_waits_for_something_else_is_not_a_mistake() {
        for snippet in [
            "{% if type == 'article' %}{{ item.author }}{% endif %}",
            "{% if type == 'product' %}{% else %}{{ item.author }}{% endif %}",
            "{% unless type == 'product' %}{{ item.author }}{% endunless %}",
            "{% case type %}{% when 'article' %}{{ item.author }}{% endcase %}",
            "{% if type == 'article' and item.author == 'x' %}{% endif %}",
            "{% if type == 'product' %}{% elsif item.author == 'x' %}{% endif %}",
            "{% for x in list %}{{ item.author }}{% endfor %}",
            "{% for x in list %}{% else %}{{ item.author }}{% endfor %}",
            "{% if type == 'product' %}{% break %}{% endif %}{{ item.author }}",
            "{% break %}{{ item.author }}",
            "{% include 'other' %}{{ item.author }}",
            "{% if key == 'author' %}{{ item[key] }}{% endif %}",
            // The condition decides what a name is, further up.
            "{% assign x = nil %}{% if type == 'article' %}{% assign x = item %}{% endif %}\
             {{ x.author }}",
            "{% assign k = 'title' %}{% if type == 'article' %}{% assign k = 'author' %}{% endif %}\
             {{ item[k] }}",
            // Nothing passes `x` yet.
            "{% assign k = x | append: 'titel' %}{{ product[k] }}",
            "{% if type == 'article' %}{% assign x = product %}{% endif %}{{ x.author }}",
            "{% if key == 'x' %}{% assign x = product %}{% endif %}{% assign y = x %}{{ y.author }}",
            "{% capture k %}author{% endcapture %}\
             {% if type == 'article' %}{% assign item = item %}{% endif %}{{ item[k] }}",
        ] {
            let mut found = verdicts(snippet, &[PRODUCT]);
            found.retain(|verdict| verdict != "fine");
            assert_eq!(found, ["for something else"], "{snippet}");
        }
        // These always run.
        for snippet in [
            "{% if item.author == 'x' %}{% endif %}{% if type == 'article' %}{% endif %}",
            "{% if item.author == 'x' and type %}{% endif %}",
            "{% if item.author != type %}{% endif %}",
            "{% if item.author == false %}{% endif %}",
            "{% assign x = item.author | escape %}{{ x }}",
            "{% assign x = item.author %}{% if x == 'x' %}{% endif %}",
            "{% render 'other', x: item.author %}",
            "{% if x %}{% endif %}{{ item.author }}{% snippet never_closed %}",
            "{% case item.author %}{% when 'x' %}{% endcase %}",
            "{% case type %}{% when 'x' %}{% when item.author %}{% endcase %}",
            "{% for x in list %}{% if x %}{% break %}{% endif %}{% endfor %}{{ item.author }}",
            "{% for x in item.author %}{% endfor %}",
            "{% form 'cart' %}{{ item.author }}{% endform %}",
        ] {
            assert_eq!(verdicts(snippet, &[PRODUCT]), [ITEM], "{snippet}");
        }
    }

    /// The snippet looks which kind of thing it got.
    #[test]
    fn a_question_whether_there_is_a_value_is_not_a_mistake() {
        for snippet in [
            "{% if item.author %}{% endif %}",
            "{% unless item.author %}{% endunless %}",
            "{% if item.author and type == 'x' %}{% endif %}",
            "{% if item.author == blank %}{% endif %}",
            "{% unless empty != item.author %}{% endunless %}",
            "{% if item.author == nil or type == 'x' %}{% endif %}",
            "{% if item.author == '' %}{% endif %}",
            "{% case item.author %}{% when 'x' %}{% when blank %}{% endcase %}",
            "{% case empty %}{% when item.author %}{% endcase %}",
            "{% assign image = item.author | default: item.title %}",
            "{{ item.author | escape | default: 'x' }}",
            "{% echo item.title | default: item.author %}",
            "{{ item.title | default: 'x', allow_false: item.author }}",
            "{% if item.title and item.author %}{% endif %}",
            "{% assign x = item.author %}{% if x %}{% endif %}",
            "{% assign x = item.author %}{% assign y = x %}{{ y | default: 'x' }}",
        ] {
            let mut found = verdicts(snippet, &[PRODUCT]);
            found.retain(|verdict| verdict != "fine");
            assert_eq!(found, ["for something else"], "{snippet}");
        }
        // The question is about all of it.
        let longer = "{% if item.zzz.name %}{% endif %}";
        let found = verdicts(longer, &[PRODUCT]);
        assert!(
            found.contains(&"for something else".to_string()),
            "{found:?}"
        );
        // What's read further down doesn't ask any more.
        let inside = "{% if item.author %}{% endif %}{{ item.author }}";
        assert_eq!(verdicts(inside, &[PRODUCT]), ["for something else", ITEM]);
        let declared =
            "{% doc %}\n @param {product} item\n{% enddoc %}{% if item.titel %}{% endif %}";
        let hint = "alone: Did you mean `title`?";
        assert_eq!(verdicts(declared, &[PRODUCT]), [hint]);
    }

    #[test]
    fn what_the_snippet_says_itself_is_reported_in_every_branch() {
        let declared = "{% doc %}\n @param {product} item\n{% enddoc %}\
                        {% if type == 'article' %}{{ item.titel }}{% endif %}";
        let hint = "alone: Did you mean `title`?";
        assert_eq!(verdicts(declared, &[PRODUCT]), [hint]);
        let global = "{% if type == 'article' %}{{ product.titel }}{% endif %}";
        assert_eq!(verdicts(global, &[PRODUCT]), [hint]);
        let text =
            "{% if type %}{% assign x = type | append: 'a' %}{{ x.size }}{{ x.y }}{% endif %}";
        assert_eq!(
            verdicts(text, &[PRODUCT]),
            ["fine", "alone: A text only has `first`, `last` and `size`."]
        );
    }

    #[test]
    fn an_owner_and_a_key_from_different_callers_are_never_a_mistake() {
        let snippet = "{{ item[key] }}";
        // `author` only comes with an article.
        assert_eq!(verdicts(snippet, &[ARTICLE]), ["fine"]);
        let works = "{% render 'a', item: product, key: 'title' %}";
        assert_eq!(verdicts(snippet, &[ARTICLE, works]), ["fine"]);
        let (owner, key) = (
            "{% render 'a', item: product %}",
            "{% render 'a', key: 'zzz' %}",
        );
        assert_eq!(verdicts(snippet, &[owner, key]), ["for something else"]);
        let (owner, key) = (
            "{% render 'a', item: product, key: nil %}",
            "{% render 'a', item: nil, key: 'zzz' %}",
        );
        assert_eq!(verdicts(snippet, &[owner, key]), ["for something else"]);
        // Such a call can leave out the key.
        let any = "{% render 'a', item: product, key: 'zzz' %}{% include kind %}";
        assert_eq!(verdicts(snippet, &[any]), ["for something else"]);
        let through_another = [
            ("snippets/a.liquid", snippet),
            ("snippets/b.liquid", "{% render 'a', item: i, key: k %}"),
            (
                "sections/main.liquid",
                "{% render 'b', i: product %}{% render 'b', k: 'zzz' %}",
            ),
        ];
        assert_eq!(verdicts_in(&through_another), ["for something else"]);
    }

    /// `b` renders `a` for an article, but it only ever gets a product.
    #[test]
    fn a_call_that_may_not_run_proves_nothing() {
        let with_call = |call: &str, snippet: &str, others: &str| {
            let caller = format!("{{% render 'b', item: product, type: 'product' %}}{others}");
            verdicts_in(&[
                ("snippets/a.liquid", snippet),
                ("snippets/b.liquid", call),
                ("sections/main.liquid", &caller),
            ])
        };
        let snippet = "{{ item.author }}";
        let guarded = "{% if type == 'article' %}{% render 'a', item: item %}{% endif %}";
        assert_eq!(with_call(guarded, snippet, ""), ["for something else"]);
        assert_eq!(with_call(guarded, snippet, PRODUCT), [ITEM]);
        let always = "{% render 'a', item: item %}";
        let origin = "`item` (as in snippets/b.liquid:1).";
        assert_eq!(with_call(always, snippet, ""), [origin]);
        // It has no `other` to share, which changes nothing about the item.
        let has_other = "{% render 'a', other: shop %}";
        assert_eq!(with_call("{% include 'a' %}", snippet, has_other), [origin]);
        let of_list = "{% for x in list %}{% render 'a', item: x %}{% endfor %}";
        let list = "{% render 'b', list: product.media %}";
        let missing = "{{ item.zzz }}";
        assert_eq!(with_call(of_list, missing, list), ["for something else"]);
        // It passes on what it says itself.
        let own = "{% if type == 'article' %}{% render 'a', item: product %}{% endif %}";
        assert_eq!(with_call(own, snippet, ""), [origin]);

        // One of the keys surely gets there, and it works.
        let guarded =
            "{% if type == 'article' %}{% render 'a', item: item, key: 'author' %}{% endif %}";
        let sure = "{% render 'a', item: product, key: 'title' %}";
        let one_text = "one of the texts that the key can be doesn't exist, and it isn't sure that \
                        it's ever used";
        assert_eq!(with_call(guarded, "{{ item[key] }}", sure), [one_text]);
        // Two callers further up, and only one of them is sure.
        let twice = verdicts_in(&[
            ("snippets/a.liquid", snippet),
            ("snippets/b.liquid", "{% render 'a', item: item %}"),
            (
                "snippets/c.liquid",
                "{% if type == 'article' %}{% render 'b', item: item %}{% endif %}",
            ),
            (
                "sections/main.liquid",
                "{% render 'c', item: product, type: 'product' %}",
            ),
        ]);
        assert_eq!(twice, ["for something else"]);
    }
}
