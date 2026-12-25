# Our checks

What each check reports, what it leaves alone, and how it treats what it can't know. Shopify's own rules are documented by Shopify.

## Rules for every check

- **CK1** A check reports only what it can show from files in the project and Shopify's published object list.
- **CK2** What it can't decide is counted as unchecked with a reason, never reported and never dropped in silence.
- **CK3** The message names the thing and where it should have been defined. A hint offers the closest real name when one is close, and offers none otherwise.
- **CK4** A new check that isn't exact on the reference themes starts off, behind its `enabled` setting.

| Check | Severity | On by default | Plan |
| --- | --- | --- | --- |
| `UndefinedSetting` | error | yes | [undefined-settings](../undefined-settings.done.md) |
| `UnknownProperty` | warning | no, until it passes a fresh precision test ([D37](../decisions.md)) | [object-properties](../object-properties.done.md) |
| `UnknownObjectProperty` | warning | no | object-properties |
| `UndefinedMetafield` | warning | no | [metafield-definitions](../metafield-definitions.done.md) |
| `UndefinedMetaobject` | warning | no | [metaobject-definitions](../metaobject-definitions.done.md) |
| `MetafieldValue` | warning | no | [definition-values](../definition-values.done.md) |
| `SnippetArgumentType` | warning | no, until it passes its precision test | [snippet-arguments](../snippet-arguments.md) |

## UndefinedSetting

A read of a setting that no schema defines. Liquid gives no error for it, so the page can quietly lose a value. Shopify doesn't say whether an old value left in `settings_data.json` is still printed.

| Where the read is | `settings.x` | `section.settings.x` | `block.settings.x` |
| --- | --- | --- | --- |
| Layout, templates | checked | unchecked | unchecked |
| Section | checked | against the section's own schema | against the section's own block types; fine if any of them defines `x` |
| Theme block | checked | unchecked: it can sit in any section | against the block's own schema |
| Theme app extension, block | unchecked: they belong to the theme the app is added to | unchecked | against the block's own schema |
| Theme app extension, snippet | unchecked, as in its blocks | unchecked | unchecked |
| Snippet | checked, unless it has its own `settings` | unchecked: any file can render it | unchecked |

- **CK5 Its own `settings`.** A snippet has its own when a caller passes an argument called `settings` or its `{% doc %}` declares one. The same goes for a block. Any file has its own when it assigns, captures or loops over that name, or passes it to a `{% snippet %}` of its own. A tag that can't be read counts too, for each name that it seems to set or pass (`x =`, `x in`, `x:`, `as x`). In a tag that Shopify's parser doesn't know, that's every word. When none of Shopify's rules reports such a tag, the summary names it. Reads of `settings` there are unchecked.
- **CK6 Other names for the same settings.** After `assign s = block.settings`, reads of `s.x` in that file are checked like `block.settings.x`. If the name is assigned anything else anywhere in the file, those reads are unchecked. So are reads of settings under a name that another file passes on, such as `block_settings`, and after a filter such as `default`.
- **CK7 Brackets.** `settings['x']` is checked. `settings[name]` is unchecked.
- **CK8 Only the setting's own name.** In `settings.palette.background` only `palette` is checked.
- **CK8a Checkout settings.** `settings.checkout_x` is unchecked when the theme doesn't define it, because Shopify can add those itself: `platform_customizations` in `settings_data.json` "contains setting values for platform-controlled settings" ([Shopify's documentation](https://shopify.dev/docs/storefronts/themes/architecture/config/settings-data-json)).
- **CK9 Shared blocks.** In a section that accepts shared theme blocks (`@theme`) or names one, `block.settings` reads are unchecked. In one that renders a static block (`content_for 'block'`), a setting that its own blocks don't define is unchecked, because Shopify doesn't say whether `section.blocks` holds the static ones.
- **CK10 A broken schema.** If the schema of a section or block can't be read, or `settings_schema.json` is missing from a theme, everything that depends on it is unchecked and the run isn't finished (FN5). A section or block with no schema at all simply has no settings, so a read of one is reported. Comments and trailing commas in a schema are allowed: Shopify accepts them and real themes have them.
- **CK11 Not looked at.** `visible_if` and keys in presets, which Shopify's rules cover, and Liquid inside comments, `{% raw %}` and `{% doc %}`.

## UnknownProperty and UnknownObjectProperty

A property that the thing it's read from doesn't have. Both are off by default and are turned on in `.theme-check.yml` (D37). Each read belongs to one of the two checks:

| Check | Read from |
| --- | --- |
| `UnknownProperty` | a section, a block, `forloop`, a text, a number, a boolean, a list, and whatever isn't known |
| `UnknownObjectProperty` | any other object, and a name that can hold one |

- **CK11a** Several possible types: reported only when none has the property.
- **CK11b** Whatever the type model calls unknown is counted with its reason. An item of a list, such as `images[0]`, and a read from `nil` aren't counted.
- **CK11c One mistake, one report.** Reads of settings belong to `UndefinedSetting`, also when it isn't clear whose settings they are, which metafield is read to `UndefinedMetafield`, which type of metaobject and which field of it to `UndefinedMetaobject`, a property that a metafield lacks and its value surely has to `MetafieldValue`, and unknown names and filters to Shopify's rules. After a missing property, the ones behind it are unchecked.
- **CK11d** The checks have no exceptions for single properties. What may exist though Shopify's documentation doesn't have it is unknown, through the corrections file (CK14). On an object so is `x` where Shopify's list has `x?`, `x?` where it has `x`, and `empty?`, which it has only for the cart. A text, a number, a boolean or a list has no `empty?`.
- **CK11e** A hint is one typing mistake away at most. For `section.width` it says to read `.settings.width` when the section's schema has that setting, and the same for blocks. In a section, every type of block has to have it, because it isn't known which one `block` is. It leaves out the variable, because a block can have any name in a loop. Names that differ only in digits, such as `text_1` and `text_3`, give no hint.
- **CK11f** A `{% doc %}` parameter declared as `{string}` doesn't say that it's a text: Shopify's own themes pass colors in them. What the callers pass settles it (CK18).
- **CK11g** In a snippet or block, a name that nothing in the file gives a value is unknown, also after `x | default: y`: a file that renders it may pass one. When the files that render a snippet are known and none does (CK18), it's nothing, but no report rests on that. In a layout, and in what it includes, a name is unknown when a Liquid template sets it, by itself or in a file that it includes: it's still there when the layout runs, also when it's one of Shopify's own, such as `product`. A template whose Liquid can't be read, or with an `include` whose name isn't written out, can set any name. One with `{% layout none %}` doesn't count.

## UndefinedMetafield

A metafield that has no definition for the kind of object it's read from. Off by default (CK4). It's compared with the files in the `Definitions` block, or with Shopify's own `.shopify/metafields.json` when none is named.

- **CK11h Reported** when a file covers the name and doesn't have it (DF3, DF4). When the code can read it from several kinds of object, only if none of them has it. For the other checks a metafield without a definition is unknown.
- **CK11i Unchecked**, each with its reason: a kind of object or an `app--` or `$app` namespace that no file covers, a namespace that is read as a whole, two files that disagree, a namespace or key that isn't written out, a read of `metafields` from something that isn't known, a namespace in `ignoreNamespaces`, and `size`, `first` and `last`, which also work on the namespace itself.
- **CK11j Message.** It names the metafield, the file and where that came from, not the folder, so the baseline works on every machine. The hint names a key or namespace that is one typing mistake away, or another kind of object that has it, and says how to refresh the file.
- **CK11k JSON templates and section groups.** Every text below a `settings` is read as Liquid, because the theme editor connects a setting by writing `{{ product.metafields.custom.x.value }}` there. Only this check and `UndefinedMetaobject` look at them. In a file with broken JSON they're unchecked.
- **CK11l Values.** The type of `value` follows from the definition, by Shopify's own mapping. A list of references isn't a plain list, so it's unknown, except when the references are to metaobjects (CK11p).

## UndefinedMetaobject

A type of metaobject that has no definition, and a field that its type doesn't have. Off by default (CK4). It's compared with the same files as `UndefinedMetafield`.

- **CK11m Reported** where the code names it, when a file covers the type and doesn't have it (DF3, DF4). A type is named by `metaobjects.author`, `closest.metaobject.author`, the `metaobject_type` of a setting, and the file name of a metaobject template, which is marked at its first line. After a type that isn't defined, the fields are unchecked. A field is named by any read from an entry. When the entry can be of several types, it's reported only if none of them has the field.
- **CK11n Unchecked**, each with its reason: a type that no file covers, one that starts with `app--`, `$app` or `shopify--` or is `product_review` and isn't in a file, two files that disagree on the field, a type or field that isn't written out, an entry whose type isn't known, and `size`, `first` and `last` of `metaobjects.author`, which Shopify doesn't document. So is a field read in a loop over `metaobjects.author` without `.values`. A handle is never judged. Not looked at, and not counted either: what a snippet reads from an entry when neither its `{% doc %}` nor every caller (CK18) says that it is one. Nothing in the snippet tells.
- **CK11o `metaobject`** has the type in the template's name: in the template, and in a section without presets that only templates of that one type use. It's unknown in a section that has presets, that other templates, a section group or another file use too, that nothing uses, or that may be on a template with broken JSON or in code that Shopify's parser can't read, and in every other file.
- **CK11p Entries.** `system` always exists, and its properties are left to `UnknownObjectProperty`. A field is a metafield, so `value`, `type` and `list?` can be read from it. A list of references to metaobjects can be looped over and has a `count`. Shopify documents nothing else, so its first, last and numbered items count as entries, and other names are unknown.
- **CK11q Message.** As in CK11j. For a name that is in `system`, the hint says to read it there. JSON files are looked at as in CK11k.

## MetafieldValue

A metafield, or the field of a metaobject, used in a way that its definition rules out. Off by default (CK4). It's compared with the same files as `UndefinedMetafield`.

- **CK11r Without `.value`**, reported: `==` and `!=` with a boolean, a loop over a `list.` type, and a property that the value surely has. That's `product.metafields.custom.maker.name`, but not `.vlaue` or a property of JSON, which stay with `UnknownObjectProperty`. Unchecked, because no source settles it: a comparison with a text or a number, and a loop over any other type. Left alone and not counted: a test for truth, printing it, and passing it to a filter. The sources are in [definition-values](../definition-values.done.md).
- **CK11s Wrong kind.** A text, number, boolean or list compared with something written out of another kind, by `==`, `!=`, `<`, `<=`, `>`, `>=`, `case`, or `contains` on a list. What those do with plain values is settled by Shopify's public `liquid` gem. An object, such as a color or a product, is unchecked.
- **CK11t Not a choice.** By `==`, `!=`, `case` and `contains`, on a text or the items of a list. A part of a choice is enough for `contains` on a text. Capitals count. It's reported without `.value` too: the metafield gives either an object or its text there, and neither equals it. When the files that have the metafield give different choices, or only some of them give any, it's unchecked. A reduced file is no exception: DF4 is about names that are missing, not about rules.
- **CK11u Always fine:** `blank`, `empty` and `nil`. A comparison with `''` is unchecked, because Shopify doesn't say what an empty metafield holds.
- **CK11v Unchecked**, each with its reason: a value after a filter, except `append: ''` and `prepend: ''` on a text and those of CK17 on a list, one that went into another text as an argument of a filter or in a `{% capture %}`, a name that an `{% include %}` or unread code can change, a comparison with something that isn't written out, a name that can also hold something else, and a type whose value isn't known. Several possible metafields are reported only when it's wrong for all.
- **CK11w What it counts:** comparisons and loops with a metafield, its value or an item of that. Other comparisons in the theme aren't counted, nor is a value whose origin isn't known, such as a snippet's parameter that no caller settles (CK18), or a `{% capture %}` that prints nothing from a metafield.
- **CK11x Message.** It names the metafield, the file and where that came from, and at most 10 choices. A `case` over a metafield without `.value`, or over a list, is reported once, at the metafield. It doesn't say that the metafield never has the value: a store can hold older or translated ones. A property is reported with every metafield whose value has it.

## The type model

Added by [type-tracking](../type-tracking.done.md), and used by every check below.

- **CK12 Types** are: text, number, boolean, nothing, a named Shopify object, the settings of the theme, a section or a block, a list of a type (some can also be read by handle), a kind of object's metafields, one namespace of them or a single metafield, all metaobjects, those of one type or a single one, a list of references, one of several types, or unknown with a reason. The value of a metafield also keeps which one it's from, whether a filter or another text changed it, and whether it can also be something unknown.
- **CK13 Three different answers** to "what is `a.b`?": the property exists and has a type; the object is known and has no such property; the object isn't known. Shopify's TypeScript code gives the same answer for the last two, so the port has to separate them.
- **CK14 Corrections.** Shopify's list has gaps, such as `line_item.index`. It also has some wrong types: a `color_lighten` gives a color, not a text. Both go in one data file here, `src/core/objects/corrections.json`, each with a link to proof. A property that the list lacks is marked `doubtful` when nothing proves it, and is then unknown instead of known. A type that isn't known is `untyped`. The items of a list of tags are a `tag`, which Shopify's list doesn't have, so what they hold is unknown. An entry for a wrong type also says what Shopify's list has, and counts only while that's still there, so a newer list at run time wins over it. A test looks at the pinned reference list and fails on every entry that no longer fits, so it speaks up when that list is updated.
- **CK15 Coverage.** When a check that uses types is on, every run prints the share of property reads that could be checked. The JSON has both numbers.
- **CK16 Keys in brackets.** In `product[key]` the key is known when it's one of at most 50 texts that are written out in the code. They're followed through `assign`, a `{% capture %}` of only text and output, `if`, `unless` and `case`, a loop over `'a,b' | split: ','`, `append`, `prepend`, and `replace` or `replace_first` when the text that they look for is a single one. After any other filter, or from anywhere else, the key is unknown, and past the limit too, with that as the reason. Every check looks at the read once for each text, and it's still one read in the count. When a text doesn't exist, that's a report only if every text is sure to get there. It isn't inside a branch or a loop that starts after the name could be several texts, since `{% if size == 's' %}` can rule the others out, after a `{% break %}` or `{% continue %}`, in a loop with `limit` or `offset`, or when two such names are put together. It's unchecked then. The message is about the first wrong text and names the others. A key of a list isn't looked at.
- **CK17 Filters on lists.** `where`, `reject`, `sort`, `sort_natural`, `reverse`, `uniq`, `compact` and `slice` keep what the items are and which metafield they're from. `first`, `last` and `find` give one of the items.
- **CK18 Values from callers.** A snippet's name has every type and text that a file passes for it, through `render` and `include` in all their forms, and through several snippets. `render ... for` also passes a `forloop`. A `render` that leaves a name out gives Shopify's own object of that name. It's unknown when Shopify gives the name only to some files or inside a tag, such as `form`, and otherwise nothing. An `include` shares every name, so it gives what its file has there under each name that the snippet gets from anybody: a block's settings and `content`, the object of a tag, its own parameters. What the types are called in a message is in a fixed order.
  - **Every caller counts**, also one in a snippet that nothing renders. If what one of them passes isn't known, so is the parameter. A call that Shopify's parser can't read and an `include` without a written name make the names that they can pass unknown, and count as leaving out all others. For the `include` those are its arguments, the snippet's own name after `with`, and every name that its file gets, or has as a block. In a block whose schema can't be read, that's any name. `{% render block %}` isn't a call of a snippet, because Liquid only takes a written name there. An extension's snippets are only rendered by its own files.
  - **Code in settings is a caller like a file**, with names of its own. It's looked for below every `settings` in JSON templates and section groups, in all of `settings_data.json`, and in schemas and `settings_schema.json`: the default of a `liquid` setting, and the settings of a preset. A default such as `t:custom.example` stands in the default language's `locales/*.default.schema.json`, where every text counts, because it isn't known which are used. When one of these can't be opened, or has broken JSON with a tag and `render` or `include` in it, no snippet is followed. A missing file is fine. `UndefinedSetting` doesn't look at such code.
  - **The snippet's own word wins.** A type in the `{% doc %}` stays, except `object`, `string`, no type, or a metaobject or list that leaves something open. What the snippet proves by itself is judged as if there were no callers.
  - **Reports.** What only follows from callers is a mistake when it's wrong for all of them, and only where the snippet surely runs. Inside any branch or loop, or after a possible end of a loop, it's unchecked with its own reason, since the code can wait for something that no file passes yet. The same goes for a name that got its value there, for a call that stands there and passes on a parameter, and for two parameters that aren't both given by every caller. Every `{% when %}` is compared, so that comparison isn't inside a branch.
  - **Questions.** Code that only asks if there's a value is unchecked too, with the same reason, because a snippet for several kinds of thing finds out that way which one it got. That's a condition with nothing but the value, a comparison with `blank`, `empty`, `nil` or `''` (for `case`, when one of the `{% when %}` has such a word), a value that goes through `default`, and what `default` gives instead. All of `item.a.b` counts as the question, and so does `{% assign x = item.a %}` when the file asks for `x`. What's printed, looped over, passed on or compared with anything else, `true` and `false` included, is still reported, also inside `{% capture %}`.
  - **Message.** The hint names each parameter with one place that passes it. It isn't in the message, because the baseline knows a finding by that and a line number moves. An unclear argument is a reason of its own, and the output lists the places: only those of the call that gives the value to the snippet with unchecked code, not of the calls before it.

## Definitions

Added by [definition-sources](../definition-sources.done.md), and used by every check on metafields and metaobjects.

- **DF1 Files only.** Gate reads definitions from files Shopify's CLI saved or an app wrote. It never contacts a store.
- **DF2 Several files** are read as one. When two disagree on a type, that name is unknown and the run isn't finished.
- **DF3 Read or not read.** Each file says what it covers. What wasn't read is unknown; what was read and is empty is really empty. Shopify can hide what another app owns, so a missing `app--` name is unknown unless a file covers it. So is `$app`, which an app's own code can write for the start of such a name, and a missing metaobject type of Shopify's own: one that starts with `shopify--`, or `product_review`.
- **DF4 A reduced file** holds only the names the code used when it was made, and says so. A name missing from it is reported as missing from the file, not from the store.
- **DF5 A failed import** leaves the old file as it was and ends with exit code 2.
- **DF6 No values.** Only definitions are stored, never what a store's records contain.
- **DF7 Read when needed.** The files are read when a check that uses types is on. One that is missing or broken is a problem then, and the run isn't finished. No file at all isn't a problem.
