# What is in the cart.

module CartFilters
  include FilterHelpers

  # https://shopify.dev/docs/api/liquid/filters/item_count_for_variant
  def item_count_for_variant(cart, variant_id = nil)
    unless cart.is_a?(ThemeObject) && cart.type_name == "cart"
      return unknown("item_count_for_variant with #{describe(cart)}")
    end
    return unknown("item_count_for_variant for #{describe(variant_id)}") unless variant_id.is_a?(Integer)

    items = @context.required(cart, "items")
    return items if items.is_a?(Unknown)

    counts = items.map { |item| count_in(item, variant_id) }
    Unknown.in(counts) || counts.sum
  end

  private

  def count_in(item, variant_id)
    id = @context.required(item, "variant_id")
    return id if id.is_a?(Unknown)

    id == variant_id ? @context.required(item, "quantity") : 0
  end
end
