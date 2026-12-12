require_relative '../lib/comma_seperated_ranges_parser'
require_relative '../lib/challenge'
require 'debug'

class TwoPartOne < Challenge
    def initialize
        super(parser: CommaSeperatedRangesParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(ranges)
        find_mirror_barcodes(ranges)

    end

    def find_mirror_barcodes(ranges)
        bad_barcodes = []
        mirror_digits = 0
        mirror_barcode = ""
        ranges.each do |range|
            mirror_barcode = range[0].to_s
            # take the first number of the range (the lower end of the range)
            # 
            # 1) if the first number of the range has an odd number of digits
            # then add one to the number of digits and set the first mirror candidate
            # barcode to the first possible mirror barcode with that many digits
            if mirror_barcode.length.odd?
                num_digits = mirror_barcode.length + 1
                mirror_size = num_digits / 2
                mirror_digits = 10.pow(mirror_size-1)
                mirror_barcode = mirror_digits.to_s + mirror_digits.to_s
            end 

            # 2) split the mirror barcode in half and use the larger of the two halves
            # as a counter to increment the mirror barcode as many times as needed to
            # reach past the end of the range
            half_mirror_barcode = mirror_barcode.length / 2
            first_half_mirror_barcode = mirror_barcode[0..half_mirror_barcode-1]
            second_half_mirror_barcode = mirror_barcode[half_mirror_barcode..-1]
            counter = 0

            if first_half_mirror_barcode.to_i >= second_half_mirror_barcode.to_i
                counter = first_half_mirror_barcode.to_i
            else
                counter = first_half_mirror_barcode.to_i + 1
            end

            while "#{counter}#{counter}".to_i <= range[1].to_i
                bad_barcodes << "#{counter}#{counter}".to_i
                counter += 1
            end
        end
        
        # convert all the bad barcodes into big decimal numbers, sum them
        # and return a string representation of the sum (wihtout the e notation)
        bad_barcodes.sum
    end

end

if __FILE__ == $0
   TwoPartOne.new.run
end