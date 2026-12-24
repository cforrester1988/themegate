# The address of a picture, and the `<img>` tag for it.

# What `image_url` gives. It's a text, and remembers what `image_tag` has to know.
class ImageAddress < String
  # The size of the picture behind the address, and its description. `query` has the
  # parameters of the address.
  attr_reader :image, :alt, :query

  def initialize(path, query, image, alt)
    @path = path
    @query = query
    @image = image
    @alt = alt
    super("#{path}?#{query.sort.map { |name, value| "#{name}=#{value}" }.join("&")}")
  end

  # The same picture in another width, for `srcset`.
  def in_width(width)
    ImageAddress.new(@path, @query.merge("width" => width), @image, @alt)
  end
end

module ImageFilters
  include FilterHelpers

  # Shopify makes it from the time of the upload.
  IMAGE_VERSION = 1
  MOST_PIXELS = 5760
  CROPS = ["top", "center", "bottom", "left", "right", "region"].freeze
  REGION = ["crop_left", "crop_top", "crop_width", "crop_height"].freeze
  SIZES = ["width", "height", *REGION].freeze

  # The property with the picture, for each type of object that the documentation names.
  # It names `country` too, but doesn't show the address of a flag.
  PICTURES = {
    "article" => "image", "collection" => "image", "line_item" => "image",
    "product" => "featured_image", "variant" => "image",
  }.freeze

  # https://shopify.dev/docs/api/liquid/filters/image_url
  def image_url(input, options = {})
    image = picture_of(input)
    return image if image.is_a?(Unknown)

    unless options["width"] || options["height"] || options["crop"] == "region"
      # The page says that this is an error, but Shopify's own themes do it on every page.
      return unknown("image_url without a width or a height")
    end
    problem = options.filter_map { |name, value| unknown_option(name, value, image) }.first
    return problem if problem

    address = cdn_address
    path = image["src"]
    alt = alt_of(input, image)
    found = Unknown.in([address, path, alt])
    return found if found

    ImageAddress.new("#{address}/#{path}", options.merge("v" => IMAGE_VERSION), image, alt)
  end

  # https://shopify.dev/docs/api/liquid/filters/image_tag
  def image_tag(address, options = {})
    fail_with("image_tag needs the address from image_url, not #{describe(address)}") unless address.is_a?(String)
    return unknown("image_tag with an address that isn't from image_url") unless address.is_a?(ImageAddress)

    # Each part gives an unknown value when it can't be known, and then the whole tag is one.
    attributes = {
      "src" => address,
      "alt" => options.fetch("alt", address.alt),
      "srcset" => srcset(address, options),
      **dimensions(address, options),
      **focal_point(address.image, options),
      **options.slice("sizes"),
      # Printed before `class`, also when the theme gives it after that.
      **loading(options),
      **options.except("alt", "srcset", "widths", "width", "height", "preload", "sizes", "loading"),
    }
    found = Unknown.in(attributes)
    return found if found

    # These can be set to nil, and are left out then.
    attributes = attributes.reject { |name, value| value.nil? && ["srcset", "width", "height"].include?(name) }
    text = html_attributes(attributes)
    text.is_a?(Unknown) ? text : "<img#{text}>"
  end

  private

  def picture_of(input)
    return unknown("image_url with a text") if input.is_a?(String)
    return unknown("the address of a country's flag") if input.is_a?(ThemeObject) && input.type_name == "country"
    return input if input.is_a?(ThemeObject) && input.type_name == "image"

    property = PICTURES[input.type_name] if input.is_a?(ThemeObject)
    fail_with("image_url needs an image, not #{describe(input)}") if property.nil?
    input[property] || unknown("image_url with #{input.type_name} without a picture")
  end

  # An unknown value when the documentation doesn't say what the option does, else nil.
  def unknown_option(name, value, image)
    is_known =
      case name
      when *SIZES then value.is_a?(Integer) && value.between?(name.start_with?("crop") ? 0 : 1, MOST_PIXELS)
      when "crop" then CROPS.include?(value)
      when "format" then ["jpg", "pjpg"].include?(value)
      when "pad_color" then value.is_a?(String) && value.match?(/\A(\h{3}|\h{6})\z/)
      when "quality" then value.is_a?(Integer) && value.between?(10, 90)
      end
    return unknown("image_url with #{name}: #{value.is_a?(String) ? value : describe(value)}") unless is_known
    return unless ["width", "height"].include?(name)

    # A picture is never made larger, but whether the address then has another number isn't
    # said.
    available = image[name]
    return available if available.is_a?(Unknown)

    unknown("image_url with a #{name} larger than the picture") if value > available
  end

  # "The media alt text, or the resource title".
  def alt_of(input, image)
    alt = image["alt"]
    return alt unless alt.nil? || alt == ""

    input.type_name == "image" ? "" : input["title"]
  end

  # `width` and `height`. When the theme gives one of them, the other isn't added.
  def dimensions(address, options)
    return options.slice("width", "height") if options.key?("width") || options.key?("height")

    width, height = address.query.values_at("width", "height")
    return { "size" => unknown("the size of a part of a picture") } if address.query["crop"] == "region"
    return { "width" => width, "height" => height } if width && height

    full_width, full_height = address.image["width"], address.image["height"]
    found = Unknown.in([full_width, full_height])
    return { "size" => found } if found

    ratio = Rational(full_width, full_height)
    { "width" => width || whole(height * ratio), "height" => height || whole(width / ratio) }
  end

  # The examples have 133 for 133.33, which could be cut off or rounded.
  def whole(number)
    number.round == number.floor ? number.floor : unknown("how the size of a picture is rounded")
  end

  def srcset(address, options)
    return options["srcset"] if options.key?("srcset")

    width = address.query["width"]
    return unknown("the srcset of a picture without a width") if width.nil?
    return unknown("the srcset of a picture with a height") if address.query["height"]

    widths = options.key?("widths") ? given_widths(options["widths"], width) : default_widths(width, options["width"])
    return widths if widths.is_a?(Unknown)

    widths.map { |one| "#{address.in_width(one)} #{one}w" }.join(", ")
  end

  def given_widths(text, most)
    widths = text.to_s.split(",").map(&:strip)
    return unknown("image_tag with these widths: #{text}") unless !widths.empty? && widths.all?(/\A[1-9]\d*\z/)

    widths = widths.map(&:to_i)
    widths.max > most ? unknown("image_tag with widths above that of image_url") : widths
  end

  # The documentation calls Shopify's own widths "a smart set". Its examples show only the
  # first one, 352, and that a picture below it has its own width.
  def default_widths(width, attribute)
    return unknown("the widths that Shopify chooses for a srcset") if width > 400
    return width < 352 ? [width] : [352] if attribute.nil?
    return [attribute, 352] if width >= 352 && attribute.is_a?(Integer) && attribute < 352

    unknown("the widths that Shopify chooses for a srcset")
  end

  # Shopify gives 50% for both when nobody has set a focal point, and adds no style then.
  def focal_point(image, options)
    presentation = image["presentation"]
    point = presentation && presentation["focal_point"]
    return { "style" => point } if point.is_a?(Unknown)
    return {} if point.nil? || [point["x"], point["y"]] == [50, 50]
    return { "style" => unknown("image_tag with a style and a focal point") } if options.key?("style")

    { "style" => "object-position:#{point["x"]}% #{point["y"]}%;" }
  end

  # Without either option Shopify adds `loading="lazy"` "for images in sections further
  # down the page", and doesn't say how far down.
  def loading(options)
    return options.slice("loading") if options.key?("loading") || options.key?("preload")
    return {} if @context.find_variable("section").nil?

    { "loading" => unknown("whether image_tag adds loading=lazy") }
  end
end
