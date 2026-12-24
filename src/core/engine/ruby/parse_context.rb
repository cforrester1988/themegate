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

  # The gem calls this for the content of each file and each block.
  def new_block_body
    ThemeBlockBody.new
  end
end

# The gem keeps each expression that it has parsed, such as `product.title`, and uses it
# again for the same text. But an expression doesn't know its line, and errors need it.
# So here each line has its own.
class ExpressionsByLine
  def initialize(parse_context)
    @parse_context = parse_context
    @expressions = {}
    # Two lists that look the same are different keys here.
    @lines = {}.compare_by_identity
  end

  # `path` is a name with its properties. Its list of properties stands for it, because
  # `{% cycle %}` works with a copy of the path, and the copy has the same list.
  def line_of(path)
    @lines[path.lookups]
  end

  # The gem's expression.rb uses these three.
  def key?(text)
    @expressions.key?([@parse_context.line_number, text])
  end

  def [](text)
    @expressions[[@parse_context.line_number, text]]
  end

  def []=(text, expression)
    @lines[expression.lookups] = @parse_context.line_number if expression.is_a?(Liquid::VariableLookup)
    @expressions[[@parse_context.line_number, text]] = expression
  end
end
