# The store's data as Liquid sees it: objects that know their type, such as `product`.
# gate has checked the data before and written it in the form that is read here.

class ThemeData
  # Which properties an object of one type has. `documented` are those in Shopify's list.
  # The list has gaps: the ones in `uncertain` may exist too, and with `is_open` any may.
  Type = Struct.new(:documented, :uncertain, :is_open)

  # Names that Shopify gives to every file.
  attr_reader :global_names

  # `settings` are the theme's own, and `theme_blocks` has each file of the folder `blocks`
  # by its type, with the values that its schema gives.
  def initialize(data, settings, theme_blocks)
    @types = data["types"].transform_values do |type|
      Type.new(type["documented"].to_set, type["uncertain"].to_set, type["is_open"])
    end
    @objects = data["objects"]
    @stand_ins = data["stand_ins"]
    @global_names = data["global_names"].to_set
    @globals = data["globals"]
    @settings = Settings.new(settings, self)
    @theme_blocks = theme_blocks
    @made = {}
  end

  # What every file can read. `others` are the ones that only this render has.
  def globals(others)
    given = @globals.merge(others).transform_values { |value| read(value) }
    { "settings" => @settings }.merge(given)
  end

  # A theme block as it is before a merchant changes it, or nil for one that isn't there.
  def unchanged_block(type, name)
    @theme_blocks[type]&.merge("name" => name)
  end

  # Turns a value from gate's JSON into what Liquid works with.
  def read(value)
    case value
    when Array then value.map { |item| read(item) }
    when Hash then read_hash(value)
    else value
    end
  end

  # `id` has the kind and the handle, as in `product/linen-shirt`. The same object is
  # made only once, so that a theme can compare it with itself.
  def object(id)
    written = @objects[id] || @stand_ins[id]
    @made[id] ||= read(written) if written
  end

  # An object that a tag makes, such as `form`.
  def object_of(type_name, properties)
    # Without Shopify's list, nothing is known about the properties that are missing.
    type = @types.fetch(type_name) { Type.new(Set.new, Set.new, true) }
    ThemeObject.new(type_name, type, properties, self)
  end

  def all_of(kind)
    ids = @objects.keys.select { |id| id.start_with?("#{kind}/") }
    ids.map { |id| object(id) }
  end

  private

  def read_hash(value)
    if value.key?("$object")
      object(value["$object"])
    elsif value.key?("$all")
      ObjectsByHandle.new(value["$all"], self)
    elsif value.key?("$setting")
      read_setting(value["$setting"], value["value"])
    elsif value.key?("$rendered_apart")
      RenderedApart.new(value["$rendered_apart"], value["before"], value["after"])
    elsif value.key?("$unknown")
      UnknownInData.new(value["$unknown"])
    elsif value.key?("$type")
      name = value["$type"]
      ThemeObject.new(name, @types.fetch(name), value, self)
    else
      value.transform_values { |inner| read(inner) }
    end
  end

  # The values that only settings have, see setting_values.rb.
  def read_setting(kind, value)
    case kind
    when "nothing" then NothingChosen.new(value)
    when "empty_text" then EmptyText.new
    when "chosen" then ChosenObject.of(object(value))
    when "list" then ChosenList.new(read(value))
    when "address" then AddressInSetting.new(value["text"], read(value["properties"]))
    when "palette" then Palette.new(read(value))
    when "settings" then Settings.new(value, self)
    end
  end
end

# One object with its properties, such as a product or an image.
class ThemeObject < Liquid::Drop
  attr_reader :type_name

  def initialize(type_name, type, properties, data)
    super()
    @type_name = type_name
    @type = type
    @properties = properties
    @data = data
    @read = {}
  end

  def [](name)
    return name if name.is_a?(Unknown)
    return value_in_data(name) if @properties.key?(name)
    return LinksInMenus.read(name, self, RenderContext.running.path_of_page) if in_menu?(name)

    cause = cause_without_value(name)
    RenderContext.running.unknown(cause) if cause
  end

  # For as long as the block runs, this list has only these items, or is unknown
  # (paginate_tag.rb).
  def with_only(name, items)
    before = @read
    @read = before.merge(name => items)
    yield
  ensure
    @read = before
  end

  # `cart == empty`: https://shopify.dev/docs/api/liquid/objects/cart#cart-empty?
  # No other object has it in Shopify's list, and one that's there isn't empty.
  def empty?
    @type.documented.include?("empty?") && RenderContext.running.required(self, "empty?")
  end

  # Whether it exists, or may exist.
  def property?(name)
    @properties.key?(name) || @type.is_open ||
      @type.documented.include?(name) || @type.uncertain.include?(name)
  end

  def copy_as(kind_of_object)
    kind_of_object.new(type_name, @type, @properties, @data)
  end

  # https://shopify.dev/docs/api/liquid/objects/search#search-results-search-result-object_type
  def as_search_result
    ThemeObject.new(type_name, @type, @properties.merge("object_type" => type_name), @data)
  end

  # Two objects written out in the data are the same one when they have the same ID.
  def ==(other)
    equal?(other) || (other.is_a?(ThemeObject) && !id.nil? && [type_name, id] == [other.type_name, other.id])
  end

  def comparable_with?(other)
    equal?(other) || type_name != other.type_name || !(id.nil? || other.id.nil?)
  end

  def id
    @properties["id"]
  end

  # What `{{ image }}` prints, for the types where Shopify's documentation says it:
  # https://shopify.dev/docs/api/liquid/objects/image#image-referencing-the-image-object-directly
  # and the same section of the others.
  def to_s
    case type_name
    when "image" then required("src").to_s
    when "country" then required("name").to_s
    when "color_scheme" then required("id").to_s
    when "url" then required("url").to_s
    when "focal_point" then "#{required("x")}% #{required("y")}%"
    when "color" then hex_code
    # Shown by `{{ option.value }}` at objects/line_item#line_item-options_with_values
    when "product_option_value" then required("name").to_s
    else RenderContext.running.unknown("what #{type_name} prints").to_s
    end
  end
  alias_method :inspect, :to_s

  private

  def required(name)
    RenderContext.running.required(self, name)
  end

  def value_in_data(name)
    @read[name] = read_property(name) unless @read.key?(name)
    UnknownInData.known(@read[name])
  end

  def read_property(name)
    value = @data.read(@properties[name])
    is_result = type_name == "search" && name == "results"
    is_result ? value.map(&:as_search_result) : value
  end

  def in_menu?(name)
    type_name == "link" && LinksInMenus::PROPERTIES.include?(name)
  end

  # Why a property without a value in the data is unknown. nil for a misspelled name with
  # strict names: it's a mistake then, and names.rb reports it.
  def cause_without_value(name)
    if @type.documented.include?(name)
      "#{type_name}.#{name} isn't in the data"
    elsif property?(name)
      "Shopify's list doesn't say whether #{type_name}.#{name} exists"
    elsif !RenderContext.running.registers[:names]
      "Shopify's list doesn't have #{type_name}.#{name}"
    end
  end

  # The documentation has no color that is transparent.
  def hex_code
    parts = ["red", "green", "blue", "alpha"].map { |name| required(name) }
    found = Unknown.in(parts)
    return found.to_s if found
    return RenderContext.running.unknown("what a transparent color prints").to_s unless parts.pop == 1

    "##{parts.map { |part| part.to_s(16).rjust(2, "0") }.join}"
  end
end

# All objects of a kind, such as `collections`. A single one can be read by its handle.
class ObjectsByHandle < Liquid::Drop
  include Enumerable

  def initialize(kind, data)
    super()
    @kind = kind
    @data = data
  end

  def [](handle)
    return handle if handle.is_a?(Unknown)
    # `all_products[settings.product]`, from when such a setting was only the handle.
    return self[handle.to_s] if handle.is_a?(ChosenObject)
    return public_send(handle) if ["size", "first", "last"].include?(handle)
    unless handle.is_a?(String) && handle != ""
      return RenderContext.running.unknown("a #{@kind} without a handle")
    end

    # The real store can have it, so it isn't a mistake.
    @data.object("#{@kind}/#{handle}") || RenderContext.running.unknown("the data has no #{@kind} #{handle}")
  end

  def each(&block)
    all.each(&block)
  end

  # The gem's filters of these names ask for them.
  def size
    all.size
  end

  def first
    all.first
  end

  def last
    all.last
  end

  # As in ThemeObject. A list has no name for its items.
  def with_only(_name, items)
    @items = items
    yield
  ensure
    @items = nil
  end

  # The gem calls this when a file reads the name of the list.
  def to_liquid
    @items.is_a?(Unknown) ? @items : self
  end

  def to_s
    RenderContext.running.unknown("what a list of every #{@kind} prints").to_s
  end

  private

  def all
    @items || @data.all_of(@kind)
  end
end
