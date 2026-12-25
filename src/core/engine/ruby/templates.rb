# The theme's Liquid files. Each one is parsed when a render first uses it, and kept for
# the renders after it.
#
# A file's name is its path without `.liquid`, as in Shopify's messages.

class Templates
  MOST_OUTPUT_BYTES = 10_000_000

  FILTERS = [
    AssetFilters, CartFilters, ColorFilters, DateFilters, ExternalVideoFilters, FontFilters,
    FormFilters, HandleFilters, ImageFilters, JsonFilters, MetafieldFilters, MoneyFilters,
    PaginationFilters, PlaceholderFilters, StandardEventFilters, TranslationFilters,
  ].freeze

  ENVIRONMENT = ThemeEnvironment.build(error_mode: :strict2) do |environment|
    AttachedFile::NAMES.each { |name| environment.register_tag(name, AttachedFile) }
    environment.register_tag("style", StyleTag)
    environment.register_tag("content_for", ContentForTag)
    environment.register_tag("render", RenderTag)
    environment.register_tag("form", FormTag)
    environment.register_tag("paginate", PaginateTag)
    ["section", "sections"].each { |name| environment.register_tag(name, SectionTag) }
    environment.register_tag("layout", LayoutTag)
    FILTERS.each { |filters| environment.register_filter(filters) }
    environment.default_resource_limits = { render_length_limit: MOST_OUTPUT_BYTES }
  end

  # Notes when a file begins to render. The gem loads the snippet of `{% render 'card' for
  # list %}` also when the list is empty, and then none of its code runs.
  class FileTemplate < Liquid::Template
    def render(context, **options)
      context.registers[:file_system].begun_files << name
      super
    end
  end

  # `error` is there instead of `template` when the file can't be parsed.
  ParsedFile = Struct.new(:template, :error, :unknown_tags, :trims_next_file)

  # `files` has the text of each file by its path in the theme.
  def initialize(files)
    @texts = files.transform_keys { |path| path.delete_suffix(".liquid") }
    # Shopify finds `{% render 'Card' %}` in card.liquid too.
    @names = @texts.keys.to_h { |name| [name.downcase, name] }
    @parse_context = ThemeParseContext.new(environment: ENVIRONMENT, line_numbers: true)
    @parsed_files = {}
    @declared_names = {}
    @names_set_in = {}.compare_by_identity
    @leaves_loop = {}.compare_by_identity
    start_render
  end

  # The names of the files that this render has come to.
  attr_reader :begun_files

  def start_render
    @used_files = {}
    @begun_files = Set.new
    @parse_context.trim_whitespace = false
  end

  # In the gem, `-%}` or `-}}` at the very end of a file also trims the start of the file
  # that is parsed after it. So a file is kept twice if need be, trimmed and not, and
  # each render gives the same text as if it were the first.
  def parsed(name)
    trimmed = @parse_context.trim_whitespace
    file = @parsed_files[[name, trimmed]] ||= parse(name)
    @parse_context.trim_whitespace = file.trims_next_file
    @used_files[name] = file
    return file.template if file.error.nil?

    @begun_files << name
    # A copy, because the gem adds the place where the file was used.
    raise file.error.dup
  end

  # Tags that Shopify doesn't have, in all files of this render, run or not.
  def misspelled_tags(shopify_tags)
    @used_files.flat_map do |name, file|
      misspelled = file.unknown_tags.reject { |tag| shopify_tags.include?(tag.tag_name) }
      misspelled.map { |tag| tag.error_in(name) }
    end
  end

  # Names that a file can use although nothing has set them: the parameters in its
  # `{% doc %}`, and variables that only another branch of the file sets.
  def declared_names(name)
    # Liquid in a setting is in a JSON file, which declares nothing.
    @declared_names[name] ||= @used_files.key?(name) ? names_in(@used_files[name].template) : []
  end

  # The variables that a tag sets, in any of its branches.
  def names_set_in(tag)
    @names_set_in[tag] ||= [].tap { |names| visitor_for_names(tag, names).visit }
  end

  # Whether a `break` or `continue` in this tag ends a loop around it.
  def leaves_loop?(tag)
    @leaves_loop.fetch(tag) { @leaves_loop[tag] = find_loop_exit(tag) }
  end

  def line_of(expression)
    @parse_context.expressions.line_of(expression)
  end

  # The gem's partial_cache.rb calls this for a snippet that this render hasn't used yet,
  # then `for`, and then `parse` of what it got.
  def read_template_file(snippet)
    text(snippet_name(snippet))
  end

  def for(snippet)
    Snippet.new(snippet_name(snippet), self)
  end

  # Takes the place of the gem's empty template. The gem hands it the text and the parse
  # context, but `parsed` has both already, and may have parsed the file before.
  Snippet = Struct.new(:name, :templates) do
    def parse(_text, _parse_context)
      templates.parsed(name)
    end
  end

  private

  def parse(name)
    template = FileTemplate.new(environment: ENVIRONMENT)
    template.name = name
    @parse_context.unknown_tags = []
    begin
      template.parse(text(name), @parse_context)
    rescue Liquid::Error => error
      template = nil
    end
    ParsedFile.new(template, error, @parse_context.unknown_tags, @parse_context.trim_whitespace)
  end

  def text(name)
    @texts[name] || raise(Liquid::FileSystemError, "Could not find asset #{name}.liquid")
  end

  def snippet_name(snippet)
    name = "snippets/#{snippet.delete_suffix(".liquid")}"
    @names.fetch(name.downcase, name)
  end

  def names_in(template)
    names = []
    visitor = visitor_for_names(template.root, names)
    visitor.add_callback_for(Liquid::Doc) do |tag|
      names.concat(tag.nodelist.first.scan(/@param\s+(?:\{[^}]*\}\s*)?\[?([\w-]+)/).flatten)
    end
    visitor.visit
    names
  end

  def find_loop_exit(node)
    return true if node.is_a?(Liquid::Break) || node.is_a?(Liquid::Continue)
    # Those in a loop end only that one.
    return false if node.is_a?(Liquid::For) || node.is_a?(Liquid::TableRow) || !node.respond_to?(:nodelist)

    node.nodelist.to_a.map { |inner| find_loop_exit(inner) }.include?(true)
  end

  def visitor_for_names(node, names)
    visitor = Liquid::ParseTreeVisitor.for(node)
    visitor.add_callback_for(Liquid::Assign, Liquid::Capture) { |tag| names << tag.to }
    visitor.add_callback_for(Liquid::Increment, Liquid::Decrement) { |tag| names << tag.variable_name }
    visitor
  end
end
