# Whether a menu's link leads to the page that is rendered. That depends on the page, so
# it isn't in the data: https://shopify.dev/docs/api/liquid/objects/link#link-active

module LinksInMenus
  PROPERTIES = ["active", "child_active", "child_current", "current"].freeze

  # `link` is an object from the data, and `path` the address of the page.
  def self.read(property, link, path)
    return path if path.is_a?(Unknown)
    # A page that doesn't exist has no path.
    return false if path.nil?
    return any_child?(link, property.delete_prefix("child_")) if property.start_with?("child_")

    address = RenderContext.running.required(link, "url")
    return address if address.is_a?(Unknown)

    is_current = without_collection(address) == without_collection(path)
    return is_current if property == "current" || is_current

    active?(address, path)
  end

  # "Matches, or contains": `/blogs/news` for the page `/blogs/news/first-post`.
  def self.active?(address, path)
    address = address.split("?").first
    return true if path.start_with?("#{address}/")
    # The home page's address, `/`, is in every other one.
    return RenderContext.running.unknown("whether a link to #{address} is active") if path.include?(address)

    false
  end

  def self.any_child?(link, property)
    children = RenderContext.running.required(link, "links")
    return children if children.is_a?(Unknown)

    answers = children.map { |child| child[property] }
    answers.include?(true) || Unknown.in(answers) || false
  end

  # A product's address counts as the same inside a collection, and the part after `?`
  # doesn't count.
  def self.without_collection(address)
    address.split("?").first.sub(%r{\A/collections/[^/]+(?=/products/)}, "")
  end
end
