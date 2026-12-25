# https://shopify.dev/docs/api/liquid/filters/default_pagination

module PaginationFilters
  include FilterHelpers

  # Always for the first page (paginate_tag.rb), so there's no link to the one before.
  def default_pagination(paginate, options = {})
    unless paginate.is_a?(ThemeObject) && paginate.type_name == "paginate"
      return unknown("default_pagination with #{describe(paginate)}")
    end

    parts = paginate["parts"]
    return parts if parts.is_a?(Unknown)

    label = options.fetch("next", "Next &raquo;")
    texts = parts.map { |part| page_link(part, part["title"], part["is_link"] ? "page" : "page current", options) }
    found = Unknown.in([label, options["anchor"], *texts])
    return found if found

    [*texts, page_link(paginate["next"], label, "next", options)].join(" ")
  end

  private

  def page_link(part, label, kind, options)
    return "<span class=\"#{kind}\">#{label}</span>" unless part["is_link"]

    address = part["url"]
    return address if address.is_a?(Unknown)

    anchor = "##{options["anchor"]}" if options["anchor"]
    "<span class=\"#{kind}\"><a href=\"#{address}#{anchor}\" title=\"\">#{label}</a></span>"
  end
end
