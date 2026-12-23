# Reports names that don't exist, when a render asks for strict names. The gem has a
# strict mode too, but it's off inside `{% render %}`, takes names from shared objects
# for undefined, and drops the whole tag. Here the tag goes on with nil, as on Shopify.

# An object from the data that knows which properties it has.
class Record < Hash
  # The gem sets it each time a template reads the object.
  attr_writer :context

  # The gem asks this before it reads a property.
  def key?(name)
    found = super
    report(name) unless found || Liquid::VariableLookup::COMMAND_METHODS.include?(name)
    found
  end

  # Ruby calls this when `[]` finds nothing, as in `products | map: "titel"`.
  def default(name = nil)
    report(name)
    nil
  end

  private

  def report(name)
    return unless name.is_a?(String)

    error = Liquid::UndefinedDropMethod.new("undefined property #{name}")
    raise error unless @context

    @context.report(error)
  end
end

class RenderContext < Liquid::Context
  attr_accessor :line_number

  def find_variable(name, raise_on_not_found: true)
    if raise_on_not_found && registers[:strict_names] && undefined?(name)
      report(Liquid::UndefinedVariable.new("undefined variable #{name}"))
    end
    super
  end

  # The gem calls this for each `{% render %}`, and leaves the setting out.
  def new_isolated_subcontext
    super.tap { |inner| inner.strict_filters = strict_filters }
  end

  def report(error)
    handle_error(error, line_number)
  end

  private

  def undefined?(name)
    name.is_a?(String) &&
      name != Liquid::Expression::SELF &&
      !variable_defined?(name) &&
      !registers[:templates].declared_names(template_name).include?(name)
  end
end

# Tells the context which line is being rendered, for the reports above.
class LineTrackingBody < Liquid::BlockBody
  private

  def render_node(context, output, node)
    line_around = context.line_number
    context.line_number = node.line_number
    super
    context.line_number = line_around
  end
end

class LineTrackingParseContext < Liquid::ParseContext
  def new_block_body
    LineTrackingBody.new
  end
end
