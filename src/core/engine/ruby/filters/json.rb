# Values as JSON, for scripts and structured data.

module JsonFilters
  include FilterHelpers

  # https://shopify.dev/docs/api/liquid/filters/json
  def json(value)
    plain = plain_value(value)
    found = Unknown.in(plain)
    return found if found

    # Shopify writes `/` as `\/`, as in this mode of Ruby's own library, and `&` as in the
    # shop's name here: https://shopify.dev/docs/api/liquid/tags/section
    JSON.generate(plain, script_safe: true).gsub("&") { "\\u0026" }
  end

  private

  # Without Liquid's objects. The result has an unknown value in it when the documentation
  # doesn't say how something is written.
  def plain_value(value)
    case value
    when nil, true, false, Integer, Float, Unknown then value
    when EmptyText then unknown("a text setting without a value as JSON")
    when String then plain_text(value)
    when Array then value.map { |item| plain_value(item) }
    when Hash then value.transform_values { |item| plain_value(item) }
    when ThemeObject
      return unknown("#{value.type_name} as JSON") unless value.type_name == "product"

      plain_value(ProductForJson.new(@context, value, cdn_address).properties)
    else unknown("#{describe(value)} as JSON")
    end
  end

  # JSON can write `<` and letters like `é` in two ways, and the examples have none.
  def plain_text(text)
    return unknown("json with < or >") if text.match?(/[<>]/)

    text.ascii_only? ? text.to_s : unknown("json with letters like é")
  end
end
