# The HTML for a metafield, depending on its type.
# https://shopify.dev/docs/api/liquid/filters/metafield_tag

module MetafieldFilters
  include FilterHelpers

  # The type of the object that a metafield refers to.
  REFERENCES = {
    "collection_reference" => "collection", "page_reference" => "page",
    "product_reference" => "product", "variant_reference" => "variant",
  }.freeze
  TEXTS = ["single_line_text_field", "multi_line_text_field"].freeze
  MEASUREMENTS = ["dimension", "volume", "weight"].freeze
  LIST = "list.single_line_text_field"

  # These types stay unknown, although the page has them:
  # - `file_reference`, because the page contradicts itself about the attributes.
  # - `rich_text_field`, `json`, and those with metaobjects, because the data can't hold them.
  # - `money`, because Shopify's list has no property with the amount.
  # - `date_time`, because it's in the customer's time zone.
  def metafield_tag(metafield, options = {})
    unless metafield.is_a?(ThemeObject) && metafield.type_name == "metafield"
      return unknown("metafield_tag with #{describe(metafield)}")
    end

    type, value = ["type", "value"].map { |name| @context.required(metafield, name) }
    found = Unknown.in([type, value])
    return found if found
    return list_of_texts(value, options) if type == LIST
    return unknown("metafield_tag with options for the type #{type}") unless options == {}

    case type
    when *TEXTS, "boolean", "color", "number_integer", "number_decimal", "rating"
      element("span", type, simple_text(type, value))
    when *MEASUREMENTS then measurement(type, value)
    when *REFERENCES.keys then link_to_object(type, value)
    when "url" then link(type, value, value.to_s.delete_prefix("https://"))
    when "date" then date_element(value)
    else unknown("metafield_tag with the type #{type}")
    end
  end

  private

  # `type` is the end of the class. That of the page's table differs for two types from the
  # one that its example prints.
  def element(name, type, content, attributes = {})
    return content if content.is_a?(Unknown)

    "<#{name}#{html_attributes({ **attributes, "class" => "metafield-#{type}" })}>#{content}</#{name}>"
  end

  def simple_text(type, value)
    case type
    when "single_line_text_field" then plain_html(value)
    when "multi_line_text_field"
      text = plain_html(value)
      text.is_a?(Unknown) ? text : text.gsub("\n", "<br />\n")
    when "boolean" then [true, false].include?(value) ? value.to_s : wrong_value(type, value)
    when "number_integer" then value.is_a?(Integer) ? value.to_s : wrong_value(type, value)
    when "number_decimal" then decimal(type, value)
    when "color" then object?(value, "color") ? value.to_s : wrong_value(type, value)
    when "rating"
      return wrong_value(type, value) unless object?(value, "rating")

      rating = @context.required(value, "rating")
      rating.is_a?(Unknown) ? rating : decimal(type, rating)
    end
  end

  def object?(value, type_name)
    value.is_a?(ThemeObject) && value.type_name == type_name
  end

  def wrong_value(type, value)
    unknown("metafield_tag with the type #{type} and #{describe(value)}")
  end

  # The examples have none of the characters that may be escaped.
  def plain_html(text)
    return unknown("metafield_tag with #{describe(text)} for a text") unless text.is_a?(String)

    text.match?(/[<>&"'\r]/) ? unknown("metafield_tag with special characters") : text
  end

  # The examples have 8.4 and 4.5. A whole number could be printed as `4` or as `4.0`.
  def decimal(type, value)
    return wrong_value(type, value) unless value.is_a?(Float)
    return unknown("metafield_tag with a whole number for #{type}") if value % 1 == 0

    exact_number(value)
  end

  # Ruby keeps about 15 digits of a decimal, and writes very small ones as `1.0e-05`. Shopify
  # allows 9 places: https://shopify.dev/docs/apps/build/metafields/list-of-data-types
  def exact_number(value)
    text = value.to_s
    is_exact = text.match?(/\A-?\d+(\.\d{1,9})?\z/) && text.count("0-9") <= 15
    is_exact ? text : unknown("metafield_tag with a number of this size")
  end

  def measurement(type, value)
    return wrong_value(type, value) unless object?(value, "measurement")

    number, unit = ["value", "unit"].map { |name| @context.required(value, name) }
    found = Unknown.in([number, unit])
    return found if found
    # "Formatted to have a precision of two" could be rounded or cut off.
    return unknown("how metafield_tag rounds a #{type}") if number.round(2) != number

    # The page has 500 for 500.0.
    number = exact_number(number % 1 == 0 ? number.to_i : number)
    return number if number.is_a?(Unknown)

    parts = element("span", "#{type}_value", "#{number} ") + element("span", "#{type}_unit", unit)
    element("span", type, parts)
  end

  def link_to_object(type, value)
    return wrong_value(type, value) unless object?(value, REFERENCES[type])

    url, title = ["url", "title"].map { |name| @context.required(value, name) }
    Unknown.in([url, title]) || link(type, url, title)
  end

  def link(type, address, text)
    # A link that doesn't start like the example's can be printed in another way.
    return unknown("metafield_tag with this address") unless address.to_s.start_with?("/", "https://")

    element("a", type, plain_html(text), { "href" => address })
  end

  def date_element(value)
    is_date = value.is_a?(String) && value.match?(/\A\d{4}-\d\d-\d\d\z/)
    date = Liquid::Utils.to_date(value) if is_date
    # Ruby reads February 30 as a day in March.
    return unknown("metafield_tag with this date") if date.nil? || date.strftime("%Y-%m-%d") != value

    # "Value is localized to the customer", and the example is in English.
    language = language_of_page
    return language if language.is_a?(Unknown)
    return unknown("a date in #{language}") unless language == "en"

    element("time", "date", date.strftime("%B %-d, %Y"), { "datetime" => value })
  end

  def list_of_texts(values, options)
    unless [{}, { "list_format" => "unordered" }, { "list_format" => "ordered" }].include?(options)
      return unknown("metafield_tag with other options than a known list_format")
    end
    return wrong_value(LIST, values) unless values.is_a?(Array)

    items = values.map { |value| element("li", "single_line_text_field", plain_html(value)) }
    found = Unknown.in(items)
    name = options["list_format"] == "ordered" ? "ol" : "ul"
    found || element(name, "single_line_text_field-array", items.join)
  end
end
