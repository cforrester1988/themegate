//! What happens when a theme goes on with a result that is known in some places only
//! (ruby/partly_known.rb). No page shows any of this, so all of it has to be unknown.

use super::filter_tests::render_each;

/// One result for each class that includes `PartlyKnown`.
const RESULTS: [&str; 4] = [
    "'#fff' | color_brightness",
    "'#EA5AB9' | color_lighten: 30",
    "videos.youtube | external_video_url",
    "videos.youtube | external_video_url | replace: 'a', 'b'",
];

const USES: [&str; 14] = [
    "{{ result | size }}",
    "{{ result | first }}",
    "{{ result | last }}",
    "{{ result | sum }}",
    "{{ result | upcase }}",
    "{{ result | split: '' }}",
    "{{ result | json }}",
    "{{ result | money }}",
    "{{ 1 | plus: result }}",
    "{{ 'a' | replace: 'a', result }}",
    "{{ result.size }}",
    "{{ result.first }}",
    "{{ product[result] }}",
    "{% cycle result: 'a', 'b' %}",
];

/// These also decide which code runs, and have to be listed for that.
const DECISIONS: [&str; 12] = [
    "{% if result contains '5' %}{% endif %}",
    "{% if '255' contains result %}{% endif %}",
    "{% if result == 'text' %}{% endif %}",
    "{% case result %}{% when 'text' %}{% endcase %}",
    "{% for one in result %}{% endfor %}",
    "{% for one in (1..result) %}{% endfor %}",
    "{% for one in (1..3) limit: result %}{% endfor %}",
    "{% for one in (1..3) offset: result %}{% endfor %}",
    "{% tablerow one in result %}{% endtablerow %}",
    "{% tablerow one in (1..3) cols: result %}{% endtablerow %}",
    "{% tablerow one in (1..3) limit: result %}{% endtablerow %}",
    "{% render 'card' for result as one %}",
];

#[test]
fn results_with_a_class_of_their_own_are_unknown_elsewhere() {
    let uses = USES.iter().chain(&DECISIONS);
    let texts: Vec<String> = uses
        .flat_map(|text| RESULTS.map(|result| format!("{{% assign result = {result} %}}{text}")))
        .collect();
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    let rendered = render_each(&texts, |shared| {
        let card = ("snippets/card.liquid".to_string(), String::new());
        shared.files.extend([card]);
    });
    for (place, (rendered, text)) in rendered.iter().zip(&texts).enumerate() {
        assert_eq!(rendered.unknown_values.len(), 1, "{text}: {rendered:?}");
        assert_eq!(rendered.errors, [], "{text}");
        let decides = place >= USES.len() * RESULTS.len();
        assert_eq!(!rendered.undecided_places.is_empty(), decides, "{text}");
    }
}
