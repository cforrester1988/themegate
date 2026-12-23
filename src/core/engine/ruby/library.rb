# Runs first and gives Ruby its library. This Ruby sees no files at all, so gate
# sends them on standard input: each one after a line with its name and its size.

LIBRARY = {}

def read_library
  $stdin.gets.to_i.times do
    name, size = $stdin.gets.split
    LIBRARY["/library/#{name}"] = $stdin.read(size.to_i).force_encoding("UTF-8")
  end
end

module Kernel
  alias_method :require_built_in, :require

  def require(name)
    path = name.start_with?("/") ? name : "/library/#{name}"
    path += ".rb" unless path.end_with?(".rb")
    # Parts written in C, such as strscan, are inside Ruby itself.
    return require_built_in(name) if $LOADED_FEATURES.include?(path) || !LIBRARY.key?(path)

    # Those parts can require a file too. They look in this list, not here.
    $LOADED_FEATURES << path
    RubyVM::InstructionSequence.compile(LIBRARY[path], path, path).eval
    true
  end

  def require_relative(name)
    require(File.expand_path(name, File.dirname(caller_locations(1, 1).first.path)))
  end
end

$LOAD_PATH.unshift("/library")
$stdin.binmode
read_library # Liquid and the parts of Ruby's library that it needs
read_library # gate's own files
$stdin.set_encoding("UTF-8")
require "main"
