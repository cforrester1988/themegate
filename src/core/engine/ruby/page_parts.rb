# The parts that a page is built from: a section, and the theme blocks inside it. gate has
# decided what is in each, and here they get their HTML element and find what's around them.

class PagePart
  # What the Liquid gives this block, such as `closest.product: product`.
  attr_reader :given

  # `values` comes from gate. `around` is the part that this one stands in, and nil for a
  # section. `page` has what all files of the page can read.
  def initialize(values, page, data, around: nil, given: {})
    @values = values
    @page = page
    @data = data
    @around = around
    @given = given
    @being_read = []
  end

  # `section` or `block`, as Liquid reads it.
  def object
    @object ||= @data.read({
      **@values["properties"],
      "$type" => @around ? "block" : "section",
      "id" => id,
      "settings" => settings,
      "blocks" => readable_blocks,
    })
  end

  # What a file of this part can read without being given it.
  def variables
    @variables ||= begin
      around = @around ? @around.variables : @page
      around.merge((@around ? "block" : "section") => object, "closest" => Closest.new(self))
    end
  end

  # The blocks that a merchant has put in here, in their order.
  def blocks(given = {})
    @values["blocks"].map { |block| part_inside(block, given) }
  end

  def has_blocks?
    @values["blocks"].any?
  end

  def block_with(id)
    blocks.find { |block| block.id == id }
  end

  # A block that the Liquid places. The template only has it when a merchant has changed it,
  # and otherwise it has the values of its schema.
  def static_block(type, id, given)
    saved = @values["static_blocks"][id]
    unchanged = @data.unchanged_block(type, id)
    # An app's block, or one that the theme doesn't have.
    return RenderContext.running.unknown("the block #{type}") if unchanged.nil?
    return part_inside(unchanged, given) if saved.nil?

    if saved["properties"]["type"] != type
      return RenderContext.running.unknown("the static block #{id}, which has another type in the template")
    end
    part_inside(saved, given)
  end

  # Shopify makes these up, and only says that they can change. Here they're made of the
  # names in the template, so that every run gives the same.
  def id
    @around ? "#{@around.id}__#{@values["name"]}" : @values["name"]
  end

  # The name of the file, such as `blocks/text`. nil for a block that has none.
  def file
    @values["file"]
  end

  def cause_without_file
    @values["cause_without_file"]
  end

  def hidden?
    @values["hidden"]
  end

  # https://shopify.dev/docs/storefronts/themes/architecture/sections/section-schema#tag
  # https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/schema#tag
  def print_in_element(output)
    element = @values["element"]
    return yield if element.nil?

    kind = @around ? "shopify-block" : "shopify-section"
    classes = [kind, element["class"]].compact.join(" ")
    output << "<#{element["tag"]} id=\"#{kind}-#{id}\" class=\"#{classes}\">"
    yield
    output << "</#{element["tag"]}>"
  end

  # `closest.product` and the like. `kind` is `product`. The order is documented:
  # "1. The closest Liquid context setter of the specified type
  #  2. The closest ancestor block setting of the specified type
  #  3. The section resource settings of the specified type
  #  4. The template resource if it's of the specified type"
  # https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/dynamic-sources#usage-in-theme-block-presets
  #
  # The same page says that a setting without a product still hides the ones further out.
  def closest(kind)
    giver = first_part { |part| part.given.key?(kind) }
    return giver.given[kind] if giver

    owner = first_part { |part| part.settings_with(kind).any? }
    return @page[kind] if owner.nil?

    ids = owner.settings_with(kind)
    return RenderContext.running.unknown("closest.#{kind} beside several #{kind} settings") if ids.size > 1

    owner.settings[ids.first]
  end

  # A block's own product setting can hold `{{ closest.product }}`. That can't mean the setting
  # itself, so `settings_with` leaves a setting out for as long as it's being read here.
  def while_reading(id)
    @being_read.push(id)
    yield
  ensure
    @being_read.pop
  end

  protected

  def settings
    @settings ||= Settings.new(@values["settings"], @data, self)
  end

  # The IDs of the settings that pick an object of this kind, whether or not one is picked.
  def settings_with(kind)
    @values["resources"].fetch(kind, []) - @being_read
  end

  # This part or the nearest around it that fits, or nil.
  def first_part(&fits)
    return self if fits.call(self)

    @around&.first_part(&fits)
  end

  private

  # `section.blocks`. No page says whether the blocks that the Liquid places are among them.
  def readable_blocks
    return blocks.map(&:object) if @values["static_blocks"].empty?

    UnknownInData.new("section.blocks beside static blocks")
  end

  def part_inside(values, given)
    PagePart.new(values, @page, @data, around: self, given: given)
  end
end

# https://shopify.dev/docs/api/liquid/objects/closest
class Closest
  include PartlyKnown

  KINDS = ["article", "blog", "collection", "page", "product"].freeze

  def initialize(part)
    @part = part
  end

  def cause
    "what closest is by itself"
  end

  def key?(kind)
    kind == "metaobject" || KINDS.include?(kind)
  end

  def [](kind)
    return ClosestMetaobjects.new(@part) if kind == "metaobject"

    found = UnknownInData.known(@part.closest(kind))
    found.nil? ? NothingChosen.new(kind) : found
  end
end

# `closest.metaobject` has one object for each type of metaobject.
class ClosestMetaobjects
  include PartlyKnown

  def initialize(part)
    @part = part
  end

  def cause
    "what closest.metaobject is by itself"
  end

  def [](type)
    @part.closest("metaobject.#{type}") || RenderContext.running.unknown("closest.metaobject")
  end
end
