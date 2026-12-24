# `{% style %}`: https://shopify.dev/docs/api/liquid/tags/style

class StyleTag < Liquid::Block
  def render_to_output_buffer(context, output)
    output << "<style data-shopify>"
    super
    output << "</style>"
  end
end
