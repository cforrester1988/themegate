# The address of a picture, and the `<img>` tag for it.

# What `image_url` gives. It's a text, and remembers what `image_tag` has to know.
class ImageAddress < String
  # `query` has the parameters of the address, `image` the size of the whole picture, and
  # `resource` is what the theme gave to `image_url`, such as a product.
  attr_reader :query, :image, :resource

  def initialize(path, query, image, resource)
    @path = path
    @query = query
    @image = image
    @resource = resource
    super("#{path}?#{query.sort.map { |name, value| "#{name}=#{value}" }.join("&")}")
  end

  # The same picture in another width, for `srcset`.
  def in_width(width)
    ImageAddress.new(@path, @query.merge("width" => width), @image, @resource)
  end
end

# Shopify prints "invalid url input". The class is there for `handle_error` in
# render_context.rb: in an `assign`, a missing picture is no mistake.
class NothingAsPicture < Liquid::ArgumentError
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
  PICTURES = {
    "article" => "image", "collection" => "image", "line_item" => "image",
    "product" => "featured_image", "variant" => "image",
  }.freeze

  MEDIA = ["external_video", "generic_media", "media", "model", "video"].freeze

  # No page says what comes without a picture. Users have seen the error for these three:
  # https://github.com/0xtlt/local-storefront/issues/124
  # https://github.com/Shopify/liquid/issues/1697
  KNOWN_TO_FAIL = ["line_item", "product", "variant"].freeze

  # "All country's flags are SVGs, normalized to an aspect ratio of 4:3":
  # https://shopify.dev/docs/api/liquid/objects/country#country-rendering-a-flag-image
  FLAG = { "width" => 4, "height" => 3 }.freeze

  # https://shopify.dev/docs/api/liquid/filters/image_url
  def image_url(input, options = {})
    return unknown("image_url with the option #{describe(options)}") unless options.is_a?(Hash)

    # The page says that the width or the height is required. But Dawn and Horizon leave out
    # both for `og:image` on every page, and Dawn gives such an address the width of the whole
    # picture in a `srcset`.
    has_size = options["width"] || options["height"] || options["crop"] == "region"
    return unknown("image_url with a crop, but without a size") if options["crop"] && !has_size
    return flag_url(input, options) if input.is_a?(ThemeObject) && input.type_name == "country"

    image = picture_of(input)
    return image if image.is_a?(Unknown)

    problem = options.filter_map { |name, value| unknown_option(name, value, image) }.first
    return problem if problem

    address = cdn_address
    path = @context.required(image, "src")
    found = Unknown.in([address, path])
    return found if found

    ImageAddress.new("#{address}/#{path}", options.merge("v" => IMAGE_VERSION), image, input)
  end

  # https://shopify.dev/docs/api/liquid/filters/image_tag
  def image_tag(address, options = {})
    fail_with("image_tag needs the address from image_url, not #{describe(address)}") unless address.is_a?(String)
    return unknown("image_tag with an address that isn't from image_url") unless address.is_a?(ImageAddress)
    return unknown("image_tag with the option #{describe(options)}") unless options.is_a?(Hash)

    # In the order of the examples. `loading` is before `class`, also when the theme gives
    # it after that.
    attributes = {
      "src" => address,
      "alt" => options.key?("alt") ? options["alt"] : alt_of(address.resource, address.image),
      "srcset" => srcset(address, options),
      **dimensions(address, options),
      **focal_point(address.image, options),
      **options.slice("sizes"),
      **loading(options),
      **options.except("alt", "srcset", "widths", "width", "height", "preload", "sizes", "loading"),
    }
    # These can be set to nil, and are left out then.
    attributes = attributes.reject { |name, value| value.nil? && ["srcset", "width", "height"].include?(name) }
    "<img#{html_attributes(attributes)}>"
  end

  private

  def picture_of(input)
    return unknown("image_url with a text") if input.is_a?(String)
    no_picture("nothing") if input.nil?
    return input if input.is_a?(ThemeObject) && input.type_name == "image"

    # Not on the page, but Dawn does it for the videos of a product.
    return unknown("image_url with #{input.type_name}") if input.is_a?(ThemeObject) && MEDIA.include?(input.type_name)

    property = PICTURES[input.type_name] if input.is_a?(ThemeObject)
    fail_with("image_url needs an image, not #{describe(input)}") if property.nil?
    picture = input[property]
    no_picture("a #{input.type_name} without a picture") if picture.nil? && KNOWN_TO_FAIL.include?(input.type_name)
    picture || unknown("image_url with #{input.type_name} without a picture")
  end

  def no_picture(input)
    raise NothingAsPicture, "invalid url input (image_url got #{input})"
  end

  def flag_url(country, options)
    # The only option that's shown there. A crop needs a format, and then it's another file.
    if options.keys != ["width"] || !options["width"].is_a?(Integer)
      return unknown("a country's flag with other options than a width")
    end

    code = @context.required(country, "iso_code")
    return code if code.is_a?(Unknown)

    ImageAddress.new("//cdn.shopify.com/static/images/flags/#{code.downcase}.svg", options, FLAG, country)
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
    available = @context.required(image, name)
    return available if available.is_a?(Unknown)

    unknown("image_url with a #{name} larger than the picture") if value > available
  end

  # "The media alt text, or the resource title for article, collection, line item, product,
  # and variant images".
  def alt_of(resource, image)
    return resource["name"] if resource.type_name == "country"

    alt = image["alt"]
    return alt unless alt.nil? || alt == ""
    return resource["title"] unless resource.type_name == "image"

    # The image doesn't say whether it was read from one of those.
    unknown("the alt of an image without one")
  end

  # `width` and `height`. When the theme gives one of them, the other isn't added.
  def dimensions(address, options)
    return options.slice("width", "height") if options.key?("width") || options.key?("height")

    width, height = address.query.values_at("width", "height")
    if width.nil? && height.nil? && address.query["crop"].nil?
      return { "width" => unknown("the size that image_tag gives a picture whose address has none") }
    end

    {
      "width" => width || other_side(address, height, "width", "height"),
      "height" => height || other_side(address, width, "height", "width"),
    }
  end

  # One side of the picture from the other one, whose length is `length`.
  def other_side(address, length, side, given_side)
    return unknown("the size of a part of a picture") if address.query["crop"] == "region"

    full, given_full = [side, given_side].map { |name| @context.required(address.image, name) }
    found = Unknown.in([full, given_full])
    return found if found

    exact = Rational(length * full, given_full)
    # The examples have 133 for 133.33, which could be cut off or rounded.
    exact.round == exact.floor ? exact.floor : unknown("how the size of a picture is rounded")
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

  # Shopify's own widths, "up to the maximum defined in the image URL". The examples have
  # one below 352, one with 400, and one with 1500, which shows these three:
  # https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings#image-focal-points
  DEFAULT_WIDTHS = [352, 832, 1200].freeze

  def default_widths(width, attribute)
    # Above 1500 there may be more. For exactly 832 or 1200 it isn't said whether that one
    # is among them.
    if width > 1500 || [832, 1200].include?(width)
      return unknown("the widths that Shopify chooses for a srcset")
    end

    widths = width < 352 ? [width] : DEFAULT_WIDTHS.select { |one| one <= width }
    return widths if attribute.nil?
    # The example adds 300 in front of 352.
    return [attribute, *widths] if width >= 352 && attribute.is_a?(Integer) && attribute < 352

    unknown("the widths that Shopify chooses for a srcset")
  end

  # Shopify gives 50% for both when nobody has set a focal point, and adds no style then.
  # A style from the theme takes its place: see the page at `DEFAULT_WIDTHS`.
  def focal_point(image, options)
    presentation = image["presentation"] unless options.key?("style")
    # A picture that stands for a video or another picture has none.
    return {} if presentation.nil?

    point = presentation.is_a?(Unknown) ? presentation : @context.required(presentation, "focal_point")
    return { "style" => point } if point.is_a?(Unknown)

    sides = ["x", "y"].map { |name| @context.required(point, name) }
    found = Unknown.in(sides)
    return { "style" => found } if found

    sides == [50, 50] ? {} : { "style" => "object-position:#{sides[0]}% #{sides[1]}%;" }
  end

  # Without either option it's `lazy` from the fourth section on, and `eager` before that
  # and where `section.index0` is nil:
  # https://shopify.dev/docs/storefronts/themes/best-practices/performance/never-lazy-load-lcp-image#use-sectionindex-for-conditional-loading
  def loading(options)
    return options.slice("loading") if options.key?("loading") || options.key?("preload")

    # In a snippet that is rendered on its own.
    return { "loading" => unknown("the loading of image_tag without a section") } if @context.missing_global?("section")

    section = @context.find_variable("section")
    place = section && section["index0"]
    return { "loading" => place } if place.is_a?(Unknown)
    return { "loading" => "lazy" } if place && place >= 3

    # The examples of `image_tag` don't show the attribute.
    { "loading" => unknown("whether image_tag prints loading=eager") }
  end
end
