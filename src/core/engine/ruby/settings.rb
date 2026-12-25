# The settings of a theme, a section or a block, as a file reads them: `block.settings.text`.
#
# gate has worked out each value before. What's left is the Liquid in some of them, such as
# `{{ closest.product.title }}`, because the same block can stand in a loop and have another
# product on each turn.

class Settings
  include PartlyKnown

  # `part` is the section or block (page_parts.rb) that has the settings, and nil for the
  # theme's own.
  def initialize(values, data, part = nil)
    @values = values
    @data = data
    @part = part
    @read = {}
    @read_in_doubt = {}
  end

  def cause
    "what all settings together are"
  end

  def [](id)
    return id if id.is_a?(Unknown)

    # Behind an undecided condition, an error in the setting isn't noted, so it's read again
    # elsewhere.
    in_doubt = RenderContext.running.behind_undecided && !@read.key?(id)
    values = in_doubt ? @read_in_doubt : @read
    values[id] = read(id) unless values.key?(id)
    UnknownInData.known(values[id])
  end

  # As in ThemeObject (theme_data.rb).
  def with_only(id, items)
    before = @read
    @read = before.merge(id => items.is_a?(Unknown) ? items : ChosenList.new(items))
    yield
  ensure
    @read = before
  end

  # Whether a schema defines the setting. It can still be without a value.
  def key?(id)
    id.is_a?(Unknown) || @values.key?(id)
  end

  private

  def read(id)
    value = @values[id]
    return @data.read(value) unless value.is_a?(Hash) && value.key?("$liquid")

    # The page only shows it for sections and blocks.
    return UnknownInData.new("Liquid in a setting of the theme itself") if @part.nil?

    result = @part.while_reading(id) { LiquidInSetting.new(value, @part).result }
    # `{{ closest.product }}` on a page without a product.
    [nil, ""].include?(result) ? @data.read(value["without_value"]) : result
  end
end

# The Liquid in a setting. It has the place in the template where the setting is written,
# because a mistake in it isn't one in the file that reads the setting.
class LiquidInSetting
  # `written` comes from gate, with the Liquid and the rest that is read here.
  def initialize(written, part)
    @written = written
    @part = part
  end

  def result
    reader = RenderContext.running
    context = reader.subcontext_of(@part, @written["file"], line: @written["line"])
    # Settings with Liquid of their own can't see those of the theme:
    # https://shopify.dev/docs/storefronts/themes/architecture/settings/input-settings#limitations
    context["settings"] = nil if @written["kind"] == "liquid"
    case @written["kind"]
    when "text", "liquid" then text(context)
    when "address" then address(value(context))
    when "list" then list(value(context))
    else value(context)
    end
  ensure
    RenderContext.running = reader
  end

  private

  def text(context)
    template = Liquid::Template.new(environment: Templates::ENVIRONMENT)
    template.parse(@written["$liquid"], parse_context)
    Unknown.if_marked(template.render(context))
  rescue Liquid::Error => error
    # Shopify prints the message in place of the setting.
    context.handle_error(error)
  end

  # The value itself, such as a product, and not what it prints. gate only asks for it when
  # the setting is a single output.
  def value(context)
    output = Liquid::Template.new(environment: Templates::ENVIRONMENT)
    output.parse(@written["$liquid"], parse_context)
    found = output.root.nodelist.first.render(context)
    # Such a setting prints the object's handle, wherever the object came from.
    found.is_a?(ThemeObject) ? ChosenObject.of(found) : found
  rescue Liquid::Error => error
    # What the setting is then, isn't documented.
    context.handle_error(error)
    context.unknown("a setting with a mistake in its Liquid")
  end

  # "A path from a dynamic source, such as `{{ page.url }}`, also returns `relative_link`."
  def address(found)
    found.is_a?(String) ? AddressInSetting.new(found, { "type" => "relative_link", "object" => nil }) : found
  end

  def list(found)
    found.is_a?(Array) ? ChosenList.new(found.map { |one| one.is_a?(ThemeObject) ? ChosenObject.of(one) : one }) : found
  end

  def parse_context
    context = ThemeParseContext.new(environment: Templates::ENVIRONMENT, line_numbers: true)
    context.unknown_tags = []
    context
  end
end
