# Decides for each call of a filter whether its result can be known.
#
# `invoke` stands in for the gem's method of that name in context.rb, through which every
# filter is called. `super` runs the filter. The checks come first, because the gem's
# filters turn whatever they get into a text or a number: without them, an object would be
# split like the text of its marker, or count as 0, and the page would look right.
# Tests: an_unknown_value_leaves_the_rest_and_is_counted_once, and
# filters_do_not_hide_what_is_unknown, in unknown_tests.rs.

module FilterCalls
  # These work with a list. The gem's other filters make a text or a number of it.
  WITH_LISTS = [
    "compact", "concat", "default", "find", "find_index", "first", "has", "join", "last", "map",
    "reject", "reverse", "size", "sort", "sort_natural", "sum", "uniq", "where",
  ].freeze
  # Of these, the ones that treat all items alike. An unknown item stays one in the result.
  WITH_ANY_ITEMS = ["concat", "first", "join", "last", "map", "reverse", "size"].freeze
  # Their result is the text they get with something added or taken off at its ends.
  KEEP_THE_TEXT = ["append", "lstrip", "prepend", "rstrip", "strip"].freeze
  WITH_NUMBERS = [
    "abs", "at_least", "at_most", "ceil", "divided_by", "floor", "minus", "modulo", "plus", "round", "times",
  ].freeze

  def invoke(filter, *arguments)
    is_built = strainer.class.invokable?(filter)
    # The gem reports a filter that Shopify doesn't have either.
    return super unless is_built || registers[:shopify_filters].include?(filter)

    input = arguments.first
    changed = input.after_filter(filter) if input.is_a?(PartlyKnown)
    return changed if changed

    found = unknown_input(filter, *arguments)
    return found if found
    return unknown("the filter #{filter}") unless is_built

    result = Unknown.if_marked(super)
    registers[:names]&.check_filter(filter, arguments[0], arguments[1], self)
    result
  end

  private

  # What makes the result unknown among the values that the filter gets, or nil.
  def unknown_input(filter, *values)
    return if KEEP_THE_TEXT.include?(filter)
    # The option takes the place of nothing, so an input that is there is known.
    return values.first.is_a?(Unknown) ? values.first : nil if filter == "default"

    # A result that this filter is made for doesn't count, so nothing stands in its place
    # while the unknown ones are looked for.
    input, *options = values.map { |value| known_here?(value, filter) ? nil : value }
    found = Unknown.of(input)
    return found if found
    # Here only an argument that is unknown as a whole counts, and not an item of `concat`'s.
    return options.filter_map { |option| Unknown.of(option) }.first if WITH_ANY_ITEMS.include?(filter)

    found = Unknown.in(options)
    return found if found
    return unknown_object(filter, [input, *options]) unless WITH_LISTS.include?(filter)

    Unknown.in(input) || unknown_property(filter, input, options)
  end

  def known_here?(value, filter)
    value.is_a?(PartlyKnown) && value.known_in_filter?(filter)
  end

  # For the gem's filters that make a text or a number of an object, or of a list with one.
  def unknown_object(filter, values)
    return unless Liquid::StandardFilters.method_defined?(filter)

    values.each do |value|
      if value.is_a?(ThemeObject) && WITH_NUMBERS.include?(filter)
        return unknown("#{filter} with #{value.type_name}")
      end
      # A part of a list is a list.
      next if value.is_a?(Array) && filter == "slice"

      text = Unknown.if_marked(Liquid::Utils.to_s(value))
      return text if text.is_a?(Unknown)
    end
    nil
  end

  # For filters that read a property of each item, as in `products | where: "available"`.
  def unknown_property(filter, input, options)
    property, expected = options
    return unless Names::FILTERS.include?(filter) && property.is_a?(String)

    items = Liquid::StandardFilters::InputIterator.new(input, self).to_a
    values = items.map { |item| item.respond_to?(:key?) ? item[property] : nil }
    found = Unknown.in(values)
    return found if found || expected.nil?

    values.each do |value|
      found = unknown_comparison(value, expected)
      return found if found
    end
    nil
  end
end
