# Prices. They are whole numbers in cents, and the store's setting says how to print them.

module MoneyFilters
  include FilterHelpers

  # https://shopify.dev/docs/api/liquid/filters/money
  def money(cents)
    formatted(cents, global("shop", "money_format"), "money")
  end

  private

  def formatted(cents, format, filter)
    return format if format.is_a?(Unknown)
    return unknown("#{filter} with #{describe(cents)}") unless cents.is_a?(Integer)
    # The documentation has no price with a sign.
    return unknown("#{filter} with a price below 0") if cents < 0

    # The other formats, such as `{{amount_with_comma_separator}}`, aren't described there.
    placeholder = /\{\{\s*(\w+)\s*\}\}/
    if format.scan(placeholder).flatten != ["amount"]
      return unknown("the money format #{format.tr("{}", "")}")
    end

    # 100100 is $1,001.00: https://shopify.dev/docs/api/ajax/reference/cart
    whole = (cents / 100).to_s.gsub(/(?<=\d)(?=(\d{3})+\z)/, ",")
    format.sub(placeholder, "#{whole}.#{(cents % 100).to_s.rjust(2, "0")}")
  end
end
