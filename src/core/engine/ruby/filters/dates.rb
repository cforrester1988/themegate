# The gem has the filter `date`. Shopify adds formats that depend on the language, as in
# `date: format: "abbreviated_date"`: https://shopify.dev/docs/api/liquid/filters/date#date-format

module DateFilters
  include FilterHelpers

  def date(input, format)
    # Only one of the formats is shown there, in English. The gem would print the option.
    return unknown("date with a format by name") if format.is_a?(Hash)

    super
  end
end
