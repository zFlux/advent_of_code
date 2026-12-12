require_relative '../lib/list_of_lines_parser'
require_relative '../lib/challenge'
require_relative './lib/safe'
require 'debug'

class OnePartTwo < Challenge
    def initialize
        super(parser: ListOfLinesParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(instructions)
        zero_counter = 0

        current_position = 50
        instructions.each_with_index do |instruction, index|
            past_instruction = index > 0 ? instructions[index - 1] : nil
            result = Safe.turn_dial(past_instruction, instruction, current_position)

            # add the full turn count
            zero_counter += result[:past_zero]
            current_position = result[:new_position]
        end

        zero_counter
    end
end

if __FILE__ == $0
   OnePartTwo.new.run
end