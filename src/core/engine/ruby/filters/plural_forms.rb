# Which form of a word a language uses for a number, such as `one` for "1 item". Shopify
# takes the rules from the Unicode Consortium:
# https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html
#
# Only the languages are here that Shopify translates its own messages into.

module PluralForms
  NAMES = ["zero", "one", "two", "few", "many", "other"].freeze

  RULES = {
    ["id", "ja", "ko", "ms", "th", "zh"] => ->(_) { "other" },
    ["bg", "da", "de", "el", "en", "fi", "hu", "nb", "nl", "no", "sv", "tr"] => ->(n) { n == 1 ? "one" : "other" },
    ["hi", "vi"] => ->(n) { n <= 1 ? "one" : "other" },
    ["es", "it", "pt-PT"] => ->(n) { n == 1 ? "one" : many_millions(n) },
    ["fr", "pt", "pt-BR"] => ->(n) { n <= 1 ? "one" : many_millions(n) },
    ["cs", "sk"] => ->(n) { n == 1 ? "one" : few_or(n.between?(2, 4), "other") },
    ["pl"] => ->(n) { n == 1 ? "one" : few_or(ends_in_2_to_4(n), "many") },
    ["ru"] => ->(n) { ends_in_1(n) ? "one" : few_or(ends_in_2_to_4(n), "many") },
    ["hr"] => ->(n) { ends_in_1(n) ? "one" : few_or(ends_in_2_to_4(n), "other") },
    ["lt"] => ->(n) { (n % 100).between?(11, 19) || n % 10 == 0 ? "other" : (n % 10 == 1 ? "one" : "few") },
    ["ro"] => ->(n) { n == 1 ? "one" : few_or(n == 0 || (n % 100).between?(1, 19), "other") },
    ["sl"] => ->(n) { { 1 => "one", 2 => "two", 3 => "few", 4 => "few" }.fetch(n % 100, "other") },
  }.freeze
  RULE_OF_LANGUAGE = RULES.flat_map { |languages, rule| languages.map { |language| [language, rule] } }.to_h.freeze

  # nil for a language without rules here, and for numbers below 0.
  def self.of(count, language)
    return if count < 0 || !RULE_OF_LANGUAGE.key?(language)
    return RULE_OF_LANGUAGE[language].call(count) if count.is_a?(Integer)

    # The rules tell 1.0 from 1, but not the same way in all languages.
    of_fraction(count, language) unless count % 1 == 0
  end

  # For numbers such as 1.5.
  def self.of_fraction(count, language)
    case language
    when "hi", "vi" then count < 1 ? "one" : "other"
    when "da", "fr", "pt", "pt-BR" then count < 2 ? "one" : "other"
    when "ro", "sl" then "few"
    when "cs", "sk", "lt" then "many"
    # It depends on the digits after the point.
    when "hr" then nil
    else "other"
    end
  end

  def self.many_millions(number)
    number != 0 && number % 1_000_000 == 0 ? "many" : "other"
  end

  def self.few_or(is_few, other)
    is_few ? "few" : other
  end

  # 1, 21, 101, but not 11.
  def self.ends_in_1(number)
    number % 10 == 1 && number % 100 != 11
  end

  # 2 to 4, 22 to 24, but not 12 to 14.
  def self.ends_in_2_to_4(number)
    (number % 10).between?(2, 4) && !(number % 100).between?(12, 14)
  end
end
