require_relative '../lib/challenge'
require_relative '../lib/single_character_array_parser'
require 'debug'

class SevenPartOne < Challenge
    def initialize
        super(parser: SingleCharacterArrayParser, 
              solver: self, 
              inputs: ["inputs/sample_input.txt", "inputs/input.txt"])
    end
    
    def solve(splitter_map)
        @splitter_count = 0
        for row in 0..splitter_map.length - 1
            for column in 0..splitter_map[0].length - 1
                if splitter_map[row][column] == "S" || splitter_map[row][column] == "|"
                    # if the character below is a . then add a beam character to the map
                    add_beam(splitter_map, row+1, column)

                    # if the character below is a ^ then add a beam character to the map
                    # on either side of the ^ (if those spaces exist and are .)
                    if splitter_map[row+1] && splitter_map[row+1][column] == "^"
                        add_beam(splitter_map, row+1, column-1)
                        add_beam(splitter_map, row+1, column+1)
                        @splitter_count += 1
                    end
                end
            end
        end
        @splitter_count
    end

    def add_beam(splitter_map, row, column)
        if splitter_map[row] && splitter_map[row][column] == "."
            splitter_map[row][column] = "|"
        end
    end
end

if __FILE__ == $0
   SevenPartOne.new.run
end