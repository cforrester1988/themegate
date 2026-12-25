# `{% paginate collection.products by 12 %}`: https://shopify.dev/docs/api/liquid/tags/paginate
#
# gate renders the first page of the list. Inside the tag, the list has only the items of that
# page, also for the snippets there.

class PaginateTag < Liquid::Block
  # The properties that can be paginated, by the type of their object. There are also
  # `collections`, `pages`, and the settings that hold a list.
  LISTS = {
    "article" => ["comments"],
    "blog" => ["articles"],
    "collection" => ["products"],
    "customer" => ["addresses", "orders"],
    "metaobject_definition" => ["values"],
    "product" => ["variants"],
    "search" => ["results"],
  }.freeze
  PAGE_SIZES = (1..250)
  # With so few pages, the page's examples show a link to each of them. How many there are
  # around the current page with more, or with `window_size`, isn't said.
  MOST_LINKS = 4

  def initialize(name, markup, parse_context)
    super
    parse_with_selected_parser(markup)
  rescue Liquid::SyntaxError
    # As in form_tag.rb. The list can be known all the same, when the mistake comes after it.
    @size = nil
  end

  def render_to_output_buffer(context, output)
    context.line_number = line_number
    owner, property = owner_and_property(context)
    size = context.evaluate(@size)
    list = list_of(owner, property, context)
    unless list.is_a?(Unknown) || (size.is_a?(Integer) && PAGE_SIZES.cover?(size))
      list = size.is_a?(Unknown) ? size : context.unknown("paginate by something else than 1 to 250")
    end

    # How many items the page has isn't known, so the whole list isn't either in here.
    is_unknown = list.is_a?(Unknown)
    items = is_unknown ? list : list.first(size)
    pagination = is_unknown ? list : paginate(list, size, owner.is_a?(Settings), context)
    context.stack({ "paginate" => pagination }) do
      owner.respond_to?(:with_only) ? owner.with_only(property, items) { super } : super
    end
  end

  private

  # What the tag names, in two parts: `collection` and `products` for `collection.products`,
  # and `collections` with nil.
  def owner_and_property(context)
    is_path = @list.is_a?(Liquid::VariableLookup) && @list.lookups.any?
    return [context.evaluate(@list), nil] unless is_path

    *steps, property = @list.lookups.map { |step| context.evaluate(step) }
    # For `section.settings.collection.products`, from `section` to the collection.
    owner = context.find_variable(context.evaluate(@list.name))
    steps.each { |step| owner = owner.respond_to?(:key?) ? owner[step] : nil }
    [owner, property]
  end

  def list_of(owner, property, context)
    return owner if owner.is_a?(Unknown)

    list =
      case owner
      when ObjectsByHandle then owner.to_a if property.nil?
      when Settings then owner[property]
      when ThemeObject then owner[property] if LISTS.fetch(owner.type_name, []).include?(property)
      end
    return list if list.is_a?(Array)

    Unknown.of(list) || context.unknown("paginate over something else than a list of the store")
  end

  # https://shopify.dev/docs/api/liquid/objects/paginate
  def paginate(list, size, is_setting, context)
    pages = (list.size.to_f / size).ceil
    # "A unique key is appended to page" for a list in a setting.
    parameter = is_setting ? UnknownInData.new("the page_param of a list in a setting") : "page"
    links = PageLinks.new(parameter, context)
    properties = {
      "current_offset" => 0, "current_page" => 1, "items" => list.size, "page_size" => size,
      "page_param" => parameter,
      "pages" => pages.zero? ? UnknownInData.new("paginate.pages of an empty list") : pages,
      # "The pagination part to go to the next page", and there may be none.
      "next" => (links.to(2) if pages > 1), "previous" => nil,
      "parts" => parts(pages, links),
    }
    context.registers[:data].object_of("paginate", properties)
  end

  def parts(pages, links)
    return UnknownInData.new("paginate.parts with window_size") if @options.key?("window_size")
    return UnknownInData.new("paginate.parts of #{pages > 1 ? "many pages" : "a single page"}") unless (2..MOST_LINKS).cover?(pages)

    [links.current(1), *(2..pages).map { |page| links.to(page, title: page.to_s) }]
  end

  def strict2_parse(markup)
    parser = @parse_context.new_parser(markup)
    @list = safe_parse_expression(parser)
    raise Liquid::SyntaxError, "paginate needs `by` and the number of items on a page" unless parser.id?("by")

    @size = safe_parse_expression(parser)
    @options = {}
    parser.consume?(:comma)
    while parser.look(:id)
      name = parser.consume(:id)
      parser.consume(:colon)
      @options[name] = safe_parse_expression(parser)
      parser.consume?(:comma)
    end
    parser.consume(:end_of_string)
  end
end

# The parts of a pagination: https://shopify.dev/docs/api/liquid/objects/part
class PageLinks
  def initialize(parameter, context)
    @parameter = parameter
    @context = context
  end

  def current(page)
    @context.registers[:data].object_of("part", { "is_link" => false, "title" => page.to_s })
  end

  # Without a title it's `next`. What that has as its title isn't said.
  def to(page, title: nil)
    properties = { "is_link" => true, "url" => address(page) }
    properties["title"] = title if title
    @context.registers[:data].object_of("part", properties)
  end

  private

  # "It consists of the current page URL path with the pagination parameter".
  def address(page)
    path = @context.static_environments.first["request"]&.[]("path")
    return UnknownInData.new("the address of a pagination link") unless path.is_a?(String) && @parameter.is_a?(String)

    "#{path}?#{@parameter}=#{page}"
  end
end
