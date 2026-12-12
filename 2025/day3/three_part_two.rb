require_relative '../lib/challenge'
require_relative '../lib/single_digit_array_parser'
require 'debug'

class ThreePartTwo < Challenge

    REQUIRED_BATTERIES = 12

    def initialize
        super(parser: SingleDigitArrayParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(battery_packs)
        battery_pack_maxes = []

        battery_packs.each do |battery_pack|
            battery_pack_max = ""
            index = 0

            # while we have less that the required number of batteries
            while battery_pack_max.length < REQUIRED_BATTERIES
                # The seek window is the number of batteries over the minimum required batteries
                # needed to to reach the required number of batteries.
                # e.g. at the start of the loop, we need 12 batteries and we have 15, 
                # so the seek window for the first battery is 4. 3 plus the 1 battery 
                # we will have picked for the first battery
                required_batteries = REQUIRED_BATTERIES - battery_pack_max.length
                batteries_remaining = battery_pack.length - index 
                seek_window = batteries_remaining - required_batteries + 1

                # search for the maximum value in the seek window
                max_index, max_value = [0, 0]
                for i in index...(index + seek_window)
                    if battery_pack[i] > max_value
                        max_index, max_value = [i, battery_pack[i]]
                    end
                end

                # update the index to the next battery after
                # the latest maximum value
                index = max_index + 1
                # add the maximum value to the battery pack max
                battery_pack_max += max_value.to_s
            end

            battery_pack_maxes << battery_pack_max.to_i
        end
        battery_pack_maxes.sum
    end

end

if __FILE__ == $0
   ThreePartTwo.new.run
end