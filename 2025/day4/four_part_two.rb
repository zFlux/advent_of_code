require_relative '../lib/challenge'
require_relative '../lib/single_character_array_parser'
require 'debug'

class FourPartTwo < Challenge
    def initialize
        super(parser: SingleCharacterArrayParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(paper_roll_map)
        @paper_roll_map = paper_roll_map
        @last_row = paper_roll_map.length - 1
        @last_column = paper_roll_map[0].length - 1
        @paper_rolls = []

        accessible_paper_roll = []
        accessible_paper_roll_sizes = []

        # For the first pass, collect the positions of all the paper rolls
        for row in 0..@last_row
            for column in 0..@last_column
                @paper_rolls << [row, column] if @paper_roll_map[row][column] == "@"
            end
        end

        # while we can still find accessible paper rolls, keep looking
        loop do
            accessible_paper_rolls = []
            @paper_rolls.each do |paper_roll|
                if number_of_adjacent_rolls(paper_roll[0], paper_roll[1]) < 4
                    accessible_paper_rolls << paper_roll
                end
            end

            break if accessible_paper_rolls.length == 0 || @paper_rolls.length == 0

            accessible_paper_roll_sizes << accessible_paper_rolls.length

            # loop through the accessible paper rolls, remove them from the list
            # and remove them from the paper roll map
            accessible_paper_rolls.each do |paper_roll|
                @paper_roll_map[paper_roll[0]][paper_roll[1]] = "."
                @paper_rolls.delete(paper_roll)
            end
        end

        accessible_paper_roll_sizes.sum
    end

    def number_of_adjacent_rolls(row, column)
        adjacent_rolls = 0
        # Check the 8 adjacent rolls clockwise from the top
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
   FourPartTwo.new.run
end