# Gate's own checks

`gate check` runs Shopify's rules and two checks of its own. `UnknownProperty` is off until you turn it on.

## UndefinedSetting

Reports a read of a setting that no schema defines, such as `{{ settings.button_text_case }}` after that setting was split in two. Liquid gives no error for it, so the page can lose a value and nobody notices. Shopify doesn't say whether an old value left in `config/settings_data.json` is still printed.

- `settings.x` is compared with `config/settings_schema.json`, `section.settings.x` with the section's own schema, and `block.settings.x` with the block's own schema or the blocks that the section defines. Other names are followed: after `assign s = block.settings`, so is `s.x`.
- When it can't tell which schema counts, it reports nothing. That's so for `section.settings.x` in a snippet, for `settings[name]`, for `settings.x` in a snippet that is given its own `settings`, and for settings that a snippet gets under any other name, such as `block_settings`. The end of the output says how many reads weren't checked. When a tag that Shopify's parser can't read may be the cause, and no finding mentions it, the line after that names the tag.
- When a schema can't be read, the run ends with code 2 and says which one.

## UnknownProperty

Reports a property that doesn't exist, such as `{{ product.titel }}`, or `{{ product.title.width }}` on a text. Liquid gives no error for it and prints nothing. It's a warning, and **off by default**: in finished themes nearly everything it found was a gap in Shopify's list of objects and not a mistake. The gaps found so far are corrected, but another theme can have more.

```yaml
UnknownProperty:
  enabled: true
```

- It follows what each name holds through `assign`, loops, filters, settings and `{% doc %}` parameters. A name that can hold several things is reported only when none of them has the property.
- What it can't follow isn't reported. That's so for a snippet's parameter without a type in its `{% doc %}`, for `product[name]`, and for metafields and metaobjects. The end of the output says how many reads were checked.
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
