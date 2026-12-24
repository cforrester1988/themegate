# Values as JSON, for scripts and structured data.

module JsonFilters
  include FilterHelpers

  # https://shopify.dev/docs/api/liquid/filters/json
  def json(value)
    plain = plain_value(value)
    found = Unknown.in(plain)
    # Shopify writes `/` as `\/`, as in this mode of Ruby's own library.
    found || JSON.generate(plain, script_safe: true)
  end

  private

  # Without Liquid's objects. The result has an unknown value in it when the documentation
  # doesn't say how something is written.
  def plain_value(value)
    case value
    when nil, true, false, Integer, Float, Unknown then value
    when String then plain_text(value)
    when Array then value.map { |item| plain_value(item) }
    when Hash then value.transform_values { |item| plain_value(item) }
    when ThemeObject
      return unknown("#{value.type_name} as JSON") unless value.type_name == "product"

      plain_value(ProductForJson.new(@context, value, cdn_address).properties)
    else unknown("#{describe(value)} as JSON")
    end
  end

  # The examples have no `<`, `&` or letters like `é`, which JSON can write in two ways.
  def plain_text(text)
    text.match?(/\A[\n\t -~&&[^<>&]]*\z/) ? text.to_s : unknown("json with characters like <, & or é")
  end
end
