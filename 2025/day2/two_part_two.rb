require_relative '../lib/comma_seperated_ranges_parser'
require_relative '../lib/challenge'
require 'debug'
require 'prime'

class TwoPartTwo < Challenge
    def initialize
        super(parser: CommaSeperatedRangesParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(ranges)
        find_repeating_digit_barcodes(ranges)
    end

    def find_repeating_digit_barcodes(ranges)
        repeating_digit_barcodes = []
        counter = 0

        ranges.each do |range|
            # 1) Find the length of the range minimum and the range maximum
            # 2) Loop between prime numbers between the two values using the index as the number of "repeats"
            #    a) for each "number of repeats", increment a counter and generate "repeat values" until 
            #       the values exceeds the range maximum. As long as the generated values are in the range, 
            #       add the value to the set
            # 3) Once the counter exceeds the range maximum, go to the next prime number and repeat the process
            # 4) After the loop completes sum the values in the set and return the result

            min_value = range[0].length
            max_value = range[1].length
            prime_numbers = (2..max_value).select { |num| num.prime? }

            prime_numbers.each do |dup_size|
                counter = 1
                dup_value = "#{counter.to_s * dup_size}".to_i
                while dup_value <= range[1].to_i
                    repeating_digit_barcodes << dup_value if dup_value >= range[0].to_i 
                    counter += 1
                    dup_value = "#{counter.to_s * dup_size}".to_i
                end
            end
        end
        # convert all the bad barcodes into big decimal numbers, sum them
        # and return a string representation of the sum (wihtout the e notation)
        repeating_digit_barcodes.uniq.sum
    end

    

end

if __FILE__ == $0
   TwoPartTwo.new.run
end