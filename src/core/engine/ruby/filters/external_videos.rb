# Videos from YouTube: the address of the player, and the `<iframe>` with it.

# What `external_video_url` gives. The documentation shows it only inside of the tag, where
# `&` is `&amp;`, so on its own it isn't known.
class ExternalVideoAddress
  include PartlyKnown

  CHANGE_THE_TEXT = [
    "append", "prepend", "remove", "remove_first", "remove_last", "replace", "replace_first", "replace_last",
  ].freeze

  attr_reader :video, :address

  # `address` is an unknown value when the documentation doesn't say what the options do.
  def initialize(video, address)
    @video = video
    @address = address
  end

  def cause
    "the address from external_video_url without external_video_tag"
  end

  def to_unknown
    address.is_a?(Unknown) ? address : super
  end

  def known_in_filter?(filter)
    filter == "external_video_tag"
  end

  def after_filter(filter)
    ChangedVideoAddress.new(self) if CHANGE_THE_TEXT.include?(filter)
  end
end

# That address after a filter such as `replace`. How it reads isn't known, but it's only a
# text now, and `external_video_tag` refuses those.
class ChangedVideoAddress
  include PartlyKnown

  def initialize(address)
    @address = address
  end

  def to_unknown
    @address.to_unknown
  end

  def known_in_filter?(filter)
    filter == "external_video_tag"
  end

  # One more change makes no difference.
  def after_filter(filter)
    self if ExternalVideoAddress::CHANGE_THE_TEXT.include?(filter)
  end
end

module ExternalVideoFilters
  include FilterHelpers

  # https://shopify.dev/docs/api/liquid/filters/external_video_url
  def external_video_url(video, options = {})
    unless video.is_a?(ThemeObject) && video.type_name == "external_video"
      return unknown("external_video_url with #{describe(video)}")
    end

    host, id = ["host", "external_id"].map { |name| @context.required(video, name) }
    shop = global("request", "host")
    found = Unknown.in([host, id, shop])
    return found if found
    # The page has no output for one from Vimeo.
    query = host == "youtube" ? player_options(options, shop) : unknown("external_video_url with a video from #{host}")
    address = query.is_a?(Unknown) ? query : "https://www.youtube.com/embed/#{id}?#{query}"
    ExternalVideoAddress.new(video, address)
  end

  # https://shopify.dev/docs/api/liquid/filters/external_video_tag
  def external_video_tag(input, options = {})
    return unknown("external_video_tag with nothing") if input.nil?

    is_media = input.is_a?(ThemeObject) && ["media", "image", "model", "video", "external_video"].include?(input.type_name)
    input = external_video_url(input) if is_media
    return input if input.is_a?(Unknown)
    if input.is_a?(ChangedVideoAddress)
      fail_with("external_video_tag needs the address as external_video_url gives it. Another filter has changed it")
    end
    unless input.is_a?(ExternalVideoAddress)
      fail_with("external_video_tag needs a video, or the address from external_video_url, not #{describe(input)}")
    end

    return input.address if input.address.is_a?(Unknown)

    # The example has one, `class`. In which order Shopify prints more of them isn't said.
    managed = ["frameborder", "allow", "allowfullscreen", "src", "title"]
    unless options.is_a?(Hash) && options.size <= 1 && (options.keys & managed).empty?
      return unknown("external_video_tag with these attributes")
    end

    attributes = {
      "frameborder" => "0",
      "allow" => "accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture",
      "allowfullscreen" => "allowfullscreen",
      **options,
      "src" => input.address,
      "title" => title_of(input.video),
    }
    "<iframe#{html_attributes(attributes)}></iframe>"
  end

  private

  def player_options(given, shop)
    is_known = given.is_a?(Hash) && given.all? do |_, value|
      # `true` could be printed as `true` or as `1`.
      value.is_a?(Integer) || (value.is_a?(String) && value.match?(/\A\w+\z/))
    end
    return unknown("external_video_url with these options") unless is_known

    shopifys = {
      "controls" => 1, "enablejsapi" => 1, "modestbranding" => 1,
      "origin" => "https%3A%2F%2F#{shop}", "playsinline" => 1, "rel" => 0,
    }
    # No example sets one of these to another value.
    return unknown("external_video_url with an option that Shopify sets") if given.keys.intersect?(shopifys.keys)

    # The example has `color` in front. Either Shopify sorts all of them by name, or it puts
    # the theme's first. The order is known when both ways give the same one.
    all = [*given, *shopifys]
    return unknown("the order of the options of external_video_url") if all != all.sort

    all.map { |name, value| "#{name}=#{value}" }.join("&")
  end

  # "If no alt text is set, then the `title` attribute is set to the product title."
  def title_of(video)
    alt = video["alt"]
    # The video doesn't say which product it belongs to.
    alt.nil? || alt == "" ? unknown("the title of a video without an alt text") : alt
  end
end
