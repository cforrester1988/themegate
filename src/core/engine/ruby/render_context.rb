# What the gem needs to know while it renders one file, and what gate adds to it: the line
# that runs, the lists of mistakes and unknown values, and which errors count.
#
# The classes here stand in for some of the gem's methods. `super` calls the gem's own.
# Each says which method it is, what goes wrong without it, and which test shows it. The
# tests are in unknown_tests.rs and tests.rs.

# A variable or property that doesn't exist (names.rb). `kind` tells gate which.
class UndefinedName < Liquid::UndefinedVariable
  attr_reader :kind

  def initialize(message, kind)
    super(message)
    @kind = kind
  end
end

# Stands in for methods in context.rb. The gem makes one context for each file:
# - `evaluate` gives the value of a name or a text. It notes who asked, so that errors and
#   unknown values get the right file and line.
#   Test: a_property_is_misspelled_or_only_left_out_of_the_data
# - `find_variable` looks up a name. Without it, a variable that the data lacks would pass
#   for nothing. Test: what_shopifys_list_may_lack_is_unknown
# - `new_isolated_subcontext` makes the context of a snippet. Without it, a misspelled
#   filter in a snippet would print its input. Test: snippets_know_the_same_filters
# - `handle_error` gets each error. Without it, an error that only comes from an unknown
#   value would be reported against the theme.
#   Tests: an_unknown_value_leaves_the_rest_and_is_counted_once, and
#   mistakes_beside_an_unknown_value_are_reported
class RenderContext < Liquid::Context
  include FilterCalls
  include GuessedNames

  class << self
    # The one that evaluated something last. The objects of the store are shared by all
    # files, so they ask here who is reading them.
    attr_accessor :running
  end

  # The line of what is evaluated now.
  attr_reader :line_number
  # The section or block (page_parts.rb) that is being rendered. nil for a file on its own.
  attr_accessor :part
  # The last unknown value that was read since the tag began which runs now, if any.
  attr_accessor :unknown_in_tag
  # For the condition that is worked out now: the answers taken for its unknown parts.
  attr_accessor :assumed_answers
  # The tag or output that runs now. nil for a file as a whole.
  attr_accessor :running_node
  # Whether an unknown value has decided that the code here runs at all. Shopify may never
  # come here with the values of this page, so an error here says nothing about the theme.
  attr_accessor :behind_undecided
  # The name in the `{% capture %}` around the code here, also around a snippet. nil without one.
  attr_accessor :captured_in

  # Makes an unknown value and notes the place, for gate to count.
  def unknown(cause)
    registers[:unknown_values] << { name: template_name, line: line_number, cause: cause }
    self.unknown_in_tag = Unknown.because(cause)
  end

  # A property that an object on Shopify always has a value for. The data can still have
  # `null` or an empty text there, and that isn't the theme's mistake.
  def required(object, property)
    value = object[property]
    return value unless value.nil? || value == ""

    unknown("#{object.type_name}.#{property}, which is nothing in the data")
  end

  # nil when it's known whether the two are equal. Shopify's documentation doesn't say how
  # an object compares with a text or a number.
  def unknown_comparison(left, right)
    left_object, right_object = [left, right].map { |side| [side].flatten.grep(ThemeObject).first }
    object = left_object || right_object
    return if object.nil?

    if left_object && right_object
      return if left_object.comparable_with?(right_object)
    else
      other = left_object ? right : left
      return if [nil, true, false, []].include?(other)
    end
    unknown("how #{object.type_name} compares with something else")
  end

  # Notes that an unknown value has decided whether the code of a tag runs, or how often.
  # `render_node` below ends `behind_undecided` with the tag.
  def note_undecided
    self.behind_undecided = true
    registers[:undecided_places] << { name: template_name, line: line_number }
  end

  # `kind` says to gate what sort of mistake it is.
  def mistake(kind, message)
    registers[:mistakes] << { kind: kind, name: template_name, line: line_number, message: message }
  end

  def path_of_page
    request = static_environments.first["request"]
    request ? request["path"] : unknown("request isn't in the data")
  end

  def evaluate(expression)
    RenderContext.running = self
    value = super
    self.unknown_in_tag = value if value.is_a?(Unknown)
    value
  end

  # Whether Shopify gives the name to every file, but the data doesn't have it.
  def missing_global?(name)
    # A snippet can read the `block` of a loop in its section. Without blocks there is no loop.
    return false if name == "block" && part && !part.has_blocks?

    registers[:global_names].include?(name) && !variable_defined?(name)
  end

  def find_variable(name, **options)
    return unknown("#{name} isn't in the data") if missing_global?(name)

    UnknownInData.known(super)
  end

  # The gem leaves the first setting out.
  def new_isolated_subcontext
    super.tap do |inner|
      inner.strict_filters = strict_filters
      inner.part = part
      inner.behind_undecided = behind_undecided
      inner.captured_in = captured_in
    end
  end

  # For the file of another part, or for a setting of it. All that goes wrong in a setting is
  # on the `line` of the template that has it, because JSON has no line breaks in a text.
  def subcontext_of(other_part, file, line: nil)
    new_isolated_subcontext.tap do |inner|
      inner.become(other_part, line)
      inner.template_name = file
    end
  end

  def line_number=(line)
    @line_number = @only_line || line
  end

  NAME_ERRORS = [UndefinedName, Liquid::UndefinedFilter].freeze
  # These don't depend on any value: a wrong name, a file that can't be parsed, and one that
  # isn't there. So they're mistakes also where a value is unknown.
  WITHOUT_VALUES = [*NAME_ERRORS, Liquid::SyntaxError, Liquid::FileSystemError].freeze

  # The gem prints what this gives back, unless the tag is one that prints nothing.
  def handle_error(error, line = nil)
    if @only_line && error.is_a?(Liquid::Error) && [nil, template_name].include?(error.template_name)
      error.line_number = @only_line
    end
    text = super(error, @only_line || line)
    raise OutputTooLong if error.is_a?(Liquid::MemoryError)

    # Not `error`: when Ruby code failed, the gem notes an error of its own instead.
    noted = errors.last
    # The gem's own list would keep every single error of a tag in a loop.
    errors.clear
    unless WITHOUT_VALUES.include?(error.class)
      excuse = excuse_for(error, noted)
      return excuse if excuse
    end
    note_error(noted, text)
    text
  end

  # What the tag prints when its error isn't a mistake of the theme, or may not be one. Else
  # nil.
  def excuse_for(error, noted)
    if unknown_in_tag
      # What the tag would have run or assigned is missing.
      note_undecided
      return unknown_in_tag.to_s
    end
    # `{% assign image = variant.image | image_url: width: 200 %}` is how a theme asks for a
    # picture that may be missing: Shopify prints nothing, and the variable isn't set.
    return "" if silent_node? && error.is_a?(NothingAsPicture)
    return if !behind_undecided || noted.is_a?(Liquid::InternalError)

    unknown("an error behind a condition or loop that an unknown value decided").to_s
  end

  # Whether Shopify leaves out the message when the tag that runs now fails. The gem decides
  # it in the same way, in `render_node` of block_body.rb: for `assign`, and for an `if` with
  # nothing to print in it.
  def silent_node?
    !running_node.nil? && !running_node.instance_of?(Liquid::Variable) && running_node.blank?
  end

  # `text` is the message as it's printed.
  def note_error(error, text)
    mistake = describe(error)
    if mistake[:kind] == "liquid" && !NAME_ERRORS.include?(error.class)
      if silent_node?
        mistake[:kind] = { silent: (running_node.to if running_node.respond_to?(:to)) }
      elsif captured_in
        mistake[:kind] = { captured: captured_in }
        registers[:captured_errors][text] = mistake
      end
    end
    registers[:mistakes] << mistake
  end

  # An error inside `{% capture %}` is only on the page when an output prints the variable.
  def note_printed(text)
    registers[:captured_errors].delete_if do |message, mistake|
      is_printed = text.include?(message)
      if is_printed
        registers[:mistakes].delete(mistake)
        registers[:mistakes] << { **mistake, kind: "liquid" }
      end
      is_printed
    end
  end

  # For the share of output tags with a known value.
  def count_output(is_known)
    registers[:outputs][is_known ? :known : :unknown] += 1
  end

  protected

  def become(part, line)
    self.part = part
    @static_environments = [part.variables].freeze
    @only_line = line
    self.line_number = line
  end
end

def describe(error)
  message = error.to_s(false)
  # The gem says only "internal" when Ruby code failed.
  cause = error.cause if error.is_a?(Liquid::InternalError)
  message = "#{message} (#{cause.class}: #{cause.message})" if cause
  kind =
    case error
    when UndefinedName then error.kind
    # A fault of gate, or of the gem. The theme isn't to blame for it.
    when Liquid::InternalError then "internal"
    else "liquid"
    end
  { kind: kind, name: error.template_name, line: error.line_number, message: message }
end

# Not a StandardError, because the gem would catch that and go on.
class OutputTooLong < Exception
  def message
    "it prints more than #{Templates::MOST_OUTPUT_BYTES / 1_000_000} MB. Is there a loop that never ends?"
  end
end

# Stands in for `render_node` in block_body.rb, which renders one tag or output, and
# catches its error. Without the first line, an unknown value read by one tag would hide the
# errors of all tags after it. Test: mistakes_beside_an_unknown_value_are_reported
# It also remembers which tag runs and ends what an undecided tag has begun.
# Tests: errors_that_shopify_does_not_print, and errors_behind_an_undecided_condition.
# And it counts the outputs. Test: output_tags_are_counted
# For the frames see early_exits.rb.
class ThemeBlockBody < Liquid::BlockBody
  # They can contain others, and only about 65 frames fit inside each other.
  NESTED = [Liquid::Block, Liquid::Render, Liquid::Include, ContentForTag].freeze

  private

  def render_node(context, output, node)
    context.unknown_in_tag = nil
    outer_node = context.running_node
    outer_is_undecided = context.behind_undecided
    context.running_node = node
    start = output.bytesize
    result = NESTED.any? { |type| node.is_a?(type) } ? super : in_own_frame { super }
    context.running_node = outer_node
    # `{% unless template contains 'product' %}{% continue %}{% endunless %}` decides about
    # what comes after it too, up to the end of the loop.
    is_guard = context.behind_undecided && context.registers[:file_system].leaves_loop?(node)
    context.behind_undecided = outer_is_undecided || is_guard
    note_output(context, output, start) if node.is_a?(Liquid::Variable) || node.is_a?(Liquid::Echo)
    result
  end

  # `start` is where the output of this one tag begins.
  def note_output(context, output, start)
    # Not `byteslice`: it shares its bytes with the output, and then the next text that is
    # added makes a copy of the whole page. `unpack1` forgets that the bytes are text.
    printed = output.unpack1("a*", offset: start).force_encoding(output.encoding)
    context.count_output(!printed.include?(Unknown::MARK))
    context.note_printed(printed) unless context.captured_in || context.registers[:captured_errors].empty?
  end
end

# Stands in for methods in variable.rb, which holds a value with its filters. Without
# `render`, an unknown value would have the line of an output before it.
# Tests: an_unknown_value_leaves_the_rest_and_is_counted_once, and
# a_byte_that_is_not_text_leaves_the_rest_of_the_file
module VariableForContext
  def render(context)
    context.line_number = line_number
    super
  end

  # `base64_decode` can give bytes that aren't text. Ruby refuses to put them beside a
  # letter like `é`, and that would stop the whole file.
  # And what gate renders apart prints a comment only here (page_tags.rb).
  def render_obj_to_output(value, output)
    value = value.printed(RenderContext.running) if value.is_a?(RenderedApart)
    if value.is_a?(String) && value.encoding == Encoding::BINARY
      value = value.dup.force_encoding(output.encoding)
    end
    super
  end
end
Liquid::Variable.prepend(VariableForContext)

# Stands in for `evaluate` in variable_lookup.rb, which reads names such as `product.title`.
# It sets the line for all that goes wrong while the name is read.
# Test: conditions_and_loops_that_an_unknown_value_decides_are_listed
module PathForContext
  def evaluate(context)
    context.line_number = context.registers[:file_system].line_of(self) || context.line_number
    value = super
    value.nil? ? unknown_key(context) : value
  end

  private

  # `list[key]` gives nil when the key is unknown.
  def unknown_key(context)
    Unknown.in([name, *lookups].map { |part| context.evaluate(part) })
  end
end
Liquid::VariableLookup.prepend(PathForContext)
