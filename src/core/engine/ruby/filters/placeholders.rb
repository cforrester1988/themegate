# The drawings that a theme shows where a picture is still missing.

module PlaceholderFilters
  include FilterHelpers

  NAMES = [
    *(1..6).map { |number| "product-#{number}" }, *(1..6).map { |number| "collection-#{number}" },
    "lifestyle-1", "lifestyle-2", "image",
    *(1..4).map { |number| "product-apparel-#{number}" },
    *(1..4).map { |number| "collection-apparel-#{number}" },
    *(1..3).map { |number| "hero-apparel-#{number}" },
    *(1..3).map { |number| "blog-apparel-#{number}" },
    "detailed-apparel-1",
  ].freeze

  # https://shopify.dev/docs/api/liquid/filters/placeholder_svg_tag
  #
  # The drawings are Shopify's, so they aren't copied. The tag is there, with a marker
  # inside instead of the drawing.
  def placeholder_svg_tag(name, css_class = nil)
    # The page only lists names. Dawn's sections/page.liquid uses another one, `page`.
    return unknown("placeholder_svg_tag with a name that isn't documented") unless NAMES.include?(name)

    attributes = html_attributes({ "class" => css_class, "xmlns" => "http://www.w3.org/2000/svg" }.compact)
    "<svg#{attributes}>#{unknown("the drawing of placeholder_svg_tag")}</svg>"
  end
end
