require 'minitest/autorun'
require_relative 'one_part_two'

class OnePartTwoTest < Minitest::Test

    def test_one_instruction
        assert_equal 1, OnePartTwo.new.solve(["L68"])
    end

    def test_two_instructions
        assert_equal 1, OnePartTwo.new.solve(["L68", "L30"])
    end

    def test_three_instructions
        assert_equal 2, OnePartTwo.new.solve(["L68", "L30", "R48"])
    end

    def test_four_instructions
        assert_equal 2, OnePartTwo.new.solve(["L68", "L30", "R48", "L5"])
    end

    def test_five_instructions
        assert_equal 3, OnePartTwo.new.solve(["L68", "L30", "R48", "L5", "R60"])
    end

    def test_six_instructions
        assert_equal 4, OnePartTwo.new.solve(["L68", "L30", "R48", "L5", "R60", "L55"])
    end

    def test_seven_instructions
        assert_equal 4, OnePartTwo.new.solve(["L68", "L30", "R48", "L5", "R60", "L55", "L1"])
    end

    def test_seven_instructions
        assert_equal 5, OnePartTwo.new.solve(["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99"])
    end

    def test_eight_instructions
        assert_equal 5, OnePartTwo.new.solve(["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14"])
    end

    def test_nine_instructions
        assert_equal 6, OnePartTwo.new.solve(["L68", "L30", "R48", "L5", "R60", "L55", "L1", "L99", "R14", "L82"])
    end

    # def test_continue_past_right_instructions
    #     assert_equal 2, OnePartTwo.new.solve(["R50", "R50"])
    # end

end