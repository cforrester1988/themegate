# https://shopify.dev/docs/api/liquid/filters/default_errors

module FormFilters
  include FilterHelpers

  # "Generates default error messages for each possible value of `form.errors`". A form that
  # wasn't sent has none.
  def default_errors(errors)
    errors.nil? ? nil : unknown("default_errors with #{describe(errors)}")
  end
end
