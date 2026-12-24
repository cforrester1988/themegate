# Reports names that don't exist, when a render asks for strict names.
#
# What is printed always comes from the gem, which takes such a name for nil and goes on.
# After a nil, the code here follows the name again, only to find the part that's missing.
#
# The gem has a strict mode too, but it's off inside `{% render %}`, takes names from
# shared objects for undefined, and drops the whole tag.

class Names
  # The filters whose first argument is a property, as in `products | map: "title"`.
  FILTERS = [
    "compact", "find", "find_index", "has", "map", "reject", "sort", "sort_natural", "sum", "uniq", "where",
  ].freeze

  def initialize(templates)
    @templates = templates
    @reported = Set.new
  end

  # `path` is the gem's object for a name with its properties, such as `product.title`.
  def check_path(path, context)
    line = @templates.line_of(path)
    name = path.name
    # The name itself can be computed, and is checked where it's evaluated.
    return unless name.is_a?(String)
    return report("undefined variable #{name}", "variable", context, line) unless variable?(name, context)

    object = context.find_variable(name)
    path.lookups.each_index do |place|
      # A name that exists can be without a value, and then nothing is known about it.
      return if object.nil?

      part = context.evaluate(path.lookups[place])
      if property?(object, part, context)
        object = object[part]
      # The gem takes `list.first` for a command, but `list["first"]` for a property.
      elsif path.lookup_command?(place) && command?(object, part)
        object = command_result(object, part)
      else
        # A computed name without a value is checked by itself.
        report_property(part, object, context, line) unless part.nil?
        return
      end
    end
  end

  def check_filter(filter, input, property, context)
    return unless FILTERS.include?(filter) && property.is_a?(String)

    # The gem's own list of what a filter works on.
    Liquid::StandardFilters::InputIterator.new(input, context).each do |item|
      next if item.nil? || property?(item, property, context)

      report_property(property, item, context, context.line_number)
    end
  end

  private

  def variable?(name, context)
    name == Liquid::Expression::SELF ||
      context.variable_defined?(name) ||
      @templates.declared_names(context.template_name).include?(name)
  end

  def property?(object, name, context)
    case object
    when Hash then object.key?(name)
    when ChosenList, AddressInSetting then name.is_a?(Integer) || object.key?(name)
    when Array then name.is_a?(Integer)
    # A setting that no schema defines is for the check `UndefinedSetting`.
    when Unknown, PartlyKnown, ObjectsByHandle, Settings, Closest, ClosestMetaobjects then true
    when ThemeObject then object.property?(name)
    # `self.title` is another way to write the variable `title`.
    when Liquid::SelfDrop then variable?(name, context)
    # An object of the gem, such as `forloop`.
    when Liquid::Drop then object.class.invokable?(name)
    else false
    end
  end

  # Whether the object has a size, a first or a last item.
  def command?(object, name)
    object.respond_to?(name) || (object.is_a?(String) && name != "size")
  end

  # The gem itself answers the first and last letter of a text. Ruby's texts can't.
  def command_result(object, name)
    return object.public_send(name) unless object.is_a?(String) && name != "size"

    name == "first" ? object[0].to_s : object[-1].to_s
  end

  def report_property(name, owner, context, line)
    report("undefined property #{name}", { property: describe_owner(owner) }, context, line)
  end

  # As `gate check` names them.
  def describe_owner(owner)
    case owner
    when String then "a text"
    when Numeric then "a number"
    when true, false then "a boolean"
    when Array then "a list"
    when ThemeObject then "the object `#{owner.type_name}`"
    when Liquid::ForloopDrop then "the object `forloop`"
    when Liquid::TablerowloopDrop then "the object `tablerowloop`"
    else "this value"
    end
  end

  # `kind` goes to gate with the error.
  def report(message, kind, context, line)
    # A loop comes here again on each turn.
    return unless @reported.add?([context.template_name, line, message])

    context.handle_error(UndefinedName.new(message, kind), line)
  end
end

# Extends the gem's variable_lookup.rb: each name in a theme is evaluated here.
module CheckedPath
  def evaluate(context)
    value = super
    context.registers[:names]&.check_path(self, context) if value.nil?
    value
  end
end
Liquid::VariableLookup.prepend(CheckedPath)
