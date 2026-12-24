# What `{{ product | json }}` has in it. The documentation doesn't list it, but shows one
# product with one variant and one picture: https://shopify.dev/docs/api/liquid/filters/json
# A product that has more than that one is unknown.

class ProductForJson
  # In this order. The ones that aren't copied from the product as they are have a method.
  PROPERTIES = [
    "id", "title", "handle", "description", "published_at", "created_at", "vendor", "type", "tags",
    "price", "price_min", "price_max", "available", "price_varies", "compare_at_price",
    "compare_at_price_min", "compare_at_price_max", "compare_at_price_varies", "variants", "images",
    "featured_image", "options", "media", "requires_selling_plan", "selling_plan_groups", "content",
  ].freeze
  VARIANT_PROPERTIES = [
    "id", "title", "option1", "option2", "option3", "sku", "requires_shipping", "taxable",
    "featured_image", "available", "name", "public_title", "options", "price", "weight",
    "compare_at_price", "inventory_management", "barcode", "requires_selling_plan",
    "selling_plan_allocations", "quantity_rule",
  ].freeze

  # `cdn_address` is the start of a picture's address.
  def initialize(context, product, cdn_address)
    @context = context
    @product = product
    @cdn_address = cdn_address
  end

  def properties
    only_variant = find_only_variant
    return only_variant if only_variant.is_a?(Unknown)

    special = {
      "published_at" => time("published_at"),
      "created_at" => time("created_at"),
      "variants" => [variant(only_variant)],
      "images" => all("images") { |image| address(image) },
      "featured_image" => address(@product["featured_image"]),
      "media" => all("media") { |media| picture(media) },
      "selling_plan_groups" => all("selling_plan_groups") { unknown("a selling plan as JSON") },
    }
    PROPERTIES.to_h { |name| [name, special.fetch(name) { @product[name] }] }
  end

  private

  def unknown(cause)
    @context.unknown(cause)
  end

  def find_only_variant
    is_alone = @product["has_only_default_variant"]
    return is_alone if is_alone.is_a?(Unknown)

    return unknown("a product with variants as JSON") unless is_alone

    variants = @context.required(@product, "variants")
    return variants if variants.is_a?(Unknown)

    variants.first || unknown("a product without a variant as JSON")
  end

  def variant(only_variant)
    return unknown("a variant with a picture as JSON") if only_variant["featured_image"]

    rule = @context.required(only_variant, "quantity_rule")
    special = {
      "option1" => only_variant["title"], "option2" => nil, "option3" => nil,
      "featured_image" => nil,
      "name" => @product["title"], "public_title" => nil,
      "options" => [only_variant["title"]],
      "selling_plan_allocations" => [],
      "quantity_rule" => ["min", "max", "increment"].to_h { |name| [name, rule[name]] },
    }
    VARIANT_PROPERTIES.to_h { |name| [name, special.fetch(name) { only_variant[name] }] }
  end

  def all(name, &block)
    list = @context.required(@product, name)
    list.is_a?(Unknown) ? list : list.map(&block)
  end

  def address(image)
    return if image.nil?

    path = @context.required(image, "src")
    found = Unknown.in([@cdn_address, path])
    found || "#{@cdn_address}/#{path}?v=#{ImageFilters::IMAGE_VERSION}"
  end

  def picture(media)
    return unknown("other media than pictures as JSON") unless media.type_name == "image"

    size = { "aspect_ratio" => media["aspect_ratio"], "height" => media["height"], "width" => media["width"] }
    {
      "alt" => media["alt"], "id" => media["id"], "position" => media["position"],
      "preview_image" => { **size, "src" => address(media) },
      "aspect_ratio" => media["aspect_ratio"], "height" => media["height"], "media_type" => "image",
      "src" => address(media), "width" => media["width"],
    }
  end

  # `2022-04-22 11:55:58 -0400` in Liquid is `2022-04-22T11:55:58-04:00` in JSON.
  def time(name)
    value = @product[name]
    return value if value.is_a?(Unknown)

    parts = value.to_s.match(/\A(\S+) (\S+) ([+-]\d\d)(\d\d)\z/)
    parts ? "#{parts[1]}T#{parts[2]}#{parts[3]}:#{parts[4]}" : unknown("this time as JSON: #{value}")
  end
end
