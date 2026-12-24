# Turns Shopify's tests for Liquid from YAML into JSON, one per line. Left out are
# those that need Ruby objects or Shopify's extensions, those for an older parser, and
# those that expect the engine to stop instead of printing something.

require "json"
require "shopify_liquid"

OTHER_FEATURES = /shopify|adversarial|ruby|drop|lax|binary|factory|resource/

def usable?(spec, features, modes)
  # Data that contains itself has no end, and gives an error at this depth.
  data = JSON.generate(spec["environment"] || {}, max_nesting: 20)
  files = spec["filesystem"] || {}

  features.none? { |feature| OTHER_FEATURES.match?(feature.to_s) } &&
    (modes.empty? || modes.include?("strict2")) &&
    # A Ruby object, or a date, which JSON doesn't have.
    !data.include?("instantiate:") && !data.match?(/"\d{4}-\d\d-\d\d/) &&
    spec["expected"].is_a?(String) &&
    files.is_a?(Hash) && files.values.all?(String)
rescue JSON::GeneratorError, JSON::NestingError
  false
end

JSON.parse($stdin.gets).each do |file, text|
  content = YAML.safe_load(text, permitted_classes: [Symbol, Date, Time, Range, Regexp], aliases: true)
  about = content.is_a?(Hash) ? content["_metadata"] || {} : {}
  specs = content.is_a?(Hash) ? content["specs"] || [] : content

  specs.each do |spec|
    features = (about["features"] || []) + (spec["features"] || [])
    modes = [spec["error_mode"] || about.dig("required_options", "error_mode")].flatten.compact
    next unless usable?(spec, features, modes.map { |mode| mode.to_s.delete(":") })

    puts JSON.generate({
      name: "#{file} #{spec["name"]}",
      template: spec["template"],
      data: spec["environment"] || {},
      snippets: spec["filesystem"] || {},
      expected: spec["expected"],
    })
  end
end
