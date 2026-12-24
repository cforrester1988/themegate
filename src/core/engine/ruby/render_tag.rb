# `{% render 'card' %}` is the gem's own. Shopify also has `{% render block %}`, which prints
# an app's block inside a loop over `section.blocks`:
# https://shopify.dev/docs/storefronts/themes/architecture/blocks/app-blocks

class RenderTag < Liquid::Render
  A_NAME = /\A\s*[\w-]+\s*\z/

  def render_to_output_buffer(context, output)
    return super if @block.nil?

    context.line_number = line_number
    block = context.evaluate(@block)
    return output << block.to_s if block.is_a?(Unknown)

    of_section = context.part&.block_with(block["id"]) if block.is_a?(ThemeObject)
    cause = of_section ? of_section.cause_without_file : "render with something else than a block"
    output << context.unknown(cause).to_s
  end

  private

  def strict2_parse(markup)
    return super unless markup.match?(A_NAME)

    @block = parse_expression(markup.strip, safe: true)
  end
end
