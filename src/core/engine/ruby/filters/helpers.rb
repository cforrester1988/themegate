# What the filters in this folder share. Each file has one family, and each filter is a
# method: `{{ product.price | money }}` calls `money(price)`.
#
# A filter gives what Shopify's documentation says. Where that is silent, it gives
# `unknown(...)` with the reason, and never a guess. When the documentation names the kinds
# of values a filter takes, any other kind is an error, as it is on Shopify.

module FilterHelpers
  private

  def unknown(cause)
    @context.unknown(cause)
  end

  # The template prints the message in place of the value.
  def fail_with(message)
    raise Liquid::ArgumentError, message
  end

  # A variable that every file has, such as `shop`, even if the theme has assigned
  # something else to the name.
  def global(name)
    @context.static_environments.first.fetch(name) { unknown("#{name} isn't in the data") }
  end

  # The start of the address of every file on Shopify's network. It uses "the domain that
  # serves the page": https://shopify.dev/docs/storefronts/themes/best-practices/performance/platform#shopify-cdn
  def cdn_address
    host = global("request")["host"]
    host.is_a?(Unknown) ? host : "//#{host}/cdn/shop"
  end

  # The attributes of an HTML tag, or an unknown value when the documentation doesn't say
  # how one of the values is printed.
  def html_attributes(attributes)
    texts = attributes.map do |name, value|
      unless value.is_a?(String) || value.is_a?(Integer)
        next unknown("the attribute #{name} with #{describe(value)}")
      end

      " #{name}=\"#{CGI.escapeHTML(value.to_s)}\""
    end
    Unknown.in(texts) || texts.join
  end

  def describe(value)
    case value
    when nil then "nothing"
    when ThemeObject then value.type_name
    else value.class.name.downcase
    end
  end
end
