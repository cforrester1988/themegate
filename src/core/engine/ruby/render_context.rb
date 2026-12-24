# What the gem needs to know while it renders one file, and what gate adds to it.

class RenderContext < Liquid::Context
  # The line of the output tag or `assign` whose filters are running.
  attr_accessor :line_number

  # Extends the gem's context.rb: each filter is called through this method.
  def invoke(filter, *arguments)
    result = super
    input, property = arguments
    registers[:names]&.check_filter(filter, input, property, self)
    result
  end

  # The gem calls this for each `{% render %}`, and leaves the setting out.
  def new_isolated_subcontext
    super.tap { |inner| inner.strict_filters = strict_filters }
  end

  # The gem calls this for each error, and prints what it gives back.
  def handle_error(error, line = nil)
    text = super
    raise OutputTooLong if error.is_a?(Liquid::MemoryError)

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
    return super if NESTED.any? { |type| node.is_a?(type) }

    in_own_frame { super }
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
