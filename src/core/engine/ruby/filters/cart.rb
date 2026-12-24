# What is in the cart of one product or variant.

module CartFilters
  include FilterHelpers

  # https://shopify.dev/docs/api/liquid/filters/item_count_for_variant
  def item_count_for_variant(cart, variant_id = nil)
    return unknown("item_count_for_variant for #{describe(variant_id)}") unless variant_id.is_a?(Integer)

    items = items_with(cart, "variant_id", variant_id, "item_count_for_variant")
    return items if items.is_a?(Unknown)

    quantities = items.map { |item| @context.required(item, "quantity") }
    Unknown.in(quantities) || quantities.sum
  end

  # https://shopify.dev/docs/api/liquid/filters/line_items_for
  def line_items_for(cart, object = nil)
    type = object.type_name if object.is_a?(ThemeObject)
    return unknown("line_items_for with #{describe(object)}") unless ["product", "variant"].include?(type)

    id = @context.required(object, "id")
    id.is_a?(Unknown) ? id : items_with(cart, "#{type}_id", id, "line_items_for")
  end

  private

  # The line items whose property `name` has the value `id`.
  def items_with(cart, name, id, filter)
    is_cart = cart.is_a?(ThemeObject) && cart.type_name == "cart"
    return unknown("#{filter} with #{describe(cart)}") unless is_cart

    items = @context.required(cart, "items")
    return items if items.is_a?(Unknown)

    # All IDs are read first, because one that's unknown could belong to the items.
    ids = items.map { |item| @context.required(item, name) }
    Unknown.in(ids) || items.select.with_index { |_, place| ids[place] == id }
  end
end
