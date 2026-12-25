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

  # A property of a variable that every file has, such as `shop`, even if the theme has
  # assigned something else to the name. Never nil.
  def global(name, property)
    object = @context.static_environments.first.fetch(name) { unknown("#{name} isn't in the data") }
    value = object[property] unless object.nil?
    value.nil? ? unknown("#{name}.#{property}, which is nothing in the data") : value
  end

  # The start of the address of every file on Shopify's network. It uses "the domain that
  # serves the page": https://shopify.dev/docs/storefronts/themes/best-practices/performance/platform#shopify-cdn
  def cdn_address
    host = global("request", "host")
    host.is_a?(Unknown) ? host : "//#{host}/cdn/shop"
  end

  def language_of_page
    global("request", "locale")["iso_code"] || unknown("the language of the page")
  end

  # The theme's texts in each of these languages, by key. A region such as `fr-CA` also
  # takes texts from its language.
  def theme_texts(language)
    @context.registers[:translations].slice(language, language.split("-").first)
  end

  # The attributes of an HTML tag. One that can't be known has the marker as its value, so
  # the rest of the tag still shows.
  def html_attributes(attributes)
    texts = attributes.map do |name, value|
      if value.is_a?(String) || value.is_a?(Integer)
        " #{name}=\"#{CGI.escapeHTML(value.to_s)}\""
      elsif value.is_a?(Unknown)
        " #{name}=\"#{value.to_s.gsub("\"", "&quot;")}\""
      else
        " #{name}=\"#{unknown("the attribute #{name} with #{describe(value)}")}\""
      end
    end
    texts.join
  end

  def describe(value)
    case value
    when nil then "nothing"
    when true, false then value.to_s
    when ThemeObject then value.type_name
    else value.class.name.downcase
    end
  end
end
