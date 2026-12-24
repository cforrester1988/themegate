# `{% content_for 'blocks' %}` and `{% content_for 'block', type: 'price', id: 'price' %}`:
# https://shopify.dev/docs/api/liquid/tags/content_for

class ContentForTag < Liquid::Tag
  # Starts the name of an argument such as `closest.product: product`.
  CLOSEST = "closest."

  def initialize(name, markup, parse_context)
    super
    parse_with_selected_parser(markup)
  end

  def render_to_output_buffer(context, output)
    context.line_number = line_number
    section_or_block = context.part
    return output << context.unknown("content_for outside of a section").to_s if section_or_block.nil?

    arguments = @arguments.transform_values { |value| context.evaluate(value) }
    given, values = arguments.partition { |name, _| name.start_with?(CLOSEST) }.map(&:to_h)
    given = given.transform_keys { |name| name.delete_prefix(CLOSEST) }
    case context.evaluate(@what)
    when "blocks"
      section_or_block.blocks(given).each { |block| print(block, {}, context, output) }
    when "block"
      print_static_block(section_or_block, values, given, context, output)
    else
      output << context.unknown("content_for with something else than blocks or block").to_s
    end
    output
  end

  private

  def print_static_block(section_or_block, values, given, context, output)
    type, id = values.values_at("type", "id")
    unless type.is_a?(String) && id.is_a?(String)
      return output << context.unknown("content_for block without a type or an id").to_s
    end

    block = section_or_block.static_block(type, id, given)
    return output << block.to_s if block.is_a?(Unknown)

    print(block, values.except("type", "id"), context, output)
  end

  # `values` are the variables that only the block's own file can read.
  def print(block, values, context, output)
    return if block.hidden?
    return output << context.unknown(block.cause_without_file).to_s if block.file.nil?

    inner = context.subcontext_of(block, block.file)
    values.each { |name, value| inner[name] = value }
    block.print_in_element(output) { print_file(block.file, inner, output) }
  end

  # A mistake that keeps the file from being parsed belongs to that file, not to the one that
  # asks for its blocks. The blocks after it still print.
  def print_file(file, inner, output)
    inner.registers[:file_system].parsed(file).render_to_output_buffer(inner, output)
  rescue Liquid::Error => error
    output << inner.handle_error(error)
  end

  # Like that of the gem's tags/render.rb, but a name can have dots.
  def strict2_parse(markup)
    parser = @parse_context.new_parser(markup)
    @what = safe_parse_expression(parser)
    parser.consume?(:comma)
    @arguments = {}
    while parser.look(:id)
      name = parser.consume(:id)
      name = "#{name}.#{parser.consume(:id)}" while parser.consume?(:dot)
      parser.consume(:colon)
      @arguments[name] = safe_parse_expression(parser)
      parser.consume?(:comma)
    end
    parser.consume(:end_of_string)
  end
end
