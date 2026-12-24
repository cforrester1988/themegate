# Answers gate: each line of standard input asks for one render, and each line of
# standard output is the answer. The first line in has the files, the first out says
# that the engine is ready.

require "json"
require "shopify_liquid"
require "attached_files"
require "unknown_tags"
require "parse_context"
require "render_context"
require "names"
require "templates"

def render(templates, question)
  templates.start_render
  mistakes = Set.new
  text = text_of(templates, question["name"], context_for(templates, question, mistakes))
  templates.unknown_tags.each { |error| mistakes << describe(error) }
  { text: text, errors: mistakes.to_a }
end

def context_for(templates, question, mistakes)
  registers = {
    mistakes: mistakes,
    names: (Names.new(templates) if question["strict_names"]),
    # The gem looks for snippets under these names.
    file_system: templates,
    template_factory: templates,
  }
  context = RenderContext.build(
    environment: Templates::ENVIRONMENT,
    static_environments: question["globals"],
    outer_scope: question["variables"],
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

def answer(templates, line)
  JSON.generate(render(templates, JSON.parse(line)))
rescue OutputTooLong => error
  JSON.generate({ failed: error.message })
rescue SystemStackError
  JSON.generate({ failed: "too many snippets and blocks are inside each other. Does a snippet render itself?" })
# NoMemoryError isn't covered by StandardError.
rescue StandardError, NoMemoryError => error
  JSON.generate({ failed: "#{error.class}: #{error.message}" })
end

templates = Templates.new(JSON.parse($stdin.gets))
puts JSON.generate({ ready: true })
$stdout.flush
while (line = $stdin.gets)
  puts in_own_frame { answer(templates, line) }
  # gate counts the steps of each render from here.
  $stdout.flush
end
