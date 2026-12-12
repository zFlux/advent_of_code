require 'minitest/autorun'
require_relative 'one_part_one'

class OnePartOneTest < Minitest::Test
    def test_sample_input
        assert_equal 3, OnePartOne.new.solve(["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82"])
    end
end