//! `UndefinedSetting` reports a read of a setting that no schema defines. Liquid
//! gives no error for it, so the page can lose a value without anyone noticing.

use crate::check::own_check::Looked;
use crate::check::own_check::OwnCheck;
use crate::check::own_check::Verdict;
use crate::check::similar_name::similar_name;
use crate::core::model::setting_reads::ReadSetting;
use crate::core::model::settings::Defined;
use crate::core::model::settings::Scope;
use crate::core::model::theme::ThemeModel;
use crate::core::report::Severity;

pub const CHECK: OwnCheck = OwnCheck {
    name: "UndefinedSetting",
    severity: Severity::Error,
    is_on_by_default: true,
    uses_types: false,
    looks_at: "settings reads",
    run: |theme, _| run(theme),
};

fn run(theme: &ThemeModel) -> Vec<Looked> {
    let mut looked = Vec::new();
    for read in &theme.setting_reads {
        looked.push(Looked {
            place: read.place.clone(),
            verdict: match &read.setting {
                ReadSetting::Decided { name, scope } => look_up(name, scope, theme),
                ReadSetting::Undecided { reason, .. } => Verdict::Unchecked(reason.text()),
            },
        });
    }
    looked
}

fn look_up(name: &str, scope: &Scope, theme: &ThemeModel) -> Verdict {
    let settings = theme
        .settings
        .defined_in(scope)
        .map_or(&[][..], Defined::settings);
    let defined: Vec<&str> = settings.iter().map(|setting| setting.id.as_str()).collect();
    if defined.contains(&name) {
        return Verdict::Fine;
    }
    Verdict::Mistake {
        message: message(name, scope),
        hint: similar_name(name, &defined).map(|similar| format!("Did you mean `{similar}`?")),
    }
}

fn message(name: &str, scope: &Scope) -> String {
    match scope {
        Scope::Theme => {
            format!("The theme setting `{name}` isn't defined in config/settings_schema.json.")
        }
        Scope::Section(_) => {
            format!("The section setting `{name}` isn't defined in this section's schema.")
        }
        Scope::BlocksOfSection(_) => {
            format!(
                "The block setting `{name}` isn't defined by any block in this section's schema."
            )
        }
        Scope::ThemeBlock(_) => {
            format!("The block setting `{name}` isn't defined in this block's schema.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::run;
    use crate::check::own_check::Verdict;
    use crate::core::model::setting_reads::ReadSetting;
    use crate::core::model::settings::Scope;
    use crate::core::model::theme::extension_of;
    use crate::core::model::theme::theme_of;

    const THEME_SETTINGS: (&str, &str) = (
        "config/settings_schema.json",
        r#"[{ "name": "theme_info" }, { "name": "Colors", "settings": [
            { "type": "header", "content": "Colors" },
            { "type": "color_palette", "id": "palette" },
            { "type": "color", "id": "color" }
        ] }]"#,
    );
    const OWN_SCHEMA: &str =
        r#"{% schema %}{ "settings": [{ "type": "text", "id": "own" }] }{% endschema %}"#;

    const FINE: &str = "fine";
    const MISTAKE: &str = "mistake";
    const COMPUTED: &str = "the setting's name is only known when the page is built";
    const OTHER_FILE: &str = "the section or block is in another file";
    const UNCLEAR: &str = "it isn't clear whose settings they are";
    const SHARED: &str = "the section accepts blocks from the blocks folder";
    const STATIC: &str = "a static block can be among the section's blocks";
    const CHECKOUT: &str = "Shopify can add checkout settings by itself";
    const BROKEN: &str = "the schema can't be read";
    const SYNTAX: &str = "the code has a syntax error";

    /// What the check says about each read, in the order of the files and the code.
    fn verdicts(files: &[(&str, &str)]) -> Vec<String> {
        let mut looked = run(&theme_of(files));
        looked.sort_by_key(|looked| (looked.place.path.clone(), looked.place.start));
        looked
            .into_iter()
            .map(|looked| text_of(looked.verdict))
            .collect()
    }

    fn text_of(verdict: Verdict) -> String {
        match verdict {
            Verdict::Fine => FINE.to_string(),
            Verdict::Mistake { .. } => MISTAKE.to_string(),
            Verdict::Unchecked(reason) => reason.to_string(),
        }
    }

    #[test]
    fn an_extension_knows_only_the_settings_of_its_own_blocks() {
        let code = "{{ block.settings.own }}{{ block.settings.missing }}\
                    {{ settings.palette }}{{ settings.checkout_x }}{{ section.settings.x }}";
        let block = format!("{code}{OWN_SCHEMA}");
        let looked = run(&extension_of(&[
            ("blocks/a.liquid", &block),
            ("snippets/b.liquid", code),
        ]));
        let verdicts: Vec<String> = looked.into_iter().map(|l| text_of(l.verdict)).collect();

        let theme = "the settings are those of the theme the app is added to";
        let in_block = [FINE, MISTAKE, theme, theme, OTHER_FILE];
        let in_snippet = [OTHER_FILE, OTHER_FILE, theme, theme, OTHER_FILE];
        assert_eq!(verdicts, [in_block, in_snippet].concat());
    }

    /// The same for one file in a theme that has only the theme settings.
    fn verdicts_in(path: &str, code: &str) -> Vec<String> {
        verdicts(&[THEME_SETTINGS, (path, code)])
    }

    /// The text of the one mistake in a file, and its hint.
    fn mistake_in(path: &str, code: &str) -> (String, Option<String>) {
        let looked = run(&theme_of(&[THEME_SETTINGS, (path, code)]));
        match looked.into_iter().next().unwrap().verdict {
            Verdict::Mistake { message, hint } => (message, hint),
            _ => panic!("no mistake in {code}"),
        }
    }

    #[test]
    fn each_kind_of_file_and_each_kind_of_setting() {
        for path in [
            "layout/theme.liquid",
            "templates/customers/login.liquid",
            "sections/a.liquid",
            "blocks/a.liquid",
            "snippets/a.liquid",
        ] {
            let code = "{{ settings.color }}{{ settings.missing }}";
            assert_eq!(verdicts_in(path, code), [FINE, MISTAKE], "{path}");
        }

        for (path, section, block) in [
            ("layout/theme.liquid", OTHER_FILE, OTHER_FILE),
            ("templates/page.liquid", OTHER_FILE, OTHER_FILE),
            ("snippets/a.liquid", OTHER_FILE, OTHER_FILE),
            ("blocks/a.liquid", OTHER_FILE, MISTAKE),
            ("sections/a.liquid", MISTAKE, MISTAKE),
        ] {
            let code = "{{ section.settings.missing }}{{ block.settings.missing }}";
            let code = format!("{code}{OWN_SCHEMA}");
            assert_eq!(verdicts_in(path, &code), [section, block], "{path}");
        }

        let code = format!("{{{{ section.settings.own }}}}{OWN_SCHEMA}");
        assert_eq!(verdicts_in("sections/a.liquid", &code), [FINE]);
        let code = format!("{{{{ block.settings.own }}}}{OWN_SCHEMA}");
        assert_eq!(verdicts_in("blocks/a.liquid", &code), [FINE]);
    }

    #[test]
    fn reads_are_found_wherever_liquid_runs() {
        let code = "\
            <a href=\"{{ settings.missing }}\" {% if settings.missing %}hidden{% endif %}>\n\
            {% liquid\n\
              for x in settings.missing\n\
                echo 'a' | append: settings.missing\n\
              endfor\n\
            %}\n\
            {% render 'a', size: settings.missing %}\n\
            <script>{{ settings.missing }}</script><!-- {{ settings.missing }} -->\n\
            {% style %}{{ settings.missing }}{% endstyle %}</a>";
        assert_eq!(verdicts_in("layout/theme.liquid", code), [MISTAKE; 8]);
    }

    #[test]
    fn text_that_does_not_run_is_not_looked_at() {
        let code = "\
            {% comment %}{{ settings.missing }}{% endcomment %}\n\
            {% # settings.missing %}\n\
            {% raw %}{{ settings.missing }}{% endraw %}\n\
            {% doc %}{{ settings.missing }} @example {{ settings.missing }}{% enddoc %}\n\
            {% javascript %}{{ settings.missing }}{% endjavascript %}\n\
            {% stylesheet %}{{ settings.missing }}{% endstylesheet %}";
        assert_eq!(verdicts_in("snippets/a.liquid", code), [""; 0]);
    }

    #[test]
    fn a_file_with_its_own_settings_is_left_alone() {
        let read = "{{ settings.missing }}";
        for own in [
            "{% doc %}\n @param {object} settings\n{% enddoc %}",
            "{% assign settings = product %}",
            "{% assign settings = settings | default: empty %}",
            "{% capture settings %}{% endcapture %}",
            "{% capture 'settings' %}{% endcapture %}",
            "{% for settings in collections %}{% endfor %}",
            "{% tablerow settings in collections %}{% endtablerow %}",
        ] {
            let code = format!("{own}{read}");
            assert_eq!(verdicts_in("snippets/a.liquid", &code), [UNCLEAR], "{own}");
            assert_eq!(verdicts_in("sections/a.liquid", &code), [UNCLEAR], "{own}");
        }

        for (call, expected) in [
            ("{% render 'a', settings: product %}", UNCLEAR),
            ("{% render 'a' with product as settings %}", UNCLEAR),
            ("{% render 'a' for products as settings %}", UNCLEAR),
            ("{% include 'a', settings: product %}", UNCLEAR),
            ("{% include name, settings: product %}", UNCLEAR),
            ("{% assign settings = 1 %}{% include 'a' %}", UNCLEAR),
            // An included snippet can include the next one.
            ("{% assign settings = 1 %}{% include 'c' %}", UNCLEAR),
            (
                "{% capture settings | x %}{% endcapture %}{% include 'a' %}",
                UNCLEAR,
            ),
            ("{% increment settings, 1 %}{% include 'a' %}", UNCLEAR),
            (
                "{% for settings in b, c %}{% include 'a' %}{% endfor %}",
                UNCLEAR,
            ),
            (
                "{% liquid\n if a\n capture settings\n include 'a'\n%}",
                UNCLEAR,
            ),
            (
                "{% liquid\n if a\n render 'a' with b as settings\n%}",
                UNCLEAR,
            ),
            (
                "{% content_for 'block', type: 'a', settings: b | c %}{% include 'a' %}",
                UNCLEAR,
            ),
            // Here `settings` is only a value.
            (
                "{% content_for 'block', type: 'x', id: 'y', a: settings.color | default: 'red' %}",
                MISTAKE,
            ),
            ("{% liquid\n if a\n echo settings.color\n%}", MISTAKE),
            (
                "{% liquid\n if a\n render 'a', b: settings.color\n%}",
                MISTAKE,
            ),
            ("{% assign a = settings.color, %}{% include 'a' %}", MISTAKE),
            (
                "{% for a in settings.color, b %}{% include 'a' %}{% endfor %}",
                MISTAKE,
            ),
            // A file that can't be read, with the word in it.
            ("{% render 'a', settings: product %}{% if %", UNCLEAR),
            ("{% render 'a', color: settings.color %}", MISTAKE),
            ("{% render 'b', settings: product %}", MISTAKE),
            // `render` shares no names.
            ("{% assign settings = 1 %}{% render 'a' %}", MISTAKE),
        ] {
            assert_eq!(verdict_in_a_snippet(call), expected, "{call}");
        }
    }

    #[test]
    fn tags_left_as_text_can_give_a_file_its_own_settings() {
        for (call, expected) in [
            // Tags that Shopify's parser leaves as text, or doesn't know.
            ("{% render 'a', settings: product | default: 1 %}", UNCLEAR),
            ("{%render'a',settings:product%}", UNCLEAR),
            ("{% future 'a', settings: product %}", UNCLEAR),
            (
                "{% liquid\n if a\n render 'a', settings: product\n%}",
                UNCLEAR,
            ),
            (
                "{% liquid\n for a in b\n assign settings = a\n include 'a'\n%}",
                UNCLEAR,
            ),
            (
                "{% assign settings = 1 %}{% include 'a', x: y | default: 1 %}",
                UNCLEAR,
            ),
            (
                "{% assign settings = 1 %}{% include 'a', a: x == 1 %}",
                UNCLEAR,
            ),
            ("{% assign settings = 1 %}{% include 'a', a=1 %}", UNCLEAR),
            (
                "{% assign settings = 1 %}{% include 'a', class: 'a' 'b' %}",
                UNCLEAR,
            ),
            (
                "{% assign settings = 1 %}{% include 'a' with a: 1 %}",
                UNCLEAR,
            ),
            ("---\n{% render 'a', settings: product %}\n---", UNCLEAR),
            ("{% if settings.color = 1 %}{% endif %}", MISTAKE),
            ("{% render 'b', settings: product | default: 1 %}", MISTAKE),
        ] {
            assert_eq!(verdict_in_a_snippet(call), expected, "{call}");
        }
    }

    /// What the check says about `settings.missing` in a snippet named `a`, when a
    /// template has this code.
    fn verdict_in_a_snippet(code: &str) -> String {
        let looked = run(&theme_of(&[
            THEME_SETTINGS,
            ("snippets/a.liquid", "{{ settings.missing }}"),
            ("snippets/c.liquid", "{% include 'a' %}"),
            ("templates/page.liquid", code),
        ]));
        let mut in_the_snippet = looked
            .into_iter()
            .filter(|looked| looked.place.path == "snippets/a.liquid");
        text_of(in_the_snippet.next().unwrap().verdict)
    }

    #[test]
    fn an_included_snippet_can_set_names_for_the_file_that_includes_it() {
        for snippet in [
            "{% assign settings = product %}",
            // It can't be read, so it may set any name in it.
            "{% assign settings = product %}{% if %",
        ] {
            let files = [
                THEME_SETTINGS,
                (
                    "layout/theme.liquid",
                    "{% include 'a' %}{{ settings.missing }}",
                ),
                ("snippets/a.liquid", snippet),
            ];
            assert_eq!(verdicts(&files)[0], UNCLEAR, "{snippet}");
        }
    }

    #[test]
    fn other_names_for_settings_are_followed() {
        for (code, expected) in [
            (
                "{% assign s = block.settings %}{{ s.missing }}{{ s.own }}",
                vec![MISTAKE, FINE],
            ),
            (
                "{% assign b = block %}{% assign s = b['settings'] %}{{ s.missing }}",
                vec![MISTAKE],
            ),
            (
                "{% assign s = block.settings %}{{ s.missing }}{% assign s = product %}",
                vec![UNCLEAR],
            ),
            (
                "{% assign s = block.settings %}{% assign s = settings %}{{ s.missing }}",
                vec![UNCLEAR],
            ),
            (
                "{% assign s = block.settings | default: product %}{{ s.missing }}",
                vec![UNCLEAR],
            ),
            (
                "{% assign s = product | default: block.settings %}{{ s.missing }}",
                vec![UNCLEAR],
            ),
            // The tag is broken, so `s` can be anything after it.
            (
                "{% assign s = block.settings %}{% liquid\n if a\n assign s = b\n%}{{ s.missing }}",
                vec![UNCLEAR],
            ),
            // Not the setting, but what it's set to.
            (
                "{% assign s = block.settings.own %}{{ s.missing }}",
                vec![FINE],
            ),
            // Because of the loop, `b` can be the product.
            (
                "{% assign a = block.settings %}{% for i in (1..2) %}{% assign b = a %}\
                 {{ b.missing }}{% assign a = product %}{% endfor %}",
                vec![UNCLEAR],
            ),
            ("{% assign a = b %}{% assign b = a %}{{ a.x }}", vec![]),
        ] {
            let code = format!("{code}{OWN_SCHEMA}");
            assert_eq!(verdicts_in("blocks/a.liquid", &code), expected, "{code}");
        }
    }

    #[test]
    fn brackets_deeper_names_and_special_names() {
        for (code, expected) in [
            ("{{ settings['missing'] }}", MISTAKE),
            ("{{ settings['color'] }}", FINE),
            ("{{ settings[name] }}", COMPUTED),
            ("{{ ['settings'].missing }}", MISTAKE),
            ("{{ [name].settings.missing }}", UNCLEAR),
            ("{{ settings.palette.anything }}", FINE),
            ("{{ settings.palette.settings.anything }}", FINE),
            ("{{ settings.missing.width }}", MISTAKE),
            ("{{ settings.checkout_logo_image }}", CHECKOUT),
            // A color scheme has settings too, which another part of the schema defines.
            ("{{ scheme.settings.background }}", UNCLEAR),
        ] {
            assert_eq!(verdicts_in("snippets/a.liquid", code), [expected], "{code}");
        }
    }

    #[test]
    fn blocks_of_a_section() {
        let read = "{% for block in section.blocks %}{{ block.settings.x }}{% endfor %}";
        let one =
            r#"{ "type": "one", "name": "One", "settings": [{ "type": "text", "id": "x" }] }"#;
        let two = r#"{ "type": "two", "name": "Two" }"#;
        for (blocks, expected) in [
            (format!("{one}, {two}"), FINE),
            (two.to_string(), MISTAKE),
            (format!(r#"{two}, {{ "type": "@app" }}"#), MISTAKE),
            (format!(r#"{two}, {{ "type": "@theme" }}"#), SHARED),
            (format!(r#"{two}, {{ "type": "text" }}"#), SHARED),
            (String::new(), MISTAKE),
        ] {
            let code = format!("{read}{{% schema %}}{{ \"blocks\": [{blocks}] }}{{% endschema %}}");
            assert_eq!(
                verdicts_in("sections/a.liquid", &code),
                [expected],
                "{blocks}"
            );
        }
    }

    #[test]
    fn block_can_be_something_else() {
        let schema = r#"{% schema %}{ "blocks": [{ "type": "a", "name": "A" }] }{% endschema %}"#;
        for (path, code, expected) in [
            (
                "sections/a.liquid",
                "{% assign b = section.blocks | where: 'type', 'a' %}\
                 {% for block in b %}{{ block.settings.x }}{% endfor %}",
                MISTAKE,
            ),
            (
                "sections/a.liquid",
                "{{ section.blocks.first.settings.x }}",
                MISTAKE,
            ),
            (
                "sections/a.liquid",
                "{{ section.blocks[0].settings.x }}",
                MISTAKE,
            ),
            (
                "sections/a.liquid",
                "{% for block in list %}{{ block.settings.x }}{% endfor %}",
                UNCLEAR,
            ),
            // Shopify doesn't say whether these include the static block.
            (
                "sections/a.liquid",
                "{% content_for 'block', type: 'b', id: 'b' %}{{ section.blocks.first.settings.x }}",
                STATIC,
            ),
            (
                "sections/a.liquid",
                "{% render 'static' %}{{ block.settings.x }}",
                STATIC,
            ),
            // The blocks inside this one, which have their own schemas.
            (
                "blocks/a.liquid",
                "{% for block in block.blocks %}{{ block.settings.x }}{% endfor %}",
                UNCLEAR,
            ),
            (
                "blocks/a.liquid",
                "{{ section.blocks.first.settings.x }}",
                UNCLEAR,
            ),
        ] {
            let code = format!("{code}{schema}");
            let files = [
                THEME_SETTINGS,
                (path, code.as_str()),
                (
                    "snippets/static.liquid",
                    "{% content_for 'block', type: 'b', id: 'b' %}",
                ),
            ];
            assert_eq!(verdicts(&files), [expected], "{code}");
        }
    }

    #[test]
    fn a_static_block_leaves_the_sections_own_blocks_known() {
        let code = r#"{% content_for "block", type: "b", id: "b" %}{{ block.settings.x }}
            {% schema %}{ "blocks": [{ "type": "a", "name": "A",
                "settings": [{ "type": "text", "id": "x" }] }] }{% endschema %}"#;
        assert_eq!(verdicts_in("sections/a.liquid", code), [FINE]);
    }

    #[test]
    fn only_blocks_that_a_section_can_render_count_as_static() {
        let schema = r#"{% schema %}{ "blocks": [{ "type": "a", "name": "A" }] }{% endschema %}"#;
        for (code, expected) in [
            // An app's block, which is no snippet of the theme.
            ("{% render block %}", MISTAKE),
            ("{% render 'static' %}", STATIC),
            ("{% include name %}", STATIC),
            ("{% content_for 'block', type: 'b', id: a | b %}", STATIC),
            (
                "{% liquid\n if a\n content_for 'block', type: 'b', id: 'b'\n%}",
                STATIC,
            ),
            ("{% liquid\n if a\n render 'static'\n%}", STATIC),
        ] {
            let section = format!("{code}{{{{ block.settings.missing }}}}{schema}");
            let files = [
                THEME_SETTINGS,
                ("sections/a.liquid", section.as_str()),
                (
                    "snippets/static.liquid",
                    "{% content_for 'block', type: 'b', id: 'b' %}",
                ),
            ];
            assert_eq!(verdicts(&files), [expected], "{code}");
        }
    }

    #[test]
    fn a_broken_tag_can_name_an_argument_after_the_snippet() {
        for call in [
            "{% render 'settings' with product | x %}",
            "{% liquid\n if a\n render 'settings' for products\n%}",
        ] {
            let files = [
                THEME_SETTINGS,
                ("snippets/settings.liquid", "{{ settings.missing }}"),
                ("templates/page.liquid", call),
            ];
            assert_eq!(verdicts(&files), [UNCLEAR, SYNTAX], "{call}");
        }
    }

    #[test]
    fn a_broken_assign_leaves_the_names_in_its_value_alone() {
        let code = "{% assign a = settings.color, %}{{ settings.missing }}";
        assert_eq!(verdicts_in("snippets/a.liquid", code), [SYNTAX, MISTAKE]);
        let code = "{% assign settings = a, %}{{ settings.missing }}";
        assert_eq!(verdicts_in("snippets/a.liquid", code), [SYNTAX, UNCLEAR]);
    }

    #[test]
    fn an_inline_snippet_gets_settings_from_its_own_file() {
        let code = "\
            {% snippet n %}{{ settings.missing }}{% endsnippet %}\
            {% render n, settings: section.settings %}";
        assert_eq!(verdicts_in("sections/a.liquid", code), [UNCLEAR]);
    }

    #[test]
    fn settings_that_are_passed_on_are_counted() {
        for call in [
            "{% render 'b', s: block.settings %}",
            "{% render 'b' with block.settings as s %}",
            "{% assign x = block.settings %}{% render 'b', s: x %}",
            // Through another snippet.
            "{% render 'c', t: block.settings %}",
            "{% assign s = block.settings %}{% include 'b' %}",
        ] {
            let files = [
                THEME_SETTINGS,
                ("blocks/a.liquid", call),
                ("snippets/b.liquid", "{{ s.missing }}{{ product.title }}"),
                ("snippets/c.liquid", "{% render 'b', s: t %}"),
            ];
            assert_eq!(verdicts(&files), [UNCLEAR], "{call}");
        }
    }

    #[test]
    fn an_undecided_read_keeps_its_name_and_place() {
        for (code, name, shown) in [
            ("{{ section.settings['old'] }}", Some("old"), "old"),
            ("{{ section.settings.old }}", Some("old"), "old"),
            ("{{ settings[old] }}", None, "old"),
        ] {
            let theme = theme_of(&[THEME_SETTINGS, ("snippets/a.liquid", code)]);
            let read = &theme.setting_reads[0];
            let ReadSetting::Undecided { name: found, .. } = &read.setting else {
                panic!("{code} is decided");
            };
            assert_eq!(found.as_deref(), name, "{code}");
            let code_read = &read.place.code;
            assert_eq!(&code_read.first_line()[code_read.marked()], shown, "{code}");
        }
    }

    #[test]
    fn schemas_as_they_really_are() {
        let read = "{{ section.settings.own }}{{ section.settings.missing }}";
        for (schema, expected) in [
            (
                r#"{% schema %}
                   // a comment
                   { /* and another */ "settings": [{ "id": "own", "type": "text", }, ], }
                   {% endschema %}"#,
                [FINE, MISTAKE],
            ),
            ("", [MISTAKE, MISTAKE]),
            ("{% schema %}{ \"settings\": [ {% endschema %}", [BROKEN; 2]),
            ("{% schema %}{% endschema %}", [BROKEN; 2]),
            (
                "{% schema %}{ \"settings\": {} }{% endschema %}",
                [BROKEN; 2],
            ),
        ] {
            let code = format!("{read}{schema}");
            assert_eq!(
                verdicts_in("sections/a.liquid", &code),
                expected,
                "{schema}"
            );
        }
        for theme_settings in ["", "{}", "[{ \"settings\": [ }]"] {
            let files = [
                ("config/settings_schema.json", theme_settings),
                ("layout/theme.liquid", "{{ settings.color }}"),
            ];
            assert_eq!(verdicts(&files), [BROKEN], "{theme_settings}");
        }
        assert_eq!(
            verdicts(&[("layout/theme.liquid", "{{ settings.color }}")]),
            [BROKEN]
        );
    }

    #[test]
    fn code_with_a_syntax_error_is_unchecked() {
        // Wrong HTML, a wrong output, and a file that can't be read at all.
        for code in [
            "<div>{{ settings.missing }}</p>",
            "{{ settings.missing | }}",
            "{{ settings.missing }}{% if %",
        ] {
            assert_eq!(verdicts_in("snippets/a.liquid", code), [SYNTAX], "{code}");
        }
    }

    #[test]
    fn every_read_is_counted_and_settings_know_their_place() {
        let section = "\
            {{ settings.color }}{{ settings.missing }}{{ settings[name] }}\n\
            {{ section.settings.own }}{{ product.title }}\n\
            {% schema %}\n\
            {\n\
              \"settings\": [\n\
                { \"type\": \"text\",\n\
                  \"id\": \"own\" }],\n\
              \"blocks\": [{ \"type\": \"a\", \"name\": \"A\", \"settings\": [\n\
                  { \"type\": \"url\", \"id\": \"link\" }] }]\n\
            }\n\
            {% endschema %}";
        let snippet = "{{ settings.color }}{{ section.settings.own }}";
        let theme = theme_of(&[
            THEME_SETTINGS,
            ("sections/a.liquid", section),
            ("snippets/a.liquid", snippet),
        ]);

        let reads = theme.setting_reads.iter();
        let (decided, undecided): (Vec<_>, Vec<_>) =
            reads.partition(|read| matches!(read.setting, ReadSetting::Decided { .. }));
        assert_eq!((decided.len(), undecided.len()), (4, 2));

        let own = "sections/a.liquid".to_string();
        for (scope, id, type_name, block_type, line) in [
            (Scope::Theme, "palette", "color_palette", None, 3),
            (Scope::Section(own.clone()), "own", "text", None, 7),
            (Scope::BlocksOfSection(own), "link", "url", Some("a"), 9),
        ] {
            let setting = &theme.settings.defined_in(&scope).unwrap().settings()[0];
            assert_eq!(
                (setting.id.as_str(), setting.type_name.as_str()),
                (id, type_name)
            );
            assert_eq!(setting.block_type.as_deref(), block_type);
            assert_eq!(setting.position.line, line, "{id}");
        }
    }

    #[test]
    fn the_message_says_where_the_setting_should_be() {
        assert_eq!(
            mistake_in("layout/theme.liquid", "{{ settings.colour }}"),
            (
                "The theme setting `colour` isn't defined in config/settings_schema.json.".into(),
                Some("Did you mean `color`?".into())
            )
        );
        let code = format!("{{{{ section.settings.color }}}}{OWN_SCHEMA}");
        assert_eq!(
            mistake_in("sections/a.liquid", &code),
            (
                "The section setting `color` isn't defined in this section's schema.".into(),
                // The theme setting has another scope.
                None
            )
        );
    }
}
