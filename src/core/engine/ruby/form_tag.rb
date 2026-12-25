# `{% form 'product', product, id: 'buy' %}`: https://shopify.dev/docs/api/liquid/tags/form
#
# The page shows the exact HTML for each type. The form is as on a page that was just opened:
# nothing has been sent, and there are no errors.

class FormTag < Liquid::Block
  def initialize(name, markup, parse_context)
    super
    parse_with_selected_parser(markup)
  rescue Liquid::SyntaxError
    # What Shopify accepts here isn't said. `gate check` reports what Shopify's rules refuse.
    @type = nil
  end

  # It prints its element also when there's nothing inside.
  def blank?
    false
  end

  def render_to_output_buffer(context, output)
    context.line_number = line_number
    type = context.evaluate(@type)
    # What's inside still renders, but nothing is known about the form around it.
    unless FormHtml::TYPES.key?(type)
      unknown = type.is_a?(Unknown) ? type : context.unknown("the form #{type || "without a type"}")
      output << unknown.to_s
      return context.stack({ "form" => unknown }) { super }
    end

    options = @options.transform_values { |value| context.evaluate(value) }
    html = FormHtml.new(type, context.evaluate(@object), options, context)
    output << html.start
    context.stack({ "form" => form(type, context) }) { super }
    output << html.end
  end

  private

  # https://shopify.dev/docs/api/liquid/objects/form
  # "If there are no errors, then `nil` is returned", and `posted_successfully?` is true "if the
  # form was submitted successfully", but always for an address.
  def form(type, context)
    properties = { "errors" => nil, "posted_successfully?" => type == "customer_address" }
    properties["password_needed"] = true if type == "customer_login"
    context.registers[:data].object_of("form", properties)
  end

  def strict2_parse(markup)
    parser = @parse_context.new_parser(markup)
    @type = safe_parse_expression(parser)
    @object = nil
    @options = {}
    while parser.consume?(:comma)
      if parser.look(:id) && parser.look(:colon, 1)
        name = parser.consume(:id)
        parser.consume(:colon)
        @options[name] = safe_parse_expression(parser)
      else
        @object = safe_parse_expression(parser)
      end
    end
    parser.consume(:end_of_string)
  end
end

# The HTML around the content of a form.
class FormHtml
  include FilterHelpers

  FILES = "multipart/form-data"
  # The attributes in Shopify's order, without those that all forms have. `{}` stands for what
  # comes from the object that the form is about.
  TYPES = {
    "activate_customer_password" => { "action" => "/account/activate" },
    "cart" => { "action" => "/cart", "id" => "cart_form", "class" => "shopify-cart-form", "enctype" => FILES },
    "contact" => { "action" => "/contact#contact_form", "id" => "contact_form", "class" => "contact-form" },
    "create_customer" => {
      "action" => "/account", "id" => "create_customer", "data-login-with-shop-sign-up" => "true"
    },
    "currency" => {
      "action" => "/cart/update", "id" => "currency_form", "class" => "shopify-currency-form", "enctype" => FILES
    },
    "customer" => { "action" => "/contact#contact_form", "id" => "contact_form", "class" => "contact-form" },
    "customer_address" => { "action" => "/account/addresses{}", "id" => "address_form_{}" },
    "customer_login" => {
      "action" => "/account/login", "id" => "customer_login", "data-login-with-shop-sign-in" => "true"
    },
    "guest_login" => { "action" => "/account/login", "id" => "customer_login_guest" },
    "localization" => {
      "action" => "/localization", "id" => "localization_form", "class" => "shopify-localization-form",
      "enctype" => FILES
    },
    "new_comment" => { "action" => "{}/comments#comment_form", "id" => "comment_form", "class" => "comment-form" },
    "product" => {
      "action" => "/cart/add", "id" => "product_form_{}", "class" => "shopify-product-form", "enctype" => FILES
    },
    "recover_customer_password" => { "action" => "/account/recover" },
    "reset_customer_password" => { "action" => "/account/reset" },
    "storefront_password" => {
      "action" => "/password", "id" => "login_form", "class" => "storefront-password-form"
    },
  }.freeze
  # These lead back to the page they're on, unless the theme says something else.
  BACK_TO_PAGE = ["currency", "localization"].freeze

  # `object` is what the form is about, such as a product. `options` are the theme's own
  # attributes, and `return_to`.
  def initialize(type, object, options, context)
    @type = type
    @context = context
    @options = options
    @from_object = value_from(object)
  end

  def start
    method = { "method" => "post", "action" => nil, "id" => nil, "accept-charset" => "UTF-8" }
    of_type = TYPES[@type].transform_values { |value| value.sub("{}") { @from_object.to_s } }
    # The page only shows it with the usual ID, which is what follows the `#`.
    if of_type["action"].include?("#") && @options.key?("id")
      of_type["action"] = unknown("the action of the form #{@type} with an id of its own")
    end
    attributes = method.merge(of_type, @options.except("return_to")).reject { |name, _| missing?(name, of_type) }
    "<form#{html_attributes(attributes)}>#{hidden("form_type", @type)}#{hidden("utf8", "✓")}#{more_inputs}"
  end

  def end
    last =
      case @type
      when "product" then "#{hidden("product-id", @from_object)}#{after_product_id}"
      when "guest_login" then hidden("guest", "true")
      end
    "#{last}</form>"
  end

  private

  # Some types have no `id`.
  def missing?(name, of_type)
    ["action", "id"].include?(name) && !of_type.key?(name) && !@options.key?(name)
  end

  def more_inputs
    method = hidden("_method", "put") if @type == "localization"
    goal = @options.fetch("return_to") { @context.path_of_page if BACK_TO_PAGE.include?(@type) }
    "#{method}#{hidden("return_to", goal) if goal}"
  end

  def hidden(name, value)
    "<input#{html_attributes({ "type" => "hidden", "name" => name, "value" => value })} />"
  end

  # In a section there's one more input on Shopify, and the page doesn't describe it.
  def after_product_id
    unknown("what follows product-id in the form of a section") if @context.part
  end

  # The part of the HTML that depends on the object.
  def value_from(object)
    return object if object.is_a?(Unknown)

    case @type
    when "product" then from(object, "product", "id")
    when "new_comment" then from(object, "article", "url")
    # The page shows only the form for a new address, and nothing tells that one from others.
    when "customer_address" then unknown("the form for the address of a customer")
    when "cart" then unknown("the form cart without a cart") unless of_type?(object, "cart")
    end
  end

  def from(object, type, property)
    return unknown("the form #{@type} without its #{type}") unless of_type?(object, type)

    @context.required(object, property)
  end

  def of_type?(object, type)
    object.is_a?(ThemeObject) && object.type_name == type
  end
end
