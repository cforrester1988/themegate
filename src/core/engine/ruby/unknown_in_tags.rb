# What the gem's tags do with an unknown value. Without this, Ruby would compare or count
# it like any other object, and the page would be wrong without anybody being told.

# Extends the gem's condition.rb, for `if`, `unless` and `case`. An unknown value counts
# as present, and a comparison with it as true, so that the code behind it still runs.
module UnknownInConditions
  private

  def interpret_condition(left, right, operator, context)
    left = context.evaluate(left)
    return left if operator.nil?

    right = context.evaluate(right)
    return super if ABSENT.include?(left) || ABSENT.include?(right)

    # `list contains 'a'` is known as soon as one of the known items is an `a`.
    found = operator == "contains" && left.is_a?(Array) && super
    found || Unknown.in([left, right]) || unknown_comparison(left, right, context) || super
  end

  # Whether something is `blank` or `empty` is known for an unknown value: it's present.
  ABSENT = [nil, *Liquid::Condition.class_variable_get(:@@method_literals).values].freeze

  # Shopify's documentation doesn't say how an object compares with a text or a number.
  def unknown_comparison(left, right, context)
    left_object, right_object = [left, right].map { |side| [side].flatten.grep(ThemeObject).first }
    object = left_object || right_object
    return if object.nil?

    if left_object && right_object
      return if left_object.comparable_with?(right_object)
    else
      other = left_object ? right : left
      return if [true, false, []].include?(other)
    end
    context.unknown("how #{object.type_name} compares with something else")
  end
end
Liquid::Condition.prepend(UnknownInConditions)

# Extends the gem's range_lookup.rb, for `(1..number)`.
module UnknownInRanges
  def evaluate(context)
    Unknown.in([context.evaluate(start_obj), context.evaluate(end_obj)]) || super
  end
end
Liquid::RangeLookup.prepend(UnknownInRanges)

# Extends the gem's capture.rb.
module UnknownInCaptures
  def render_to_output_buffer(context, output)
    super
    variables = context.scopes.last
    variables[to] = Unknown.if_marked(variables[to])
    output
  end
end
Liquid::Capture.prepend(UnknownInCaptures)
