# Dates as text, and in a `<time>` tag. The gem has the filter `date`. Shopify adds formats by
# name, as in `date: format: "month_day_year"`:
# https://shopify.dev/docs/api/liquid/filters/date#date-format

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

  # https://shopify.dev/docs/api/liquid/filters/time_tag
  def time_tag(input, *arguments)
    options = arguments.last.is_a?(Hash) ? arguments.pop : {}
    # The format is given either as `time_tag: "%Y"` or as `time_tag: format: "%Y"`.
    formats = [*arguments, options["format"]].compact
    format = formats.first
    is_known = formats.size == 1 && format.is_a?(String) && (options.keys - ["format", "datetime"]).empty?
    return unknown("time_tag with these options") unless is_known
    # The gem would give the input back. In a theme's own format, `format_of_theme` sees to it.
    return unknown("time_tag without a format") if format.empty?

    time = exact_time(input)
    return time if time.is_a?(Unknown)

    text = options.key?("format") ? date(input, { "format" => format }) : date_in_english(input, format)
    datetime = time.getutc.strftime("%Y-%m-%dT%H:%M:%SZ")
    datetime = own_datetime(time, options["datetime"]) if options.key?("datetime")
    found = Unknown.in([text, datetime])
    return found if found
    return unknown("time_tag with special characters") if text.match?(/[<>&"']/)

    "<time#{html_attributes({ "datetime" => datetime })}>#{text}</time>"
  end

  private

  # The attribute is in UTC, so it can't be known when the input doesn't name its zone. The
  # examples have no fractions of a second.
  def exact_time(input)
    parts = input.match(/\d:\d\d(\.\d+)? ?([+-]\d\d:?\d\d|Z|UTC)\z/) if input.is_a?(String)
    return unknown("time_tag with a time without a time zone") if parts.nil?
    return unknown("time_tag with fractions of a second") if parts[1]

    Liquid::Utils.to_date(input) || unknown("time_tag with a time that doesn't exist")
  end

  def date_in_english(input, format)
    unknown_words(format) || date(input, format)
  end

  # nil when the format has no names of months and days, or the page is in English. The
  # documentation shows them only in English.
  def unknown_words(format)
    language = language_of_page
    return language if language.is_a?(Unknown)

    unknown("the words of a date in #{language}") if format.match?(WITH_WORDS) && !language.start_with?("en")
  end

  # The page's example is the same in the time of the input and in UTC.
  def own_datetime(time, format)
    return unknown("time_tag with a datetime of #{describe(format)}") unless format.is_a?(String) && format != ""

    found = unknown_words(format)
    return found if found

    in_utc = time.getutc.strftime(format)
    in_utc == time.strftime(format) ? in_utc : unknown("the time zone of time_tag's datetime")
  end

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
    return unknown("a date with the empty format #{name}") if format.empty?

    return format if language.start_with?("en") || !format.match?(WITH_WORDS)

    unknown("the words of a date in #{language}")
  end
end
