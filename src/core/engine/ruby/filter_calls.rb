# Decides for each call of a filter whether its result can be known. Extends the gem's
# context.rb, which calls every filter through `invoke`.

module FilterCalls
  # These don't look at the items of a list, or make a text that shows what is unknown.
  WORK_WITH_UNKNOWN_ITEMS = [
    "compact", "concat", "default", "first", "join", "last", "map", "reverse", "size", "slice",
  ].freeze
  # Their result is the text they get with something added or taken off at its ends.
  KEEP_THE_TEXT = ["append", "lstrip", "prepend", "rstrip", "strip"].freeze

  def invoke(filter, *arguments)
    unless strainer.class.invokable?(filter)
      # The gem reports a filter that Shopify doesn't have either.
      return super unless registers[:shopify_filters].include?(filter)

      return Unknown.in(arguments) || unknown("the filter #{filter}")
    end

    found = unknown_result(filter, *arguments)
    return found if found

    result = Unknown.if_marked(super)
    registers[:names]&.check_filter(filter, arguments[0], arguments[1], self)
    result
  end

  private

  # The unknown value that makes the result unknown, or nil when there is none.
  def unknown_result(filter, input, *arguments)
    return if KEEP_THE_TEXT.include?(filter)
    return input if input.is_a?(Unknown)
    # The other value takes the place of nothing, so a value that is there is known.
    return if filter == "default"

    in_arguments = Unknown.in(arguments)
    return in_arguments if in_arguments
    return if WORK_WITH_UNKNOWN_ITEMS.include?(filter)

    Unknown.in(input) || unknown_property(filter, input, arguments)
  end

  # For filters that read a property of each item, as in `products | where: "available"`.
  def unknown_property(filter, input, arguments)
    property, expected = arguments
    return unless Names::FILTERS.include?(filter) && property.is_a?(String)

    items = Liquid::StandardFilters::InputIterator.new(input, self).to_a
    values = items.map { |item| item.respond_to?(:key?) ? item[property] : nil }
    if !expected.nil? && !expected.is_a?(ThemeObject) && values.any?(ThemeObject)
      return unknown("how the objects in #{property} compare with something else")
    end

    Unknown.in(values)
  end
end
