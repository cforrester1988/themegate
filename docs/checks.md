# Gate's own checks

`gate check` runs Shopify's rules and six checks of its own. All but `UndefinedSetting` are off until you turn them on.

## UndefinedSetting

Reports a read of a setting that no schema defines, such as `{{ settings.button_text_case }}` after that setting was split in two. Liquid gives no error for it, so the page can lose a value and nobody notices. Shopify doesn't say whether an old value left in `config/settings_data.json` is still printed.

- `settings.x` is compared with `config/settings_schema.json`, `section.settings.x` with the section's own schema, and `block.settings.x` with the block's own schema or the blocks that the section defines. Other names are followed: after `assign s = block.settings`, so is `s.x`.
- When it can't tell which schema counts, it reports nothing. That's so for `section.settings.x` in a snippet, for `settings[name]`, for `settings.x` in a snippet that is given its own `settings`, and for settings that a snippet gets under any other name, such as `block_settings`. The end of the output says how many reads weren't checked. When a tag that Shopify's parser can't read may be the cause, and no finding mentions it, the line after that names the tag.
- When a schema can't be read, the run ends with code 2 and says which one.

In a theme app extension, `block.settings.x` in a block is compared with the block's own schema. `settings.x` and `section.settings.x` belong to whichever theme the app is added to, so they're counted as not checked. That goes for the checks below too: what is read from such a setting isn't known. Nor is a block's setting that is read as a variable, as in `{{ heading }}`: Shopify documents that for theme blocks only.

## UndefinedMetafield

Reports a metafield that has no definition, such as `{{ product.metafields.custom.lead_tme }}`. Liquid gives no error for it and prints nothing. It's a warning and **off by default**:

```yaml
UndefinedMetafield:
  enabled: true
  ignoreNamespaces: [reviews]
```

- It compares the code with [definitions files](definitions.md) in the project, or with `.shopify/metafields.json`, and never contacts a store. A file holds what one store had on one day, so a report can also mean that the file is old. The message names the file and the store.
- It knows what the metafield is read from: one that's defined for variants is reported when it's read from a product. When the code can read it from either, one definition is enough.
- Settings that the theme editor connected to a metafield, in JSON templates and section groups, are checked too.
- **A metafield can have a value without a definition,** for example one that an app or an old import wrote. Such a report is true but of no use, so list the namespace under `ignoreNamespaces`. Shopify's own themes read `reviews`, which only stores with a review app have.
- What it can't decide isn't reported, and the end of the output counts it with the reason: a kind of object that no file covers, such as customers in Shopify's file, a namespace that starts with `app--` or `$app`, `metafields.custom[key]` when the key isn't put together from written texts, a loop over a whole namespace, and an object that isn't known. `size`, `first` and `last` without a definition aren't reported either, because `product.metafields.custom.size` then gives the number of metafields.
- It doesn't see, or count, metafields in a tag that Shopify's parser can't read, or in a text such as `where: 'metafields.custom.lead_tme'`.

## UndefinedMetaobject

Reports a type of metaobject that has no definition, such as `metaobjects.autor`, and a field that its type doesn't have, such as `{{ author.biograpy }}`. Liquid gives no error for either and prints nothing. It's a warning and **off by default**:

```yaml
UndefinedMetaobject:
  enabled: true
```

- It compares the code with [definitions files](definitions.md) that hold metaobjects. Shopify's `.shopify/metafields.json` has none, so with only that file nothing is reported.
- It knows the type of an entry however the code got it: by its handle, in a loop over `metaobjects.author.values`, through a metafield or a field that refers to one or several, or from a setting. When it can be one of several types, one that has the field is enough.
- A setting whose `metaobject_type` isn't defined is reported in the schema. A template in `templates/metaobject` for a type that isn't defined is reported once, at its first line. The fields that are read from an entry of such a type aren't reported again.
- `metaobject` has the template's type in the template, and in a section without presets that is only on templates of that one type. A section with presets can be added anywhere, so there it could be any type, and nothing is reported.
- Settings that the theme editor connected to a metaobject, in JSON templates and section groups, are checked too.
- `system` is always fine. `{{ author.handle }}` is reported unless the type has such a field, because Shopify has the handle under `author.system.handle`.
- When two definitions files give a field different types, that field isn't checked and the run ends with code 2.
- What it can't decide isn't reported, and the end of the output counts it with the reason: a type that no file covers, one that belongs to an app (`app--` or `$app`) or to Shopify (`shopify--` or `product_review`) and isn't in a file, `metaobjects[type]` when the type isn't put together from written texts, and a reference whose definition doesn't say what it points to.
- It follows an entry into the snippets that get it, [as below](#values-that-a-snippet-gets). When neither the snippet's `{% doc %}` nor the files that render it say that a parameter is an entry, what's read from it isn't seen or counted. Whether there is an entry with a certain handle isn't checked either: that's content of the store.

## MetafieldValue

Reports code that uses a metafield, or the field of a metaobject, in a way that its definition rules out. Liquid gives no error for it, so the page takes the wrong branch. It's a warning and **off by default**:

```yaml
MetafieldValue:
  enabled: true
```

| Reported | Example |
| --- | --- |
| A text that isn't one of the choices in the definition | `{% if product.metafields.custom.fit.value == 'regulr' %}` |
| Another kind of value than the metafield holds | a boolean compared with `'true'`, a number with `'5'`, a whole list with one text |
| A metafield without `.value`, compared with `true` or `false` | `{% if product.metafields.custom.new == true %}` |
| A loop over a list without `.value` | `{% for size in product.metafields.custom.sizes %}` |
| A property that only the value has | `{{ product.metafields.custom.maker.name }}`, where `.value.name` was meant |

- It compares the code with [definitions files](definitions.md). Only a file imported from a store, or written by an app, has choices. Shopify's `.shopify/metafields.json` doesn't, so with only that file the first row is never reported.
- It looks at `==`, `!=`, `<`, `>`, `contains` and each value after a `{% when %}`. Capitals count, as they do in Liquid. The items of a list have the list's choices, and `list contains 'x'` is checked too. A name is followed through `assign` and loops, and `append: ''` doesn't change a text.
- `blank`, `empty` and `nil` are always fine, and so is a metafield that is only tested for a value, as in `{% if product.metafields.custom.fit %}`.
- **A store can still hold a value that isn't a choice any more,** from before the definition changed, and a translated value can differ from every choice. The message names the file and the store it came from.
- When two definitions files have different choices, or only one of them has any, the comparison is unchecked. When the code can read one of several metafields, it's reported only if it's wrong for all of them.
- What it can't decide isn't reported, and the end of the output counts it with the reason: a value that went through any other filter, such as `downcase` or `default` (but `sort`, `where` and others that only pick or reorder the items of a list are fine), or into another text with `append` or `{% capture %}`, a name that an `{% include %}` can change, a comparison with another variable, a comparison with `''`, and types such as JSON, files and products. So is a metafield without `.value` that is compared with a text or a number, because Shopify doesn't say what that does. A text that isn't one of its choices is still reported there, because it's wrong either way.
- It follows a value into the snippets that get it, [as below](#values-that-a-snippet-gets).

## UnknownProperty and UnknownObjectProperty

Both report a property that doesn't exist. Liquid gives no error for it and prints nothing. Both are warnings and **off by default**; the block below turns them on.

- `UnknownProperty` looks at sections, blocks, `forloop`, texts, numbers, booleans and lists: `{{ section.width }}` where `section.settings.width` was meant, or `{{ product.title.width }}` on a text. On 100 public themes it gave 14 reports: 10 right, none wrong and 4 that couldn't be settled, whose cause is fixed. That's too few to know how often it's wrong, so it stays off for now.
- `UnknownObjectProperty` looks at every other object, such as `{{ product.titel }}`. Shopify's list of these objects has gaps, so expect wrong reports. It's of most use for a look through a theme you're working on.

```yaml
UnknownProperty:
  enabled: true
UnknownObjectProperty:
  enabled: true
```

- They follow what each name holds through `assign`, loops, filters, settings and `{% doc %}` parameters. A name that can hold several things is reported only when none of them has the property.
- What they can't follow isn't reported. That's so for a name in a snippet or block that nothing gives a value, for one in a layout that a Liquid template sets, also when it's one of Shopify's own such as `product`, and for `product[name]`.
- `product[key]` is checked when every text that the key can be is written out in the code, as after `assign key = size | append: '_label'` in a loop over `'s,m,l' | split: ','`. The message names the text that doesn't exist. That goes for metafields and metaobjects too. When a condition may keep such a text away from the read, as in `{% if size == 's' %}`, it's counted as not checked. So is a key that went through any filter but `append`, `prepend`, `replace`, `replace_first` and `split`, or that can be more than 50 texts.
- The end of the output says how many reads were checked. Reads from something that isn't known count under `UnknownProperty`, so the share of `UnknownObjectProperty` is always high. `UnknownProperty` could judge 63% on 76 other public themes, so no report doesn't mean no mistake.
- With definitions files they also know what a metafield's `value` holds: `{{ product.metafields.custom.lead_time.value.width }}` is reported when it's a number. The same goes for the field of a metaobject: `{{ author.name.value.width }}` is reported by `UnknownProperty` when the name is a text. Lists of products, files and the like aren't followed.
- Settings are left to `UndefinedSetting`, metafields without a definition to `UndefinedMetafield`, types and fields of metaobjects to `UndefinedMetaobject`, a property that only a metafield's `value` has to `MetafieldValue`, and names that don't exist to Shopify's `UndefinedObject`. So `product.metafields.custom.maker.name` is only reported when `MetafieldValue` is on.
- When a report is wrong, the property is probably missing from [Shopify's own reference](https://shopify.dev/docs/api/liquid/objects). Silence it with a comment as below.

## Values that a snippet gets

The checks that are off by default follow what a file passes with `render` or `include` into the snippet, also through several snippets. So `{{ item.titel }}` in a snippet is reported when every file that renders it passes a product as `item`. The hint then says where one of them does.

- A type in the snippet's `{% doc %}` wins. Without one, or with only `{object}`, `{metaobject}` or `{string}`, which themes also use for colors, the files that render the snippet decide.
- All of them count, and so does code in a setting: a "Custom Liquid" section in a JSON template or section group, `config/settings_data.json`, and the default of a `liquid` setting. When one passes something that gate can't tell, reads from that parameter are unchecked, and the end of the output names an argument that leaves something unchecked. `--format json` lists all of them. A type in the `{% doc %}` settles it.
- With `include`, a snippet gets every name that the file has at that place: a block's settings, `form` inside a `{% form %}`, and what the file got itself. A file that doesn't pass `product` leaves the snippet with Shopify's own.
- An `include` whose snippet isn't written out, as in `{% include name %}`, can be of any snippet. What it can pass is unknown in all of them.
- When JSON that can hold such code can't be read, gate doesn't know every file that renders a snippet, and leaves all of this unchecked.
- A snippet can be ready for more than the theme uses today. With only products passed, `{% if type == 'article' %}{{ item.author }}{% endif %}` isn't a mistake. So what follows only from other files is reported where the snippet always runs, and not inside a condition or a loop, nor after a `{% break %}`. There it's counted as not checked.
- Such a snippet can also look which kind of thing it got. So `{% if item.author %}`, `{{ item.excerpt | default: item.description }}` and a comparison with `blank`, `empty`, `nil` or `''` aren't reported either when the mistake follows only from other files, and neither is `{% assign author = item.author %}` when the snippet asks for `author` that way.
- What `{% content_for 'block' %}` passes to a block isn't followed, and neither is anything in a snippet that no file renders.
- `UndefinedSetting` doesn't use this.

## Settings

In the theme's `.theme-check.yml`, beside those for Shopify's rules:

```yaml
UndefinedSetting:
  enabled: true
  severity: warning # error is the default
  ignore:
    - snippets/old-*.liquid
```

Shopify's CLI skips this block. Gate reads it only from the theme's own file, not from one that it names under `extends`. The `ignore` list and `root` of the whole file apply to gate's checks too, and those are followed through `extends`.

Shopify's comments silence gate's checks as well:

```liquid
{% # theme-check-disable-next-line UndefinedSetting %}
{{ settings.old_name }}
```
