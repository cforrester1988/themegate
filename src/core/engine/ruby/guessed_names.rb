# Follows an unknown value into the variables that depend on it:
#
#   {% if template == 'product' %}{% assign has_price = true %}{% endif %}
#   {% if has_price %}{{ 100 | divided_by: product.price }}{% endif %}
#
# gate can't know the first condition. `has_price` prints as `true`, but it's a guess, and so
# a condition that reads it is undecided as well. Without this, the error behind the second
# condition would be reported. Test: errors_behind_an_undecided_condition, in unknown_tests.rs.
#
# Only names in the same file are followed, and only through `{% assign b = a %}`.

# Part of RenderContext: which names are guesses.
module GuessedNames
  # `expression` is one side of a condition.
  def guessed?(expression)
    return false if @guessed_names.nil?

    expression.is_a?(Liquid::VariableLookup) && @guessed_names.include?(expression.name)
  end

  def note_guess(name, is_guess)
    if is_guess
      (@guessed_names ||= Set.new) << name
    else
      @guessed_names&.delete(name)
    end
  end
end

# Added to the gem's assign.rb and capture.rb. A name that gets a value outside of such a
# condition is known again.
module GuessInAssign
  def render_to_output_buffer(context, output)
    super
    context.note_guess(to, context.behind_undecided || (from.filters.empty? && context.guessed?(from.name)))
    output
  end
end
Liquid::Assign.prepend(GuessInAssign)

module GuessInCapture
  def render_to_output_buffer(context, output)
    super
    context.note_guess(to, context.behind_undecided)
    output
  end
end
Liquid::Capture.prepend(GuessInCapture)

# Added to `if`, `unless` and `case`. The branches that didn't run count too, as Shopify may
# have run one of them.
module GuessInBranches
  def render_to_output_buffer(context, output)
    super
    if context.behind_undecided
      context.registers[:file_system].names_set_in(self).each { |name| context.note_guess(name, true) }
    end
    output
  end
end
Liquid::If.prepend(GuessInBranches)
Liquid::Unless.prepend(GuessInBranches)
Liquid::Case.prepend(GuessInBranches)
