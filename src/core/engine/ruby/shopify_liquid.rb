# Loads Shopify's liquid gem, unchanged. Before that it evens out what this Ruby does
# otherwise than the one on Shopify's servers, because it's older, runs in 32 bits and
# sees no files.

require "strscan"

# The gem asks for strscan 3.1.1, and Ruby 3.3 has 3.0.9, without these two.
class StringScanner
  def peek_byte
    string.getbyte(pos)
  end

  def scan_byte
    byte = string.getbyte(pos)
    self.pos += 1 if byte
    byte
  end
end

class Array
  # Ruby 3.4 writes this method in Ruby, and 3.3 in C. In WebAssembly Ruby crashes when
  # about 65 calls of a C method are inside each other, and Liquid calls this one for
  # each `if`, `for` and `render`. Liquid's own limit is 100, with a proper message.
  def each
    return to_enum(:each) { size } unless block_given?

    index = 0
    while index < size
      yield self[index]
      index += 1
    end
    self
  end

  # On Linux, Ruby keeps the order of items that are equal, such as products with the
  # same price. In WebAssembly it doesn't, so equal items are compared by their place.
  alias_method :sort_in_any_order, :sort

  def sort
    return sort_in_any_order unless block_given?

    sorted = each_with_index.to_a.sort_in_any_order do |(item, place), (other, other_place)|
      order = yield(item, other)
      order == 0 ? place <=> other_place : order
    end
    sorted.map(&:first)
  end
end

# The gem's own lists use this one.
module Enumerable
  def sort(&compare)
    to_a.sort(&compare)
  end
end

# The filter `size` prints the bytes of a number: 8 or more in 64 bits, 4 in 32.
class Integer
  def size
    bytes = (bit_length + 7) / 8
    bytes < 8 ? 8 : bytes
  end
end

# The part of psych written in C requires this file, and can't find it by itself.
require "psych/syntax_error"
require "yaml"

# The gem reads its error messages from a file.
def YAML.load_file(path)
  YAML.load(LIBRARY.fetch(path))
end

require "liquid"
