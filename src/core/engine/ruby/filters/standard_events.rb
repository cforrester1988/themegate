# The data that a theme gives to scripts when a customer looks at a product or a collection.
# https://shopify.dev/docs/api/liquid/filters/standard_event_data

module StandardEventFilters
  include FilterHelpers

  CONTEXTS = ["page", "search", "collection", "dialog", "recommendation"].freeze

  def standard_event_data(object, event = nil, options = {})
    return unknown("standard_event_data with nothing") if object.nil?

    type = object.type_name if object.is_a?(ThemeObject)
    unless ["product", "collection", "cart"].include?(type)
      # Horizon gives it the articles and pages that a search finds, and the page doesn't say
      # what comes out.
      return unknown("standard_event_data of #{type}") if type

      fail_with("standard_event_data needs a product, a collection or the cart, not #{describe(object)}")
    end
    unless event == "view" && options.is_a?(Hash) && (options.keys - ["context"]).empty?
      return unknown("standard_event_data with other options than \"view\" and a context")
    end

    case type
    when "product" then product_event(object, options)
    when "collection" then collection_event(object)
    # The page only shows what is printed before the cart is created. An empty cart can be
    # one that hasn't been, or one that the customer has emptied.
    else unknown("standard_event_data of the cart")
    end
  end

  private

  def product_event(product, options)
    context = options["context"]
    if options.key?("context") && !CONTEXTS.include?(context)
      return unknown("standard_event_data with a context that Shopify doesn't have")
    end

    variant = product["selected_variant"]
    return variant if variant.is_a?(Unknown)
    # The example has none, and no selected options.
    return unknown("standard_event_data of a product with a selected variant") if variant

    values = ["id", "title", "handle"].to_h { |name| [name, @context.required(product, name)] }
    event_json({ "product" => { **values, "selectedVariant" => nil }, "context" => context, "selectedOptions" => [] })
  end

  def collection_event(collection)
    id = collection["id"]
    handle = @context.required(collection, "handle")
    # The example is the collection of all products, which Shopify makes without an ID.
    id = @context.required(collection, "id") if id.nil? && handle != "all"
    counts = ["products_count", "all_products_count"].map { |name| @context.required(collection, name) }
    found = Unknown.in([id, handle, counts])
    return found if found
    # With a filter they differ, and the page doesn't say which one it is.
    return unknown("which products standard_event_data counts") if counts.uniq.size > 1

    event_json({ "collection" => { "id" => id, "handle" => handle, "productsCount" => counts.first } })
  end

  def event_json(values)
    found = Unknown.in(values)
    return found if found

    text = JSON.generate(values)
    # JSON can write these letters in more than one way, and the examples have none.
    is_plain = text.ascii_only? && !text.match?(%r{[<>&'/\\]})
    is_plain ? text : unknown("standard_event_data with special characters")
  end
end
