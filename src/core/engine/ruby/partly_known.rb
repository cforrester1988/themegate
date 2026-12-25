# The rule for results of filters that are known in some places only, such as the brightness
# of white: Shopify's documentation shows that it can be compared, but not how it's printed.
#
# A class of such results includes `PartlyKnown`. Then a result is unknown everywhere: when
# it's printed, given to a filter, compared, looped over, or asked for its size. Each class
# says in which places it's known. The gem's own filters and tags would take it for an empty
# object or a number, and nobody would be told.
#
# `Unknown.of` and `Unknown.in` in unknown.rb ask here, and through them the rules for tags
# and filters. Test: results_with_a_class_of_their_own_are_unknown_elsewhere, in
# further_use_tests.rs. A new class needs a line there.

module PartlyKnown
  # Each class says in `cause` what isn't known about it.
  def to_unknown
    RenderContext.running.unknown(cause)
  end

  def known_in_filter?(_filter)
    false
  end

  # What a filter makes of it when that is known in some places too, else nil.
  def after_filter(_filter)
    nil
  end

  def known_comparison?(_operator, _other)
    false
  end

  def known_in_loop?
    false
  end

  def to_s
    to_unknown.to_s
  end

  def inspect
    to_s
  end

  # The gem calls the methods below, as in unknown.rb.
  def to_liquid
    self
  end

  def key?(_property)
    true
  end

  def [](_property)
    to_unknown
  end

  def each
    yield to_unknown
  end

  def count
    to_unknown
  end
end
