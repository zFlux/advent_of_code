require_relative '../lib/challenge'
require_relative '../lib/ingredient_inventory_parser'
require_relative 'lib/range_merger'
require_relative 'lib/binary_search'
require 'debug'

class FivePartOne < Challenge
    def initialize
        super(parser: IngredientInventoryParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(ingredient_inventory)
        # sort the fresh ingredient ranges by the start of the range
        ingredient_inventory[:fresh_ingredient_ranges] = ingredient_inventory[:fresh_ingredient_ranges].sort_by { |range| range[0].to_i }

        merged_fresh_ingredient_ranges = RangeMerger.merge(ingredient_inventory[:fresh_ingredient_ranges])

        fresh_ingredients = []
        # use a binary search on the merged and sorted ingredient ranges
        # to find if the ingredients given are within any of the ranges
        ingredient_inventory[:ingredients].each do |ingredient|
            exists = BinarySearch.search(merged_fresh_ingredient_ranges, ingredient)
            fresh_ingredients << ingredient if exists
        end

        binding.break
        fresh_ingredients.length
    end

end

if __FILE__ == $0
   FivePartOne.new.run
end