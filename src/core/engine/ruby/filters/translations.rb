# The theme's texts in the language of the page.
# The rules: https://shopify.dev/docs/storefronts/themes/architecture/locales/storefront-locale-files

module TranslationFilters
  include FilterHelpers

  # Shopify has texts of its own under these.
  SHOPIFYS_KEYS = ["shopify.", "customer_accounts."].freeze

  # The page says that "any HTML character" is escaped, unless the key says that the text
  # is HTML. But its example prints `You've made 1 order` as it is, so an apostrophe stays.
  # Both look the same in a browser.
  ESCAPED = { "&" => "&amp;", "<" => "&lt;", ">" => "&gt;", "\"" => "&quot;" }.freeze

  # https://shopify.dev/docs/api/liquid/filters/translate
  def translate(key, values = {})
    return unknown("t with #{describe(key)}") unless key.is_a?(String)
    return unknown("t with the option #{describe(values)}") unless values.is_a?(Hash)

    language = language_of_page
    return language if language.is_a?(Unknown)

    text = translation(key, language, values["count"])
    return text if text.is_a?(Unknown)

    text = with_values(text, values, key)
    return text if text.is_a?(Unknown)

    key.end_with?("_html") ? text : text.gsub(/[&<>"]/, ESCAPED)
  end
  alias_method :t, :translate

  private

  def translation(key, language, count)
    in_theme = theme_texts(language)
    in_theme.each do |name, texts|
      text = texts[key] || plural(texts, key, name, count)
      return text if text
    end
    return shopifys_text(key, language, count) if key.start_with?(*SHOPIFYS_KEYS)
    return unknown("texts in #{language}, which the theme doesn't have") if in_theme.empty?

    # The key can come from a value that Shopify wouldn't have here.
    if @context.behind_undecided
      return unknown("a missing translation behind a condition or loop that an unknown value decided")
    end

    @context.mistake("translation", "missing translation #{key} in #{language}")
    unknown("the missing translation #{key}")
  end

  # The list that Shopify publishes is in English and may not be complete.
  def shopifys_text(key, language, count)
    texts = @context.registers[:shopifys_translations]
    text = (texts[key] || plural(texts, key, "en", count)) if language.start_with?("en")
    text || unknown("Shopify's own text #{key} in #{language}")
  end

  # nil when there are no texts for one and many under this key.
  def plural(texts, key, language, count)
    forms = PluralForms::NAMES.select { |form| texts.key?("#{key}.#{form}") }
    return if forms.empty?
    unless count.is_a?(Integer) || count.is_a?(Float)
      return unknown("a translation for one or many, with #{describe(count)} as its count")
    end

    form = PluralForms.of(count, language)
    # The language may not have a form for 0, but the theme does.
    is_unclear = form.nil? || !forms.include?(form) || (count == 0 && forms.include?("zero") && form != "zero")
    return unknown("which form #{language} has for #{count}") if is_unclear

    texts["#{key}.#{form}"]
  end

  # Puts the values in place of `{{ name }}`. Shopify's own texts also have `%{name}`.
  def with_values(text, values, key)
    pattern = key.start_with?(*SHOPIFYS_KEYS) ? /\{\{\s*(\w+)\s*\}\}|%\{(\w+)\}/ : /\{\{\s*(\w+)\s*\}\}/
    missing = text.scan(pattern).flatten.compact.reject { |name| !values[name].nil? }
    return unknown("a translation without its value #{missing.first}") unless missing.empty?

    texts = values.transform_values { |value| Liquid::Utils.to_s(value) }
    # The page only says that the text itself stays HTML.
    if key.end_with?("_html") && texts.values.any?(/[<>&"]/)
      return unknown("whether t escapes a value in the text of #{key}")
    end

    text.gsub(pattern) { texts[$1 || $2] }
  end
end
