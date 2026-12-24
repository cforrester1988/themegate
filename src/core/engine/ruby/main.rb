# Answers gate: each line of standard input asks for one render, and each line of
# standard output is the answer. The first line in has the theme's files and the store's
# data, the first out says that the engine is ready.

require "json"
require "shopify_liquid"
require "attached_files"
require "unknown_tags"
require "parse_context"
require "unknown"
require "theme_data"
require "unknown_in_tags"
require "filter_calls"
require "render_context"
require "names"
require "templates"

# What all renders of a run work with.
Theme = Struct.new(:templates, :data, :shopify_filters)

def read_theme(shared)
  Theme.new(Templates.new(shared["files"]), ThemeData.new(shared["data"]), shared["shopify_filters"])
end

def render(theme, question)
  theme.templates.start_render
  context = context_for(theme, question)
  text = text_of(theme.templates, question["name"], context)
  mistakes = context.registers[:mistakes]
  theme.templates.unknown_tags.each { |error| mistakes << describe(error) }
  { text: text, errors: mistakes.to_a, unknown_values: context.registers[:unknown_values].to_a }
end

def context_for(theme, question)
  registers = {
    mistakes: Set.new,
    unknown_values: Set.new,
    names: (Names.new(theme.templates) if question["strict_names"]),
    shopify_filters: theme.shopify_filters,
    global_names: theme.data.global_names,
    # The gem looks for snippets under these names.
    file_system: theme.templates,
    template_factory: theme.templates,
  }
  context = RenderContext.build(
    environment: Templates::ENVIRONMENT,
    static_environments: theme.data.globals(question["globals"]),
    outer_scope: theme.data.read(question["variables"]),
    registers: registers,
  )
  context.strict_filters = true
  context
end

def text_of(templates, name, context)
  text = templates.parsed(name).render(context)
  # `base64_decode` can print bytes that aren't text. `scrub` replaces them, as a browser does.
  text.force_encoding("UTF-8").scrub
rescue Liquid::Error => error
  # The file itself is broken. Shopify prints the message in its place.
  context.template_name = name
  context.handle_error(error)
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

theme = read_theme(JSON.parse($stdin.gets))
puts JSON.generate({ ready: true })
$stdout.flush
while (line = $stdin.gets)
  puts in_own_frame { answer(theme, line) }
  # gate counts the steps of each render from here.
  $stdout.flush
end
