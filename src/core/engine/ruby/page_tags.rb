# The tags that a layout or a Liquid template puts a page together with. gate renders each
# section by itself, so in its place there's only a comment. gate also gets to know that the
# tag ran on this page, because a section behind a condition may not be a part of it.

# `{% section 'header' %}` and `{% sections 'header-group' %}`:
# https://shopify.dev/docs/api/liquid/tags/section
class SectionTag < Liquid::Tag
  A_NAME = /\A\s*(?:'([^']+)'|"([^"]+)")\s*\z/

  def initialize(name, markup, parse_context)
    super
    @file = markup[A_NAME, 1] || markup[A_NAME, 2]
  end

  def render_to_output_buffer(context, output)
    context.line_number = line_number
    # The page says nothing about either.
    return output << context.unknown("#{tag_name} without a plain name").to_s if @file.nil?
    return output << context.unknown("#{tag_name} inside of a section").to_s if context.part

    file = "sections/#{@file}"
    asked_for = context.registers[:asked_for]
    asked_for[file] = asked_for.fetch(file, true) && !!context.behind_undecided
    output << RenderedApart.new(file).to_s
  end
end

# `{% layout 'password' %}`: https://shopify.dev/docs/api/liquid/tags/layout
# gate has read it before.
class LayoutTag < Liquid::Tag
  def render_to_output_buffer(_context, output)
    output
  end

  def blank?
    true
  end
end

# What gate renders by itself, such as `content_for_layout`. It prints a comment, and is
# unknown as a value that the theme looks into.
class RenderedApart
  include PartlyKnown

  # `around` is the HTML for the template's `wrapper`, with a place for the comment.
  def initialize(what, around = "%s")
    @what = what
    @around = around
  end

  def cause
    "the text of #{@what}"
  end

  def to_s
    return to_unknown.to_s if RenderContext.running.captured_in

    @around.sub("%s") { "<!-- #{@what} -->" }
  end
end
