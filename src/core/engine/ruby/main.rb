# Answers gate: each line of standard input asks for one render, and each line of
# standard output is the answer. The first line in has the theme's files and the store's
# data, the first out says that the engine is ready.

require "json"
require "shopify_liquid"
require "attached_files"
require "style_tag"
require "unknown_tags"
require "parse_context"
require "partly_known"
require "unknown"
require "content_for_tag"
require "render_tag"
require "links_in_menus"
require "theme_data"
require "settings"
require "setting_values"
require "page_parts"
require "page_tags"
require "unknown_in_tags"
require "guessed_names"
require "filter_calls"
require "render_context"
require "names"
require "filters/helpers"
require "form_tag"
require "paginate_tag"
require "filters/assets"
require "filters/cart"
require "filters/colors"
require "filters/dates"
require "filters/external_videos"
require "filters/fonts"
require "filters/forms"
require "filters/handles"
require "filters/images"
require "filters/json"
require "filters/metafields"
require "filters/money"
require "filters/pagination"
require "filters/placeholders"
require "filters/plural_forms"
require "filters/product_for_json"
require "filters/standard_events"
require "filters/translations"
require "templates"

# What all renders of a run work with.
class Theme
  attr_reader :templates, :data, :for_context

  # `shared` is the first line from gate.
  def initialize(shared)
    @templates = Templates.new(shared["files"])
    @data = ThemeData.new(shared["data"], shared["settings"], shared["theme_blocks"])
    @for_context = {
      shopify_filters: shared["shopify_filters"],
      shopify_tags: shared["shopify_tags"],
      assets: shared["assets"],
      translations: shared["translations"]["by_language"],
      shopifys_translations: shared["translations"]["shopifys"],
    }
  end
end

def render(theme, question)
  theme.templates.start_render
  context = context_for(theme, question)
  text = text_of(theme.templates, question["name"], context)
  mistakes = context.registers[:mistakes]
  theme.templates.misspelled_tags(context.registers[:shopify_tags]).each { |error| mistakes << describe(error) }
  { text: text, errors: mistakes.to_a, unknown_values: context.registers[:unknown_values].to_a,
    undecided_places: context.registers[:undecided_places].to_a, outputs: context.registers[:outputs],
    asked_for: context.registers[:asked_for], layout_tags: context.registers[:layout_tags].values,
    begun_files: theme.templates.begun_files.to_a }
end

def context_for(theme, question)
  registers = {
    mistakes: Set.new,
    unknown_values: Set.new,
    undecided_places: Set.new,
    outputs: { known: 0, unknown: 0 },
    # The sections and section groups that the file asks for (page_tags.rb), and whether an
    # unknown value has decided that it does.
    asked_for: {},
    # What the `layout` tags say that ran. The same tag can run twice, in a loop.
    layout_tags: {}.compare_by_identity,
    # Errors inside a `{% capture %}`, by the text that they put there.
    captured_errors: {},
    names: (Names.new(theme.templates) if question["strict_names"]),
    global_names: theme.data.global_names,
    data: theme.data,
    # The gem looks for snippets under these names.
    file_system: theme.templates,
    template_factory: theme.templates,
    **theme.for_context,
  }
  page = theme.data.globals(question["globals"])
  section = PagePart.new(question["section"], page, theme.data) if question["section"]
  context = RenderContext.build(
    environment: Templates::ENVIRONMENT,
    static_environments: section ? section.variables : page,
    outer_scope: theme.data.read(question["variables"]),
    registers: registers,
  )
  context.strict_filters = true
  context.part = section
  context
end

def text_of(templates, name, context)
  text = +""
  if context.part
    context.part.print_in_element(text) { print_file(templates, name, context, text) }
  else
    print_file(templates, name, context, text)
  end
  # `base64_decode` can print bytes that aren't text. `scrub` replaces them, as a browser does.
  text.force_encoding("UTF-8").scrub
end

def print_file(templates, name, context, text)
  templates.parsed(name).render(context, output: text)
rescue Liquid::Error => error
  # The file itself is broken. Shopify prints the message in its place.
  context.template_name = name
  text << context.handle_error(error)
end

def answer(theme, line)
  JSON.generate(render(theme, JSON.parse(line)))
rescue OutputTooLong => error
  JSON.generate({ failed: error.message })
rescue SystemStackError
  JSON.generate({ failed: "too many snippets and blocks are inside each other. Does a snippet render itself?" })
# NoMemoryError isn't covered by StandardError.
rescue StandardError, NoMemoryError => error
  JSON.generate({ failed: "#{error.class}: #{error.message}" })
end

theme = Theme.new(JSON.parse($stdin.gets))
puts JSON.generate({ ready: true })
$stdout.flush
while (line = $stdin.gets)
  puts in_own_frame { answer(theme, line) }
  # gate counts the steps of each render from here.
  $stdout.flush
end
