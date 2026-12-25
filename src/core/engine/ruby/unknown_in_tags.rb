# What the gem's tags do with an unknown value (unknown.rb): it counts as there, a
# comparison with it as true, and a loop over it runs once. So all code behind it runs.
#
# Each module below is put in front of one class of the gem and stands in for the methods
# named above it. `super` calls the gem's own method. A module that's missing or wrong
# doesn't fail: Ruby compares or counts an unknown value like any object, and the page is
# wrong without anybody being told. The tests are in unknown_tests.rs, named at each one.

# Stands in for `evaluate` and `interpret_condition` in condition.rb, for `if`, `unless`
# and `case`. Tests: an_unknown_value_leaves_the_rest_and_is_counted_once, and
# conditions_and_loops_that_an_unknown_value_decides_are_listed.
module UnknownInConditions
  # `nil`, and the words `blank` and `empty`, which the gem keeps as objects of their own.
  ABSENT = [nil, *Liquid::Condition.class_variable_get(:@@method_literals).values].freeze

  # Works out the whole condition, such as `a and b`. An unknown part has decided it when
  # the answer taken for that part is also the answer of the whole.
  def evaluate(context)
    context.assumed_answers = []
    answer = super
    context.note_undecided if context.assumed_answers.include?(answer ? true : false)
    answer
  end

  private

  # Works out one part, such as `a == b`, or `a` without an operator.
  def interpret_condition(left, right, operator, context)
    has_guess = context.guessed?(left) || context.guessed?(right)
    left = context.evaluate(left)
    right = context.evaluate(right)
    answer = answer_for_unknown(left, right, operator, context)
    is_assumed = has_guess || !answer.nil?
    # The gem evaluates both again. That is harmless, because a value gives itself.
    answer = super(left, right, operator, context) if answer.nil?
    context.assumed_answers << (answer ? true : false) if is_assumed
    answer
  end

  # nil when neither side is unknown, and the gem can answer.
  def answer_for_unknown(left, right, operator, context)
    # `{% if section.settings.product %}` asks the same as `section.settings.product != nil`.
    return answer_for_nothing_chosen(left, nil, "!=") if left.is_a?(NothingChosen) && operator.nil?
    return (left if left.is_a?(Unknown)) if operator.nil?
    return answer_for_absent(right, left, operator) if ABSENT.include?(left)
    return answer_for_absent(left, right, operator) if ABSENT.include?(right)
    return answer_for_empty_text(operator, context) if empty_text_and_quotes?(left, right)
    # `list contains 'a'` is known as soon as one of the known items is an `a`, and an empty
    # list has nothing.
    return if operator == "contains" && left.is_a?(Array) && (left.empty? || left.include?(right))

    return if known_comparison?(left, operator, right) || known_comparison?(right, operator, left)

    Unknown.in([left, right]) || context.unknown_comparison(left, right)
  end

  # `section.settings.title == ''`, when nothing has been entered (EmptyText in
  # setting_values.rb). Two such settings are the same.
  def empty_text_and_quotes?(left, right)
    left == "" && right == "" && left.is_a?(EmptyText) != right.is_a?(EmptyText)
  end

  # It's taken for equal, because the text is empty either way.
  def answer_for_empty_text(operator, context)
    return unless ["==", "!=", "<>"].include?(operator)

    context.unknown("whether a text setting without a value equals ''")
    operator == "=="
  end

  def known_comparison?(value, operator, other)
    value.is_a?(PartlyKnown) && value.known_comparison?(operator, other)
  end

  # Whether `value` is `absent`, one of ABSENT. An unknown value is taken for something
  # that's there.
  def answer_for_absent(value, absent, operator)
    return ["!=", "<>"].include?(operator) if value.is_a?(Unknown)
    return answer_for_nothing_chosen(value, absent, operator) if value.is_a?(NothingChosen)

    # `cart == empty`, when the data doesn't say whether the cart is empty. For `cart == nil`
    # that doesn't matter.
    is_empty = value.empty? if value.is_a?(ThemeObject) && !absent.nil?
    is_empty if is_empty.is_a?(Unknown)
  end

  # A setting where nothing is chosen is `blank`. Whether it's `nil` too, and so skips the
  # code in `{% if section.settings.product %}`, isn't documented. It's taken for `nil`, unlike
  # other unknown values: the code would find no product, and its errors would be wrong.
  def answer_for_nothing_chosen(value, absent, operator)
    return unless absent.nil?

    value.to_unknown
    !["!=", "<>"].include?(operator)
  end
end
Liquid::Condition.prepend(UnknownInConditions)

# Stands in for `render_to_output_buffer` in tags/case.rb, which runs every `when` that
# matches. Of those that only may match, just the first runs, as at most one of them would.
# Test: a_case_with_an_unknown_value_runs_one_branch
module UnknownInCases
  def render_to_output_buffer(context, output)
    has_match = false
    blocks.each do |branch|
      if branch.else?
        branch.attachment.render_to_output_buffer(context, output) unless has_match
        next
      end

      answer = branch.evaluate(context)
      next if !answer || (has_match && answer.is_a?(Unknown))

      has_match = true
      branch.attachment.render_to_output_buffer(context, output)
      return output if answer.is_a?(Unknown)
    end
    output
  end
end
Liquid::Case.prepend(UnknownInCases)

# Stands in for `render_to_output_buffer` in tags/for.rb. The gem would count one item, and
# so take `forloop.last` for known, and `offset: 1` would skip the only turn. How often the
# loop runs is noted as undecided, because what it assigns looks known.
# Tests for this and the next three: loops_over_an_unknown_value_run_once, and
# conditions_and_loops_that_an_unknown_value_decides_are_listed
module UnknownInLoops
  def render_to_output_buffer(context, output)
    list = Unknown.of_list(context.evaluate(collection_name))
    # An unknown `limit` or `offset` fails in the gem. That it was unknown has to be noted
    # before, or the theme gets the blame.
    [limit, from].each { |value| Unknown.of(context.evaluate(value)) }
    return super if list.nil?

    context.note_undecided
    # A loop inside this one looks here for `forloop.parentloop`.
    outer_loops = context.registers[:for_stack] ||= []
    outer_loops.push(list)
    context.stack({ "forloop" => list, variable_name => list }) do
      @for_block.render_to_output_buffer(context, output)
      # A `{% break %}` ends only this loop.
      context.pop_interrupt if context.interrupt?
    end
    outer_loops.pop
    output
  end
end
Liquid::For.prepend(UnknownInLoops)

# The same for tags/table_row.rb.
module UnknownInTableRows
  def render_to_output_buffer(context, output)
    list = Unknown.of_list(context.evaluate(collection_name))
    # As in the loops above, and for `cols`.
    attributes.each_value { |value| Unknown.of(context.evaluate(value)) }
    return super if list.nil?

    context.note_undecided
    output << "<tr class=\"row1\">\n<td class=\"col1\">"
    context.stack({ "tablerowloop" => list, variable_name => list }) do
      @body.render_to_output_buffer(context, output)
      context.pop_interrupt if context.interrupt?
    end
    output << "</td></tr>\n"
  end
end
Liquid::TableRow.prepend(UnknownInTableRows)

# Stands in for `render_to_output_buffer` in tags/render.rb and tags/include.rb, which render
# a snippet once for each item of a list. Without this, nothing would say that an unknown list
# has decided how often.
module UnknownInSnippetLoops
  def render_to_output_buffer(context, output)
    # `include` also goes through a list that is given as `with list`.
    may_loop = variable_name_expr && (for_loop? || is_a?(Liquid::Include))
    context.note_undecided if may_loop && Unknown.of_list(context.evaluate(variable_name_expr))
    super
  end
end
Liquid::Render.prepend(UnknownInSnippetLoops)
Liquid::Include.prepend(UnknownInSnippetLoops)

# Stands in for `to_liquid` in forloop_drop.rb, which gives the `forloop` that a file
# reads. In `{% render 'card' for list %}` the gem takes the length from `list.count`, and
# `Unknown#count` gives the unknown list itself. A length is never unknown in another way.
module UnknownInForloops
  def to_liquid
    length.is_a?(Unknown) ? length : super
  end
end
Liquid::ForloopDrop.prepend(UnknownInForloops)

# Stands in for `render_to_output_buffer` in tags/cycle.rb. In `{% cycle name: 'a', 'b' %}`
# the name says which cycle goes on, so without it the text is unknown.
# Test: an_unknown_value_leaves_the_rest_and_is_counted_once
module UnknownInCycles
  def render_to_output_buffer(context, output)
    name = Unknown.of(context.evaluate(@name))
    name ? output << name.to_s : super
  end
end
Liquid::Cycle.prepend(UnknownInCycles)

# Stands in for `evaluate` in range_lookup.rb, for `(1..number)`. Same test.
module UnknownInRanges
  def evaluate(context)
    Unknown.in([context.evaluate(start_obj), context.evaluate(end_obj)]) || super
  end
end
Liquid::RangeLookup.prepend(UnknownInRanges)

# Stands in for `render_to_output_buffer` in tags/capture.rb. Same test, and
# errors_that_shopify_does_not_print for what goes wrong inside.
module UnknownInCaptures
  def render_to_output_buffer(context, output)
    outer = context.captured_in
    context.captured_in = to
    super
    context.captured_in = outer
    variables = context.scopes.last
    variables[to] = Unknown.if_marked(variables[to])
    output
  end
end
Liquid::Capture.prepend(UnknownInCaptures)
