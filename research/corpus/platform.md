# Platform notes (accessed 2026-12-23)
## A (docs)
- settings_data.json: current, presets, platform_customizations. https://shopify.dev/docs/storefronts/themes/architecture/config/settings-data-json
- JSON template format: sections.<id>.settings/blocks.<id>.settings; 25 sections, 50 blocks. .../architecture/templates/json-templates
- default/presets may hold dynamic source "{{ product.title }}"; dynamic sources not for general theme settings (yet limits table lists "general theme settings 100" - docs inconsistent). .../settings/dynamic-sources
- color_palette refs "{{ settings.colors.accent }}" in color values/defaults. .../settings/input-settings#color_palette
- color_scheme_group role maps to definition ids. .../input-settings#role
- visible_if "{{ block.settings.x == 'flex' }}". .../architecture/settings
- static blocks persisted in JSON with static:true; presets id+static. .../blocks/theme-blocks/static-blocks
- Block schema "name"/preset can reference setting id as title ("If a setting with a matching id value doesn't exist, block name is used"). section-schema
- theme JSON supports comments and trailing commas: .../storefronts/themes/architecture ("Theme files with JSON support comments")
## A (more)
- Theme store update rules: "changing the ID of a setting is equivalent to removing the current setting and adding a new one with the default value ... should be avoided." https://shopify.dev/docs/storefronts/themes/store/success/updates
- Comments: not persisted/auto header in templates/*.json, section groups, settings_data.json, locales/*.json. https://shopify.dev/docs/storefronts/themes/architecture#json-with-comments
- Unknown setting values: undocumented. Anecdotes: https://community.shopify.com/t/244994 (2023: undeclared settings deleted on upload, theme dev editor sync); https://community.shopify.com/t/296415 (2024: stale data stays in settings_data.json)
- theme-check ValidSettingsKey covers schema presets/default only (theme-tools 2c67a54 2026-12-22)
- {% block 'x', id: val %} arguments matching a setting id set that setting (rename must cover them). https://shopify.dev/docs/api/liquid/tags/block
## B
- Changelog 2026-07-21 preview. Feature preview `liquid_july_26_changes` still listed 2026-12-23 https://shopify.dev/docs/api/release-notes/developer-previews ; no GA entry in shopify.dev changelog feed (to 2026-12-18)
- preview docs URLs now 301 to mainline docs (architecture, api/liquid/tags/block, architecture/partials)
- skeleton-theme main a7a655e 2026-10-01 is block-first, no JSON templates; liquid-tips.liquid says partial renders only when shop.features.agentic_editor_enabled? on
- @shopify/partial-rendering npm 404; staff 2026-07-22 https://community.shopify.dev/t/36228
- {% doc %} "documentation only"; schema stays. theme-check 3.30 merges schema+LiquidDoc for block calls
## C
- https://community.shopify.dev/t/40286 Gray-Shopify 2026-12-02: "definitely on our radar. I can't comment on any timelines"
- https://help.shopify.com/en/manual/online-store/themes/canvas/requirements : no download of Canvas-edited theme files; theme editor can't open them; no theme updates; can't add/configure app blocks
- https://community.shopify.dev/t/38212 Nick_Lepine 2026-11-19 "Canvas is optional"; apps "coming soon"; https://community.shopify.dev/t/38211 2026-10-01 3P compat "before Canvas begins to become the default editor"
## D
- TOML metafields [product.metafields.app.key] https://shopify.dev/docs/apps/build/metafields/definitions ; metaobjects [metaobjects.app.author.fields.x] https://shopify.dev/docs/apps/build/metaobjects
- extension Liquid: metafields["$app:custom"].k.value ; shop.metaobjects["$app:custom"]["h"] (config doc). app.metafields = app-data on AppInstallation, "can't be created using shopify.app.toml" (metafields.md)
- limits doc: 10MB, 30 blocks, 100 locale files, 15KB locale, Liquid 100KB enforced, CSS 100KB/JS 10KB suggested. CLI e1e53d8 theme.ts enforces 500kB Liquid, 10MB, extensions; no 30-block check. CONFLICT
- theme-check:theme-app-extension = recommended + AppBlockMissingSchema, AppBlockValidTags, AssetSizeAppBlockCSS/JS; app build only prints offenses (build-theme-step.ts)
- theme-check reads no shopify.app.toml
- add-ons: listing association only; shopify app dev --theme for host theme
- https://shopify.dev/changelog/binary-testing-for-shopify-functions ; automated-testing-for-shopify-ui-extensions...
- D5: cli#4795 (closed 2024-11), theme-tools#332 (open), theme-tools#647, community 24629
## E
- cli metafields-pull: owner types article..shop, all namespaces, no metaobject definitions. .shopify/ gets .gitignore '*' (hidden-folder.ts). cli#6154 closed duplicate 2025-07: "we have an issue tracking this already"; no public plan
## F
- CLI theme-fs.ts THEME_DIRECTORY_PATTERNS only; GitHub doc "Folders ... that don't match ... are ignored"; .shopifyignore not read by GitHub integration (staff 2025-08-11 community 19908; 2026-05-19 34482); staff 2026-05-29 34482: no longer deleting non-blob files when syncing; Dawn has .theme-check.yml, .prettierrc.json, .github
- metaobject/metafield completion gaps: theme-tools#544 open, #776, #827
- GitHub sync dropped files bug, staff shipped potential fix 2026-10-23: https://community.shopify.dev/t/37428
- clones used (removed): Shopify/theme-tools 2c67a54, Shopify/cli e1e53d8, skeleton-theme a7a655e
