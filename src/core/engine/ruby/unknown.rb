# Stands in for a value that gate can't know, such as the result of a filter that isn't
# built. It prints a marker with the cause, and what is read from it or made with it is
# unknown too.
#
# `RenderContext#unknown` makes one and notes where. The rules for tags and filters that
# meet one are in unknown_in_tags.rb and filter_calls.rb.

class Unknown
  MARK = "[unknown: "

  # The unknown value itself, or one in place of a result that is known only in other places
  # (partly_known.rb). nil for any other value.
  def self.of(value)
    case value
    when Unknown then value
    when PartlyKnown then value.to_unknown
    end
  end

  # The same for something that a loop goes through.
  def self.of_list(value)
    of(value) unless value.is_a?(PartlyKnown) && value.known_in_loop?
  end

  # The same, or the first one inside a list.
  def self.in(value)
    case value
    when Unknown, PartlyKnown then return self.of(value)
    when Hash then return self.in(value.values)
    when Array
      value.each do |item|
        found = self.in(item)
        return found if found
      end
    end
    nil
  end

  # A text with a marker in it was made with an unknown value, so it's unknown as well.
  # It still prints all of its text, so that the known parts stay on the page.
  def self.if_marked(value)
    value.is_a?(String) && value.include?(MARK) ? new(value) : value
  end

  def self.because(cause)
    # The marker can be printed inside an HTML attribute.
    new("#{MARK}#{cause.delete("<>\"&")}]")
  end

  def initialize(text)
    @text = text
  end

  def to_s
    @text
  end
  alias_method :inspect, :to_s

  # The gem calls the methods below, as it does for any object with properties.
  def to_liquid
    self
  end

  def [](_property)
    self
  end

  def key?(_property)
    true
  end

  # A loop runs once, so that the code in it is tried out.
  def each
    yield self
  end

  def count
    self
  end
end
