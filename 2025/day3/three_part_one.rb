require_relative '../lib/challenge'
require_relative '../lib/single_digit_array_parser'
require 'debug'

class ThreePartOne < Challenge
    def initialize
        super(parser: SingleDigitArrayParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(battery_packs)
        battery_pack_maxes = []
        # loop through each battery pack
        battery_packs.each do |battery_pack|
            # for each battery pack find the index of the maximum number 
            # not considering the the last value in the array
            first_max_value = battery_pack[0..-2].max
            first_max_index = battery_pack.index(first_max_value)
            
            # find the max number from the max_index to the end of the array
            second_max_value = battery_pack[first_max_index+1..].max
            battery_pack_max = "#{first_max_value}#{second_max_value}".to_i
            battery_pack_maxes << battery_pack_max
        end
        battery_pack_maxes.sum
    end

end

if __FILE__ == $0
   ThreePartOne.new.run
end