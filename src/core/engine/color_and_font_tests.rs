//! Shopify's filters for colors and fonts, each with the cases of its documentation page.

use super::filter_tests::{assert_prints, assert_unknown};

/// <https://shopify.dev/docs/api/liquid/filters/color-filters>
#[test]
fn colors() {
    let text = |text: &str| text.to_string();
    assert_prints(&[
        // https://shopify.dev/docs/api/liquid/filters/color_brightness
        ("{{ '#EA5AB9' | color_brightness }}", text("143.89")),
        (
            "{{ 'rgb(234, 90, 185)' | color_brightness }} {{ blue | color_brightness }}",
            text("143.89 82.14"),
        ),
        // 82.14 is (51 * 299 + 79 * 587 + 180 * 114) / 1000, from the formula that the page
        // names. White has a whole number, which can be compared but not printed.
        (
            "{% assign white = '#fff' | color_brightness %}{% assign gray = '#808080' | color_brightness %}\
             {% if white > 128 and 128 < white and white == 255 and gray < white and white > 82.1 %}yes{% endif %}",
            text("yes"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/color_contrast
        ("{{ '#E800B0' | color_contrast: '#D9D8FF' }}", text("3.0")),
        // White on black has the largest contrast there is, 21 to 1. A color has 1 to 1 with
        // itself: https://www.w3.org/TR/WCAG20/#contrast-ratiodef
        (
            "{{ '#fff' | color_contrast: '#000' }} {{ blue | color_contrast: blue }}",
            text("21.0 1.0"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/color_to_hex
        ("{{ 'rgb(234, 90, 185)' | color_to_hex }}", text("#ea5ab9")),
        (
            "{{ 'rgba(234, 90, 185, 0.5)' | color_to_hex }} {{ glass | color_to_hex }} \
             {{ '#EA5AB980' | color_to_hex }}",
            text("#ea5ab9 #334fb4 #ea5ab9"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/color_modify
        (
            "{{ '#EA5AB9' | color_modify: 'red', 255 }}",
            text("#ff5ab9"),
        ),
        (
            "{{ '#EA5AB9' | color_modify: 'alpha', 0.85 }}",
            text("rgba(234, 90, 185, 0.85)"),
        ),
        (
            "{{ '#EA5AB9' | color_modify: 'alpha', 0.85 | color_modify: 'alpha', 0.3 }}",
            text("rgba(234, 90, 185, 0.3)"),
        ),
        // The page calls it a text, so it's used like one.
        (
            "{% assign new = '#EA5AB9' | color_modify: 'red', 255 %}{{ new | size }} {{ new.size }} \
             {{ new | first }}{{ new.last }} {% for one in new %}once{% endfor %} \
             {% if new contains '5ab' and new == '#ff5ab9' %}yes{% endif %}",
            text("7 7 #9 once yes"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/color_lighten
        ("{{ '#EA5AB9' | color_lighten: 30 }}", text("#fbe2f3")),
        // https://shopify.dev/docs/api/liquid/filters/color_darken
        ("{{ '#EA5AB9' | color_darken: 30 }}", text("#98136b")),
        // Black has the lightness 0 and white 100, and 0 percent change nothing.
        (
            "{{ '#000' | color_lighten: 100 }} {{ blue | color_darken: 0 }}",
            text("#ffffff #334fb4"),
        ),
        // Dawn reads the parts of the new color.
        (
            "{% assign light = '#EA5AB9' | color_lighten: 30 %}{{ light.red }},{{ light.blue }} \
             {{ light.alpha }} {{ light | color_brightness }}",
            // (251 * 299 + 226 * 587 + 243 * 114) / 1000 is 235.413.
            text("251,243 1.0 235.41"),
        ),
    ]);
}

#[test]
fn colors_that_stay_unknown() {
    let not_a_color = "color_brightness with a value that isn't a color";
    let whole = "a whole number from color_brightness, outside of a comparison";
    assert_unknown(&[
        ("{{ 'red' | color_brightness }}", not_a_color),
        ("{{ '' | color_brightness }}", not_a_color),
        ("{{ 'rgb(300, 0, 0)' | color_brightness }}", not_a_color),
        (
            "{{ nil | color_brightness }}",
            "color_brightness with nothing",
        ),
        (
            "{{ 5 | color_brightness }}",
            "color_brightness with integer",
        ),
        (
            "{{ product | color_brightness }}",
            "color_brightness with product",
        ),
        (
            "{{ '#fff,#000' | split: ',' | color_brightness }}",
            "color_brightness with array",
        ),
        (
            "{{ partial_color | color_brightness }}",
            "color.red, which is nothing in the data",
        ),
        (
            "{{ glass | color_brightness }}",
            "color_brightness with a transparent color",
        ),
        ("{{ '#fff' | color_brightness }}", whole),
        // 124.999 is rounded to a whole number.
        ("{{ '#748180' | color_brightness }}", whole),
        (
            "{{ '#000500' | color_brightness }}",
            "how color_brightness rounds a 5",
        ),
        (
            "{{ '#fff' | color_contrast: '#767676' }}{{ '#fff' | color_contrast: '#777' }}",
            "how color_contrast is rounded",
        ),
        (
            "{{ '#fff' | color_contrast }}",
            "color_contrast with nothing",
        ),
        (
            "{{ '#fff' | color_modify: 'hue', 20 }}",
            "color_modify with hue",
        ),
        ("{{ '#fff' | color_modify }}", "color_modify with nothing"),
        (
            "{{ '#fff' | color_modify: 'red', '20' }}",
            "color_modify with red: string",
        ),
        (
            "{{ '#fff' | color_modify: 'alpha', 0 }}",
            "color_modify with an alpha of 0",
        ),
        (
            "{{ '#fff' | color_modify: 'alpha', 0.333 }}",
            "color_modify with an alpha of 0.333",
        ),
        (
            "{{ 'rgb(1, 2, 3)' | color_modify: 'red', 20 }}",
            "the format that color_modify gives this color",
        ),
        (
            "{% assign new = '#fff' | color_modify: 'red', 20 %}{{ new.red }}",
            "red of a color from color_modify",
        ),
        (
            "{% assign new = '#fff' | color_modify: 'red', 20 %}{{ new.oklch }}",
            "oklch of a color from color_modify",
        ),
        (
            "{{ 'rgb(1, 2, 3)' | color_lighten: 20 }}",
            "the format that color_lighten gives this color",
        ),
        (
            "{{ '#fff' | color_lighten: 20 }}",
            "color_lighten beyond white or black",
        ),
        (
            "{{ '#fff' | color_darken: 10 }}",
            "how color_darken rounds a half",
        ),
        (
            "{{ '#fff' | color_darken: '10' }}",
            "color_darken with string",
        ),
        ("{{ '#fff' | color_darken: 101 }}", "color_darken with 101"),
        ("{{ '#fff' | color_darken }}", "color_darken with nothing"),
    ]);
}

/// Shopify makes the last part of a font file's name from its content, so that can't match the
/// pages.
#[test]
fn fonts() {
    let file = "//shop.example/cdn/fonts/assistant/assistant";
    let face = |display: &str| {
        format!(
            "@font-face {{\n  font-family: Assistant;\n  font-weight: 400;\n  \
             font-style: normal;\n{display}  src: url(\"{file}_n4.1.woff2\") format(\"woff2\"),\n       \
             url(\"{file}_n4.1.woff\") format(\"woff\");\n}}"
        )
    };
    assert_prints(&[
        // https://shopify.dev/docs/api/liquid/filters/font_face
        ("{{ font | font_face }}", face("")),
        (
            "{{ font | font_face: font_display: 'swap' }}",
            face("  font-display: swap;\n"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/font_url
        ("{{ font | font_url }}", format!("{file}_n4.1.woff2")),
        ("{{ font | font_url: 'woff' }}", format!("{file}_n4.1.woff")),
        // https://shopify.dev/docs/api/liquid/filters/font_modify
        (
            "{% assign bold = font | font_modify: 'weight', 'bold' %}{{ bold.weight }} \
             {{ bold | font_modify: 'weight', '-300' | font_url }} \
             {{ font | font_modify: 'style', 'italic' | font_url }}",
            format!("700 {file}_n4.1.woff2 {file}_i4.1.woff2"),
        ),
        // A variant that doesn't exist is nothing.
        (
            "{% assign bold = font | font_modify: 'weight', 'bold' %}\
             {% assign heavy = font | font_modify: 'weight', '900' | default: bold %}\
             {% assign oblique = font | font_modify: 'style', 'oblique' %}\
             {{ heavy.weight }}{% unless oblique %} none{% endunless %}",
            "700 none".to_string(),
        ),
    ]);
    assert_unknown(&[
        ("{{ nil | font_face }}", "font_face with nothing"),
        ("{{ 'assistant_n4' | font_face }}", "font_face with string"),
        ("{{ blue | font_url }}", "font_url with color"),
        (
            "{{ arial | font_face }}",
            "font_face with a font of the system",
        ),
        (
            "{{ oblique | font_url }}",
            "the file of a font with the style oblique and the weight 400",
        ),
        (
            "{{ two_words | font_url }}",
            "the file of the font \"DM Sans\"",
        ),
        (
            "{{ font | font_face: font_display: 'x' }}",
            "font_face with other options than a known font_display",
        ),
        (
            "{{ font | font_face: 'swap' }}",
            "font_face with other options than a known font_display",
        ),
        (
            "{{ font | font_url: 'ttf' }}",
            "font_url with another format than woff2 or woff",
        ),
        (
            "{{ nil | font_modify: 'style', 'italic' }}",
            "font_modify with nothing",
        ),
        (
            "{{ font | font_modify: 'weight', 700 }}",
            "font_modify with weight: integer",
        ),
        (
            "{{ font | font_modify: 'weight', 'bolder' }}",
            "font_modify with weight: bolder",
        ),
        (
            "{{ font | font_modify }}",
            "font_modify with nothing: nothing",
        ),
        (
            "{{ two_words | font_modify: 'weight', 'bold' }}",
            "font.variants, which is nothing in the data",
        ),
    ]);
}
