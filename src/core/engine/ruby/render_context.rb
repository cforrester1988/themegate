# What the gem needs to know while it renders one file, and what gate adds to it.

class RenderContext < Liquid::Context
  include FilterCalls

  class << self
    # The one that evaluated something last. Objects use it to say where they were read.
    attr_accessor :running
  end

  # The line of what is evaluated now.
  attr_accessor :line_number
  # The last unknown value that the tag which runs now has read, if any.
  attr_accessor :unknown_in_tag

  # Makes an unknown value and notes the place, for gate to count.
  def unknown(cause)
    registers[:unknown_values] << { name: template_name, line: line_number, cause: cause }
    Unknown.because(cause)
  end

  def mistake(message)
    registers[:mistakes] << { name: template_name, line: line_number, message: message }
  end

  def path_of_page
    request = static_environments.first["request"]
    request ? request["path"] : unknown("request isn't in the data")
  end

  def evaluate(expression)
    RenderContext.running = self
    value = super
    self.unknown_in_tag = value if value.is_a?(Unknown)
    value
  end

  # Whether Shopify gives the name to every file, but the data doesn't have it.
  def missing_global?(name)
    registers[:global_names].include?(name) && !variable_defined?(name)
  end

  def find_variable(name, **options)
    missing_global?(name) ? unknown("#{name} isn't in the data") : super
  end

  # The gem calls this for each `{% render %}`, and leaves the setting out.
  def new_isolated_subcontext
    super.tap { |inner| inner.strict_filters = strict_filters }
  end

  # Mistakes also in a tag that has read an unknown value. Any other error in such a tag
  # may come from that value.
  NAME_ERRORS = [Liquid::UndefinedVariable, Liquid::UndefinedFilter].freeze

  # The gem calls this for each error, and prints what it gives back.
  def handle_error(error, line = nil)
    text = super
    raise OutputTooLong if error.is_a?(Liquid::MemoryError)

    if unknown_in_tag && !NAME_ERRORS.include?(error.class)
      errors.clear
      return unknown_in_tag.to_s
    end
    # Not `error`: when Ruby code failed, the gem notes an error of its own instead.
    registers[:mistakes] << describe(errors.last)
    # The gem's own list would keep every single error of a tag in a loop.
    errors.clear
    text
  end
end

def describe(error)
  message = error.to_s(false)
  # The gem says only "internal" when Ruby code failed.
  cause = error.cause if error.is_a?(Liquid::InternalError)
  message = "#{message} (#{cause.class}: #{cause.message})" if cause
  { name: error.template_name, line: error.line_number, message: message }
end

# Not a StandardError, because the gem would catch that and go on.
class OutputTooLong < Exception
  def message
    "it prints more than #{Templates::MOST_OUTPUT_BYTES / 1_000_000} MB. Is there a loop that never ends?"
  end
end

# Extends the gem's block_body.rb, which catches the errors of each tag.
class ThemeBlockBody < Liquid::BlockBody
  # They can contain others, and only about 65 frames fit inside each other.
  NESTED = [Liquid::Block, Liquid::Render, Liquid::Include].freeze

  private

  def render_node(context, output, node)
    unknown_in_outer_tag = context.unknown_in_tag
    context.unknown_in_tag = nil
    if NESTED.any? { |type| node.is_a?(type) }
      super
    else
      in_own_frame { super }
    end
    context.unknown_in_tag = unknown_in_outer_tag
  end
end

# Extends the gem's variable.rb, which holds a value with its filters.
module VariableForContext
  def render(context)
    context.line_number = line_number
    super
  end

  # `base64_decode` can give bytes that aren't text. Ruby refuses to put them beside a
  # letter like `é`, and that would stop the whole file.
  def render_obj_to_output(value, output)
    if value.is_a?(String) && value.encoding == Encoding::BINARY
      value = value.dup.force_encoding(output.encoding)
    end
    super
  end
end
Liquid::Variable.prepend(VariableForContext)

# Extends the gem's variable_lookup.rb, which reads names such as `product.title`.
module PathForContext
  def evaluate(context)
    context.line_number = context.registers[:file_system].line_of(self) || context.line_number
    value = super
    value.nil? ? unknown_key(context) : value
  end

  private

  # `product[key]` gives nil when the key is unknown.
  def unknown_key(context)
    Unknown.in([name, *lookups].map { |part| context.evaluate(part) })
  end
end
Liquid::VariableLookup.prepend(PathForContext)
