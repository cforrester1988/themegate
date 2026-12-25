//! Runs `gate render` on small themes: what it reports, how it ends, and what it admits
//! not to know.

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use common::small_themes::theme;
use common::{CheckRun, command_for, gate_check, run};

fn gate_render(name: &str, theme: &Path, options: &[&str]) -> CheckRun {
    run(command_for(name, &["render"], theme).args(options))
}

fn json_of(run: &CheckRun) -> Value {
    serde_json::from_str(&run.stdout).unwrap()
}

/// A template with one section, `sections/a.liquid`, and these settings.
fn template(settings: &str) -> String {
    format!(
        r#"{{
  "sections": {{
    "main": {{
      "type": "a",
      "settings": {settings}
    }}
  }},
  "order": ["main"]
}}"#
    )
}

#[test]
fn planted_mistakes_are_found_with_their_file_line_and_page() {
    let section = "{% assign size = 'large' %}\n\
        {% assign key = 'sizes.' | append: size %}<p>{{ key | t }}</p>\n\
        {% render 'price', number: section.settings.number %}\n\
        {{ section.settings.code }}\n\
        {% schema %}{ \"name\": \"A\", \"settings\": [\n\
          { \"type\": \"number\", \"id\": \"number\", \"label\": \"Number\" },\n\
          { \"type\": \"liquid\", \"id\": \"code\", \"label\": \"Code\" }] }{% endschema %}\n";
    let price = "{% assign picture = number %}\n\
        {{ picture | image_url: width: 100 }}\n{{ 10 | divided_by: number }}\n";
    let index = template("{ \"number\": 0,\n \"code\": \"{{ 'a' | t }\" }");
    let product = template(r#"{ "number": 0 }"#);
    let files = [
        ("sections/a.liquid", section),
        ("snippets/price.liquid", price),
        (
            "locales/en.default.json",
            r#"{ "sizes": { "small": "Small" } }"#,
        ),
        ("templates/index.json", index.as_str()),
        ("templates/product.json", product.as_str()),
    ];
    let theme = theme("planted-mistakes", &files);

    let run = gate_render("planted-mistakes", &theme, &["--format", "json"]);

    let both = [
        "templates/index.json (main)",
        "templates/product.json (main)",
    ];
    let finding = |finding: &Value| {
        let field = |name: &str| finding[name].clone();
        let line = finding["start"]["line"].clone();
        (
            field("check"),
            field("path"),
            line,
            field("message"),
            field("seenIn"),
        )
    };
    let report = json_of(&run);
    let found: Vec<_> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(finding)
        .collect();
    let expected = [
        (
            "MissingTranslation",
            "sections/a.liquid",
            2,
            "The theme has no translation `sizes.large` in `en`.",
            &both[..],
        ),
        (
            "LiquidError",
            "snippets/price.liquid",
            2,
            "Liquid error: image_url needs an image, not integer",
            &both[..],
        ),
        (
            "LiquidError",
            "snippets/price.liquid",
            3,
            "Liquid error: divided by 0",
            &both[..],
        ),
        (
            "LiquidError",
            "templates/index.json",
            6,
            "Liquid error: Variable '{{ 'a' | t }' was not properly terminated with regexp: /\\}\\}/",
            &both[..1],
        ),
    ];
    let expected = expected.map(|(check, path, line, message, seen_in)| {
        (
            json!(check),
            json!(path),
            json!(line),
            json!(message),
            json!(seen_in),
        )
    });
    assert_eq!(found, expected);
    assert_eq!(run.code, Some(1));

    let check = gate_check("planted-mistakes", &theme, &["--format", "json"]);
    let findings = json_of(&check)["findings"].clone();
    let in_liquid = findings.as_array().unwrap().iter();
    let in_liquid: Vec<_> = in_liquid
        .filter(|one| one["path"] != "templates/index.json")
        .collect();
    assert!(in_liquid.is_empty(), "{in_liquid:?}");

    let text = gate_render("planted-mistakes", &theme, &[]).stdout;
    let expected = "snippets/price.liquid:3:1: error[LiquidError]: Liquid error: divided by 0";
    assert!(text.contains(expected), "{text}");
    assert!(
        text.contains("note: seen in templates/index.json (main), templates/product.json (main)")
    );
}

#[test]
fn unknown_parts_are_named_and_the_rest_renders() {
    let section = "{{ content_for_header }}{{ 1 | divided_by: 0 }}\n\
        {% for block in section.blocks %}{% render block %}{% endfor %}\n\
        {% if content_for_header %}{% endif %}\n\
        {% schema %}{ \"name\": \"A\", \"blocks\": [{ \"type\": \"@app\" }], \
        \"settings\": [{ \"type\": \"page\", \"id\": \"page\", \"label\": \"Page\" }] }{% endschema %}";
    let index = r#"{ "sections": {
        "main": { "type": "a", "settings": { "page": "our-story" }, "custom_css": ["p { color: red }"],
          "blocks": { "stars": { "type": "shopify://apps/reviews/blocks/stars/0190-ab" } },
          "block_order": ["stars"] },
        "apps": { "type": "apps" } },
      "order": ["main", "apps"] }"#;
    let files = [
        ("sections/a.liquid", section),
        ("templates/index.json", index),
        ("templates/index.context.canada.json", "{}"),
        ("sections/header-group.context.canada.json", "{}"),
        ("sections/header-group.context.b2b.json", "{}"),
    ];
    let theme = theme("unknown-parts", &files);

    let run = gate_render("unknown-parts", &theme, &["--format", "json"]);

    let report = json_of(&run);
    let expected = json!({
        "languages": ["en"],
        "templates": 1,
        "layouts": 1,
        "sections": 1,
        "unusedSections": 0,
        "outputs": 4,
        "knownOutputs": 2,
        "undecided": 1,
        "standIns": 1,
        "leftOut": {
            "Shopify's own section apps": 1,
            "a template's changes for one market": 1,
            "custom CSS from the theme editor": 1,
            "the section group header-group for one market": 2,
        },
        "notUsed": [],
        "notRun": [],
    });
    assert_eq!(report["rendered"], expected);
    let expected =
        json!({ "content_for_header isn't in the data": 3, "the app block reviews/stars": 1 });
    assert_eq!(report["unchecked"]["LiquidError"]["reasons"], expected);
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);

    let text = gate_render("unknown-parts", &theme, &[]).stdout;
    for line in [
        "Rendered 1 template, 1 layout, 1 section and 0 unused sections: 1 error, 0 warnings, 0 infos",
        "Known values: 2 of 4 outputs (50%)",
        "     1  the app block reviews/stars",
        "Left out: Shopify's own section apps (1)",
    ] {
        assert!(text.lines().any(|one| one == line), "{line}: {text}");
    }
}

#[test]
fn the_exit_code_says_how_the_run_ended() {
    let silent = "{% assign a = 1 | divided_by: 0 %}";
    let endless =
        "{% for a in (1..99999999) %}{% for b in (1..99999999) %}{% endfor %}{% endfor %}";
    let good = template("{}");
    let missing = r#"{ "sections": { "main": { "type": "gone" }, "a": { "type": "a" } },
        "order": ["main", "a"] }"#;
    let cases = [
        ("clean", "{{ 'a' }}", good.as_str(), 0, None),
        ("error", "{{ 1 | divided_by: 0 }}", &good, 1, None),
        ("silent-error", silent, &good, 0, None),
        ("unknown-filter", "{{ 1 | payment_terms }}", &good, 0, None),
        ("endless", endless, &good, 2, Some("render-stopped")),
        (
            "unreadable",
            "a",
            "{ \"sections\": ",
            2,
            Some("broken-template"),
        ),
        ("missing-section", "a", missing, 2, Some("broken-template")),
        (
            "order",
            "a",
            r#"{ "sections": {}, "order": "main" }"#,
            2,
            Some("broken-template"),
        ),
        (
            "sections-list",
            "a",
            r#"{ "sections": [], "order": [] }"#,
            2,
            Some("broken-template"),
        ),
        // Bytes that aren't text beside a letter stop Ruby itself.
        (
            "fault",
            "{{ '/w==' | base64_decode | append: 'é' }}",
            &good,
            2,
            Some("crashed"),
        ),
        (
            "broken-schema",
            "a{% schema %}{ 1 }{% endschema %}",
            &good,
            2,
            Some("unreadable-schema"),
        ),
    ];
    for (name, section, template, code, problem) in cases {
        let name = format!("render-{name}");
        let files = [
            ("sections/a.liquid", section),
            ("templates/index.json", template),
            ("templates/page.json", &good),
        ];
        let theme = theme(&name, &files);
        let run = gate_render(&name, &theme, &["--format", "json"]);
        assert_eq!(run.code, Some(code), "{name}: {}", run.stderr);
        let report = json_of(&run);
        let problems = report["problems"].as_array().unwrap();
        // The section is on two templates, and a file is named only once.
        assert_eq!(
            problems.len(),
            usize::from(problem.is_some()),
            "{name}: {problems:?}"
        );
        let code = problems
            .first()
            .map(|problem| problem["code"].as_str().unwrap());
        assert_eq!(code, problem, "{name}: {problems:?}");
        assert_eq!(report["finished"], json!(problem.is_none()), "{name}");
    }
}

#[test]
fn a_section_behind_a_condition_counts_only_when_it_is_on_the_page() {
    let mistake = "{{ 1 | divided_by: 0 }}";
    let layout = "{% if template.name == 'index' %}{% section 'home' %}{% endif %}\
        {% if template.name == 'cart' %}{% section 'nowhere' %}{% endif %}\
        {% if content_for_header contains 'x' %}{% section 'maybe' %}{% endif %}";
    let empty = r#"{ "sections": {}, "order": [] }"#;
    let files = [
        ("layout/theme.liquid", layout),
        ("sections/home.liquid", mistake),
        ("sections/nowhere.liquid", mistake),
        ("sections/maybe.liquid", mistake),
        ("templates/index.json", empty),
        ("templates/page.json", empty),
    ];
    let theme = theme("behind-a-condition", &files);

    let run = gate_render("behind-a-condition", &theme, &["--format", "json"]);

    let report = json_of(&run);
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{findings:?}");
    let place = "sections/home.liquid (static) on templates/index.json";
    assert_eq!(findings[0]["seenIn"], json!([place]));
    let rendered = &report["rendered"];
    assert_eq!(rendered["sections"], 2);
    let left_out = "sections/nowhere.liquid (static), which isn't on any page that gate rendered";
    assert_eq!(rendered["leftOut"], json!({ left_out: 1 }));
    let doubtful = "an error in a section that an unknown value put on the page";
    assert_eq!(report["unchecked"]["LiquidError"]["reasons"][doubtful], 1);
}

const NO_SECTIONS: &str = r#"{ "sections": {}, "order": [] }"#;

fn with_layout(layout: &str) -> String {
    format!(r#"{{ "layout": "{layout}", "sections": {{}}, "order": [] }}"#)
}

/// All places of all findings, and what the summary says was left out.
fn seen_in_and_left_out(report: &Value) -> (Vec<&str>, Vec<&str>) {
    let findings = report["findings"].as_array().unwrap().iter();
    let places = findings.flat_map(|finding| finding["seenIn"].as_array().unwrap());
    let left_out = report["rendered"]["leftOut"].as_object().unwrap();
    (
        places.map(|place| place.as_str().unwrap()).collect(),
        left_out.keys().map(String::as_str).collect(),
    )
}

#[test]
fn a_layout_that_reads_the_suffix_is_rendered_for_each_and_unused_ones_are_named() {
    let layout = "{% if template.suffix == 'gift' %}{% section 'gift' %}{% endif %}";
    let mistake = "{{ 1 | divided_by: 0 }}";
    let files = [
        ("layout/theme.liquid", layout),
        ("layout/old.liquid", mistake),
        ("sections/gift.liquid", mistake),
        ("sections/old-group.json", NO_SECTIONS),
        ("templates/product.json", NO_SECTIONS),
        ("templates/product.gift.json", NO_SECTIONS),
        // This one is compared with a name only, which costs too much time to try each time.
        (
            "layout/plain.liquid",
            "{% if template == 'page' %}{% endif %}",
        ),
        ("templates/page.json", &with_layout("plain")),
        ("templates/page.faq.json", &with_layout("plain")),
        ("templates/page.contact.json", &with_layout("plain")),
        // This one prints it, so the text of the page differs.
        ("layout/prints.liquid", "{{ template.suffix }}"),
        ("templates/blog.json", &with_layout("prints")),
        ("templates/blog.news.json", &with_layout("prints")),
    ];
    let theme = theme("render-suffix", &files);
    let run = gate_render("render-suffix", &theme, &["--format", "json"]);
    let report = json_of(&run);
    let expected = (
        vec!["sections/gift.liquid (static) on templates/product.gift.json"],
        vec![
            "layout/old.liquid, which no template asks for by its name",
            "layout/plain.liquid for a template with a suffix, where it may differ",
            "layout/prints.liquid for a template with a suffix, where it may differ",
            "sections/old-group.json, which no rendered layout or template asks for by its name",
        ],
    );
    assert_eq!(seen_in_and_left_out(&report), expected);
}

/// The condition of an `unless` counts as true when it's unknown, so its tag doesn't run.
#[test]
fn a_layout_tag_counts_only_when_it_ran() {
    let mistake = "{{ 1 | divided_by: 0 }}";
    let files = [
        ("layout/theme.liquid", mistake),
        ("layout/other.liquid", mistake),
        (
            "templates/index.json",
            r#"{ "layout": false, "sections": {}, "order": [] }"#,
        ),
        (
            "templates/cart.liquid",
            "{% if template.name == 'x' %}{% layout none %}{% endif %}",
        ),
        ("templates/page.liquid", "{% layout 'other' %}"),
        ("templates/blog.liquid", "{% layout none %}"),
        (
            "templates/search.liquid",
            "{% if content_for_header %}{% layout none %}{% endif %}",
        ),
        (
            "templates/article.liquid",
            "{% unless content_for_header %}{% layout none %}{% endunless %}",
        ),
        (
            "templates/404.liquid",
            "{% layout none %}{% layout 'other' %}",
        ),
    ];
    let theme = theme("render-layout-tags", &files);
    let run = gate_render("render-layout-tags", &theme, &["--format", "json"]);
    let report = json_of(&run);
    let unknown = "because an unknown value decides which one it has";
    let expected = [
        "the layout of templates/404.liquid, because more than one `layout` tag ran".to_string(),
        format!("the layout of templates/article.liquid, {unknown}"),
        format!("the layout of templates/search.liquid, {unknown}"),
    ];
    let (places, left_out) = seen_in_and_left_out(&report);
    assert_eq!(
        places,
        [
            "layout/other.liquid on templates/page.liquid",
            "layout/theme.liquid on templates/cart.liquid",
        ]
    );
    assert_eq!(left_out, expected);
}

/// The template and its layout both have the section.
#[test]
fn a_place_is_named_once() {
    let foot = "{% section 'foot' %}";
    let files = [
        ("layout/theme.liquid", foot),
        ("sections/foot.liquid", "{{ 1 | divided_by: 0 }}"),
        (
            "templates/index.json",
            r#"{ "layout": false, "sections": {}, "order": [] }"#,
        ),
        ("templates/cart.liquid", foot),
    ];
    let theme = theme("render-one-place", &files);
    let run = gate_render("render-one-place", &theme, &["--format", "json"]);
    let place = "sections/foot.liquid (static) on templates/cart.liquid";
    assert_eq!(seen_in_and_left_out(&json_of(&run)).0, [place]);
}

#[test]
fn a_layout_or_group_that_is_missing_or_broken_leaves_the_run_unfinished() {
    let files = [
        (
            "layout/theme.liquid",
            "{% sections 'broken' %}{% sections 'partly' %}",
        ),
        (
            "layout/other.liquid",
            "{% section 'gone' %}{% sections 'gone' %}",
        ),
        ("sections/broken.json", "{ 1 }"),
        (
            "sections/partly.json",
            r#"{ "type": "footer", "sections": { "a": { "type": "gone" } }, "order": ["a"] }"#,
        ),
        ("templates/index.json", &with_layout("theme")),
        ("templates/page.json", &with_layout("other")),
        ("templates/cart.json", &with_layout("nowhere")),
        ("templates/search.liquid", "{% layout 'gone' %}"),
    ];
    let theme = theme("render-broken-layouts", &files);
    let run = gate_render("render-broken-layouts", &theme, &["--format", "json"]);
    assert_eq!(run.code, Some(2));
    let report = json_of(&run);
    let problems = report["problems"].as_array().unwrap().iter();
    let paths: Vec<&str> = problems.map(|one| one["path"].as_str().unwrap()).collect();
    let expected = [
        "templates/cart.json",
        "sections/broken.json",
        "sections/partly.json",
        "layout/gone.liquid",
        "sections/gone.json",
        "sections/gone.liquid",
    ];
    assert_eq!(paths, expected, "{}", run.stderr);
}

#[test]
fn a_theme_can_turn_checks_on_and_off() {
    let section = "{{ product.titel }}{{ section.widht }}{{ 'gone' | t }}\n\
        {% # theme-check-disable LiquidError %}\n{{ 1 | divided_by: 0 }}";
    let product = template("{}");
    let mut files = vec![
        ("locales/en.default.json", r#"{ "here": "Here" }"#),
        ("sections/a.liquid", section),
        ("templates/product.json", product.as_str()),
    ];
    let checks = |theme: &Path| {
        let run = gate_render("render-config", theme, &["--format", "json"]);
        let findings = json_of(&run)["findings"].clone();
        let findings = findings.as_array().unwrap().iter();
        findings
            .map(|one| format!("{} {}", one["severity"], one["message"]).replace('"', ""))
            .collect::<Vec<_>>()
    };
    let missing = "error The theme has no translation `gone` in `en`.";
    assert_eq!(checks(&theme("render-config", &files)), [missing]);

    let config = "UnknownProperty:\n  enabled: true\nUnknownObjectProperty:\n  enabled: true\n\
                  MissingTranslation:\n  severity: info\n";
    files.push((".theme-check.yml", config));
    assert_eq!(
        checks(&theme("render-config", &files)),
        [
            missing.replace("error", "info").as_str(),
            "warning The property `titel` doesn't exist on the object `product`.",
            "warning The property `widht` doesn't exist on the object `section`.",
        ]
    );
}

#[test]
fn a_file_that_cannot_be_read_is_named() {
    let good = template("{}");
    let files = [
        ("sections/a.liquid", "a"),
        ("templates/index.json", good.as_str()),
        ("locales/en.default.json", "{ 1 }"),
    ];
    let theme = theme("render-bad-locale", &files);
    let run = gate_render("render-bad-locale", &theme, &["--format", "json"]);
    assert_eq!(run.code, Some(2));
    assert_eq!(
        json_of(&run)["problems"][0]["path"],
        "locales/en.default.json"
    );
}

#[test]
fn warnings_fail_a_run_only_when_asked_and_github_shows_the_page() {
    let index = template("{}");
    let files = [
        ("sections/a.liquid", "{% assign a = 1 | divided_by: 0 %}"),
        ("templates/index.json", index.as_str()),
    ];
    let theme = theme("render-fail-level", &files);
    let run = gate_render(
        "render-fail-level",
        &theme,
        &["--fail-level", "warning", "--format", "github"],
    );
    assert_eq!(run.code, Some(1), "{}", run.stderr);
    let message = "Shopify shows no message here, so `a` stays what it was before.";
    assert!(run.stdout.contains(message), "{}", run.stdout);
    assert!(
        run.stdout.contains("templates/index.json (main)"),
        "{}",
        run.stdout
    );
}

/// gate looks for the engine beside itself, and here a folder without its files is there.
#[test]
fn a_missing_engine_is_said() {
    let index = template("{}");
    let files = [
        ("sections/a.liquid", "a"),
        ("templates/index.json", index.as_str()),
    ];
    let theme = theme("render-no-engine", &files);
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("gate-without-engine");
    fs::create_dir_all(folder.join("liquid-engine")).unwrap();
    let program = folder.join("gate");
    let _ = fs::remove_file(&program);
    fs::copy(env!("CARGO_BIN_EXE_gate"), &program).unwrap();
    let usual = command_for("render-no-engine", &["render"], &theme);
    let environment = usual.get_envs().map(|(name, value)| (name, value.unwrap()));

    let mut command = Command::new(&program);
    command
        .args(usual.get_args())
        .args(["--format", "json"])
        .envs(environment);
    let run = run(&mut command);
    assert_eq!(run.code, Some(2));
    assert_eq!(json_of(&run)["problems"][0]["code"], "no-engine");
}

#[test]
fn the_documented_example_is_what_gate_prints() {
    let section = "{% assign share = 100 | divided_by: section.settings.columns %}\n\
        <p>{{ 100 | divided_by: section.settings.columns }}</p>\n\
        {% if canonical_url contains '/products/' %}\n  \
        {{ 100 | divided_by: product.price }}\n\
        {% endif %}\n\
        {% schema %}\n\
        { \"name\": \"Grid\", \"settings\": [{ \"type\": \"number\", \"id\": \"columns\", \"label\": \"Columns\" }] }\n\
        {% endschema %}\n";
    let page = r#"{ "sections": { "main": { "type": "grid", "settings": { "columns": 0 } } }, "order": ["main"] }"#;
    let files = [
        ("sections/grid.liquid", section),
        ("templates/collection.json", page),
        ("templates/page.json", page),
    ];
    let run = gate_render("doc-render", &theme("doc-render", &files), &[]);
    assert_eq!(run.code, Some(1), "{}", run.stderr);

    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/output.md");
    let text = fs::read_to_string(file).unwrap();
    let (_, section) = text.split_once("\n## A render\n").unwrap();
    let (_, example) = section.split_once("```text\n").unwrap();
    let example = example.split_once("```").unwrap().0;
    assert!(
        run.stdout == example,
        "Replace the example under \"A render\" in docs/output.md with this:\n{}",
        run.stdout
    );
}
