# Stands in for tags that the engine doesn't know. Liquid itself refuses the whole
# file then. This way only the tag is an error, and the rest still renders.

class UnknownTagError < Liquid::SyntaxError
  attr_reader :tag

  def initialize(tag)
    super("Unknown tag '#{tag}'")
    @tag = tag
  end
end

class UnknownTag < Liquid::Tag
  def render_to_output_buffer(_context, _output)
    raise UnknownTagError, tag_name
  end
end

# The end of an unknown tag, such as `endform`. It's the same mistake as its start,
# so it's an error only when there was no start.
class UnknownEndTag < Liquid::Tag
  def render_to_output_buffer(context, output)
    start = tag_name.delete_prefix("end")
    reported = context.errors.any? do |error|
      error.is_a?(UnknownTagError) && error.tag == start && error.template_name == context.template_name
    end
    raise UnknownTagError, tag_name unless reported

    output
  end
end

class ThemeEnvironment < Liquid::Environment
  # The gem asks for these like for a tag, and `nil` tells it that the tag around them
  # has to deal with them.
  PARTS_OF_TAGS = ["else", "elsif", "when"].freeze

  def tag_for_name(name)
    known = super
    return known if known || PARTS_OF_TAGS.include?(name)
    return UnknownTag unless name.start_with?("end")

    ends_known_tag = tags.key?(name.delete_prefix("end"))
    ends_known_tag ? nil : UnknownEndTag
  end
end
