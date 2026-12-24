# Two ways in which Ruby for WebAssembly loses memory, and what is done against them.
#
# 1. A method written in C, as most of Ruby's own are, loses 24 KB for good each time its
#    block is left early: with `break`, `return` or an error. A loop in a theme can do that
#    40,000 times, and then the memory is full. So the methods that the gem leaves early
#    are here in Ruby, where nothing is lost.
#    There's a second reason for `Array#each` and `map`: Ruby crashes when about 65 calls
#    of C methods are inside each other. Liquid calls `each` for each `if`, `for` and
#    `render`, up to its own limit of 100, and `map` to look through a file's tags.
# 2. Each error that is rescued takes a part of the stack, and after about 40,000 Ruby
#    crashes. The part comes back when the C method around the `rescue` ends, so
#    `in_own_frame` puts one there.
#
# Both hold for gate's own Ruby code too: `break`, `return` and errors have to stay out of
# blocks for other methods than these.

# Runs the block inside a method written in C.
def in_own_frame
  result = nil
  1.upto(1) { result = yield }
  result
end

class Array
  def each
    return to_enum(:each) { size } unless block_given?

    index = 0
    while index < size
      yield self[index]
      index += 1
    end
    self
  end

  def map
    return to_enum(:map) { size } unless block_given?

    results = []
    each { |item| results << yield(item) }
    results
  end

  def each_index
    return to_enum(:each_index) { size } unless block_given?

    index = 0
    while index < size
      yield index
      index += 1
    end
    self
  end
end

class Hash
  def each
    return to_enum(:each) { size } unless block_given?

    to_a.each { |pair| yield pair }
    self
  end

  # In C this one leaves `each` early.
  def first(*count)
    to_a.first(*count)
  end
end

class Range
  alias_method :each_of_any_kind, :each

  # Liquid only has ranges of whole numbers.
  def each(&block)
    return each_of_any_kind(&block) unless block && self.begin.is_a?(Integer) && self.end.is_a?(Integer)

    number = self.begin
    last = exclude_end? ? self.end - 1 : self.end
    while number <= last
      yield number
      number += 1
    end
    self
  end
end

# What the filters call on their list. They leave it early when an item isn't an object,
# as in `where: "price"` on a list of numbers.
module ListForFilters
  def map
    return super unless block_given?

    results = []
    each { |item| results << yield(item) }
    results
  end

  def select
    return super unless block_given?

    chosen = []
    each { |item| chosen << item if yield(item) }
    chosen
  end

  def reject
    return super unless block_given?

    select { |item| !yield(item) }
  end

  def all?
    return super unless block_given?

    each { |item| return false unless yield(item) }
    true
  end

  def any?
    return super unless block_given?

    each { |item| return true if yield(item) }
    false
  end

  def find
    each { |item| return item if yield(item) }
    nil
  end

  def find_index
    index = 0
    each do |item|
      return index if yield(item)

      index += 1
    end
    nil
  end

  def uniq
    return super unless block_given?

    items = {}
    each do |item|
      value = yield(Liquid::Utils.to_liquid_value(item))
      items[value] = item unless items.key?(value)
    end
    items.values
  end
end
