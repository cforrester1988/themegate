# Stands in for tags that the engine doesn't know. Liquid itself refuses the whole
# file then. This way only the tag is an error, and the rest still renders.
#
# A tag that Shopify has, but that isn't built here, is an unknown value instead of an
# error. What's inside it still renders.

class UnknownTag < Liquid::Tag
  # These give their content a variable of their own name, such as `form.errors`.
  WITH_VARIABLE = ["form", "paginate"].freeze

  def initialize(name, markup, parse_context)
    super
    # Noted here and not when it's rendered, because the tag can be in a part that isn't
    # rendered: in `{% if a %}{% elseif b %}` it's inside the `if`.
    parse_context.unknown_tags << self
  end

  # `file` is the one with the tag.
  def error_in(file)
    error = Liquid::SyntaxError.new("Unknown tag '#{tag_name}'")
    error.template_name = file
    error.line_number = line_number
    error
  end

  def render_to_output_buffer(context, output)
    raise error_in(context.template_name) unless context.registers[:shopify_tags].include?(tag_name)

    context.line_number = line_number
    value = context.unknown("the tag #{tag_name}")
    context.scopes.last[tag_name] = value if WITH_VARIABLE.include?(tag_name)
    output << value.to_s
  end
end

# The end of an unknown tag, such as `endform`. It's the same mistake as the start, so
# nothing is noted or printed for it.
class UnknownEndTag < Liquid::Tag
  # Without a start it's a mistake of its own.
  def self.parse(name, markup, tokenizer, parse_context)
    start = name.delete_prefix("end")
    return super if parse_context.unknown_tags.any? { |tag| tag.tag_name == start }

    UnknownTag.parse(name, markup, tokenizer, parse_context)
  end
end

# Extends the gem's environment.rb, which knows the class of each tag.
class ThemeEnvironment < Liquid::Environment
  # They belong to the tag around them. The gem asks that tag when it gets nil here.
  PARTS_OF_TAGS = ["else", "elsif", "when"].freeze

  def tag_for_name(name)
    known = super
    if known || PARTS_OF_TAGS.include?(name)
      known
    elsif !name.start_with?("end")
      UnknownTag
    elsif !tags.key?(name.delete_prefix("end"))
      UnknownEndTag
    end
  end
end
