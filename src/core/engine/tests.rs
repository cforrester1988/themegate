use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Map, Value, json};

use super::run::Ending;
use super::run::MEMORY_ALONE;
use super::side_by_side::json_line;
use super::side_by_side::waiting_for;
use super::store::Store;
use super::theme_files::Assets;
use super::translations::Translations;
use super::waiting::Waiting;
use super::{
    Engine, ErrorKind, LiquidError, RUBY_FILES, Render, Rendered, Shared, installed_folder,
};
use crate::core::error::Error;

/// The engine that scripts/liquid_engine.py prepared.
pub fn engine() -> Engine {
    Engine::load(&installed_folder().unwrap()).unwrap()
}

/// Liquid files on their own, without data.
pub fn files(files: &[(&str, &str)]) -> Shared {
    let files = files.iter();
    Shared {
        files: files
            .map(|(path, text)| (path.to_string(), text.to_string()))
            .collect(),
        assets: Assets::new(),
        translations: Translations::default(),
        data: Store::empty(),
        settings: Map::new(),
        theme_blocks: BTreeMap::new(),
        shopify_filters: Vec::new(),
        shopify_tags: Vec::new(),
    }
}

/// A render with strict names. `variables` has to be a JSON object.
pub fn strict(name: &str, variables: Value) -> Render {
    Render {
        name: name.to_string(),
        section: None,
        globals: Map::new(),
        variables: variables.as_object().unwrap().clone(),
        strict_names: true,
    }
}

fn render_all(theme: &[(&str, &str)], renders: &[Render]) -> Vec<Result<Rendered, Error>> {
    engine().render_all(&files(theme), renders).unwrap()
}

fn render(theme: &[(&str, &str)], name: &str, variables: Value) -> Rendered {
    let mut results = render_all(theme, &[strict(name, variables)]);
    results.remove(0).unwrap()
}

pub fn error(name: &str, line: usize, message: &str) -> LiquidError {
    let kind = match message {
        _ if message.starts_with("undefined variable") => ErrorKind::Variable,
        _ => ErrorKind::Liquid,
    };
    LiquidError {
        kind,
        name: name.to_string(),
        line: Some(line),
        message: message.to_string(),
    }
}

/// A property that `owner` doesn't have.
pub fn missing_property(name: &str, line: usize, property: &str, owner: &str) -> LiquidError {
    LiquidError {
        kind: ErrorKind::Property(owner.to_string()),
        ..error(name, line, &format!("undefined property {property}"))
    }
}

pub fn waiting(renders: &[Render]) -> Arc<Waiting> {
    Arc::new(waiting_for(renders).unwrap())
}

/// Runs Ruby code and gives back what it prints.
fn run_ruby(code: &str) -> (String, Ending) {
    let engine = engine();
    let run = engine
        .ruby
        .run(
            &engine.library,
            &[("main.rb", code)],
            b"",
            &waiting(&[]),
            MEMORY_ALONE,
        )
        .unwrap();
    (run.output, run.ending)
}

#[test]
fn ruby_reaches_no_files_programs_or_connections() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let file = file.to_str().unwrap();
    let written = temporary_folder().join("written-by-ruby");
    let written = written.to_str().unwrap();
    for attempt in [
        format!("File.read({file:?})"),
        format!("File.write({written:?}, 'text')"),
        "Dir.children('/')".to_string(),
        "require 'socket'; TCPSocket.new('localhost', 80)".to_string(),
        "require 'open-uri'; URI.open('http://localhost')".to_string(),
        "puts `ls`".to_string(),
        "fork { puts 'started' }".to_string(),
    ] {
        let code = format!(
            "$stdout.sync = true; puts 'started'
             begin; {attempt}; puts 'worked'; rescue Exception; puts 'refused'; end"
        );
        let (output, ending) = run_ruby(&code);
        // Either Ruby knows by itself that it can't, or the call ends it.
        let refused = output == "started\nrefused\n";
        let stopped = output == "started\n" && matches!(ending, Ending::Failed(_));
        assert!(refused || stopped, "{attempt}: {output}");
    }
    assert!(!Path::new(written).exists());
}

#[test]
fn liquid_reaches_only_the_files_it_was_given() {
    let theme = [(
        "sections/a.liquid",
        "{% render '../../../../etc/passwd' %}|{% render 'missing' %}",
    )];
    let rendered = render(&theme, "sections/a", json!({}));
    let expected = [
        "Could not find asset snippets/../../../../etc/passwd.liquid",
        "Could not find asset snippets/missing.liquid",
    ];
    assert_eq!(
        rendered.errors,
        expected.map(|message| error("sections/a", 1, message))
    );
}

#[test]
fn a_misspelled_name_in_a_nested_snippet_is_an_error() {
    let theme = [
        (
            "sections/list.liquid",
            "{% for level in levels %}{% render 'outer', level: level %}{% endfor %}",
        ),
        (
            "snippets/outer.liquid",
            "{% doc %}\n  @param {object} level\n  @param {string} [label]\n{% enddoc %}\n\
             {{ label }}{% render 'inner', level: level %}",
        ),
        (
            "snippets/inner.liquid",
            "{{ level.title }}\n{% if level.titel %}yes{% else %}no{% endif %}\n{{ levle }}",
        ),
    ];
    // The same mistake on each turn of a loop is one error.
    let levels = json!({ "levels": [{ "title": "One" }, { "title": "Two" }] });
    let rendered = render(&theme, "sections/list", levels);

    // As on Shopify, a name without a value counts as false.
    assert_eq!(rendered.text, "\nOne\nno\n\nTwo\nno\n");
    assert_eq!(
        rendered.errors,
        [
            missing_property("snippets/inner", 2, "titel", "this value"),
            error("snippets/inner", 3, "undefined variable levle"),
        ]
    );
}

#[test]
fn strict_names_accept_what_a_theme_can_rely_on() {
    let text = "{% doc %}\n @param {product} [product] - optional\n @param size\n{% enddoc %}\
                {{ product.title }}{{ size }}\
                {% if false %}{% assign found = 1 %}{% endif %}{{ found }}\
                {{ shop.name }}{{ shop.owner }}{{ list.size }}{{ list.first.name }}\
                {% for item in list %}{{ forloop.index }}{{ item.name }}{% endfor %}";
    let theme = [("sections/a.liquid", text)];
    let mut question = strict("sections/a", json!({ "list": [{ "name": "x" }] }));
    // Known, but without a value.
    let shop = json!({ "name": "Shop", "owner": null });
    question.globals.insert("shop".to_string(), shop);

    let results = render_all(&theme, &[question]);
    let rendered = results[0].as_ref().unwrap();
    assert_eq!(rendered.errors, []);
    assert_eq!(rendered.text, "Shop1x1x");
}

#[test]
fn a_misspelled_name_is_an_error_on_every_kind_of_value() {
    let text = "{{ list.frist.title }}\n\
                {% for item in list %}{{ forloop.indx }}{% endfor %}\n\
                {{ list.first.title.siez }}\n\
                {{ price.amount }}\n\
                {{ self.shpo }}\n\
                {{ list | map: 'titel' | size }}\n\
                {% if price == 0 %}\n\
                {% elsif list.titel %}\n\
                {% endif %}\n\
                {% case price %}\n\
                {% when list.lsat %}{% endcase %}\n\
                {% comment %}assign levle{% endcomment %}{{ levle }}\n\
                {{ list.first.title.last.nope }}\n\
                {% cycle levle, 'a' %}\n\
                {% assign light = '#EA5AB9' | color_lighten: 30 %}{{ light.red.rde }}";
    let theme = [("sections/a.liquid", text)];
    let mut question = strict(
        "sections/a",
        json!({ "list": [{ "title": "x" }], "price": 5 }),
    );
    let checked = render_all(&theme, std::slice::from_ref(&question)).remove(0);
    let checked = checked.unwrap();
    let missing = |line, property, owner| missing_property("sections/a", line, property, owner);
    let undefined = |line| error("sections/a", line, "undefined variable levle");
    let expected = [
        missing(1, "frist", "a list"),
        missing(2, "indx", "the object `forloop`"),
        missing(3, "siez", "a text"),
        missing(4, "amount", "a number"),
        missing(5, "shpo", "this value"),
        missing(6, "titel", "this value"),
        missing(8, "titel", "a list"),
        missing(11, "lsat", "a list"),
        undefined(12),
        missing(13, "nope", "a text"),
        undefined(14),
        missing(15, "rde", "a number"),
    ];
    assert_eq!(checked.errors, expected);

    // The names are only reported. What's printed stays the same.
    question.strict_names = false;
    let unchecked = render_all(&theme, &[question]).remove(0).unwrap();
    assert_eq!(unchecked.errors, []);
    assert_eq!(unchecked.text, checked.text);
}

#[test]
fn renders_do_not_see_each_other() {
    let text = "{{ title }}{{ kept }}{% assign kept = title %}{% increment count %}\
                {% cycle 'a', 'b' %}{% render 'inner' %}";
    let theme = [
        ("sections/a.liquid", text),
        ("snippets/inner.liquid", "[{{ title }}{{ shop }}]"),
    ];
    let mut renders = Vec::new();
    for title in ["One", "Two", ""] {
        let mut question = strict("sections/a", json!({ "title": title }));
        question.strict_names = false;
        question.globals.insert("shop".to_string(), json!("Shop"));
        renders.push(question);
    }
    renders[2].variables.clear();

    let results = render_all(&theme, &renders);
    let texts: Vec<&str> = results
        .iter()
        .map(|result| result.as_ref().unwrap().text.as_str())
        .collect();
    assert_eq!(texts, ["One0a[Shop]", "Two0a[Shop]", "0a[Shop]"]);
}

/// In the gem, `-%}` at the end of a file trims the file that is parsed after it.
#[test]
fn a_render_prints_the_same_after_others_as_alone() {
    let theme = [
        ("sections/both.liquid", "{% render 'a' %}{% render 'b' %}"),
        ("sections/only-b.liquid", "{% render 'b' %}"),
        ("snippets/a.liquid", "A{% if true -%}x{% endif -%}"),
        ("snippets/b.liquid", " B"),
    ];
    let names = ["both", "only-b", "both"];
    let renders = names.map(|name| strict(&format!("sections/{name}"), json!({})));
    let results = render_all(&theme, &renders);
    let texts: Vec<&str> = results
        .iter()
        .map(|result| result.as_ref().unwrap().text.as_str())
        .collect();
    assert_eq!(texts, ["AxB", " B", "AxB"]);
}

#[test]
fn an_error_leaves_the_rest_of_the_file() {
    let text = "one {{ 'a' | shout }}\ntwo {% sparkle %}\nthree {{ 5 | divided_by: 0 }}\nfour";
    let theme = [("sections/a.liquid", text)];
    let rendered = render(&theme, "sections/a", json!({}));
    assert_eq!(
        rendered.text,
        "one \n\
         two Liquid syntax error (sections/a line 2): Unknown tag 'sparkle'\n\
         three Liquid error (sections/a line 3): divided by 0\n\
         four"
    );
    assert_eq!(
        rendered.errors,
        [
            error("sections/a", 1, "undefined filter shout"),
            error("sections/a", 2, "Unknown tag 'sparkle'"),
            error("sections/a", 3, "divided by 0"),
        ]
    );
}

#[test]
fn a_byte_that_is_not_text_leaves_the_rest_of_the_file() {
    let theme = [("sections/a.liquid", "a{{ '/w==' | base64_decode }}\u{e9}")];
    let rendered = render(&theme, "sections/a", json!({}));
    assert_eq!(rendered.text, "a\u{FFFD}\u{e9}");
}

#[test]
fn an_unknown_tag_with_an_end_is_one_error() {
    let text = "{% box %}in{% if true %}side{% endif %}{% endbox %}\n{% endcircle %}";
    let theme = [("sections/a.liquid", text)];
    let rendered = render(&theme, "sections/a", json!({}));
    assert!(rendered.text.contains("inside"), "{}", rendered.text);
    assert_eq!(
        rendered.errors,
        [
            error("sections/a", 1, "Unknown tag 'box'"),
            error("sections/a", 2, "Unknown tag 'endcircle'"),
        ]
    );
}

/// `elseif` is the typo that matters: the rest of the file looks right without it.
#[test]
fn an_unknown_tag_is_an_error_where_it_is_not_run() {
    let theme = [
        (
            "snippets/a.liquid",
            "{% if a == 1 %}one\n{% elseif a == 2 %}two{% else %}other{% endif %}",
        ),
        ("sections/a.liquid", "{% render 'a', a: 2 %}"),
        (
            "sections/broken.liquid",
            "{% box %}\n{% else %}{% endbox %}",
        ),
    ];
    let renders = ["a", "a", "broken"].map(|name| strict(&format!("sections/{name}"), json!({})));
    let results = render_all(&theme, &renders);
    // The second one uses a file that is parsed already.
    for result in &results[..2] {
        let rendered = result.as_ref().unwrap();
        assert_eq!(rendered.text, "other");
        assert_eq!(
            rendered.errors,
            [error("snippets/a", 2, "Unknown tag 'elseif'")]
        );
    }
    // The cause is named beside the error that stopped the file.
    assert_eq!(
        results[2].as_ref().unwrap().errors,
        [
            error("sections/broken", 2, "Unexpected outer 'else' tag"),
            error("sections/broken", 1, "Unknown tag 'box'"),
        ]
    );
}

#[test]
fn an_error_of_ruby_itself_leaves_the_rest_of_the_file() {
    let text = "a{{ '/w==' | base64_decode | append: '\u{e9}' }}b";
    let rendered = render(&[("sections/a.liquid", text)], "sections/a", json!({}));
    assert_eq!(
        rendered.text,
        "aLiquid error (sections/a line 1): internalb"
    );
    let message = &rendered.errors[0].message;
    assert!(
        message.starts_with("internal (Encoding::CompatibilityError"),
        "{message}"
    );
}

/// The names in the file are looked up in all its tags, 99 levels deep.
#[test]
fn a_name_inside_deep_blocks_is_checked() {
    for depth in [30, 60, 99] {
        let text = "{% if true %}".repeat(depth) + "{{ levle }}" + &"{% endif %}".repeat(depth);
        let rendered = render(&[("sections/a.liquid", &text)], "sections/a", json!({}));
        let expected = [error("sections/a", 1, "undefined variable levle")];
        assert_eq!(rendered.errors, expected);
    }
}

/// Ruby itself would crash at about 65 calls inside each other.
#[test]
fn a_snippet_that_renders_itself_stops_at_liquids_limit() {
    let theme = [(
        "snippets/loop.liquid",
        "{% if true %}{% render 'loop' %}{% endif %}",
    )];
    let rendered = render(&theme, "snippets/loop", json!({}));
    let expected = [error("snippets/loop", 1, "Nesting too deep")];
    assert_eq!(rendered.errors, expected);
}

/// Liquid counts to 100 snippets, but not the blocks between them.
#[test]
fn too_many_blocks_in_a_snippet_that_renders_itself_are_an_error() {
    let text = "{% if true %}".repeat(30) + "{% render 'loop' %}" + &"{% endif %}".repeat(30);
    let theme = [("snippets/loop.liquid", text.as_str())];
    let results = render_all(&theme, &[strict("snippets/loop", json!({}))]);
    assert_eq!(
        results[0].as_ref().unwrap_err().to_string(),
        "snippets/loop couldn't be rendered: too many snippets and blocks are inside each other. \
         Does a snippet render itself?"
    );
}

#[test]
fn a_schema_is_neither_read_as_liquid_nor_printed() {
    let schema = r#"{ "visible_if": "{{ block.settings.width == 'custom' }}" }"#;
    let text = format!(
        "a{{% schema %}}{schema}{{% endschema %}}b{{%- stylesheet -%}}{{% if %}}{{%- endstylesheet -%}}c"
    );
    let rendered = render(&[("sections/a.liquid", &text)], "sections/a", json!({}));
    assert_eq!(rendered.errors, []);
    assert_eq!(rendered.text, "abc");
}

#[test]
fn a_syntax_error_is_printed_in_place_of_its_file() {
    let theme = [
        ("sections/broken.liquid", "a\n{% if true %}"),
        ("sections/around.liquid", "before {% render 'bad' %} after"),
        ("snippets/bad.liquid", "\n\n{{ 'a' | }}"),
    ];
    let renders = ["sections/broken", "sections/around"].map(|name| strict(name, json!({})));
    let results = render_all(&theme, &renders);

    let broken = results[0].as_ref().unwrap();
    let message = "'if' tag was never closed";
    assert_eq!(broken.errors, [error("sections/broken", 2, message)]);
    assert!(broken.text.ends_with(message), "{}", broken.text);

    let around = results[1].as_ref().unwrap();
    assert_eq!(around.errors[0].name, "snippets/bad");
    assert_eq!(around.errors[0].line, Some(3));
    assert!(
        around
            .text
            .starts_with("before Liquid syntax error (snippets/bad line 3)")
    );
    assert!(around.text.ends_with(" after"));
}

#[test]
fn a_file_that_is_not_there_is_not_empty() {
    let rendered = render(&[], "sections/a", json!({}));
    let message = "Could not find asset sections/a.liquid";
    let expected = LiquidError {
        kind: ErrorKind::Liquid,
        name: "sections/a".to_string(),
        line: None,
        message: message.to_string(),
    };
    assert_eq!(rendered.errors, [expected]);
    assert_eq!(rendered.text, format!("Liquid error: {message}"));
}

#[test]
fn a_render_that_exceeds_a_limit_is_named_and_the_others_go_on() {
    let endless = "{% for a in (1..99999) %}{% for b in (1..99999) %}{% endfor %}{% endfor %}";
    let greedy = "{% assign text = 'aaaaaaaaaaaaaaaa' %}{% for i in (1..40) %}\
                  {% assign text = text | append: text %}{% endfor %}";
    let long =
        "{% for a in (1..99999) %}{% for b in (1..99999) %}a long text{% endfor %}{% endfor %}";
    let theme = [
        ("sections/a.liquid", "fine"),
        ("sections/endless.liquid", endless),
        ("sections/greedy.liquid", greedy),
        ("sections/long.liquid", long),
    ];
    let names = ["a", "endless", "a", "greedy", "a", "long", "a"];
    let renders = names.map(|name| strict(&format!("sections/{name}"), json!({})));
    let results = render_all(&theme, &renders);
    let side_by_side = engine().render_side_by_side(&files(&theme), &renders, 3);
    assert_eq!(
        format!("{:?}", side_by_side.unwrap()),
        format!("{results:?}")
    );

    for index in [0, 2, 4, 6] {
        assert_eq!(results[index].as_ref().unwrap().text, "fine");
    }
    assert_eq!(
        results[1].as_ref().unwrap_err().to_string(),
        "sections/endless couldn't be rendered: it takes too long. Is there a loop that never ends?"
    );
    let greedy = results[3].as_ref().unwrap_err().to_string();
    assert!(greedy.contains("failed to allocate memory"), "{greedy}");
    assert_eq!(
        results[5].as_ref().unwrap_err().to_string(),
        "sections/long couldn't be rendered: it prints more than 10 MB. Is there a loop that never ends?"
    );
}

/// Ruby for WebAssembly loses memory where a block is left early or an error is rescued.
/// `early_exits.rb` works around that, and each part here would lose 40 MB or more.
#[test]
fn a_long_loop_does_not_fill_the_memory() {
    let parts = [
        "{% if product.nope %}{% endif %}",
        "{% for pair in product limit: 1 %}{% endfor %}",
        "{% for number in (1..3) %}{% break %}{% endfor %}",
        "{{ product | first }}{{ (1..3) | sum }}",
        "{{ numbers | where: 'x' }}{{ numbers | map: 'x' }}{{ numbers | uniq: 'x' }}",
        "{{ mixed | sort }}{{ prices | sort: 'x' }}",
        "{{ 'x' | date: '%Y' }}{{ 1 | divided_by: 0 }}",
        "{% assign x = 1 | not_built %}{% if x > 1 %}{{ x | plus: 1 }}{% endif %}\
         {% for y in x limit: x %}{% endfor %}{% capture z %}{{ x }}{% endcapture %}",
    ];
    let data = json!({
        "product": { "title": "x" }, "numbers": [1, 2], "mixed": [1, "1"], "prices": [1.5]
    });
    let mut theme = files(&[]);
    theme.shopify_filters.push("not_built".to_string());
    let mut renders = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let text = format!("{{% for i in (1..2000) %}}{part}{{% endfor %}}");
        theme.files.insert(format!("sections/{index}.liquid"), text);
        renders.push(strict(&format!("sections/{index}"), data.clone()));
    }
    let engine = engine();
    let memory_used = |renders: &[Render]| {
        let start = json_line(&theme).unwrap();
        let run = engine.ruby.run(
            &engine.library,
            &RUBY_FILES,
            &start,
            &waiting(renders),
            MEMORY_ALONE,
        );
        run.unwrap().memory_used
    };

    let at_the_start = memory_used(&[]);
    for (part, render) in parts.iter().zip(&renders) {
        let taken = memory_used(std::slice::from_ref(render)) - at_the_start;
        assert!(taken < 10_000_000, "{part} took {taken} bytes");
    }
}

/// The first file needs more memory than an engine has beside others, so it gets one of its own.
#[test]
fn a_full_memory_does_not_stop_a_render_or_the_next() {
    // 64 MB, six times.
    let large = "{% assign text = 'aaaaaaaaaaaaaaaa' %}{% for i in (1..22) %}\
                 {% assign text = text | append: text %}{% endfor %}\
                 {% assign a = text | append: 'a' %}{% assign b = text | append: 'b' %}\
                 {% assign c = text | append: 'c' %}{% assign d = text | append: 'd' %}\
                 {% assign e = text | append: 'e' %}{{ e | size }}";
    let theme = files(&[
        ("sections/large.liquid", large),
        ("sections/a.liquid", "fine"),
    ]);
    let renders = ["large", "a"].map(|name| strict(&format!("sections/{name}"), json!({})));
    let engine = engine();
    let start = json_line(&theme).unwrap();
    let run = engine
        .ruby
        .run(
            &engine.library,
            &RUBY_FILES,
            &start,
            &waiting(&renders),
            MEMORY_ALONE,
        )
        .unwrap();
    assert_eq!(run.steps.len(), 1);
    assert!(
        matches!(run.ending, Ending::NeedsFreshStart),
        "{}",
        run.ending
    );

    let results = engine.render_all(&theme, &renders).unwrap();
    let texts: Vec<&str> = results
        .iter()
        .map(|result| result.as_ref().unwrap().text.as_str())
        .collect();
    assert_eq!(texts, ["67108865", "fine"]);
}

#[test]
fn a_missing_damaged_or_other_engine_file_is_named() {
    let folder = temporary_folder().join("damaged-engine");
    fs::create_dir_all(&folder).unwrap();
    let real = installed_folder().unwrap();
    let made_by = fs::read_to_string(real.join("made-by")).unwrap();
    for name in ["library", "ruby.cwasm"] {
        fs::copy(real.join(name), folder.join(name)).unwrap();
    }

    let message = message_when_loading(&folder.join("missing"));
    assert!(message.contains("made-by can't be read"), "{message}");
    assert!(message.contains("Install themegate again"), "{message}");

    for (right, wrong, expected) in [
        (
            "\"5.14.1\"",
            "\"5.10.0\"",
            "with Liquid 5.10.0, and this gate needs 5.14.1",
        ),
        (
            "\"52.0.1\"",
            "\"53.0.0\"",
            "with wasmtime 53.0.0, and this gate needs 52.0.1",
        ),
        (
            std::env::consts::ARCH,
            "riscv64",
            "it was made for riscv64-",
        ),
    ] {
        fs::write(folder.join("made-by"), made_by.replace(right, wrong)).unwrap();
        let message = message_when_loading(&folder);
        assert!(message.contains(expected), "{message}");
    }

    fs::write(folder.join("made-by"), &made_by).unwrap();
    assert!(Engine::load(&folder).is_ok());
    for name in ["library", "ruby.cwasm"] {
        let whole = fs::read(real.join(name)).unwrap();
        fs::write(folder.join(name), &whole[..whole.len() / 2]).unwrap();
        let message = message_when_loading(&folder);
        assert!(message.contains(&format!("{name} is damaged")), "{message}");
        fs::write(folder.join(name), whole).unwrap();
    }
}

#[test]
fn an_engine_that_cannot_start_says_why() {
    let mut engine = engine();
    engine.library = b"0\n".to_vec();
    let renders = [strict("sections/a", json!({}))];
    let error = engine.render_all(&files(&[]), &renders).unwrap_err();
    let message = error.to_string();
    assert!(
        message.starts_with("The Liquid engine couldn't start: "),
        "{message}"
    );
    assert!(message.contains("json"), "{message}");
}

/// Not in /tmp, which can be too small for the engine.
pub fn temporary_folder() -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn message_when_loading(folder: &Path) -> String {
    match Engine::load(folder) {
        Ok(_) => panic!("{} was loaded", folder.display()),
        Err(error) => error.to_string(),
    }
}
