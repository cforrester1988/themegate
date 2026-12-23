# Notes: theme-check crates (read 2026-12-23; nothing built or run)
S = the `src` folder of theme-check 0.2.0 (crates.io 0.2.0, git c00b0e8b, published 2026-12-01)
M = Shopify/theme-tools (main 2c67a541, 2026-12-22)

## Q1 public API (S)
Stable surface = lib.rs root items. Every module except `fs` is `#[doc(hidden)] pub`; comment lib.rs:74 "The port's internals, for the CLI and the specs. They aren't part of the API." (so `visitor::walk`, `runner`, `node`, `context`, `schema`, `yaml`, `json` are hidden). Re-exports lib.rs:111-116: Check(=context::CheckDef), CheckError, CheckResult, Context, Create, LiquidCheck, Severity, Schema, Disk, FileSystem, MemoryFs, ast. No "unstable" feature flags.

pub fn check(root: &Path, config: Option<&Path>) -> Result<Report, Error>            lib.rs:210
pub fn fix(root: &Path, config: Option<&Path>) -> Result<(), Error>                  lib.rs:217  (writes safe fixes to disk)
pub fn checks() -> impl Iterator<Item = &'static Check>                              lib.rs:261
#[non_exhaustive] Report { offenses: Vec<Offense>, files: Vec<PathBuf> }             lib.rs:136
#[non_exhaustive] Offense { check: &'static str, path: PathBuf, message: String, severity: Severity, range: Range<usize> (bytes), start: Position, end: Position }  lib.rs:145
Position { line: usize (0-based), column: usize (byte offset in line) }               lib.rs:159
Error: Display, is_cancelled()                                                       lib.rs:167-206
enum Severity { Error=0, Warning=1, Info=2 }                                         context.rs:19
Docs::from_json(filters:&str, objects:&str, tags:&str, system_translations:&str) -> Result<Self,Error>  lib.rs:272 ; no path/download loader on Docs
struct Schema { uri: String, file_match: Vec<String>, json: String }                  docs.rs:36
Checker (Sync, Default): new(), docs(Docs), schemas(Vec<Schema>), checks(impl IntoIterator<Item=&'static Check>), settings(serde_json::Map<String,Value>), ignore(impl IntoIterator<Item=impl Into<String>>), threads(usize), run(&self,&dyn FileSystem, impl AsRef<Path>) -> Result<Report,Error>, cancelable<'a>(&'a self, &'a (dyn Fn()->bool+Sync)) -> Cancelable<'a> (has .run)   lib.rs:302-420
trait FileSystem: Sync { read_to_string(&Path)->io::Result<String>; read_dir(&Path)->io::Result<Vec<(PathBuf,bool)>>; size(&Path)->io::Result<u64> }  fs.rs:11 ; Disk; MemoryFs: FromIterator<(P,S)>
  main adds read_bytes (default impl) + MemoryFs::insert_bytes/insert_size (M/crates/theme-check/src/fs.rs)
Check{code,name,aliases,severity,recommended,deprecated,schema:&[(&str,&str)],create:Create}  context.rs:189
enum Create { Liquid(for<'a> fn(&mut Context<'a>)->Option<Box<dyn LiquidCheck<'a>+'a>>), #[doc(hidden)] Json(..) }  context.rs:178
trait LiquidCheck<'a>: kinds, exit_kinds, start, enter(node,ancestors,cx), exit, end -> CheckResult  context.rs:101
Context: pub settings: &Map, source(), path(), report(msg, Span)  context.rs:624-660 ; report_with(fix,suggest) is pub(crate)
CheckError(pub String); CheckError::new
visitor::walk<'a>(NodeRef<'a>) -> Walk<'a> (Iterator, preorder) visitor.rs:8 (hidden)
Cancellation: only Checker::cancelable; polled before each file read/parse/check and before graph. check()/fix() not cancellable.
Fixes: not on public Offense. Only theme_check::fix(). Hidden: fixes::{Fix,Suggestion,autofix,apply_fix_to_string} (fixes.rs:32-160), but public report() drops them.
Panics: not swallowed; resumed on caller (runner.rs:66-72, test lib.rs a_panic_is_resumed_with_its_message).

## Q2 network (S/docs.rs)
- One setup per manager per run: create_dir_all(cache), then GET data/latest.json EVERY run (docs.rs:178-197). Revision equal -> keep cache; differ -> download all into temp dir, rename swap (docs.rs:203-226). Failure: logged, ignored; check() passes a no-op logger (node/mod.rs:306, lib.rs:212 Box::new(|_|{})).
- No max age, no expiry: stale cache used indefinitely.
- Order per resource: <cache>/<name>.json, else <dir of current exe>/data/<name>.json (docs.rs:135-160, 298-302), else empty.
- No cache + no network: docset = only hardcoded aliases/undocumented names (docset.rs:21-80); schemas = empty. Run returns Ok. Inferred: UnknownFilter and UndefinedObject report almost every filter/object (unknown_filter.rs:36; undefined_object.rs create only skips if docset is None); JSON schema validation passes everything except syntax (json_validator/mod.rs:184).
- Partial: load_schema failure -> empty string (docs.rs:125).
- Cache dir docs.rs:275-295: Linux $XDG_CACHE_HOME or $HOME/.cache + /theme-liquid-docs-nodejs ; macOS ~/Library/Caches/theme-liquid-docs-nodejs ; Windows %LOCALAPPDATA%\theme-liquid-docs-nodejs\Cache. Same path env-paths gives the TS tool (comment docs.rs:276).
- Env: SHOPIFY_TLD_ROOT (read local checkout instead of GitHub; if its latest.json revision differs it REPLACES the shared cache) docs.rs:64,88,253. XDG_CACHE_HOME, HOME, LOCALAPPDATA. No offline switch.
- Transport: spawns `curl -fsL <url>` , no --max-time/--connect-timeout (docs.rs:261). Default curl connect timeout applies; a stalled transfer can hang (inferred). curl honours proxy env vars here.
- Docs are fetched lazily; Checker with .docs() and .schemas() both set never touches network/cache for them. check() always calls schemas(mode) and docset() (node/mod.rs:306-320).
- Remote requests from checks: only AssetSizeCSS / AssetSizeJavaScript (asset_size.rs:85 -> file_utils.rs:65-90, 313-370): `curl -q -s -I --http1.1 --noproxy * --connect-to --resolve`, no timeout, public IPs only, no redirects. Both recommended:false (asset_size.rs:17) and absent from recommended.yml; all.yml:23 enables them. Disable with `enabled: false`. RemoteAsset is static (no request). AssetSizeAppBlock* read local files.

## Q3
- check() takes only root + config path. No docs/schema/fs injection. Disk only.
- Checker: no config-file loading ("A theme's .theme-check.yml is only read by check" lib.rs:300). Public: .settings(map) merges with recommended, .ignore(list), .checks(). No public `extends`, `root`, `context`.
- Bridge via hidden API: theme_check::node::config::load_config(Some/None, root) -> NodeConfig{settings, context, checks: Vec<usize> into check_metas(), ignore: Vec<Value>, root_uri} (node/config.rs:91). Map metas code -> theme_check::checks() (ValidRange*/ValidSelectDefault/ValidSettingsKey/ValidVisibleIf have 2 defs per code), feed .checks/.settings/.ignore, honour root yourself. Caveats: unknown check keys are dropped from NodeConfig.settings; Checker is Mode::Theme only (lib.rs:468 comment).
- main 0.3.0 did not change lib.rs/docs.rs/runner.rs/node/config.rs (diff empty).
- 0.3.0 NOT on crates.io (versions 0.1.0 2026-11-11, 0.1.1 11-16, 0.2.0 12-01). CHANGELOG 0.3.0 at M/crates/theme-check/CHANGELOG.md:3-17 (commit 580181bf 2026-12-14 "Update from World (#1485)" added it): parse_liquid_strict; javascript/stylesheet bodies raw; LiquidSyntaxError on strict AST + more errors; read_bytes/insert_bytes/insert_size; `<>`; case-insensitive .liquid/.json; word-boundary tag splitting. Pending changesets (.changeset/): ContentForBlocksOncePerFile (new check), multi-line block/render/include in {% liquid %}.

## Q4 swallowed failures
- runner.rs:93-108 `fail()`: Err(CheckError) marks the check dead for that file and pushes CheckFailure{check,uri,message} into CheckOutput.errors.
- Dropped at node/mod.rs:396: `Some(crate::runner::check(...)?.offenses)`. No public signal in 0.2.0 or main: no onError, no errors list, no completed flag.
- Hidden route: runner::check(config,&Deps,threads,cancelled) -> Option<CheckOutput{offenses,errors}> is pub in a hidden module (runner.rs:33); requires assembling Deps/SourceCode yourself (copy of node/mod.rs check_theme).
- Also silent: check() drops unreadable files (node/mod.rs:197) and unreadable dirs; Checker::run fails on them.
- TS: index.ts:146 `config.onError || defaultErrorHandler` (silently ignores); onError in types.ts:118; theme-check-node never sets it.

## Q5 config
- Found only as <root>/.theme-check.yml, no walking up (node/config.rs find_config_path), else recommended; theme-check:theme-app-extension if no file and root holds *.extension.toml or *.app.toml (load_config).
- extends: string or list; theme-check:{nothing,recommended,theme-app-extension,all}, legacy names, relative/absolute paths, node_modules/<exact file>. Root file without extends -> recommended. Cycles error. merge = deep, last wins; ignore/require concatenate.
- resolve_path only finds an exact FILE under node_modules: a package-name require/extends that TS resolves by package main -> "Cannot find module" error in Rust (node/config.rs resolve_path, ponytail comment).
- root: relative only, resolved against the theme root argument (resolve_root).
- context: only "theme"/"app" accepted, else ignored.
- require: paths resolved (error if missing), never executed; stderr "Custom Theme Checks are disabled..." (load_config_description).
- Unknown check key with an object value: silently dropped, no warning, both (Rust enabled_checks "settings of unknown checks are dropped"; TS load-config-description.ts unaliasedSettings). Unknown key with NON-object value (e.g. `Foo: true`) -> error "Expected a plain object value" (resolve_check_settings; TS same function, inferred). Unknown setting inside a KNOWN check -> stderr "Unexpected setting", not fatal (validate_config). Keys are camelCased; severity names allowed.
- So an `UndefinedSetting: {...}` block is tolerated by both, but the crate's loader throws it away: read it with theme_check::yaml::parse (hidden, yaml.rs:247) or own YAML, and `extends` chain merging of it is then ours.

## Q6 disable comments
- runner.rs:328 regex ^theme-check-(disable-next-line|disable|enable) ?(.*) ; names split on ",[ ]*"; any string accepted, no validation, no warning. is_disabled matches offense.check or @all.
- TS disabled-checks/index.ts:21-77 same: map keyed by arbitrary string; no warning.
- Forms: {% # ... %} and {% comment %}. Liquid files only (not JSON). Only global `ignore` turns the comment handling off.

## Q7 type system (M/packages/theme-language-server-common/src)
- TypeSystem.ts 1174 lines; TypeSystem.spec.ts 1100 lines, 44 `it(`/`it.each` sites.
- Exports: GetModeForURI:46; class TypeSystem:48 ctor(themeDocset, getThemeSettingsSchemaForURI, getMetafieldDefinitions(rootUri), getModeForURI='theme'); inferType:56; availableVariables:65; themeSettingProperties:~84; objectMap:127; metafieldDefinitionsObjectMap:206; filtersMap, filterEntries, objectEntries; Untyped:411; Unknown:415; PseudoType:422; InferredType:424; ArrayType:455; UnionType:465; docsetEntryReturnType:984; isArrayType:1005; getStringLiterals:1010; getBaseType:1016.
- Depends on: liquid-html-parser AST (+ node._source for schema); theme-check-common (ThemeDocset filters/objects/liquidDrops; schemaSettingLiquidType; FETCHED_METAFIELD_CATEGORIES; getValidParamTypes/parseDocParamType/BasicParamTypes = LiquidDoc; BLOCK_CONTENT_PARAMETER; parseJSON; path; visit); ./settings (settings_schema.json types, isInputSetting = has id,type,label); ./utils (findLast, memo).
- No snippet-caller inference: snippet params typed from its own {% doc %} only.
- Metafields: theme-check-common/src/context-utils.ts:182 categories (article, blog, collection, company, company_location, location, market, order, page, product, variant, shop); :197-233 reads <root>/.shopify/metafields.json (:215), per category maps {key,name,namespace,description,type{category,name}}; bad JSON or category -> empty. types.ts:289-304. File written by `shopify theme metafields pull` (LSP runs it, theme-language-server-node/src/metafieldDefinitions.ts).
- Shape: <cat>.metafields.<ns>.<key> -> objects `<cat>_metafields` / `<cat>_metafield_<ns>` / `metafield_<T>[_array]` (TypeSystem.ts:206-280); `metafields` property of those categories re-typed at :143-153.
- Mapping TypeSystem.ts:1050-1074 (METAFIELD_TYPE_TO_TYPE):
  single_line_text_field string; multi_line_text_field string; url_reference string; date string; date_time string;
  number_integer number; number_decimal number; product_reference product; collection_reference collection;
  variant_reference variant; page_reference page; boolean boolean; color color; weight measurement; volume measurement;
  dimension measurement; rating rating; money money; json untyped; metaobject_reference metaobject;
  mixed_reference untyped; rich_text_field untyped; file_reference untyped
  Not listed (-> untyped): e.g. url, id, link, language, article_reference, etc.
  :1076 REFERENCE_TYPE_METAFIELDS; :1080-1096 `list.` prefix -> metafield_<T>_array; :1100-1143 value type: list of reference types -> `untyped`, else array of T. NB REFERENCE list is by mapped type, so url_reference makes `string` lists untyped too (inferred from code: filter yields 'string', which also matches single_line_text_field lists).
- Settings: global: settings.<id> from settings_schema.json (:84-105, :127). section.settings only when uri has /sections/ (:156-172); block.settings only for files directly in blocks/ (:175-200); ids from regex-sliced {% schema %} of the same file (:1145-1174); theme block setting ids also seeded as bare variables. Local/section blocks' settings in section files: not typed (inferred). Setting type mapping theme-check-common/src/schema-settings.ts:6-52 (unmapped -> return_type [] -> type falls back to property name, objectEntryType:~975).
- Unknown values: 'untyped' (any: unknown property on a known object, non-string lookup, unmapped) vs 'unknown' (undeclared variable, bad property on string, bad property on array). So an unknown-property check cannot rely on the return value: unknown property on product yields Untyped (comment "Might be that we have outdated docs").
- Also mutates shared docset objects (:135-153 WARNING comment).
- Licence: MIT, M/LICENSE.md "Copyright 2022-present, Shopify Inc."; no file headers, no package LICENSE in the LSP package dir. Keep the notice with the port.

## Q8
- 0.2.0: 92 unique codes (node/checks-meta.json): see end. main adds ContentForBlocksOncePerFile.
- Added since 2026-10-01 (git log): ValidSelectDefault (dc25d30, 11-25), ValidRangeDefault + ValidRangeStepCount (66e654a, 11-25), ContentForBlocksOncePerFile (f2632be, 12-20). (249de3a 10-09 is an import commit for the rest.)
- Settings/types related: ValidSettingsKey (unknown setting keys in presets, section default and JSON templates - not Liquid), ValidVisibleIf (undefined settings in visible_if), ValidRenderSnippetArgumentTypes (literal args only: args_utils.rs check_argument_type returns Unchecked for any VariableLookup), ValidBlockArgumentTypes, ValidContentForArgumentTypes, ValidDocParamTypes, ValidSelectDefault, ValidRange*, UniqueSettingId, ValidBlockContentSettingType, UndefinedObject.
- None for undefined settings in Liquid, undefined metafields, unknown properties, types of variable args. No "metafield" in any crate check.
- Branches (111, all fetched at depth 1): no undefined-setting/metafield/property check on any. UnknownBlockSetting seen on 5 older branches: was on main, removed by #1306 2026-09-29 with block.settings.* caller args (M/packages/theme-check-common/CHANGELOG.md:175,253). Old WIP: albchu/settings-id-check (2024-06), albchu/conditional-settings-string-check (2025-02, visible-if usage). Not a sign of anything coming. Open PRs: API returned [] .

## Q9
- No public parsed schema. Hidden: source::to_source_code(uri,&str) (source.rs:98) + schema::to_schema(Mode,&SourceCode)->Option<ThemeSchema{kind,name,ast,parsed:Result<Option<Value>,String>,offset,value,static_block_defs,..}> (schema.rs:26,96); Deps::get_block_schema/get_section_schema. Not reachable from a custom LiquidCheck's Context (pub(crate)).
- settings_schema.json / locales: no model. Hidden json::parse_json (comments + trailing commas tolerated, json.rs:1153-1177; parser "comments allowed" :704), Deps::default_translations/default_schema_translations. LiquidDoc: liquid_doc::extract_doc_definition (liquid_doc.rs:40, hidden).

## Q10
- rust-version 1.84, edition 2021, MIT. Deps: liquid-ast 0.2.0, liquid-parser 0.2.0, regex 1, serde_json 1 (preserve_order), yaml-rust2 0.11 (no default features). No features of its own. liquid-parser deps: liquid-ast only.
- Locked versions' declared rust_version all <= 1.82 (serde_json, serde, syn 3.0.9, indexmap 2.13.1, yaml-rust2, hashlink, hashbrown, regex, memchr, zmij, foldhash, proc-macro2).
- No TLS stack, no HTTP crate, no C code seen in deps: curl binary on PATH at runtime. Static musl: nothing blocking (inferred; not built). Fallback data dir next to exe is not shipped in crate.
- Windows: upstream "Symlinks, and Windows paths aren't supported yet." M/crates/theme-check/tests/cli.rs:5 `#![cfg(unix)]`; lib.rs:221 resolve() uses posix_resolve, so C:\ absolute paths are treated as relative (inferred broken). Rust CI jobs are ubuntu-latest only (ci.yml:55-78).
- macOS: cache path handled; no other blocker seen (inferred; no macOS CI for Rust).
- ThirdPartyNotices.txt: minimatch (Blue Oak) etc. in src/minimatch.rs; include when distributing binaries.

## Codes (0.2.0)
AppBlockMissingSchema, AppBlockValidTags, AssetPreload, AssetSizeAppBlockCSS, AssetSizeAppBlockJavaScript, AssetSizeCSS, AssetSizeJavaScript, BlockContentUsage, BlockIdUsage, CdnPreconnect, ContentForHeaderModification, DeprecateBgsizes, DeprecateLazysizes, DeprecatedFilter, DeprecatedFontsOnSectionsAndBlocks, DeprecatedFontsOnSettingsData, DeprecatedFontsOnSettingsSchema, DeprecatedTag, DuplicateBlockArguments, DuplicateContentForArguments, DuplicateRenderSnippetArguments, EmptyBlockContent, ExcessiveSettingsCount, HardcodedRoutes, ImgWidthAndHeight, JSONMissingBlock, JSONMissingSection, JSONSyntaxError, JavascriptOncePerFile, JavascriptTagInWrongFile, LiquidComplexity, LiquidFreeSettings, LiquidHTMLSyntaxError, LiquidNestingDepth, LiquidSyntaxError, MatchingTranslations, MaxFileSize, MissingAsset, MissingBlockArguments, MissingContentForArguments, MissingRenderSnippetArguments, MissingTemplate, OrphanedSnippet, PaginationSize, ParserBlockingScript, RemoteAsset, RequiredLayoutThemeObject, ReservedDocParamNames, SchemaOncePerFile, SchemaPresetsBlockOrder, SchemaPresetsStaticBlocks, SchemaSectionOrBlockOnly, StaticStylesheetAndJavascriptTags, StylesheetOncePerFile, StylesheetTagInWrongFile, TranslationKeyExists, UnclosedHTMLElement, UndefinedObject, UniqueDocParamNames, UniqueSettingId, UniqueStaticBlockId, UnknownFilter, UnrecognizedBlockArguments, UnrecognizedContentForArguments, UnrecognizedRenderSnippetArguments, UnsupportedDocTag, UnsupportedFilterArguments, UnusedAssign, UnusedDocParam, ValidBlockArgumentTypes, ValidBlockContentSettingType, ValidBlockTagPlacement, ValidBlockTarget, ValidContentForArgumentTypes, ValidContentForArguments, ValidDocParamTypes, ValidHTMLTranslation, ValidJSON, ValidLocalBlocks, ValidRangeDefault, ValidRangeStepCount, ValidRenderSnippetArgumentTypes, ValidSchema, ValidSchemaName, ValidSchemaTranslations, ValidScopedCSSClass, ValidSelectDefault, ValidSettingsKey, ValidStandardEventData, ValidStaticBlockType, ValidVisibleIf, VariableName
