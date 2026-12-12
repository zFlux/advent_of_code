require_relative '../lib/list_of_lines_parser'
require_relative '../lib/challenge'
require_relative './lib/safe'
require 'debug'

class OnePartOne < Challenge
    def initialize
        super(parser: ListOfLinesParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(instructions)
        zero_counter = 0

        current_position = 50
        instructions.each do |instruction|
            next_position = Safe.turn_dial(nil, instruction, current_position)[:new_position]
            zero_counter += 1 if next_position == 0
            current_position = next_position
        end

        zero_counter
    end
end

if __FILE__ == $0
   OnePartOne.new.run
end