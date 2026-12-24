# The files in the theme's `assets` folder: their address, and their content in the page.

module AssetFilters
  include FilterHelpers

  # Shopify counts a store's themes, and makes the version from the content. Neither can
  # be known here, so they're always the same.
  THEME_NUMBER = 1
  VERSION = 1

  # https://shopify.dev/docs/api/liquid/filters/asset_url
  def asset_url(name)
    return unknown("asset_url with #{describe(name)}") unless name.is_a?(String)
    return unknown("the asset #{name}, which isn't in the theme") unless assets.key?(name)

    address = cdn_address
    return address if address.is_a?(Unknown)

    "#{address}/t/#{THEME_NUMBER}/assets/#{name}?v=#{VERSION}"
  end

  # https://shopify.dev/docs/api/liquid/filters/inline_asset_content
  def inline_asset_content(name)
    return unknown("inline_asset_content with #{describe(name)}") unless name.is_a?(String)

    unless name.end_with?(".svg", ".js", ".css")
      fail_with("inline_asset_content needs an SVG, JS or CSS file, and #{name} is none")
    end
    return unknown("the asset #{name}, which isn't in the theme") unless assets.key?(name)

    content = assets[name]
    return unknown("the asset #{name}, which is made with Liquid") if content.nil?

    # "Less than 15KB" can mean either number.
    fail_with("#{name} is too large. inline_asset_content takes less than 15 KB") if content.bytesize >= 15 * 1024
    return unknown("whether #{name} is too large") if content.bytesize >= 15_000

    content
  end

  # https://shopify.dev/docs/api/liquid/filters/stylesheet_tag
  def stylesheet_tag(address, *options)
    return unknown("stylesheet_tag with #{describe(address)}") unless address.is_a?(String)

    given = options.last.is_a?(Hash) ? options.last : {}
    media = options.first.is_a?(Hash) ? nil : options.first
    # `preload` only changes a header of the response.
    given = given.reject { |name, _| ["href", "rel", "preload"].include?(name) }
    managed = { "href" => address, "rel" => "stylesheet", "type" => "text/css", "media" => media || "all" }
    attributes = html_attributes(managed.merge(given))
    return attributes if attributes.is_a?(Unknown)

    "<link#{attributes} />"
  end

  private

  # The text of each asset by name, or nil for one that Liquid makes.
  def assets
    @context.registers[:assets]
  end
end
