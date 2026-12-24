# Values that only settings have.
# https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings
#
# Three classes stand for something that isn't there, or isn't known:
# - Unknown (unknown.rb): gate can't tell the value, and this place has been counted.
# - UnknownInData: the same, but in the data, where no file has read it yet. Reading it gives
#   an Unknown. So a value that no file uses isn't counted.
# - NothingChosen: gate knows that a setting is empty, and what that prints. Only a few uses
#   of it are unknown.

# A setting that picks a product, a menu, a color or the like, when nothing is picked. The
# page above says that it's `blank`, but not how it does as a condition of its own.
class NothingChosen
  include PartlyKnown

  # These ask for more than a property.
  ABOUT_LISTS = ["count", "first", "last", "size"].freeze

  # `kind` is the setting's type, such as `product`.
  def initialize(kind)
    @kind = kind
  end

  def cause
    "what a #{@kind} setting without a value is, outside of a comparison with blank"
  end

  # There is nothing to go through, whatever Shopify has in its place.
  def known_in_loop?
    true
  end

  def known_in_filter?(filter)
    filter == "default"
  end

  # The gem asks this for `== blank`, `== empty` and the filter `default`.
  def empty?
    true
  end

  def each; end

  def count
    0
  end

  def [](property)
    ABOUT_LISTS.include?(property) ? to_unknown : nil
  end

  def to_s
    ""
  end
end

# A text setting where nothing has been entered. Shopify gives "an `empty` object", which
# prints nothing and is `blank`, `empty` and true, all like an empty text. Only whether it
# equals `''` isn't said, see `answer_for_empty_text` in unknown_in_tags.rb.
class EmptyText < String
end

# An object that a setting has picked. "Outputting the setting directly will return the
# object's handle", also for a loop over a setting with several of them.
class ChosenObject < ThemeObject
  KINDS = ["article", "blog", "collection", "page", "product"].freeze

  # Any other object, such as an image, prints the same as everywhere.
  def self.of(object)
    KINDS.include?(object.type_name) ? object.copy_as(self) : object
  end

  def to_s
    required("handle").to_s
  end
  alias_method :inspect, :to_s
end

# "You can also append `.count` to the setting key to return the number".
class ChosenList < Array
  def key?(property)
    property == "count"
  end

  def [](*places)
    places == ["count"] ? size : super
  end
end

# The address in a `url` or `video_url` setting. It's a text that has properties as well.
class AddressInSetting < String
  def initialize(text, properties)
    super(text)
    @properties = properties
  end

  def key?(property)
    @properties.key?(property)
  end

  def [](*places)
    return super unless key?(places.first)

    UnknownInData.known(@properties[places.first])
  end
end

# The colors of a `color_palette`. A loop goes through the colors without their names.
class Palette
  include PartlyKnown

  def initialize(colors)
    @colors = colors
  end

  def cause
    "what a color palette is, outside of a loop"
  end

  def known_in_loop?
    true
  end

  def key?(name)
    @colors.key?(name)
  end

  def [](name)
    UnknownInData.known(@colors[name])
  end

  def each(&block)
    @colors.values.each(&block)
  end
end

# In place of a value that gate knows to be missing in its data. It becomes an unknown value
# when a file reads it, because only then there's a place to note.
UnknownInData = Struct.new(:cause) do
  # Gives any other value back as it is.
  def self.known(value)
    value.is_a?(self) ? RenderContext.running.unknown(value.cause) : value
  end

  def to_liquid
    self
  end
end
