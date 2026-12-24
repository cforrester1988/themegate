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
        // White has a whole number, which can be compared but not printed.
        (
            "{% assign white = '#fff' | color_brightness %}{% assign gray = '#808080' | color_brightness %}\
             {% if white > 128 and 128 < white and white == 255 and gray < white and white > 82.1 %}yes{% endif %}",
            text("yes"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/color_contrast
        ("{{ '#E800B0' | color_contrast: '#D9D8FF' }}", text("3.0")),
        (
            "{{ '#fff' | color_contrast: '#000' }} {{ blue | color_contrast: blue }}",
            text("21.0 1.0"),
        ),
        // https://shopify.dev/docs/api/liquid/filters/color_to_hex
        ("{{ 'rgb(234, 90, 185)' | color_to_hex }}", text("#ea5ab9")),
        (
            "{{ 'rgba(234, 90, 185, 0.5)' | color_to_hex }} {{ glass | color_to_hex }}",
            text("#ea5ab9 #334fb4"),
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
        // https://shopify.dev/docs/api/liquid/filters/color_lighten
        ("{{ '#EA5AB9' | color_lighten: 30 }}", text("#fbe2f3")),
        // https://shopify.dev/docs/api/liquid/filters/color_darken
        ("{{ '#EA5AB9' | color_darken: 30 }}", text("#98136b")),
        (
            "{{ '#000' | color_lighten: 100 }} {{ blue | color_darken: 0 }}",
            text("#ffffff #334fb4"),
        ),
        // Dawn reads the parts of the new color.
        (
            "{% assign light = '#EA5AB9' | color_lighten: 30 %}{{ light.red }},{{ light.blue }}",
            text("251,243"),
        ),
    ]);
}

#[test]
fn colors_that_stay_unknown() {
    let not_a_color = "color_brightness with a value that isn't a color";
    let whole = "how color_brightness prints a whole number";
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
        ("{{ '#fff' | color_brightness | plus: 1 }}", whole),
        ("{{ '#fff' | color_brightness | append: '' }}", whole),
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
