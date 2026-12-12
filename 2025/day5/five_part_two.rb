require_relative '../lib/challenge'
require_relative '../lib/ingredient_inventory_parser'
require_relative 'lib/range_merger'
require 'debug'

class FivePartTwo < Challenge
    def initialize
        super(parser: IngredientInventoryParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(ingredient_inventory)
        # sort the fresh ingredient ranges by the start of the range
        ingredient_inventory[:fresh_ingredient_ranges] = ingredient_inventory[:fresh_ingredient_ranges].sort_by { |range| range[0].to_i }
        merged_fresh_ingredient_ranges = RangeMerger.merge(ingredient_inventory[:fresh_ingredient_ranges])
        # Count the size of all of the merged fresh ingredient ranges added together
        total_fresh = merged_fresh_ingredient_ranges.sum { |range| range[1].to_i - range[0].to_i + 1 }

        total_fresh
    end

end

if __FILE__ == $0
   FivePartTwo.new.run
end