# The store's data as Liquid sees it: objects that know their type, such as `product`.
# gate has checked the data before and written it in the form that is read here.

class ThemeData
  # Which properties an object of one type has. `documented` are those in Shopify's list.
  # The list has gaps: the ones in `uncertain` may exist too, and with `is_open` any may.
  Type = Struct.new(:documented, :uncertain, :is_open)

  # Names that Shopify gives to every file.
  attr_reader :global_names

  def initialize(data)
    @types = data["types"].transform_values do |type|
      Type.new(type["documented"].to_set, type["uncertain"].to_set, type["is_open"])
    end
    @objects = data["objects"]
    @global_names = data["global_names"].to_set
    @globals = data["globals"]
    @made = {}
  end

  # What every file can read. `others` are the ones that only this render has.
  def globals(others)
    @globals.merge(others).transform_values { |value| read(value) }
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
    @made[id] ||= read(@objects[id]) if @objects.key?(id)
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
    elsif value.key?("$type")
      name = value["$type"]
      ThemeObject.new(name, @types.fetch(name), value, self)
    else
      value.transform_values { |inner| read(inner) }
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
    if @properties.key?(name)
      @read[name] = @data.read(@properties[name]) unless @read.key?(name)
      @read[name]
    elsif type_name == "link" && LinksInMenus::PROPERTIES.include?(name)
      LinksInMenus.read(name, self, RenderContext.running.path_of_page)
    elsif @type.documented.include?(name)
      RenderContext.running.unknown("#{type_name}.#{name} isn't in the data")
    elsif property?(name)
      RenderContext.running.unknown("Shopify's list doesn't say whether #{type_name}.#{name} exists")
    # With strict names it's a mistake, and names.rb reports it.
    elsif !RenderContext.running.registers[:names]
      RenderContext.running.unknown("Shopify's list doesn't have #{type_name}.#{name}")
    end
  end

  # Whether it exists, or may exist.
  def property?(name)
    @properties.key?(name) || @type.is_open ||
      @type.documented.include?(name) || @type.uncertain.include?(name)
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
    when "image" then self["src"].to_s
    when "country" then self["name"].to_s
    when "color_scheme" then self["id"].to_s
    when "url" then self["url"].to_s
    when "focal_point" then "#{self["x"]}% #{self["y"]}%"
    else RenderContext.running.unknown("what #{type_name} prints").to_s
    end
  end
  alias_method :inspect, :to_s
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
    case handle
    when "size", "first", "last" then public_send(handle)
    else
      # The real store can have it, so it isn't a mistake.
      @data.object("#{@kind}/#{handle}") || RenderContext.running.unknown("the data has no #{@kind} #{handle}")
    end
  end

  def each(&block)
    @data.all_of(@kind).each(&block)
  end

  # The gem's filters of these names ask for them.
  def size
    @data.all_of(@kind).size
  end

  def first
    @data.all_of(@kind).first
  end

  def last
    @data.all_of(@kind).last
  end

  def to_s
    RenderContext.running.unknown("what a list of every #{@kind} prints").to_s
  end
end
