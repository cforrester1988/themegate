# Gate's own checks

`gate check` runs Shopify's rules and three checks of its own. `UnknownProperty` and `UnknownObjectProperty` are off until you turn them on.

## UndefinedSetting

Reports a read of a setting that no schema defines, such as `{{ settings.button_text_case }}` after that setting was split in two. Liquid gives no error for it, so the page can lose a value and nobody notices. Shopify doesn't say whether an old value left in `config/settings_data.json` is still printed.

- `settings.x` is compared with `config/settings_schema.json`, `section.settings.x` with the section's own schema, and `block.settings.x` with the block's own schema or the blocks that the section defines. Other names are followed: after `assign s = block.settings`, so is `s.x`.
- When it can't tell which schema counts, it reports nothing. That's so for `section.settings.x` in a snippet, for `settings[name]`, for `settings.x` in a snippet that is given its own `settings`, and for settings that a snippet gets under any other name, such as `block_settings`. The end of the output says how many reads weren't checked. When a tag that Shopify's parser can't read may be the cause, and no finding mentions it, the line after that names the tag.
- When a schema can't be read, the run ends with code 2 and says which one.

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
- What they can't follow isn't reported. That's so for a snippet's parameter that its `{% doc %}` gives no type, or only `{string}`, which themes also use for colors. It's also so for a name in a snippet or block that nothing there sets, for `product[name]`, and for metafields and metaobjects.
- The end of the output says how many reads were checked. Reads from something that isn't known count under `UnknownProperty`, so the share of `UnknownObjectProperty` is always high. `UnknownProperty` could judge 37% on those 100 themes, so no report doesn't mean no mistake.
- Settings are left to `UndefinedSetting`, and names that don't exist to Shopify's `UndefinedObject`.
- When a report is wrong, the property is probably missing from [Shopify's own reference](https://shopify.dev/docs/api/liquid/objects). Silence it with a comment as below.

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
