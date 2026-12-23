# `{% schema %}`, `{% stylesheet %}` and `{% javascript %}`: JSON, CSS and JavaScript
# that Shopify takes out of a file and doesn't print. Read as Liquid, a condition in a
# schema's `visible_if` would be a syntax error and stop the whole file.

class AttachedFile < Liquid::Raw
  NAMES = ["schema", "stylesheet", "javascript"].freeze

  def render_to_output_buffer(_context, output)
    output
  end
end
