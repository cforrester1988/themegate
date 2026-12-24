# Handles, the names in addresses: `Linen shirt` becomes `linen-shirt`.

module HandleFilters
  include FilterHelpers

  # The rules are in https://shopify.dev/docs/api/liquid/basics#creating-and-modifying-handles
  def handleize(text)
    return unknown("handleize with #{describe(text)}") unless text.is_a?(String)
    # They don't say what a special character is. A letter with an accent may stay, and
    # an apostrophe may go: the documentation's own shop, Polina's Potent Potions, has the
    # address polinas-potent-potions.
    return unknown("handleize with special characters") if text.match?(%r{[^\w\s&+,./:;!?%#*=|-]|_})

    handle = text.downcase.gsub(/[^a-z0-9]+/, "-").delete_prefix("-")
    # They only say what happens to special characters at the beginning.
    return unknown("handleize with special characters at the end") if handle.end_with?("-")

    handle
  end
  alias_method :handle, :handleize
end
