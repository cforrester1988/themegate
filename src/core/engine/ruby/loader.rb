# Runs first and loads the rest. This Ruby sees no files at all, so gate sends them on
# standard input: each one after a line with its name and its size.

FILES = {}

def read_files
  $stdin.gets.to_i.times do
    name, size = $stdin.gets.split
    FILES["/library/#{name}"] = $stdin.read(size.to_i).force_encoding("UTF-8")
  end
end

module Kernel
  alias_method :require_built_in, :require

  def require(name)
    path = name.start_with?("/") ? name : "/library/#{name}"
    path += ".rb" unless path.end_with?(".rb")
    return false if $LOADED_FEATURES.include?(path)
    # Such as strscan, which is written in C and is a part of this Ruby.
    return require_built_in(name) unless FILES.key?(path)

    # Ruby's own list of what is loaded. It's noted before the file runs, so that two files
    # can require each other. The parts written in C look here too, because they don't
    # come through this method.
    $LOADED_FEATURES << path
    RubyVM::InstructionSequence.compile(FILES[path], path, path).eval
    true
  end

  def require_relative(name)
    require(File.expand_path(name, File.dirname(caller_locations(1, 1).first.path)))
  end
end

$LOAD_PATH.unshift("/library")
$stdin.binmode
read_files # Liquid and the parts of Ruby's library that it needs
read_files # gate's own files
$stdin.set_encoding("UTF-8")
require "main"
