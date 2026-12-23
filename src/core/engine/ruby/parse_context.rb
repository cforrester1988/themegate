# What the gem needs to know while it parses, and what gate wants to know afterwards:
# the line of each expression, and the tags that nobody knows. Extends the gem's
# parse_context.rb.

class ThemeParseContext < Liquid::ParseContext
  attr_reader :expressions
  attr_accessor :unknown_tags

  def initialize(options)
    @expressions = ExpressionsByLine.new(self)
    super(options.merge(expression_cache: @expressions))
  end

  def new_block_body
    ThemeBlockBody.new
  end
end

# Extends the gem's block_body.rb, which catches the errors of each tag.
class ThemeBlockBody < Liquid::BlockBody
  # They can contain others, and only about 65 frames fit inside each other.
  NESTED = [Liquid::Block, Liquid::Render, Liquid::Include].freeze

  private

  def render_node(context, output, node)
    return super if NESTED.any? { |type| node.is_a?(type) }

    in_own_frame { super }
  end
end

# The gem keeps each expression that it has parsed, such as `product.title`, and uses it
# again for the same text. But an expression doesn't know its line, and errors need it.
# So here each line has its own.
class ExpressionsByLine
  def initialize(parse_context)
    @parse_context = parse_context
    @expressions = {}
    # Two expressions that look the same are different keys here.
    @lines = {}.compare_by_identity
  end

  def line_of(expression)
    @lines[expression]
  end

  # The gem's expression.rb uses these three.
  def key?(text)
    @expressions.key?([@parse_context.line_number, text])
  end

  def [](text)
    @expressions[[@parse_context.line_number, text]]
  end

  def []=(text, expression)
    @lines[expression] = @parse_context.line_number
    @expressions[[@parse_context.line_number, text]] = expression
  end
end
