# The gem has the filter `date`. Shopify adds formats by name, as in
# `date: format: "month_day_year"`: https://shopify.dev/docs/api/liquid/filters/date#date-format

module DateFilters
  include FilterHelpers

  # Only one of these is shown there, and only in English.
  SHOPIFYS_FORMATS = [
    "abbreviated_date", "basic", "date", "date_at_time", "default", "on_date", "short", "long",
  ].freeze
  # The names of months and days, and `am`. The gem writes them in English.
  WITH_WORDS = /%[^a-zA-Z%]*[aAbBchpPrvx+]/

  def date(input, format)
    return super unless format.is_a?(Hash)

    name = format["format"]
    return unknown("date with the format #{name || "nothing"}") if name.nil? || SHOPIFYS_FORMATS.include?(name)

    format = format_of_theme(name)
    format.is_a?(Unknown) ? format : super(input, format)
  end

  private

  # A theme has its own formats under `date_formats` in its locale files.
  def format_of_theme(name)
    language = language_of_page
    return language if language.is_a?(Unknown)

    texts = theme_texts(language)
    return unknown("texts in #{language}, which the theme doesn't have") if texts.empty?

    format = texts.values.filter_map { |by_key| by_key["date_formats.#{name}"] }.first
    # "If a custom format is missing in the locale file of the active language, then a
    # Liquid error is rendered":
    # https://shopify.dev/docs/storefronts/themes/architecture/locales/storefront-locale-files#custom-formats
    fail_with("the date format #{name} is missing in #{language}") if format.nil?
    return format if language.start_with?("en") || !format.match?(WITH_WORDS)

    unknown("the words of a date in #{language}")
  end
end
