require_relative '../lib/challenge'
require_relative '../lib/single_character_array_parser'
require 'debug'

class FourPartOne < Challenge
    def initialize
        super(parser: SingleCharacterArrayParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(paper_roll_map)
        @paper_roll_map = paper_roll_map
        @last_row = paper_roll_map.length - 1
        @last_column = paper_roll_map[0].length - 1

        accessible_paper_rolls = []

        for row in 0..@last_row
            for column in 0..@last_column
                if @paper_roll_map[row][column] == "@" && number_of_adjacent_rolls(row, column) < 4
                    accessible_paper_rolls << [row, column]
                end
            end
        end
        accessible_paper_rolls.length
    end

    def number_of_adjacent_rolls(row, column)
        adjacent_rolls = 0
        # Check the 8 adjacent rolls clockwise from the top left
        adjacent_rolls += paper_roll_value(row - 1, column)
        adjacent_rolls += paper_roll_value(row - 1, column + 1)
        adjacent_rolls += paper_roll_value(row, column + 1)
        adjacent_rolls += paper_roll_value(row + 1, column + 1)
        adjacent_rolls += paper_roll_value(row + 1, column)
        adjacent_rolls += paper_roll_value(row + 1, column - 1)
        adjacent_rolls += paper_roll_value(row, column - 1)
        adjacent_rolls += paper_roll_value(row - 1, column - 1)

        adjacent_rolls
    end

    def paper_roll_value(row, column)
        return 0 if row > @last_row || column > @last_column || row < 0 || column < 0
        return @paper_roll_map[row][column] == "@" ? 1 : 0
    end

end

if __FILE__ == $0
   FourPartOne.new.run
end