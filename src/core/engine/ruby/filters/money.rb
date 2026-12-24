# Prices. They are whole numbers in cents, and the store's settings say how to print them.

module MoneyFilters
  include FilterHelpers

  # The place of the price in a format, such as `${{amount}}`.
  PRICE = /\{\{\s*(\w+)\s*\}\}/

  # https://shopify.dev/docs/api/liquid/filters/money
  def money(cents)
    formatted(cents, global("shop", "money_format"), "money")
  end

  # https://shopify.dev/docs/api/liquid/filters/money_with_currency
  def money_with_currency(cents)
    formatted(cents, global("shop", "money_with_currency_format"), "money_with_currency")
  end

  # https://shopify.dev/docs/api/liquid/filters/money_without_currency
  def money_without_currency(cents)
    format = global("shop", "money_format")
    # Whether the tags are printed without the symbol isn't said.
    return unknown("money_without_currency with HTML in the money format") if format.to_s.include?("<")

    amount(cents, format, "money_without_currency")
  end

  private

  def formatted(cents, format, filter)
    amount = amount(cents, format, filter)
    amount.is_a?(Unknown) ? amount : format.sub(PRICE, amount)
  end

  # The price without the rest of the format.
  def amount(cents, format, filter)
    return format if format.is_a?(Unknown)
    return unknown("#{filter} with #{describe(cents)}") unless cents.is_a?(Integer)
    # The documentation has no price with a sign.
    return unknown("#{filter} with a price below 0") if cents < 0

    # The other formats, such as `{{amount_with_comma_separator}}`, aren't described there.
    if format.scan(PRICE).flatten != ["amount"]
      return unknown("the money format #{format.tr("{}", "")}")
    end

    # 100100 is $1,001.00: https://shopify.dev/docs/api/ajax/reference/cart
    whole = (cents / 100).to_s.gsub(/(?<=\d)(?=(\d{3})+\z)/, ",")
    "#{whole}.#{(cents % 100).to_s.rjust(2, "0")}"
  end
end
