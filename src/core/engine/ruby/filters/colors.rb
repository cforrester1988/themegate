# Colors: how bright they are, how well two can be told apart, and changed ones.

# What `color_brightness` gives for white, black and every gray: a whole number. A theme can
# compare it, but how it's printed isn't known. The page of `color_contrast` shows `3.0`, and
# that of `brightness_difference` shows `134`.
class WholeBrightness < Numeric
  include PartlyKnown

  attr_reader :number

  def initialize(number)
    super()
    @number = number
  end

  def cause
    "a whole number from color_brightness, outside of a comparison"
  end

  def known_comparison?(operator, other)
    operator != "contains" && other.is_a?(Numeric)
  end

  # Ruby makes `==`, `<` and the like from this, and asks `coerce` when the other number is
  # on the left, as in `128 < brightness`.
  def <=>(other)
    number <=> (other.is_a?(WholeBrightness) ? other.number : other)
  end

  def coerce(other)
    [other, number]
  end
end

# What `color_lighten` and `color_darken` give. The documentation calls it a text, but Dawn
# reads `.red` from it, so it's a color. What else a theme can do with it isn't known.
# https://github.com/Shopify/dawn/blob/ff017e5e8e628baecea4dd43fc94b6c1116fee3e/layout/theme.liquid#L107
class ChangedColor
  include PartlyKnown

  def initialize(red, green, blue)
    # As the page of the `color` object describes the alpha, "between 0.0 and 1.0".
    @properties = { "red" => red, "green" => green, "blue" => blue, "alpha" => 1.0 }
  end

  def cause
    "a color from color_lighten or color_darken, used as something else"
  end

  def known_in_filter?(filter)
    filter.start_with?("color_")
  end

  def [](name)
    @properties.fetch(name) { to_unknown }
  end

  def to_s
    ColorFilters.hex(@properties.values_at("red", "green", "blue"))
  end
end

# What `color_modify` gives. The documentation calls it a text. As Dawn reads `.red` from the
# result of `color_lighten`, whether this one has it too isn't known.
class ModifiedColor < String
  # All that a color has: https://shopify.dev/docs/api/liquid/objects/color
  PROPERTIES = [
    "alpha", "blue", "chroma", "color_space", "green", "hue", "lightness", "oklch", "oklcha", "red",
    "rgb", "rgba", "saturation",
  ].freeze

  def key?(name)
    PROPERTIES.include?(name)
  end

  def [](*places)
    return super unless key?(places.first)

    RenderContext.running.unknown("#{places.first} of a color from color_modify")
  end
end

module ColorFilters
  include FilterHelpers

  # Red, green and blue from 0 to 255, and the alpha from 0 to 1. `is_hex` is true for a
  # color that Shopify prints like `#ea5ab9`. In which format the others come back after a
  # change isn't documented.
  Color = Struct.new(:red, :green, :blue, :alpha, :is_hex) do
    def parts
      [red, green, blue]
    end
  end

  # `rgb(234, 90, 185)`, or `rgba(234, 90, 185, 0.85)`
  RGB = /\Argb\((\d+), ?(\d+), ?(\d+)\)\z/
  RGBA = /\Argba\((\d+), ?(\d+), ?(\d+), ?(\d*\.?\d+)\)\z/

  def self.hex(parts)
    "##{parts.map { |part| part.to_s(16).rjust(2, "0") }.join}"
  end

  # https://shopify.dev/docs/api/liquid/filters/color_brightness
  # The page names the formula: https://www.w3.org/WAI/ER/WD-AERT/#color-contrast
  def color_brightness(input)
    color = opaque_color(input, "color_brightness")
    return color if color.is_a?(Unknown)

    thousandths = color.red * 299 + color.green * 587 + color.blue * 114
    # The example has 143.89 for 143.886.
    return unknown("how color_brightness rounds a 5") if thousandths % 10 == 5

    brightness = Rational(thousandths, 1000).round(2)
    brightness % 1 == 0 ? WholeBrightness.new(brightness.to_i) : brightness.to_f
  end

  # https://shopify.dev/docs/api/liquid/filters/color_contrast
  # "Contrast ratio" is defined in WCAG 2.0: https://www.w3.org/TR/WCAG20/#contrast-ratiodef
  def color_contrast(input, other = nil)
    colors = [input, other].map { |one| opaque_color(one, "color_contrast") }
    found = Unknown.in(colors)
    return found if found

    darker, lighter = colors.map { |color| luminance(color) }.sort
    # Without the small errors of Ruby's decimals.
    ratio = ((lighter + 0.05) / (darker + 0.05)).round(6)
    # The example has 3.0 for 3.008, which could be rounded or cut off.
    return unknown("how color_contrast is rounded") if ratio.round(1) != ratio.floor(1)

    ratio.round(1)
  end

  # https://shopify.dev/docs/api/liquid/filters/color_to_hex
  def color_to_hex(input)
    color = read_color(input, "color_to_hex")
    color.is_a?(Unknown) ? color : ColorFilters.hex(color.parts)
  end

  # https://shopify.dev/docs/api/liquid/filters/color_modify
  def color_modify(input, component = nil, value = nil)
    color = read_color(input, "color_modify")
    return color if color.is_a?(Unknown)

    case component
    when "red", "green", "blue"
      return unknown("color_modify with #{component}: #{describe(value)}") unless part?(value)
      return unknown("the format that color_modify gives this color") unless color.is_hex

      color[component] = value
      ModifiedColor.new(ColorFilters.hex(color.parts))
    when "alpha"
      # Whether a whole number is printed as `1` or `1.0`, and what happens to more than two
      # places, isn't said.
      is_known = value.is_a?(Float) && value > 0 && value < 1 && value.round(2) == value
      return unknown("color_modify with an alpha of #{describe_number(value)}") unless is_known

      ModifiedColor.new("rgba(#{color.parts.join(", ")}, #{value})")
    else
      unknown("color_modify with #{component.is_a?(String) ? component : describe(component)}")
    end
  end

  # https://shopify.dev/docs/api/liquid/filters/color_lighten
  def color_lighten(input, percentage = nil)
    with_lightness(input, percentage, 1, "color_lighten")
  end

  # https://shopify.dev/docs/api/liquid/filters/color_darken
  def color_darken(input, percentage = nil)
    with_lightness(input, percentage, -1, "color_darken")
  end

  private

  # Changes the lightness of HSL, and keeps hue and saturation. Both pages only show an
  # example. This gives the result of both, which it doesn't with rounded steps between:
  # https://www.w3.org/TR/css-color-4/#hsl-to-rgb
  def with_lightness(input, percentage, direction, filter)
    color = opaque_color(input, filter)
    return color if color.is_a?(Unknown)
    return unknown("the format that #{filter} gives this color") unless color.is_hex

    is_number = percentage.is_a?(Integer) || percentage.is_a?(Float)
    unless is_number && percentage.between?(0, 100)
      return unknown("#{filter} with #{describe_number(percentage)}")
    end

    # Exact fractions, because a text like "0.1" isn't exact as a Float.
    parts = color.parts.map { |part| Rational(part, 255) }
    lightness = parts.minmax.sum / 2
    changed = lightness + direction * Rational(percentage.to_s) / 100
    return unknown("#{filter} beyond white or black") unless changed.between?(0, 1)

    # Red, green and blue lie around the lightness. The saturation says how far away they are,
    # as a share of the most that this lightness allows. So when the most gets smaller by a
    # third, their distances do too. In white and black there is none.
    most = most_distance(lightness)
    scale = most == 0 ? 0 : most_distance(changed) / most
    exact = parts.map { |part| (changed + (part - lightness) * scale) * 255 }
    return unknown("how #{filter} rounds a half") if exact.any? { |part| part % 1 == Rational(1, 2) }

    ChangedColor.new(*exact.map(&:round))
  end

  # A part can't be below 0 or above 1, so near white and black there's little room.
  def most_distance(lightness)
    [lightness, 1 - lightness].min
  end

  def luminance(color)
    red, green, blue = color.parts.map do |part|
      share = part / 255.0
      share <= 0.03928 ? share / 12.92 : ((share + 0.055) / 1.055)**2.4
    end
    0.2126 * red + 0.7152 * green + 0.0722 * blue
  end

  def part?(value)
    value.is_a?(Integer) && value.between?(0, 255)
  end

  def describe_number(value)
    value.is_a?(Numeric) ? value.to_s : describe(value)
  end

  # The pages don't say what the alpha does to a brightness or a contrast.
  def opaque_color(input, filter)
    color = read_color(input, filter)
    return color if color.is_a?(Unknown) || color.alpha == 1

    unknown("#{filter} with a transparent color")
  end

  # A `Color` from a color object, or from a text in one of the formats that the pages show.
  def read_color(input, filter)
    input = input.to_s if input.is_a?(ChangedColor)
    is_color = input.is_a?(ThemeObject) && input.type_name == "color"
    return unknown("#{filter} with #{describe(input)}") unless is_color || input.is_a?(String)

    color = is_color ? color_from_object(input) : color_from_text(input)
    return color if color.is_a?(Unknown)

    is_valid = color && color.parts.all? { |part| part?(part) } && color.alpha.between?(0, 1)
    is_valid ? color : unknown("#{filter} with a value that isn't a color")
  end

  def color_from_object(object)
    values = ["red", "green", "blue", "alpha"].map { |name| @context.required(object, name) }
    Unknown.in(values) || Color.new(*values, values.last == 1)
  end

  # nil for any other text.
  def color_from_text(text)
    case text
    when /\A#(\h)(\h)(\h)\z/ then Color.new(*$~.captures.map { |digit| (digit * 2).hex }, 1, true)
    when /\A#(\h\h)(\h\h)(\h\h)\z/ then Color.new(*$~.captures.map(&:hex), 1, true)
    # Two more digits for the alpha: "#00000000" is one of the values that a setting can have.
    # https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings#color
    when /\A#(\h\h)(\h\h)(\h\h)(\h\h)\z/
      *parts, alpha = $~.captures.map(&:hex)
      Color.new(*parts, alpha / 255.0, false)
    when RGB then Color.new(*$~.captures.map(&:to_i), 1, false)
    when RGBA then Color.new(*$~.captures.first(3).map(&:to_i), $4.to_f, false)
    end
  end
end
