# Answers gate: each line of standard input asks for one render, and each line of
# standard output is the answer. The first line in has the files, the first out says
# that the engine is ready.

require "json"
require "shopify_liquid"
require "attached_files"
require "unknown_tags"
require "names"
require "templates"

def render(templates, question)
  strict = question["strict_names"]
  registers = {
    strict_names: strict,
    templates: templates,
    # The gem looks for snippets under these names.
    file_system: templates,
    template_factory: templates,
    cached_partials: templates.parsed_snippets,
  }
  context = RenderContext.build(
    environment: Templates::ENVIRONMENT,
    # `to_h`, because a missing variable is reported by the context.
    static_environments: question["globals"].to_h,
    outer_scope: question["variables"].to_h,
    registers: registers,
  )
  context.strict_filters = true

  text = templates.parsed(question["name"]).render(context)
  # `base64_decode` can print bytes that aren't text. `scrub` replaces them, as a browser does.
  text = text.force_encoding("UTF-8").scrub
  { text: text, errors: context.errors.map { |error| describe(error) }.uniq }
rescue Liquid::Error => error
  # The file itself is broken. Shopify prints the message in its place.
  error.template_name ||= question["name"]
  { text: error.to_s, errors: [describe(error)] }
end

def describe(error)
  message = error.to_s(false)
  # The gem says only "internal" when Ruby code failed.
  cause = error.cause if error.is_a?(Liquid::InternalError)
  message = "#{message} (#{cause.class}: #{cause.message})" if cause
  { name: error.template_name, line: error.line_number, message: message }
end

def answer(templates, line)
  question = JSON.parse(line)
  # Read again, because only now it's known that the data has to report its names.
  question = JSON.parse(line, object_class: Record) if question["strict_names"]
  JSON.generate(render(templates, question))
# The last two aren't covered by StandardError.
rescue StandardError, NoMemoryError, SystemStackError => error
  JSON.generate({ failed: "#{error.class}: #{error.message}" })
end

templates = Templates.new(JSON.parse($stdin.gets))
puts JSON.generate({ ready: true })
$stdout.flush
while (line = $stdin.gets)
  puts answer(templates, line)
  # gate counts the steps of each render from here.
  $stdout.flush
end
