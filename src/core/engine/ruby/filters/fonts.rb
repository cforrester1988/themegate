# Shopify's fonts: the CSS that loads one, the address of its file, and its variants.

module FontFilters
  include FilterHelpers

  # Shopify makes the last part of a file's name from its content.
  FONT_VERSION = 1
  FILE_FORMATS = ["woff2", "woff"].freeze
  # https://developer.mozilla.org/en-US/docs/Web/CSS/@font-face/font-display
  FONT_DISPLAYS = ["auto", "block", "swap", "fallback", "optional"].freeze
  STYLES = ["normal", "italic", "oblique"].freeze
  WEIGHTS = { "normal" => 400, "bold" => 700 }.merge((1..9).to_h { |n| ["#{n}00", n * 100] }).freeze

  # https://shopify.dev/docs/api/liquid/filters/font_face
  def font_face(font, options = {})
    addresses = FILE_FORMATS.map { |format| font_address(font, format, "font_face") }
    return addresses.first if addresses.first.is_a?(Unknown)

    display = options["font_display"] if options.is_a?(Hash)
    unless options == {} || (FONT_DISPLAYS.include?(display) && options.size == 1)
      return unknown("font_face with other options than a known font_display")
    end

    <<~CSS.chomp
      @font-face {
        font-family: #{font["family"]};
        font-weight: #{font["weight"]};
        font-style: #{font["style"]};#{"\n  font-display: #{display};" if display}
        src: url("#{addresses[0]}") format("woff2"),
             url("#{addresses[1]}") format("woff");
      }
    CSS
  end

  # https://shopify.dev/docs/api/liquid/filters/font_url
  def font_url(font, format = "woff2")
    return unknown("font_url with another format than woff2 or woff") unless FILE_FORMATS.include?(format)

    font_address(font, format, "font_url")
  end

  # https://shopify.dev/docs/api/liquid/filters/font_modify
  # nil when the font has no such variant.
  def font_modify(font, property = nil, value = nil)
    return unknown("font_modify with #{describe(font)}") unless font?(font)

    style, weight = ["style", "weight"].map { |name| @context.required(font, name) }
    found = Unknown.in([style, weight])
    return found if found

    if property == "style" && STYLES.include?(value)
      style = value
    elsif property == "weight" && WEIGHTS.key?(value)
      weight = WEIGHTS[value]
    elsif property == "weight" && value.is_a?(String) && value.match?(/\A[+-][1-9]00\z/)
      weight += value.to_i
    else
      # `lighter` and `bolder` too: their rules look for the nearest weight that is there,
      # and no example shows which one that is.
      given = [property, value].map { |one| one.is_a?(String) ? one : describe(one) }
      return unknown("font_modify with #{given.join(": ")}")
    end
    variant(font, style, weight)
  end

  private

  def font?(value)
    value.is_a?(ThemeObject) && value.type_name == "font"
  end

  def variant(font, style, weight)
    return font if font["style"] == style && font["weight"] == weight

    variants = @context.required(font, "variants")
    return variants if variants.is_a?(Unknown)

    values = variants.map { |one| [@context.required(one, "style"), @context.required(one, "weight")] }
    found = Unknown.in(values)
    return found if found

    place = values.index([style, weight])
    variants[place] if place
  end

  # The example has `/cdn/fonts/assistant/assistant_n4.9120912a469cad1cc292572851508ca49d12e768.woff2`.
  # The end of the name is the font's handle: https://shopify.dev/docs/storefronts/themes/architecture/settings/fonts
  def font_address(font, format, filter)
    return unknown("#{filter} with #{describe(font)}") unless font?(font)

    host = global("request", "host")
    properties = ["system?", "family", "style", "weight"].map { |name| @context.required(font, name) }
    found = Unknown.in([host, *properties])
    return found if found

    is_system, family, style, weight = properties
    return unknown("#{filter} with a font of the system") if is_system
    # How the name of the folder and the file are made from more than one word isn't shown.
    return unknown("the file of the font #{family}") unless family.match?(/\A[A-Z][a-z]+\z/)
    # No page shows the address of an oblique one.
    unless ["normal", "italic"].include?(style) && WEIGHTS.value?(weight)
      return unknown("the file of a font with the style #{style} and the weight #{weight}")
    end

    name = family.downcase
    "//#{host}/cdn/fonts/#{name}/#{name}_#{style[0]}#{weight / 100}.#{FONT_VERSION}.#{format}"
  end
end
