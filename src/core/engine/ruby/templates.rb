# The theme's Liquid files. Each one is parsed when a render first uses it.
#
# A file's name is its path without `.liquid`, as in Shopify's messages.

class Templates
  ENVIRONMENT = ThemeEnvironment.build(error_mode: :strict2) do |environment|
    AttachedFile::NAMES.each { |name| environment.register_tag(name, AttachedFile) }
  end
  # Shared, because each new one would read the gem's messages again.
  MESSAGES = Liquid::I18n.new

  # Where the gem keeps the snippets it has parsed.
  attr_reader :parsed_snippets

  # `files` has the text of each file by its path in the theme.
  def initialize(files)
    @texts = files.transform_keys { |path| path.delete_suffix(".liquid") }
    # Shopify finds `{% render 'Card' %}` in card.liquid too.
    @names = @texts.keys.to_h { |name| [name.downcase, name] }
    @parsed = {}
    @parsed_snippets = {}
    @declared_names = {}
  end

  def parsed(name)
    @parsed[name] ||= begin
      options = { environment: ENVIRONMENT, locale: MESSAGES, line_numbers: true }
      template_for(name).parse(text(name), LineTrackingParseContext.new(options))
    end
  end

  # The gem calls this for a snippet, and then `for` to get an empty template for it.
  def read_template_file(snippet)
    text(snippet_name(snippet))
  end

  def for(snippet)
    template_for(snippet_name(snippet))
  end

  # Names that a file can use although nothing has set them: the parameters in its
  # `{% doc %}`, and variables that only another branch of the file sets.
  def declared_names(name)
    @declared_names[name] ||= begin
      parameters = text(name).scan(/@param\s+(?:\{[^}]*\}\s*)?\[?([\w-]+)/)
      variables = text(name).scan(/\b(?:assign|capture|increment|decrement)\s+["']?([\w-]+)/)
      (parameters + variables).flatten
    end
  end

  private

  def text(name)
    @texts.fetch(name) { raise Liquid::FileSystemError, "Could not find asset #{name}.liquid" }
  end

  def snippet_name(snippet)
    name = "snippets/#{snippet.delete_suffix(".liquid")}"
    @names.fetch(name.downcase, name)
  end

  def template_for(name)
    Liquid::Template.new(environment: ENVIRONMENT).tap { |template| template.name = name }
  end
end
